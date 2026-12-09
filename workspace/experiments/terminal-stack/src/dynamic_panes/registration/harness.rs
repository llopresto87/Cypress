//! The programs the Projects launcher can start in a project folder.
//!
//! A project remembers only a harness *kind*, never an executable path. The
//! executable is resolved when a console is launched: `claude`, `opencode`,
//! `codex` and `prime-agent` are searched for on `PATH` at that moment (no directory scan at startup, no
//! guess from a document's contents), and the shell is the platform default.
//! Only absolute `PATH` entries count, so a relative entry such as `.` can never
//! make a project folder supply its own `claude`.
//!
//! Default chosen by the implementer, open to the owner's reversal: a project
//! that has never been opened starts with the shell, which always exists.
use std::{
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::dynamic_panes) enum HarnessKind {
    ClaudeCode,
    OpenCode,
    Codex,
    PrimeAgent,
    Shell,
}

impl HarnessKind {
    pub(in crate::dynamic_panes) const ALL: [HarnessKind; 5] = [
        Self::ClaudeCode,
        Self::OpenCode,
        Self::Codex,
        Self::PrimeAgent,
        Self::Shell,
    ];

    /// The name shown in the launcher and on the pane header.
    pub(in crate::dynamic_panes) fn label(self) -> &'static str {
        match self {
            Self::ClaudeCode => "Claude Code",
            Self::OpenCode => "OpenCode",
            Self::Codex => "Codex",
            Self::PrimeAgent => "Prime Agent",
            Self::Shell => "Shell",
        }
    }

    /// The stable name written to the preferences file.
    pub(in crate::dynamic_panes) fn key(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude-code",
            Self::OpenCode => "opencode",
            Self::Codex => "codex",
            Self::PrimeAgent => "prime-agent",
            Self::Shell => "shell",
        }
    }

    pub(in crate::dynamic_panes) fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.key() == text)
    }

    /// The program looked up on `PATH`, or `None` for the shell.
    fn program(self) -> Option<&'static str> {
        match self {
            Self::ClaudeCode => Some("claude"),
            Self::OpenCode => Some("opencode"),
            Self::Codex => Some("codex"),
            Self::PrimeAgent => Some("prime-agent"),
            Self::Shell => None,
        }
    }
}

/// What a launch needs: an absolute executable and its arguments.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::dynamic_panes) struct Resolved {
    pub(in crate::dynamic_panes) executable: PathBuf,
    pub(in crate::dynamic_panes) arguments: Vec<OsString>,
}

/// Resolve `kind` against `path_var` (the value of `PATH`). The error text is
/// shown to the user as is, so it says what to do next.
pub(in crate::dynamic_panes) fn resolve(
    kind: HarnessKind,
    path_var: Option<&OsStr>,
) -> Result<Resolved, String> {
    let (executable, arguments) = match kind.program() {
        Some(program) => (
            find_on_path(program, path_var).ok_or_else(|| {
                format!(
                    "{program} was not found on PATH. Install it, or choose Shell for this project."
                )
            })?,
            Vec::new(),
        ),
        // A shell starts as a login shell, so its profile puts the user's tools
        // (claude, in ~/.local/bin, for one) on PATH.
        None => (default_shell(), vec![OsString::from("-l")]),
    };
    Ok(Resolved {
        executable,
        arguments,
    })
}

/// The first executable file called `name` in an absolute `PATH` directory.
pub(in crate::dynamic_panes) fn find_on_path(
    name: &str,
    path_var: Option<&OsStr>,
) -> Option<PathBuf> {
    let path_var = path_var?;
    std::env::split_paths(path_var)
        .filter(|directory| directory.is_absolute())
        .flat_map(|directory| candidates(&directory, name))
        .find(|candidate| is_executable(candidate))
}

#[cfg(windows)]
fn candidates(directory: &Path, name: &str) -> Vec<PathBuf> {
    ["exe", "cmd", "bat"]
        .iter()
        .map(|extension| directory.join(format!("{name}.{extension}")))
        .collect()
}

#[cfg(not(windows))]
fn candidates(directory: &Path, name: &str) -> Vec<PathBuf> {
    vec![directory.join(name)]
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|metadata| metadata.is_file())
}

/// The shell a console starts when the user names none. A desktop launcher often
/// gives the app no `SHELL`, and the plain POSIX `sh` is a poor default for someone
/// sitting at a prompt. On macOS zsh is the login shell, so it wins; elsewhere bash
/// does. Each is looked up first on `PATH`, then in the usual places (Homebrew
/// included), and `/bin/sh` is only the last resort.
#[cfg(unix)]
pub(in crate::dynamic_panes) fn default_shell() -> PathBuf {
    unix_default_shell(std::env::var_os("PATH").as_deref())
}

/// The shells the default tries, in order.
#[cfg(unix)]
fn preferred_shells() -> &'static [&'static str] {
    if cfg!(target_os = "macos") {
        &["zsh", "bash"]
    } else {
        &["bash"]
    }
}

/// Where a shell is looked for when `PATH` does not name it.
#[cfg(unix)]
fn usual_locations(name: &str) -> &'static [&'static str] {
    match name {
        "zsh" => &["/bin/zsh", "/usr/bin/zsh", "/usr/local/bin/zsh", "/opt/homebrew/bin/zsh"],
        _ => &["/bin/bash", "/usr/bin/bash", "/usr/local/bin/bash", "/opt/homebrew/bin/bash"],
    }
}

#[cfg(unix)]
fn unix_default_shell(path_var: Option<&OsStr>) -> PathBuf {
    preferred_shells()
        .iter()
        .find_map(|name| {
            find_on_path(name, path_var).or_else(|| {
                usual_locations(name)
                    .iter()
                    .map(PathBuf::from)
                    .find(|candidate| is_executable(candidate))
            })
        })
        .unwrap_or_else(|| PathBuf::from("/bin/sh"))
}

/// The shell a console starts on Windows when the user names none: PowerShell.
/// PowerShell 7 (`pwsh`) when it is on `PATH`, otherwise the Windows PowerShell
/// that ships with the system; `cmd.exe` only when neither can be found.
#[cfg(windows)]
pub(in crate::dynamic_panes) fn default_shell() -> PathBuf {
    pick_windows_shell(
        find_on_path("pwsh", std::env::var_os("PATH").as_deref()),
        std::env::var_os("SystemRoot").as_deref(),
        std::env::var_os("COMSPEC").as_deref(),
        is_executable,
    )
}

/// The choice itself, separate from the environment so it can be tested anywhere.
#[cfg_attr(not(windows), allow(dead_code))]
fn pick_windows_shell(
    pwsh: Option<PathBuf>,
    system_root: Option<&OsStr>,
    comspec: Option<&OsStr>,
    exists: impl Fn(&Path) -> bool,
) -> PathBuf {
    if let Some(pwsh) = pwsh {
        return pwsh;
    }
    let root = system_root
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let windows_powershell = root
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    if exists(&windows_powershell) {
        return windows_powershell;
    }
    comspec
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows\System32\cmd.exe"))
}

/// The shell a plain terminal runs: the user's own (`SHELL`) when it names an
/// absolute executable file, otherwise the platform default. Windows has no
/// `SHELL` convention, so it always takes the default.
pub(in crate::dynamic_panes) fn user_shell() -> PathBuf {
    choose_shell(std::env::var_os("SHELL").as_deref())
}

fn choose_shell(shell_var: Option<&OsStr>) -> PathBuf {
    #[cfg(unix)]
    if let Some(candidate) = shell_var.map(PathBuf::from) {
        if candidate.is_absolute() && is_executable(&candidate) {
            return candidate;
        }
    }
    #[cfg(not(unix))]
    let _ = shell_var;
    default_shell()
}

/// The user's home folder, where a plain terminal starts. `None` when the
/// environment names no absolute existing folder.
pub(in crate::dynamic_panes) fn user_home() -> Option<PathBuf> {
    home_from(
        std::env::var_os("HOME").as_deref(),
        std::env::var_os("USERPROFILE").as_deref(),
    )
}

fn home_from(home: Option<&OsStr>, profile: Option<&OsStr>) -> Option<PathBuf> {
    let candidates = if cfg!(windows) {
        [profile, home]
    } else {
        [home, profile]
    };
    candidates
        .into_iter()
        .flatten()
        .map(PathBuf::from)
        .find(|path| path.is_absolute() && path.is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_plain_terminal_runs_the_users_shell_when_it_is_usable() {
        let directory = scratch("shell");
        let shell = write_program(&directory, "myshell", true);
        assert_eq!(choose_shell(Some(shell.as_os_str())), shell);
        // Not executable, relative, or missing: the platform default.
        let plain = write_program(&directory, "plain", false);
        assert_eq!(choose_shell(Some(plain.as_os_str())), default_shell());
        assert_eq!(choose_shell(Some(OsStr::new("zsh"))), default_shell());
        assert_eq!(choose_shell(None), default_shell());
    }

    #[cfg(unix)]
    #[test]
    fn the_default_shell_is_the_preferred_one_when_there_is_one() {
        // The first preferred shell on PATH wins over every fixed location:
        // zsh on macOS, bash elsewhere.
        let first = preferred_shells()[0];
        let directory = scratch("preferred-path");
        let shell = write_program(&directory, first, true);
        assert_eq!(unix_default_shell(Some(directory.as_os_str())), shell);
        // Without one on PATH the usual places are tried, in preference order;
        // only when none exists does the default fall back to the POSIX shell.
        let empty = scratch("no-preferred");
        let chosen = unix_default_shell(Some(empty.as_os_str()));
        let usual = preferred_shells()
            .iter()
            .flat_map(|name| usual_locations(name).iter().map(PathBuf::from))
            .find(|candidate| is_executable(candidate));
        assert_eq!(chosen, usual.unwrap_or_else(|| PathBuf::from("/bin/sh")));
        assert_eq!(unix_default_shell(None), chosen);
    }

    #[test]
    fn windows_defaults_to_powershell_then_cmd() {
        // The roots must be absolute on the host for the choice to trust them.
        let root = std::ffi::OsString::from(super::super::bookmark_prefs::absolute_for_test("/win"));
        let comspec = PathBuf::from(&root).join("System32").join("cmd.exe").into_os_string();
        let system_ps = PathBuf::from(&root)
            .join("System32")
            .join("WindowsPowerShell")
            .join("v1.0")
            .join("powershell.exe");
        // PowerShell 7 on PATH wins over everything.
        let pwsh = PathBuf::from("/tools/pwsh.exe");
        assert_eq!(
            pick_windows_shell(Some(pwsh.clone()), Some(&root), Some(&comspec), |_| true),
            pwsh
        );
        // Otherwise the Windows PowerShell that ships with the system.
        assert_eq!(
            pick_windows_shell(None, Some(&root), Some(&comspec), |path| path == system_ps),
            system_ps
        );
        // Only when neither exists: the command interpreter.
        assert_eq!(
            pick_windows_shell(None, Some(&root), Some(&comspec), |_| false),
            PathBuf::from(&comspec)
        );
        assert_eq!(
            pick_windows_shell(None, None, None, |_| false),
            PathBuf::from(r"C:\Windows\System32\cmd.exe")
        );
    }

    #[test]
    fn a_plain_terminal_starts_in_an_existing_absolute_home() {
        let home = scratch("home");
        assert_eq!(home_from(Some(home.as_os_str()), None), Some(home.clone()));
        assert_eq!(home_from(Some(OsStr::new("relative")), None), None);
        assert_eq!(home_from(Some(home.join("missing").as_os_str()), None), None);
        assert_eq!(home_from(None, None), None);
    }

    fn scratch(name: &str) -> PathBuf {
        let mut random = [0u8; 8];
        crate::fsid::random_bytes(&mut random).expect("random bytes");
        let tag: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
        let path = std::env::temp_dir().join(format!("cypress-harness-{name}-{tag}"));
        std::fs::create_dir_all(&path).expect("scratch directory");
        path
    }

    #[cfg(unix)]
    fn write_program(directory: &Path, name: &str, executable: bool) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = directory.join(name);
        std::fs::write(&path, "#!/bin/sh\nexit 0\n").expect("write program");
        let mode = if executable { 0o755 } else { 0o644 };
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).expect("mode");
        path
    }

    #[test]
    fn kinds_round_trip_through_their_saved_names() {
        for kind in HarnessKind::ALL {
            assert_eq!(HarnessKind::parse(kind.key()), Some(kind));
        }
        assert_eq!(HarnessKind::parse("Claude Code"), None);
        assert_eq!(HarnessKind::parse(""), None);
        let labels: Vec<_> = HarnessKind::ALL.iter().map(|kind| kind.label()).collect();
        assert_eq!(labels, ["Claude Code", "OpenCode", "Codex", "Prime Agent", "Shell"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_program_is_found_in_an_absolute_path_directory() {
        let first = scratch("first");
        let second = scratch("second");
        let in_second = write_program(&second, "claude", true);
        let path = std::env::join_paths([&first, &second]).expect("join");
        assert_eq!(find_on_path("claude", Some(&path)), Some(in_second.clone()));
        let resolved = resolve(HarnessKind::ClaudeCode, Some(&path)).expect("resolved");
        assert_eq!(resolved.executable, in_second);
        assert!(resolved.arguments.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn the_earlier_directory_wins() {
        let first = scratch("early");
        let second = scratch("late");
        let early = write_program(&first, "opencode", true);
        write_program(&second, "opencode", true);
        let path = std::env::join_paths([&first, &second]).expect("join");
        assert_eq!(find_on_path("opencode", Some(&path)), Some(early));
    }

    #[cfg(unix)]
    #[test]
    fn a_file_without_the_executable_bit_is_not_a_program() {
        let directory = scratch("plain");
        write_program(&directory, "claude", false);
        let path = std::env::join_paths([&directory]).expect("join");
        assert_eq!(find_on_path("claude", Some(&path)), None);
        let error = resolve(HarnessKind::ClaudeCode, Some(&path)).unwrap_err();
        assert_eq!(
            error,
            "claude was not found on PATH. Install it, or choose Shell for this project."
        );
    }

    #[cfg(unix)]
    #[test]
    fn relative_path_entries_never_count() {
        // A project folder must not supply its own `claude` through `.` or a
        // relative entry.
        let directory = scratch("relative");
        write_program(&directory, "claude", true);
        let relative = std::env::join_paths([".", "bin", "relative/dir"]).expect("join");
        assert_eq!(find_on_path("claude", Some(&relative)), None);
        // The same directory named absolutely does count.
        let absolute = std::env::join_paths([&directory]).expect("join");
        assert!(find_on_path("claude", Some(&absolute)).is_some());
    }

    #[test]
    fn no_path_means_nothing_is_found() {
        assert_eq!(find_on_path("claude", None), None);
        assert!(resolve(HarnessKind::OpenCode, None).is_err());
    }

    #[test]
    fn the_shell_needs_no_path() {
        let resolved = resolve(HarnessKind::Shell, None).expect("shell");
        assert!(resolved.executable.is_absolute());
        assert_eq!(resolved.executable, default_shell());
        assert_eq!(resolved.arguments, vec![OsString::from("-l")]);
    }
}
