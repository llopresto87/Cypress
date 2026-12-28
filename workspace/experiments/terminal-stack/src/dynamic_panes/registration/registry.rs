use super::launch::Cancellation;
#[cfg(unix)]
use super::{arguments, startup::Startup};
#[cfg(unix)]
use rustix::fs::{open, Mode, OFlags};
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs::File,
    io,
    path::{Path, PathBuf},
};

const MAX_PROJECTS: usize = 64;
#[cfg(unix)]
pub(crate) const EXEC_ARG: &str = "--internal-exec-registered-console";

#[derive(Clone, Copy, PartialEq, Eq)]
struct Identity {
    device: u64,
    inode: u64,
}

pub(in crate::dynamic_panes) type SavedIdentity = (u64, u64, u64, u32);

/// The durable form of a folder's identity: object identity plus creation time.
pub(super) fn saved_identity(
    metadata: &std::fs::Metadata,
    (device, inode): (u64, u64),
) -> Option<SavedIdentity> {
    let created = metadata
        .created()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    Some((
        durable_device(device),
        inode,
        created.as_secs(),
        created.subsec_nanos(),
    ))
}

/// The device number as kept in a saved identity. macOS renumbers volumes
/// across reboots and updates, so there the inode and creation time alone
/// identify the folder and the device is stored as 0. Elsewhere it is kept.
pub(super) fn durable_device(device: u64) -> u64 {
    if cfg!(target_os = "macos") {
        0
    } else {
        device
    }
}

#[cfg(unix)]
fn open_directory(path: &Path) -> io::Result<(File, Identity)> {
    let descriptor = open(
        path,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    let directory = File::from(descriptor);
    let (device, inode) = crate::fsid::file_identity(&directory)?;
    Ok((directory, Identity { device, inode }))
}

/// Windows: open the folder itself, never through a link, and take its identity.
#[cfg(windows)]
fn open_directory(path: &Path) -> io::Result<(File, Identity)> {
    use std::os::windows::fs::OpenOptionsExt;
    let directory = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(crate::winsys::FILE_FLAG_BACKUP_SEMANTICS | crate::winsys::FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let metadata = directory.metadata()?;
    if !metadata.is_dir() || crate::winsys::is_link_handle(&directory) {
        return Err(invalid("The registered project path is a link or not a folder"));
    }
    let (device, inode) = crate::fsid::file_identity(&directory)?;
    Ok((directory, Identity { device, inode }))
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

/// Whether an unregistered folder of the history is still at `path`. `saved` is
/// the identity recorded for it when it was registered, if the preferences held
/// one: a different folder there now means it was replaced. With none recorded
/// nothing shows a replacement, so a folder at the path counts as the same one.
pub(in crate::dynamic_panes) fn folder_still_there(path: &Path, saved: Option<SavedIdentity>) -> bool {
    match saved {
        Some(saved) => Project::restore(path.to_owned(), saved).is_ok(),
        None => open_directory(path).is_ok(),
    }
}

pub(in crate::dynamic_panes) struct Project {
    pub(in crate::dynamic_panes) path: PathBuf,
    identity: Identity,
    saved_identity: Option<SavedIdentity>,
    // Keep the registered inode alive so deleting it cannot permit inode reuse.
    _directory: File,
}

impl Project {
    pub(in crate::dynamic_panes) fn try_clone(&self) -> io::Result<Self> {
        Ok(Self {
            path: self.path.clone(),
            identity: self.identity,
            saved_identity: self.saved_identity,
            _directory: self._directory.try_clone()?,
        })
    }

    #[cfg(feature = "plant-link-check")]
    pub(in crate::dynamic_panes) fn load_plant(&self) -> io::Result<crate::plant::Plant> {
        crate::plant::Plant::open_expected(&self.path, Some(self.identity()))
    }

    pub(in crate::dynamic_panes) fn identity(&self) -> (u64, u64) {
        (self.identity.device, self.identity.inode)
    }

    /// The registered folder is still at its path and is the same folder: not
    /// moved away, deleted or replaced since it was registered.
    pub(in crate::dynamic_panes) fn still_in_place(&self) -> bool {
        open_directory(&self.path).is_ok_and(|(_, identity)| identity == self.identity)
    }

    pub(in crate::dynamic_panes) fn persistent_identity(&self) -> io::Result<SavedIdentity> {
        self.saved_identity
            .ok_or_else(|| invalid("This filesystem cannot establish a durable project identity"))
    }

    pub(super) fn restore(path: PathBuf, expected: SavedIdentity) -> io::Result<Self> {
        let (directory, identity) = open_directory(&path)?;
        let identity_now = (identity.device, identity.inode);
        let expected = (durable_device(expected.0), expected.1, expected.2, expected.3);
        if saved_identity(&directory.metadata()?, identity_now) != Some(expected)
            || crate::fsid::canonicalize(&path)? != path
        {
            return Err(invalid("Saved project directory changed"));
        }
        Ok(Self {
            path,
            identity,
            saved_identity: Some(expected),
            _directory: directory,
        })
    }

    fn validate(&self, executable: &Path) -> io::Result<()> {
        if open_directory(&self.path)?.1 != self.identity {
            return Err(invalid("The registered project folder was replaced"));
        }
        check_executable(executable)
    }

    #[cfg(unix)]
    pub(super) fn launch(
        &self,
        executable: &Path,
        argv: &[OsString],
        size: crate::terminal_geometry::TerminalSize,
        admission: crate::terminal_admission::Lease,
        cancel: &Cancellation,
    ) -> Result<crate::Session, Box<dyn std::error::Error>> {
        cancel.check()?;
        self.validate(executable)?;
        cancel.check()?;
        let startup = Startup::listen()
            .map_err(|error| io::Error::other(format!("Open launcher status socket: {error}")))?;
        let mut command = portable_pty::CommandBuilder::new(std::env::current_exe()?);
        command.arg(EXEC_ARG);
        command.arg(startup.path());
        command.arg(&self.path);
        command.arg(self.identity.device.to_string());
        command.arg(self.identity.inode.to_string());
        command.arg(executable);
        command.args(argv);
        cancel.check()?;
        let mut session = crate::Session::open_registered_console(command, size, admission)
            .map_err(|error| io::Error::other(format!("Start the PTY helper: {error}")))?;
        if let Err(error) = startup
            .check(session.registered_startup_pid()?, cancel)
            .and_then(|()| cancel.check())
            .and_then(|()| session.verify_registered_startup())
        {
            session.abort_registered_startup()?;
            return Err(io::Error::other(format!("Console helper startup: {error}")).into());
        }
        Ok(session)
    }
}

/// Windows: no descriptor-passing helper exists. The folder is re-checked by
/// identity immediately before the shell starts inside it by path.
#[cfg(windows)]
impl Project {
    pub(super) fn launch(
        &self,
        executable: &Path,
        argv: &[OsString],
        size: crate::terminal_geometry::TerminalSize,
        admission: crate::terminal_admission::Lease,
        cancel: &Cancellation,
    ) -> Result<crate::Session, Box<dyn std::error::Error>> {
        cancel.check()?;
        self.validate(executable)?;
        let mut command = portable_pty::CommandBuilder::new(executable);
        command.args(argv);
        cancel.check()?;
        let mut session =
            crate::Session::open_registered_console_in(command, &self.path, size, admission)
                .map_err(|error| io::Error::other(format!("Start the console: {error}")))?;
        if let Err(error) = cancel
            .check()
            .and_then(|()| session.verify_registered_startup())
        {
            session.abort_registered_startup()?;
            return Err(io::Error::other(format!("Console startup: {error}")).into());
        }
        Ok(session)
    }
}

#[cfg(unix)]
fn check_executable(path: &Path) -> io::Result<()> {
    if !path.is_absolute() {
        return Err(invalid("Enter the absolute path to an executable"));
    }
    if !path.metadata()?.is_file() {
        return Err(invalid("The executable must be a regular file"));
    }
    rustix::fs::access(path, rustix::fs::Access::EXEC_OK)?;
    Ok(())
}

#[cfg(windows)]
fn check_executable(path: &Path) -> io::Result<()> {
    if !path.is_absolute() {
        return Err(invalid("Enter the absolute path to an executable"));
    }
    if !path.metadata()?.is_file() {
        return Err(invalid("The executable must be a regular file"));
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
pub(in crate::dynamic_panes) enum Registration {
    New,
    Existing,
    Relocated,
}

#[derive(Default)]
pub(in crate::dynamic_panes) struct Registry {
    entries: BTreeMap<usize, Project>,
    next_id: usize,
}

impl Registry {
    pub(in crate::dynamic_panes) fn register(
        &mut self,
        path: &Path,
        display: impl FnOnce(usize, &Path) -> io::Result<()>,
    ) -> io::Result<(usize, Registration)> {
        if !path.is_absolute() {
            return Err(invalid("Enter an absolute project folder path"));
        }
        let path = crate::fsid::canonicalize(path)?;
        if !path
            .to_str()
            .is_some_and(|path| !path.chars().any(char::is_control))
        {
            return Err(invalid(
                "The canonical folder path contains characters this form cannot display",
            ));
        }
        let (directory, identity) = open_directory(&path)?;
        if let Some(index) = self
            .entries
            .iter()
            .find_map(|(&id, project)| (project.identity == identity).then_some(id))
        {
            let previous = self.entries.get_mut(&index).expect("registered project");
            if previous.path != path
                && !open_directory(&previous.path).is_ok_and(|(_, id)| id == identity)
            {
                display(index, &path)?;
                previous.path = path;
                return Ok((index, Registration::Relocated));
            }
            display(index, &previous.path)?;
            return Ok((index, Registration::Existing));
        }
        if self.entries.len() >= MAX_PROJECTS {
            return Err(invalid(
                "This session has reached its limit of 64 registered projects",
            ));
        }
        let durable = saved_identity(&directory.metadata()?, (identity.device, identity.inode));
        let index = self.next_id;
        let next = index
            .checked_add(1)
            .filter(|next| *next <= usize::MAX - 2)
            .ok_or_else(|| invalid("Project identities exhausted"))?;
        display(index, &path)?;
        self.next_id = next;
        self.entries.insert(
            index,
            Project {
                path,
                identity,
                saved_identity: durable,
                _directory: directory,
            },
        );
        Ok((index, Registration::New))
    }

    pub(in crate::dynamic_panes) fn add_restored(
        &mut self,
        project: Project,
        display: impl FnOnce(usize, &Path) -> io::Result<()>,
    ) -> io::Result<usize> {
        if let Some(index) = self
            .entries
            .iter()
            .find_map(|(&id, entry)| (entry.identity == project.identity).then_some(id))
        {
            return Ok(index);
        }
        if self.entries.len() >= MAX_PROJECTS {
            return Err(invalid("Too many saved projects"));
        }
        let index = self.next_id;
        let next = index
            .checked_add(1)
            .filter(|next| *next <= usize::MAX - 2)
            .ok_or_else(|| invalid("Project identities exhausted"))?;
        display(index, &project.path)?;
        self.next_id = next;
        self.entries.insert(index, project);
        Ok(index)
    }

    pub(in crate::dynamic_panes) fn find_persistent(
        &self,
        identity: SavedIdentity,
    ) -> Option<usize> {
        self.entries
            .iter()
            .find_map(|(&id, project)| (project.saved_identity == Some(identity)).then_some(id))
    }

    pub(in crate::dynamic_panes) fn remove(&mut self, index: usize) -> Option<Project> {
        self.entries.remove(&index)
    }

    pub(in crate::dynamic_panes) fn get(&self, index: usize) -> Option<&Project> {
        self.entries.get(&index)
    }

    /// Every registered project with its session-local id, in id order.
    pub(in crate::dynamic_panes) fn iter(&self) -> impl Iterator<Item = (usize, &Project)> {
        self.entries.iter().map(|(&id, project)| (id, project))
    }
}

#[cfg(unix)]
pub(crate) fn exec_registered(args: impl IntoIterator<Item = OsString>) -> io::Result<()> {
    let mut args = args.into_iter();
    let status_path = args
        .next()
        .ok_or_else(|| invalid("Missing launcher status path"))?;
    let parent = rustix::process::getppid()
        .ok_or_else(|| invalid("The console launcher parent has exited"))?
        .as_raw_nonzero()
        .get();
    Startup::report(Path::new(&status_path), parent, |ready| {
        launch_verified(args, ready)
    })
}

#[cfg(unix)]
fn launch_verified(
    mut args: impl Iterator<Item = OsString>,
    ready: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    let path = args
        .next()
        .ok_or_else(|| invalid("Missing registered directory"))?;
    let mut number = || {
        args.next()
            .and_then(|value| value.to_str()?.parse().ok())
            .ok_or_else(|| invalid("Invalid registered project identity"))
    };
    let expected = Identity {
        device: number()?,
        inode: number()?,
    };
    let executable = args.next().ok_or_else(|| invalid("Missing executable"))?;
    if !Path::new(&path).is_absolute() {
        return Err(invalid("Invalid registered console arguments"));
    }
    let argv = arguments::collect(args).map_err(invalid)?;
    check_executable(Path::new(&executable))?;
    let (directory, actual) = open_directory(Path::new(&path))?;
    if actual != expected {
        return Err(invalid("The registered project folder was replaced"));
    }
    // portable-pty opens its launcher from a known directory. Only the process
    // that owns this verified directory handle may change into it and exec.
    rustix::process::fchdir(&directory)?;
    ready()?;
    Err(std::process::Command::new(executable)
        .args(argv)
        .env("PWD", path)
        .exec())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    #[test]
    fn helper_rejects_excess_arguments_before_authorizing_exec() {
        let args = [
            OsString::from("/"),
            OsString::from("0"),
            OsString::from("0"),
            OsString::from("/usr/bin/true"),
        ]
        .into_iter()
        .chain(std::iter::repeat_n(OsString::new(), 33));
        let error =
            launch_verified(args, || panic!("oversized argument vector authorized")).unwrap_err();
        assert!(error.to_string().contains("at most 32 arguments"));
    }

    fn shown(_: usize, _: &Path) -> io::Result<()> {
        Ok(())
    }

    #[test]
    fn registration_deduplicates_an_alias_and_keeps_stable_identity() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
        let root = scratch.working_directory(false)?;
        let first = root.join("first");
        let alias = root.join("alias");
        fs::create_dir(&first)?;
        symlink(&first, &alias)?;
        let result = (|| {
            let mut registry = Registry::default();
            assert!(registry
                .register(&first, |_, _| Err(io::Error::other("failed display")))
                .is_err());
            assert!(registry.get(0).is_none());
            assert_eq!(registry.register(&first, shown)?, (0, Registration::New));
            assert_eq!(
                registry.register(&alias, shown)?,
                (0, Registration::Existing)
            );
            assert_eq!(registry.get(0).unwrap().path, first.canonicalize()?);
            assert!(registry
                .get(0)
                .unwrap()
                .validate(Path::new("/bin/sh"))
                .is_ok());
            assert!(registry.get(0).unwrap().validate(Path::new("sh")).is_err());
            Ok(())
        })();
        fs::remove_file(alias)?;
        fs::remove_dir(first)?;
        result
    }

    #[test]
    fn forgetting_keeps_other_ids_and_never_reuses_the_removed_id() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
        let first = scratch.working_directory(false)?;
        let second = scratch.working_directory(true)?;
        let mut registry = Registry::default();
        let (old, _) = registry.register(first, shown)?;
        let (other, _) = registry.register(second, shown)?;
        assert!(registry.remove(old).is_some());
        assert!(registry.get(old).is_none());
        assert_eq!(registry.get(other).unwrap().path, second.canonicalize()?);
        let (new, outcome) = registry.register(first, shown)?;
        assert_eq!(outcome, Registration::New);
        assert!(new > other);
        assert!(registry.get(old).is_none());
        Ok(())
    }

    #[test]
    fn replacement_fails_closed_even_after_the_helper_was_prepared() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
        let root = scratch.working_directory(false)?;
        let first = root.join("first");
        let original = root.join("original");
        fs::create_dir(&first)?;
        let result = (|| {
            let mut registry = Registry::default();
            registry.register(&first, shown)?;
            let project = registry.get(0).unwrap();
            let canonical = first.canonicalize()?;
            fs::rename(&first, &original)?;
            fs::create_dir(&first)?;
            assert!(project.validate(Path::new("/bin/sh")).is_err());
            // Wrong identity must stop without ever executing this program.
            let error = launch_verified(
                [
                    canonical.into_os_string(),
                    project.identity.device.to_string().into(),
                    project.identity.inode.to_string().into(),
                    "/usr/bin/false".into(),
                ]
                .into_iter(),
                || panic!("a replaced cwd must never authorize exec"),
            )
            .unwrap_err();
            assert!(error.to_string().contains("replaced"));
            assert_eq!(
                registry.register(&original, shown)?,
                (0, Registration::Relocated)
            );
            assert!(registry
                .get(0)
                .unwrap()
                .validate(Path::new("/bin/sh"))
                .is_ok());
            assert_eq!(registry.register(&first, shown)?, (1, Registration::New));
            Ok(())
        })();
        fs::remove_dir(first)?;
        fs::remove_dir(original)?;
        result
    }
}
