//! The user's login `PATH` for an app started from the Dock or Finder.
//!
//! launchd gives such an app `/usr/bin:/bin:/usr/sbin:/sbin`, none of the folders
//! a user's tools live in (`claude` is in `~/.local/bin`). The app asks the user's
//! own login shell for its `PATH` once, before any thread starts, and adopts it,
//! so what a console runs finds what a terminal finds. A start from a terminal
//! already has that `PATH` and asks nothing.

/// Adopt the login shell's `PATH` when the app was not started from a terminal.
pub(crate) fn adopt() {
    #[cfg(target_os = "macos")]
    macos::adopt();
}

/// The `PATH` between our two markers in `output`, if it names only absolute
/// folders; startup files may print anything around it.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn parse(output: &str) -> Option<String> {
    const START: &str = "__CYPRESS_PATH_START__";
    const END: &str = "__CYPRESS_PATH_END__";
    let after = output.split_once(START)?.1;
    let path = after.split_once(END)?.0.trim();
    let usable = !path.is_empty() && path.split(':').all(|folder| folder.starts_with('/'));
    usable.then(|| path.to_owned())
}

#[cfg(target_os = "macos")]
mod macos {
    use std::{
        io::{IsTerminal, Read},
        path::Path,
        process::{Command, Stdio},
        time::{Duration, Instant},
    };

    /// A slow or hung startup file must not hold the window back.
    const LIMIT: Duration = Duration::from_secs(3);

    pub(super) fn adopt() {
        if std::io::stdin().is_terminal() {
            return;
        }
        let shell = std::env::var_os("SHELL")
            .map(std::path::PathBuf::from)
            .filter(|shell| shell.is_absolute() && shell.is_file())
            .unwrap_or_else(|| Path::new("/bin/zsh").to_path_buf());
        let Ok(mut child) = Command::new(&shell)
            .args([
                "-l",
                "-i",
                "-c",
                "printf '__CYPRESS_PATH_START__%s__CYPRESS_PATH_END__' \"$PATH\"",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        else {
            return;
        };
        let Some(mut stdout) = child.stdout.take() else {
            return;
        };
        let reader = std::thread::spawn(move || {
            let mut out = String::new();
            let _ = stdout.read_to_string(&mut out);
            out
        });
        let started = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if started.elapsed() < LIMIT => std::thread::sleep(Duration::from_millis(10)),
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
            }
        }
        if let Some(path) = reader.join().ok().and_then(|out| super::parse(&out)) {
            std::env::set_var("PATH", path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn the_path_is_read_between_the_markers_and_ignores_startup_noise() {
        let out = "motd\n__CYPRESS_PATH_START__/Users/a/.local/bin:/usr/bin__CYPRESS_PATH_END__\nbye";
        assert_eq!(parse(out).as_deref(), Some("/Users/a/.local/bin:/usr/bin"));
        assert_eq!(parse("no markers"), None);
        assert_eq!(parse("__CYPRESS_PATH_START____CYPRESS_PATH_END__"), None);
        // A relative folder would search the current directory.
        assert_eq!(parse("__CYPRESS_PATH_START__bin:/usr/bin__CYPRESS_PATH_END__"), None);
    }
}
