//! Open the inspected file with the system's default program.
//!
//! The file is the one the inspector shows, found under its plant's root; it is
//! handed to the operating system's opener (`open`, `xdg-open`, `explorer`) as
//! an argument, never through a shell. Files a default opener would run rather
//! than show (programs, scripts, shortcuts, app bundles) are refused.
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

/// Extensions the system would execute or install instead of display.
const REFUSED: &[&str] = &[
    "app", "bat", "cmd", "com", "command", "desktop", "exe", "jar", "lnk", "msi", "pif", "ps1",
    "scpt", "scr", "sh", "url", "vbs", "workflow", "appimage", "run",
];

/// The absolute file under `root` that `relative` names, when it is a plain file
/// inside the plant. `Err` is a sentence for the status line.
pub(super) fn resolve(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let relative = Path::new(relative);
    if relative.as_os_str().is_empty()
        || relative.is_absolute()
        || relative.components().any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err("This document has no file to open".to_owned());
    }
    let full = root.join(relative);
    let (Ok(canonical), Ok(root)) = (full.canonicalize(), root.canonicalize()) else {
        return Err("The file is not on disk".to_owned());
    };
    if !canonical.starts_with(&root) {
        return Err("The file is outside the plant".to_owned());
    }
    if !canonical.is_file() {
        return Err("The file is not on disk".to_owned());
    }
    if let Some(reason) = refusal(&canonical) {
        return Err(reason.to_owned());
    }
    Ok(canonical)
}

/// Why the system opener must not be given this file, if it must not.
pub(super) fn refusal(path: &Path) -> Option<&'static str> {
    let extension = path
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if REFUSED.contains(&extension.as_str()) {
        return Some("Programs and scripts are not opened from the inspector");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if std::fs::metadata(path).is_ok_and(|meta| meta.permissions().mode() & 0o111 != 0) {
            return Some("Executable files are not opened from the inspector");
        }
    }
    None
}

/// The opener for this system and its arguments.
pub(super) fn opener(path: &Path) -> (&'static str, Vec<std::ffi::OsString>) {
    let path = path.as_os_str().to_owned();
    if cfg!(target_os = "macos") {
        ("open", vec![path])
    } else if cfg!(windows) {
        ("explorer.exe", vec![path])
    } else {
        ("xdg-open", vec![path])
    }
}

/// Start the opener and leave it running; a thread reaps it.
pub(super) fn open(path: &Path) -> Result<(), String> {
    let (program, arguments) = opener(path);
    let mut child = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("Could not open the file: {program}: {error}"))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_that_leave_the_plant_or_name_nothing_are_refused() {
        let root = std::env::temp_dir();
        assert!(resolve(&root, "").is_err());
        assert!(resolve(&root, "../etc/passwd").is_err());
        assert!(resolve(&root, "/etc/passwd").is_err());
        assert!(resolve(&root, "no-such-file-here.md").is_err());
    }

    #[test]
    fn programs_scripts_and_executables_are_refused_documents_are_not() {
        assert!(refusal(Path::new("/p/run.sh")).is_some());
        assert!(refusal(Path::new("/p/Thing.APP")).is_some());
        assert!(refusal(Path::new("/p/a.command")).is_some());
        assert!(refusal(Path::new("/p/doc.md")).is_none());
        assert!(refusal(Path::new("/p/shot.png")).is_none());
    }

    #[test]
    fn a_plain_file_inside_the_plant_resolves() {
        let dir = std::env::temp_dir().join(format!("open-external-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("docs")).unwrap();
        std::fs::write(dir.join("docs/a.md"), "x").unwrap();
        let found = resolve(&dir, "docs/a.md").unwrap();
        assert!(found.ends_with("docs/a.md"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
