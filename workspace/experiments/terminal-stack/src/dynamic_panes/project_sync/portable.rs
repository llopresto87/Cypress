//! The selected-project watcher for Linux (inotify) and Windows
//! (`ReadDirectoryChangesW`), with the same subscription set, quiet period,
//! bounds and outcome semantics as the macOS watcher in the parent module.
//!
//! The watcher is read-only and never follows a link out of the plant: every
//! directory and file it subscribes to is first opened through the plant's
//! confined, no-follow `watch_*` accessors, and the kernel subscription is made
//! on that already-opened object, never on a path.

use super::{retarget, Changes, Document, Outcomes, Target};
use crate::plant::{Collection, FileVersion, Plant};
#[cfg(windows)]
use std::ffi::OsString;
use std::{
    collections::BTreeMap,
    fs::File,
    io,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

const QUIET: Duration = Duration::from_millis(140);
const MAX_DELAY: Duration = Duration::from_millis(700);
const MAX_PARENT_DEPTH: usize = 16;
const MAX_HANDLES: usize = 24;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Directory { catalog: bool },
    Seed,
    GitDirectory,
    GitHead,
    Document,
    Image,
}

/// One kernel notification for a subscribed object.
struct Note {
    kind: Kind,
    /// The subscribed object itself was deleted, renamed or revoked.
    breaks: bool,
    /// Notifications were lost; the subscription must be treated as changed.
    lost: bool,
    /// The failing subscription, not a change.
    failed: bool,
}

enum Wait {
    Timeout,
    /// A control command (or a stop) is pending; discard stale notifications.
    Woken,
    Notes(Vec<Note>),
    /// Only the inotify backend can fail outright (a polling or read error).
    #[cfg_attr(windows, allow(dead_code))]
    Failed,
}

#[cfg(target_os = "linux")]
use linux::{Source, Wake};
#[cfg(windows)]
use windows::{Source, Wake};

enum Command {
    Set(u64, Option<(Target, Plant)>),
    Stop,
}

struct Shared {
    wake: Wake,
    command: Mutex<Option<Command>>,
    outcome: Mutex<Outcomes>,
    alive: AtomicBool,
}

pub(in crate::dynamic_panes) struct Sync {
    shared: Arc<Shared>,
    key: Option<Target>,
    generation: u64,
}

impl Sync {
    pub(in crate::dynamic_panes) fn new() -> io::Result<Self> {
        let shared = Arc::new(Shared {
            wake: Wake::new()?,
            command: Mutex::new(None),
            outcome: Mutex::default(),
            alive: AtomicBool::new(true),
        });
        let worker = shared.clone();
        thread::Builder::new()
            .name("selected-project-watch".into())
            .spawn(move || {
                worker_loop(&worker);
                worker.alive.store(false, Ordering::Release);
                fltk::app::awake();
            })?;
        Ok(Self {
            shared,
            key: None,
            generation: 0,
        })
    }

    pub(in crate::dynamic_panes) fn set(&mut self, next: Option<(Target, Plant)>) {
        if self.key.as_ref() == next.as_ref().map(|(key, _)| key) {
            return;
        }
        self.key = next.as_ref().map(|(key, _)| key.clone());
        self.generation = self.generation.wrapping_add(1);
        *self.shared.command.lock().unwrap() = Some(Command::Set(self.generation, next));
        if self.shared.wake.wake().is_err() {
            publish(
                &self.shared,
                self.generation,
                Changes {
                    unavailable: true,
                    ..Changes::default()
                },
            );
        }
    }

    pub(in crate::dynamic_panes) fn failed(&self) -> bool {
        !self.shared.alive.load(Ordering::Acquire)
    }

    pub(in crate::dynamic_panes) fn poll(&self) -> Option<Changes> {
        self.key.as_ref()?;
        self.shared
            .outcome
            .lock()
            .unwrap()
            .take_current(self.generation)
    }
}

impl Drop for Sync {
    fn drop(&mut self) {
        *self.shared.command.lock().unwrap() = Some(Command::Stop);
        let _ = self.shared.wake.wake();
    }
}

fn publish(shared: &Shared, generation: u64, changes: Changes) {
    let wake = shared.outcome.lock().unwrap().push(generation, changes);
    if wake {
        crate::wake_ui();
    }
}

struct Installed {
    generation: u64,
    target: Target,
    plant: Plant,
    source: Option<Source>,
    handles: usize,
    git_head_version: Option<FileVersion>,
}

fn include_ancestors(paths: &mut BTreeMap<PathBuf, bool>, path: &Path, catalog: bool) -> bool {
    if path.components().count() > MAX_PARENT_DEPTH {
        return false;
    }
    for ancestor in path.ancestors() {
        *paths.entry(ancestor.to_owned()).or_default() |= catalog;
    }
    true
}

impl Installed {
    fn new(
        wake: &Wake,
        generation: u64,
        target: Target,
        plant: Plant,
        initial: bool,
    ) -> (Self, Changes) {
        let mut watch = Self {
            generation,
            target,
            plant,
            source: None,
            handles: 0,
            git_head_version: None,
        };
        let mut changes = Changes {
            catalog_attached: initial && watch.target.collection.is_some(),
            armed: true,
            ..Changes::default()
        };
        match Source::new(wake) {
            Ok(source) => watch.source = Some(source),
            Err(_) => {
                changes.unavailable = true;
                return (watch, changes);
            }
        }
        let root = match watch.plant.watch_root() {
            Ok(root) => root,
            Err(_) => {
                changes.metadata = true;
                changes.unavailable = true;
                return (watch, changes);
            }
        };
        let mut paths = BTreeMap::new();
        include_ancestors(&mut paths, Path::new("docs/graph"), false);
        include_ancestors(&mut paths, Path::new(".cypress"), false);
        if let Some(collection) = watch.target.collection {
            let path = Plant::collection_watch_path(collection);
            changes.unavailable |= !include_ancestors(&mut paths, &path, true);
        }
        let overview = watch.target.collection == Some(Collection::Index);
        if let Some(parent) = watch
            .target
            .document
            .as_ref()
            .and_then(|doc| doc.path.parent())
        {
            changes.unavailable |= !include_ancestors(&mut paths, parent, false);
        }
        if let Some(parent) = watch
            .target
            .image
            .as_ref()
            .and_then(|image| image.path.parent())
        {
            changes.image |= !include_ancestors(&mut paths, parent, false);
        }
        let catalog = paths.remove(Path::new("")).unwrap_or_default();
        watch.add(root, Kind::Directory { catalog }, Path::new(""), &mut changes);
        for (path, catalog) in paths {
            match watch.plant.watch_directory(&path) {
                Ok(file) => watch.add(file, Kind::Directory { catalog }, &path, &mut changes),
                // A watched ancestor will report creation of the missing component.
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(_) => changes.unavailable = true,
            }
        }
        match watch.plant.watch_seed() {
            Ok(file) => watch.add(file, Kind::Seed, Path::new(".cypress/seed.json"), &mut changes),
            Err(_) => changes.unavailable = true,
        }
        if overview {
            let mut git = Changes::default();
            match watch.plant.watch_directory(Path::new(".git")) {
                Ok(directory) => {
                    watch.add(directory, Kind::GitDirectory, Path::new(".git"), &mut git);
                    match watch.plant.watch_git_head() {
                        Ok((file, version)) => {
                            watch.git_head_version = Some(version);
                            watch.add(file, Kind::GitHead, Path::new(".git/HEAD"), &mut git);
                        }
                        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                        Err(_) => git.unavailable = true,
                    }
                }
                // Missing .git can be created under the watched project root.
                // A Git pointer file denotes a checkout this reader does not follow.
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                    ) => {}
                Err(_) => git.unavailable = true,
            }
            changes.git_unavailable = git.unavailable;
        }
        if let Some(document) = &watch.target.document {
            let relative = document.path.clone();
            match watch.plant.watch_document(&document.path) {
                Ok((file, version)) => {
                    changes.document = version != document.version;
                    watch.add(file, Kind::Document, &relative, &mut changes);
                }
                Err(_) => changes.document = true,
            }
        }
        if let Some(image) = &watch.target.image {
            let relative = image.path.clone();
            match watch.plant.watch_png(&image.path) {
                Ok((file, version)) => {
                    changes.image |= version != image.version;
                    let mut asset = Changes::default();
                    watch.add(file, Kind::Image, &relative, &mut asset);
                    changes.image |= asset.unavailable;
                }
                Err(_) => changes.image = true,
            }
        }
        if watch.plant.watch_root().is_err() {
            watch.source = None;
            watch.handles = 0;
            changes.metadata = true;
            changes.unavailable = true;
        }
        (watch, changes)
    }

    fn add(&mut self, file: File, kind: Kind, relative: &Path, changes: &mut Changes) {
        let Some(source) = self.source.as_mut() else {
            changes.unavailable = true;
            return;
        };
        if self.handles >= MAX_HANDLES || source.add(file, kind, relative).is_err() {
            changes.unavailable = true;
            return;
        }
        self.handles += 1;
    }

    fn observe(&self, note: &Note, changes: &mut Changes) {
        let failed = note.failed;
        if matches!(note.kind, Kind::GitDirectory | Kind::GitHead) {
            changes.git_unavailable |= failed;
        } else {
            changes.unavailable |= failed;
        }
        if note.lost {
            // Notifications were dropped: every subscribed view may be stale.
            changes.catalog = true;
            changes.metadata |= matches!(note.kind, Kind::Seed);
            changes.rearm = true;
            return;
        }
        match note.kind {
            Kind::Directory { catalog } => {
                changes.catalog |= catalog;
                changes.rearm = true;
            }
            Kind::Seed => changes.metadata = true,
            Kind::GitDirectory | Kind::GitHead => changes.rearm = true,
            Kind::Document | Kind::Image => changes.rearm |= note.breaks,
        }
    }
}

fn is_current(plant: &Plant, doc: &Document) -> bool {
    plant
        .watch_document(&doc.path)
        .is_ok_and(|(_, current)| doc.version == current)
}

fn worker_loop(shared: &Shared) {
    let mut installed = None::<Installed>;
    let mut dirty = Changes::default();
    let mut debounce = None::<(Instant, Instant)>;
    loop {
        let command = shared.command.lock().unwrap().take();
        match command {
            Some(Command::Stop) => return,
            Some(Command::Set(generation, next)) => {
                let previous = installed.take();
                let carry = retarget(
                    &shared.outcome,
                    previous
                        .as_ref()
                        .map(|old| (old.generation, &old.target, &old.plant)),
                    next.as_ref(),
                    generation,
                    &mut dirty,
                );
                debounce = debounce.filter(|_| dirty.catalog || dirty.metadata);
                if let Some((target, plant)) = next {
                    let (watch, mut changes) =
                        Installed::new(&shared.wake, generation, target, plant, !carry);
                    let mut previous = previous;
                    // The old watch is still subscribed: what changed before the
                    // new one was is queued on it, and read here. The catalog and
                    // metadata changes are the ones a retarget carries.
                    if let Some(old) = previous.as_mut().filter(|_| carry) {
                        let notes = old.source.as_mut().map_or_else(Vec::new, Source::pending);
                        let mut missed = Changes::default();
                        for note in &notes {
                            old.observe(note, &mut missed);
                        }
                        dirty.metadata |= missed.metadata;
                        dirty.catalog |= missed.catalog;
                        if missed.metadata || missed.catalog {
                            let now = Instant::now();
                            debounce.get_or_insert((now, now + QUIET));
                        }
                    }
                    // A HEAD the old watch saw move but had not compared yet is
                    // compared here.
                    let git_head_version = previous.and_then(|old| old.git_head_version);
                    changes.catalog |= carry && git_head_version != watch.git_head_version;
                    publish(shared, generation, changes);
                    installed = Some(watch);
                }
            }
            None => {}
        }
        let now = Instant::now();
        let remaining = debounce.map(|(_, deadline)| deadline.saturating_duration_since(now));
        if remaining == Some(Duration::ZERO) {
            if let Some(watch) = &installed {
                dirty.metadata |= watch.plant.watch_root().is_err();
                dirty.document = watch
                    .target
                    .document
                    .as_ref()
                    .is_some_and(|doc| dirty.metadata || !is_current(&watch.plant, doc));
                dirty.image |= watch.target.image.as_ref().is_some_and(|image| {
                    dirty.metadata
                        || !watch
                            .plant
                            .watch_png(&image.path)
                            .is_ok_and(|(_, version)| version == image.version)
                });
                let generation = watch.generation;
                if dirty.rearm && !dirty.metadata {
                    let (updated, changes) = Installed::new(
                        &shared.wake,
                        generation,
                        watch.target.clone(),
                        watch.plant.clone(),
                        false,
                    );
                    dirty.metadata |= changes.metadata;
                    dirty.document |= changes.document;
                    dirty.image |= changes.image;
                    dirty.unavailable |= changes.unavailable;
                    dirty.catalog |= watch.git_head_version != updated.git_head_version;
                    dirty.git_unavailable = changes.git_unavailable;
                    dirty.armed |= changes.armed;
                    installed = Some(updated);
                }
                publish(shared, generation, std::mem::take(&mut dirty));
            }
            debounce = None;
            continue;
        }

        let outcome = match installed.as_mut().and_then(|watch| watch.source.as_mut()) {
            Some(source) => source.wait(&shared.wake, remaining),
            None => shared.wake.wait_idle(remaining),
        };
        match outcome {
            Wait::Timeout => {}
            // A new target is handled before any older notification.
            Wait::Woken => continue,
            Wait::Failed => {
                if let Some(watch) = &installed {
                    publish(
                        shared,
                        watch.generation,
                        Changes {
                            unavailable: true,
                            ..Changes::default()
                        },
                    );
                }
                return;
            }
            Wait::Notes(notes) => {
                if let Some(watch) = &installed {
                    for note in &notes {
                        watch.observe(note, &mut dirty);
                    }
                    if !notes.is_empty() {
                        let now = Instant::now();
                        let first = debounce.map_or(now, |(first, _)| first);
                        debounce = Some((first, (now + QUIET).min(first + MAX_DELAY)));
                    }
                }
            }
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use rustix::{
        event::{eventfd, poll, EventfdFlags, PollFd, PollFlags},
        fd::{AsFd, AsRawFd, OwnedFd},
        fs::inotify::{self, CreateFlags, ReadFlags, WatchFlags},
        io::Errno,
        time::Timespec,
    };
    use std::mem::MaybeUninit;

    pub(super) struct Wake {
        fd: OwnedFd,
    }

    impl Wake {
        pub(super) fn new() -> io::Result<Self> {
            let fd = eventfd(0, EventfdFlags::CLOEXEC | EventfdFlags::NONBLOCK)?;
            Ok(Self { fd })
        }

        pub(super) fn wake(&self) -> io::Result<()> {
            match rustix::io::write(&self.fd, &1u64.to_ne_bytes()) {
                Ok(_) | Err(Errno::AGAIN) => Ok(()),
                Err(error) => Err(error.into()),
            }
        }

        fn drain(&self) {
            let mut counter = [0u8; 8];
            let _ = rustix::io::read(&self.fd, &mut counter);
        }

        /// Wait for a command while nothing is subscribed.
        pub(super) fn wait_idle(&self, timeout: Option<Duration>) -> Wait {
            let mut fds = [PollFd::new(&self.fd, PollFlags::IN)];
            match poll_for(&mut fds, timeout) {
                Ok(0) => Wait::Timeout,
                Ok(_) => {
                    self.drain();
                    Wait::Woken
                }
                Err(Errno::INTR) => Wait::Timeout,
                Err(_) => Wait::Failed,
            }
        }
    }

    fn poll_for(fds: &mut [PollFd<'_>], timeout: Option<Duration>) -> Result<usize, Errno> {
        let timeout = timeout.map(|value| Timespec {
            tv_sec: value.as_secs() as _,
            tv_nsec: value.subsec_nanos() as _,
        });
        poll(fds, timeout.as_ref())
    }

    pub(super) struct Source {
        inotify: OwnedFd,
        marks: Vec<(i32, Kind)>,
    }

    impl Source {
        pub(super) fn new(_wake: &Wake) -> io::Result<Self> {
            let inotify = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK)?;
            Ok(Self {
                inotify,
                marks: Vec::with_capacity(MAX_HANDLES),
            })
        }

        /// Subscribe to the object behind an already-opened, confined handle.
        /// `/proc/self/fd/N` names that open object, so no path inside the
        /// plant is resolved again and a link swapped in later is not followed.
        pub(super) fn add(&mut self, file: File, kind: Kind, _relative: &Path) -> io::Result<()> {
            let directory = matches!(
                kind,
                Kind::Directory { .. } | Kind::GitDirectory
            );
            let mut flags =
                WatchFlags::ATTRIB | WatchFlags::DELETE_SELF | WatchFlags::MOVE_SELF;
            if directory {
                flags |=
                    WatchFlags::ONLYDIR | WatchFlags::CREATE | WatchFlags::DELETE | WatchFlags::MOVE;
            } else {
                flags |= WatchFlags::MODIFY;
            }
            let link = format!("/proc/self/fd/{}", file.as_raw_fd());
            let wd = inotify::add_watch(&self.inotify, link.as_str(), flags)?;
            self.marks.push((wd, kind));
            // The watch lives on the inode; the descriptor is no longer needed.
            drop(file);
            Ok(())
        }

        pub(super) fn wait(&mut self, wake: &Wake, timeout: Option<Duration>) -> Wait {
            let mut fds = [
                PollFd::new(&wake.fd, PollFlags::IN),
                PollFd::new(&self.inotify, PollFlags::IN),
            ];
            match poll_for(&mut fds, timeout) {
                Ok(0) => return Wait::Timeout,
                Ok(_) => {}
                Err(Errno::INTR) => return Wait::Timeout,
                Err(_) => return Wait::Failed,
            }
            if !fds[0].revents().is_empty() {
                wake.drain();
                return Wait::Woken;
            }
            match self.read() {
                Some(notes) => Wait::Notes(notes),
                None => Wait::Failed,
            }
        }

        /// The notifications queued now, without waiting.
        pub(super) fn pending(&mut self) -> Vec<Note> {
            self.read().unwrap_or_default()
        }

        /// Everything the descriptor holds; `None` when reading it failed.
        fn read(&mut self) -> Option<Vec<Note>> {
            let mut notes = Vec::new();
            let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
            let mut reader = inotify::Reader::new(self.inotify.as_fd(), &mut buffer);
            loop {
                match reader.next() {
                    Ok(event) => {
                        let flags = event.events();
                        let lost = flags.contains(ReadFlags::QUEUE_OVERFLOW);
                        let breaks = flags.intersects(
                            ReadFlags::DELETE_SELF | ReadFlags::MOVE_SELF | ReadFlags::IGNORED,
                        );
                        if lost {
                            // The queue overflowed: attribute it to every mark.
                            for (_, kind) in &self.marks {
                                notes.push(Note {
                                    kind: *kind,
                                    breaks: true,
                                    lost: true,
                                    failed: false,
                                });
                            }
                            continue;
                        }
                        for (wd, kind) in &self.marks {
                            if *wd == event.wd() {
                                notes.push(Note {
                                    kind: *kind,
                                    breaks,
                                    lost: false,
                                    failed: false,
                                });
                            }
                        }
                    }
                    Err(Errno::AGAIN) => break,
                    Err(_) => return None,
                }
            }
            Some(notes)
        }
    }
}

#[cfg(windows)]
mod windows {
    use super::*;
    use std::{
        mem::MaybeUninit,
        os::windows::{
            fs::OpenOptionsExt,
            io::{AsRawHandle, FromRawHandle, IntoRawHandle, OwnedHandle},
        },
        sync::{atomic::AtomicU64, Condvar},
    };
    use windows_sys::Win32::{
        Foundation::{CloseHandle, GetLastError, ERROR_OPERATION_ABORTED, HANDLE},
        Storage::FileSystem::{
            GetFileInformationByHandle, GetFinalPathNameByHandleW, ReadDirectoryChangesW,
            BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
            FILE_FLAG_OPEN_REPARSE_POINT, FILE_FLAG_OVERLAPPED, FILE_LIST_DIRECTORY,
            FILE_NOTIFY_CHANGE_ATTRIBUTES, FILE_NOTIFY_CHANGE_CREATION,
            FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME,
            FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_NOTIFY_CHANGE_SIZE, FILE_SHARE_DELETE,
            FILE_SHARE_READ, FILE_SHARE_WRITE,
        },
        System::{
            Threading::{CreateEventW, ResetEvent},
            IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED},
        },
    };

    const FILE_ACTION_REMOVED: u32 = 2;
    const FILE_ACTION_RENAMED_OLD_NAME: u32 = 4;
    const BUFFER_WORDS: usize = 4096;

    static SERIAL: AtomicU64 = AtomicU64::new(1);

    enum Raw {
        Entries(usize, Vec<(u32, OsString)>),
        Lost(usize),
        Failed(usize),
    }

    #[derive(Default)]
    struct State {
        woken: bool,
        raw: Vec<(u64, Raw)>,
    }

    struct Signal {
        state: Mutex<State>,
        changed: Condvar,
    }

    enum Waited {
        Timeout,
        Woken,
        Raw(Vec<Raw>),
    }

    pub(super) struct Wake {
        signal: Arc<Signal>,
    }

    impl Wake {
        pub(super) fn new() -> io::Result<Self> {
            Ok(Self {
                signal: Arc::new(Signal {
                    state: Mutex::new(State::default()),
                    changed: Condvar::new(),
                }),
            })
        }

        pub(super) fn wake(&self) -> io::Result<()> {
            self.signal.state.lock().unwrap().woken = true;
            self.signal.changed.notify_all();
            Ok(())
        }

        /// Wait for a command while nothing is subscribed.
        pub(super) fn wait_idle(&self, timeout: Option<Duration>) -> Wait {
            match wait_state(&self.signal, 0, timeout) {
                Waited::Timeout => Wait::Timeout,
                _ => Wait::Woken,
            }
        }
    }

    fn wait_state(signal: &Signal, serial: u64, timeout: Option<Duration>) -> Waited {
        let deadline = timeout.map(|value| Instant::now() + value);
        let mut state = signal.state.lock().unwrap();
        loop {
            if state.woken {
                state.woken = false;
                // Queued notifications stay: a retarget reads the old source's
                // (`Source::pending`), and the next wait drops other sources'.
                return Waited::Woken;
            }
            // Notifications from a superseded subscription set are stale.
            state.raw.retain(|(source, _)| *source == serial);
            if !state.raw.is_empty() {
                return Waited::Raw(state.raw.drain(..).map(|(_, raw)| raw).collect());
            }
            match deadline {
                None => state = signal.changed.wait(state).unwrap(),
                Some(deadline) => {
                    let now = Instant::now();
                    if now >= deadline {
                        return Waited::Timeout;
                    }
                    state = signal
                        .changed
                        .wait_timeout(state, deadline - now)
                        .unwrap()
                        .0;
                }
            }
        }
    }

    struct Reader {
        handle: Option<OwnedHandle>,
        stop: Arc<AtomicBool>,
        thread: Option<thread::JoinHandle<()>>,
    }

    pub(super) struct Source {
        serial: u64,
        signal: Arc<Signal>,
        readers: Vec<Reader>,
        /// Relative path and kind of each directory reader, by index.
        directories: Vec<(PathBuf, Kind)>,
        /// Files have no notification of their own: their parent directory
        /// reports them, matched by name.
        files: Vec<(PathBuf, Kind)>,
    }

    impl Source {
        pub(super) fn new(wake: &Wake) -> io::Result<Self> {
            Ok(Self {
                serial: SERIAL.fetch_add(1, Ordering::Relaxed),
                signal: wake.signal.clone(),
                readers: Vec::new(),
                directories: Vec::new(),
                files: Vec::new(),
            })
        }

        pub(super) fn add(&mut self, file: File, kind: Kind, relative: &Path) -> io::Result<()> {
            if !matches!(kind, Kind::Directory { .. } | Kind::GitDirectory) {
                self.files.push((relative.to_owned(), kind));
                return Ok(());
            }
            // A new, overlapped file object for the same directory. It must not
            // share the plant reader's file object: a synchronous wait on that
            // one would block the reader's own I/O. The object is reopened by
            // the confined handle's final path and then proven to be the very
            // same directory (volume and file index) and not a link, so a path
            // swapped in between is rejected rather than watched.
            let handle = reopen_for_watching(&file).inspect_err(|error| {
                eprintln!("Project watcher: reopening a directory failed: {error}");
            })?;
            let stop = Arc::new(AtomicBool::new(false));
            let index = self.directories.len();
            let address = handle.as_raw_handle() as usize;
            let (issued, first_read) = std::sync::mpsc::channel();
            let thread = {
                let stop = stop.clone();
                let signal = self.signal.clone();
                let serial = self.serial;
                thread::Builder::new()
                    .name("selected-project-dir-watch".into())
                    .spawn(move || {
                        read_changes(address as HANDLE, &stop, &signal, serial, index, &issued)
                    })?
            };
            // Windows reports nothing that happens before the first
            // ReadDirectoryChangesW call is in flight, so the subscription is
            // not armed until the reader thread has issued it (bounded: a
            // reader that cannot start reports its failure instead).
            let _ = first_read.recv_timeout(Duration::from_secs(5));
            self.directories.push((relative.to_owned(), kind));
            self.readers.push(Reader {
                handle: Some(handle),
                stop,
                thread: Some(thread),
            });
            Ok(())
        }

        pub(super) fn wait(&mut self, wake: &Wake, timeout: Option<Duration>) -> Wait {
            match wait_state(&wake.signal, self.serial, timeout) {
                Waited::Timeout => Wait::Timeout,
                Waited::Woken => Wait::Woken,
                Waited::Raw(raw) => Wait::Notes(self.notes(raw)),
            }
        }

        /// The notifications queued now for this source, without waiting.
        pub(super) fn pending(&mut self) -> Vec<Note> {
            let mine = {
                let mut state = self.signal.state.lock().unwrap();
                let (mine, others): (Vec<_>, Vec<_>) = std::mem::take(&mut state.raw)
                    .into_iter()
                    .partition(|(source, _)| *source == self.serial);
                state.raw = others;
                mine
            };
            self.notes(mine.into_iter().map(|(_, raw)| raw).collect())
        }

        fn notes(&self, raw: Vec<Raw>) -> Vec<Note> {
            let mut notes = Vec::new();
            for event in raw {
                match event {
                    Raw::Entries(index, entries) => {
                        let (directory, kind) = &self.directories[index];
                        notes.push(note(*kind, false, false, false));
                        for (path, file_kind) in &self.files {
                            if path.parent().unwrap_or(Path::new("")) != directory.as_path() {
                                continue;
                            }
                            let Some(name) = path.file_name() else {
                                continue;
                            };
                            let name = name.to_string_lossy().to_lowercase();
                            for (action, entry) in &entries {
                                if entry.to_string_lossy().to_lowercase() == name {
                                    let breaks = matches!(
                                        *action,
                                        FILE_ACTION_REMOVED | FILE_ACTION_RENAMED_OLD_NAME
                                    );
                                    notes.push(note(*file_kind, breaks, false, false));
                                }
                            }
                        }
                    }
                    Raw::Lost(index) => {
                        let (directory, kind) = &self.directories[index];
                        notes.push(note(*kind, true, true, false));
                        for (path, file_kind) in &self.files {
                            if path.parent().unwrap_or(Path::new("")) == directory.as_path() {
                                notes.push(note(*file_kind, true, true, false));
                            }
                        }
                    }
                    Raw::Failed(index) => {
                        notes.push(note(self.directories[index].1, true, false, true))
                    }
                }
            }
            notes
        }
    }

    fn note(kind: Kind, breaks: bool, lost: bool, failed: bool) -> Note {
        Note {
            kind,
            breaks,
            lost,
            failed,
        }
    }

    impl Drop for Source {
        fn drop(&mut self) {
            for reader in &self.readers {
                reader.stop.store(true, Ordering::Release);
            }
            // CancelIoEx only reaches a call already in flight, so repeat it
            // until each reader has observed the stop flag and exited.
            let deadline = Instant::now() + Duration::from_secs(2);
            for reader in &mut self.readers {
                let mut finished = false;
                while let (Some(thread), Some(handle)) = (&reader.thread, &reader.handle) {
                    if thread.is_finished() {
                        finished = true;
                        break;
                    }
                    if Instant::now() >= deadline {
                        break;
                    }
                    // SAFETY: the handle is open and owned by `reader`.
                    unsafe {
                        CancelIoEx(handle.as_raw_handle() as HANDLE, std::ptr::null());
                    }
                    thread::sleep(Duration::from_millis(2));
                }
                if let Some(thread) = reader.thread.take() {
                    if finished {
                        let _ = thread.join();
                    } else if let Some(handle) = reader.handle.take() {
                        // A reader that did not stop may still use the handle:
                        // leak it rather than close it underneath the thread.
                        std::mem::forget(handle);
                    }
                }
            }
        }
    }

    fn information(handle: HANDLE) -> io::Result<BY_HANDLE_FILE_INFORMATION> {
        // SAFETY: an all-zero struct is a valid out-parameter for the call.
        let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { MaybeUninit::zeroed().assume_init() };
        // SAFETY: handle is open for the call's duration.
        if unsafe { GetFileInformationByHandle(handle, &mut info) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(info)
    }

    fn final_path(handle: HANDLE) -> io::Result<PathBuf> {
        use std::os::windows::ffi::OsStringExt;
        let mut buffer = vec![0u16; 1024];
        loop {
            // SAFETY: the buffer length passed matches its allocation.
            let length = unsafe {
                GetFinalPathNameByHandleW(handle, buffer.as_mut_ptr(), buffer.len() as u32, 0)
            } as usize;
            if length == 0 {
                return Err(io::Error::last_os_error());
            }
            if length < buffer.len() {
                return Ok(PathBuf::from(std::ffi::OsString::from_wide(&buffer[..length])));
            }
            buffer.resize(length + 1, 0);
        }
    }

    fn reopen_for_watching(original: &File) -> io::Result<OwnedHandle> {
        let original_handle = original.as_raw_handle() as HANDLE;
        let expected = information(original_handle)?;
        let path = final_path(original_handle)?;
        let file = std::fs::OpenOptions::new()
            .access_mode(FILE_LIST_DIRECTORY)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED | FILE_FLAG_OPEN_REPARSE_POINT,
            )
            .open(&path)?;
        let actual = information(file.as_raw_handle() as HANDLE)?;
        let same = actual.dwVolumeSerialNumber == expected.dwVolumeSerialNumber
            && actual.nFileIndexHigh == expected.nFileIndexHigh
            && actual.nFileIndexLow == expected.nFileIndexLow;
        if !same || actual.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(io::Error::other(
                "The directory changed while its watch was being opened",
            ));
        }
        // SAFETY: into_raw_handle transfers ownership of an open handle.
        Ok(unsafe { OwnedHandle::from_raw_handle(file.into_raw_handle()) })
    }

    fn post(signal: &Signal, serial: u64, raw: Raw) {
        signal.state.lock().unwrap().raw.push((serial, raw));
        signal.changed.notify_all();
    }

    fn read_changes(
        handle: HANDLE,
        stop: &AtomicBool,
        signal: &Signal,
        serial: u64,
        index: usize,
        issued: &std::sync::mpsc::Sender<()>,
    ) {
        const FILTER: u32 = FILE_NOTIFY_CHANGE_FILE_NAME
            | FILE_NOTIFY_CHANGE_DIR_NAME
            | FILE_NOTIFY_CHANGE_ATTRIBUTES
            | FILE_NOTIFY_CHANGE_SIZE
            | FILE_NOTIFY_CHANGE_LAST_WRITE
            | FILE_NOTIFY_CHANGE_CREATION;
        // SAFETY: an unnamed manual-reset event; closed below.
        let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
        if event.is_null() {
            post(signal, serial, Raw::Failed(index));
            let _ = issued.send(());
            return;
        }
        let mut buffer = vec![0u32; BUFFER_WORDS];
        while !stop.load(Ordering::Acquire) {
            // SAFETY: an all-zero OVERLAPPED is valid; the event is set below.
            let mut overlapped: OVERLAPPED = unsafe { MaybeUninit::zeroed().assume_init() };
            overlapped.hEvent = event;
            // SAFETY: event is open; buffer and overlapped outlive the I/O,
            // which is awaited to completion by GetOverlappedResult below.
            let started = unsafe {
                ResetEvent(event);
                ReadDirectoryChangesW(
                    handle,
                    buffer.as_mut_ptr().cast(),
                    (buffer.len() * 4) as u32,
                    0,
                    FILTER,
                    std::ptr::null_mut(),
                    &mut overlapped,
                    None,
                )
            };
            // Armed (or failed): release the thread waiting in `Source::add`.
            let _ = issued.send(());
            if started == 0 {
                eprintln!(
                    "Project watcher: ReadDirectoryChangesW failed: {}",
                    io::Error::last_os_error()
                );
                post(signal, serial, Raw::Failed(index));
                break;
            }
            let mut bytes = 0u32;
            // SAFETY: waits for the I/O started above on this handle.
            let done = unsafe { GetOverlappedResult(handle, &overlapped, &mut bytes, 1) };
            if done == 0 {
                // SAFETY: reads the calling thread's last error.
                let error = unsafe { GetLastError() };
                if !(error == ERROR_OPERATION_ABORTED && stop.load(Ordering::Acquire)) {
                    eprintln!(
                        "Project watcher: waiting for changes failed: {}",
                        io::Error::from_raw_os_error(error as i32)
                    );
                    post(signal, serial, Raw::Failed(index));
                }
                break;
            }
            if bytes == 0 {
                // The buffer overflowed: changes were lost.
                post(signal, serial, Raw::Lost(index));
                continue;
            }
            let mut entries = Vec::new();
            let base = buffer.as_ptr().cast::<u8>();
            let mut offset = 0usize;
            while offset + 12 <= bytes as usize {
                // SAFETY: FILE_NOTIFY_INFORMATION records lie within `bytes`.
                let (next, action, length) = unsafe {
                    let record = base.add(offset).cast::<u32>();
                    (
                        record.read(),
                        record.add(1).read(),
                        record.add(2).read() as usize,
                    )
                };
                if offset + 12 + length > bytes as usize {
                    break;
                }
                let units: Vec<u16> = (0..length / 2)
                    .map(|unit| {
                        // SAFETY: bounded by the length check above.
                        unsafe { base.add(offset + 12).cast::<u16>().add(unit).read_unaligned() }
                    })
                    .collect();
                entries.push((action, OsString::from(String::from_utf16_lossy(&units))));
                if next == 0 {
                    break;
                }
                offset += next as usize;
            }
            post(signal, serial, Raw::Entries(index, entries));
        }
        // SAFETY: the event was created above and is no longer used.
        unsafe { CloseHandle(event) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A slow shared runner (Windows CI) can take seconds to deliver a
    /// notification; a passing run returns as soon as the outcome arrives, so
    /// the bound only limits how long a real failure takes to report.
    const DEADLINE: Duration = Duration::from_secs(60);

    fn wait_for(sync: &Sync, expected: impl Fn(&Changes) -> bool) -> Changes {
        let deadline = Instant::now() + DEADLINE;
        loop {
            if let Some(changes) = sync.poll() {
                if expected(&changes) {
                    return changes;
                }
            }
            assert!(Instant::now() < deadline, "watched change did not arrive");
            thread::sleep(Duration::from_millis(10));
        }
    }

    /// Let every delayed notification for earlier steps arrive and be dropped:
    /// Windows reports one write as several notifications, spread over time.
    fn settle(sync: &Sync) {
        thread::sleep(QUIET * 4);
        while sync.poll().is_some() {}
    }

    fn plant_in(root: &Path) -> io::Result<Plant> {
        fs::create_dir(root.join(".cypress"))?;
        fs::create_dir_all(root.join("docs/graph"))?;
        fs::write(root.join(".cypress/seed.json"), r#"{"seed":"cypress"}"#)?;
        Plant::open(root)
    }

    fn target(collection: Option<Collection>) -> Target {
        Target {
            selection: 1,
            plant_revision: 0,
            collection,
            document: None,
            image: None,
        }
    }

    #[test]
    fn create_modify_rename_and_delete_each_notify_once_after_the_quiet_period() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
        let root = scratch.working_directory(false)?;
        let plant = plant_in(&root)?;
        let mut sync = Sync::new()?;
        sync.set(Some((target(Some(Collection::Documents)), plant)));
        let armed = wait_for(&sync, |changes| changes.armed);
        assert!(armed.catalog_attached && !armed.unavailable && !armed.metadata);

        let started = Instant::now();
        fs::write(root.join("created.md"), "# created")?;
        assert!(wait_for(&sync, |changes| changes.catalog).catalog);
        assert!(
            started.elapsed() >= QUIET,
            "the notification must wait out the quiet period"
        );
        thread::sleep(QUIET * 3);
        assert!(sync.poll().is_none(), "one change must produce one outcome");

        fs::rename(root.join("created.md"), root.join("renamed.md"))?;
        wait_for(&sync, |changes| changes.catalog);
        thread::sleep(QUIET * 3);
        assert!(sync.poll().is_none());

        fs::remove_file(root.join("renamed.md"))?;
        wait_for(&sync, |changes| changes.catalog);
        thread::sleep(QUIET * 3);
        assert!(sync.poll().is_none());
        Ok(())
    }

    #[test]
    fn a_burst_of_changes_is_coalesced_into_one_outcome() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
        let root = scratch.working_directory(false)?;
        let plant = plant_in(&root)?;
        let mut sync = Sync::new()?;
        sync.set(Some((target(Some(Collection::Documents)), plant)));
        wait_for(&sync, |changes| changes.armed);
        for index in 0..20 {
            fs::write(root.join(format!("burst-{index}.md")), "# burst")?;
            thread::sleep(Duration::from_millis(5));
        }
        wait_for(&sync, |changes| changes.catalog);
        thread::sleep(QUIET * 3);
        assert!(
            sync.poll().is_none(),
            "the burst arrived as more than one outcome"
        );
        Ok(())
    }

    #[test]
    fn rearms_a_created_collection_and_invalidates_a_replaced_graph_ancestor() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
        let root = scratch.working_directory(false)?;
        let plant = plant_in(&root)?;
        let mut sync = Sync::new()?;
        sync.set(Some((target(Some(Collection::Api)), plant)));
        assert!(!wait_for(&sync, |changes| changes.armed).unavailable);
        fs::create_dir(root.join("docs/graph/api"))?;
        let added = wait_for(&sync, |changes| changes.catalog && changes.armed);
        assert!(!added.metadata);
        fs::write(root.join("docs/graph/api/inside.md"), "new descendant")?;
        wait_for(&sync, |changes| changes.catalog && changes.armed);

        // Windows refuses to rename a directory that has open descendants (the
        // plant reader's own handles are enough), so a replaced graph cannot
        // arise there while the plant is open.
        #[cfg(unix)]
        {
            fs::rename(root.join("docs"), root.join("old-docs"))?;
            fs::create_dir_all(root.join("docs/graph"))?;
            wait_for(&sync, |changes| changes.metadata);
        }
        Ok(())
    }

    #[test]
    fn watches_head_creation_update_and_atomic_replacement_for_the_overview() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
        let root = scratch.working_directory(false)?;
        let plant = plant_in(&root)?;
        let mut sync = Sync::new()?;
        sync.set(Some((target(Some(Collection::Index)), plant)));
        assert!(!wait_for(&sync, |changes| changes.armed).unavailable);
        fs::create_dir(root.join(".git"))?;
        let head = root.join(".git/HEAD");
        fs::write(&head, "ref: refs/heads/first\n")?;
        assert!(!wait_for(&sync, |changes| changes.catalog && changes.armed).unavailable);
        settle(&sync);
        fs::write(root.join(".git/unrelated"), "other Git metadata")?;
        let unrelated = wait_for(&sync, |changes| changes.armed);
        assert!(!unrelated.catalog && !unrelated.git_unavailable);
        settle(&sync);
        fs::write(&head, "ref: refs/heads/second\n")?;
        assert!(!wait_for(&sync, |changes| changes.catalog).unavailable);
        settle(&sync);
        let fresh = root.join(".git/new-head");
        fs::write(&fresh, "ref: refs/heads/third\n")?;
        fs::rename(&fresh, &head)?;
        assert!(!wait_for(&sync, |changes| changes.catalog && changes.armed).unavailable);
        Ok(())
    }

    #[test]
    fn watches_atomic_replace_of_the_open_document_and_drops_inactive_project_events(
    ) -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
        let a = scratch.working_directory(false)?;
        let b = scratch.working_directory(true)?;
        let path = PathBuf::from("docs/graph/record.md");
        let build = |root: &Path| -> io::Result<Plant> {
            let plant = plant_in(root)?;
            fs::write(root.join(&path), "before")?;
            Ok(plant)
        };
        let first = build(&a)?;
        let second = build(&b)?;
        let document = |selection, plant: &Plant| -> io::Result<Target> {
            Ok(Target {
                selection,
                plant_revision: 0,
                collection: Some(Collection::Index),
                image: None,
                document: Some(Document {
                    path: path.clone(),
                    version: plant.read(&path)?.version,
                }),
            })
        };
        let mut sync = Sync::new()?;
        sync.set(Some((document(1, &first)?, first)));
        let armed = wait_for(&sync, |changes| changes.armed);
        assert!(!armed.document && !armed.unavailable);
        fs::write(a.join("new"), "atomic replacement")?;
        fs::rename(a.join("new"), a.join(&path))?;
        let changed = wait_for(&sync, |changes| changes.document);
        assert!(!changed.metadata);
        sync.set(Some((document(2, &second)?, second)));
        wait_for(&sync, |changes| changes.armed);
        fs::write(a.join(&path), "inactive")?;
        thread::sleep(QUIET * 3);
        assert!(
            sync.poll().is_none(),
            "an unselected project must not notify"
        );
        fs::remove_file(b.join(&path))?;
        wait_for(&sync, |changes| changes.document);
        Ok(())
    }

    #[test]
    fn a_seed_change_reports_metadata() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
        let root = scratch.working_directory(false)?;
        let plant = plant_in(&root)?;
        let mut sync = Sync::new()?;
        sync.set(Some((target(Some(Collection::Documents)), plant)));
        wait_for(&sync, |changes| changes.armed);
        fs::write(root.join(".cypress/seed.json"), r#"{"seed":"changed"}"#)?;
        assert!(wait_for(&sync, |changes| changes.metadata).metadata);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn a_link_out_of_the_project_is_not_followed_or_watched() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
        let root = scratch.working_directory(false)?;
        let outside = scratch.working_directory(true)?;
        let plant = plant_in(&root)?;
        let mut sync = Sync::new()?;
        sync.set(Some((target(Some(Collection::Documents)), plant)));
        wait_for(&sync, |changes| changes.armed);
        std::os::unix::fs::symlink(&outside, root.join("escape"))?;
        wait_for(&sync, |changes| changes.catalog);
        thread::sleep(QUIET * 3);
        let _ = sync.poll();
        fs::write(outside.join("secret.md"), "outside the project")?;
        fs::create_dir(outside.join("deeper"))?;
        fs::write(outside.join("deeper/more.md"), "outside the project")?;
        thread::sleep(QUIET * 4);
        assert!(
            sync.poll().is_none(),
            "a change behind a link out of the project must not notify"
        );
        Ok(())
    }

    #[test]
    fn dropping_the_watcher_stops_its_worker_thread() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
        let root = scratch.working_directory(false)?;
        let plant = plant_in(&root)?;
        let mut sync = Sync::new()?;
        sync.set(Some((target(Some(Collection::Documents)), plant)));
        wait_for(&sync, |changes| changes.armed);
        let shared = sync.shared.clone();
        assert!(shared.alive.load(Ordering::Acquire));
        drop(sync);
        let deadline = Instant::now() + DEADLINE;
        while shared.alive.load(Ordering::Acquire) {
            assert!(Instant::now() < deadline, "the watcher thread did not stop");
            thread::sleep(Duration::from_millis(10));
        }
        Ok(())
    }
}
