//! The folder chooser: wherever the app asks for a project folder it opens the
//! system's chooser instead of making the user type a path.
//!
//! FLTK's `NativeFileChooser` is the native panel on Windows and macOS. On
//! Linux it loads GTK at run time when it can (no link-time dependency), then
//! tries `zenity` and `kdialog`, and falls back to FLTK's own chooser, so a
//! folder can always be picked. No crate is added.
//!
//! The chooser only *names* a folder. The path it returns goes through the same
//! validation and registration as a typed one (canonical path, identity, the
//! non-CYPRESS-directory honesty, the shell fallback); nothing here trusts it.
//!
//! It is modal and blocks, so it is called from the event loop with no state
//! borrowed, inside [`Focus::with_modal_dialog`], and it is injectable: the
//! chooser is a plain function pointer that tests replace.
use super::registration::LauncherRecord;
use std::path::{Path, PathBuf};

/// Opens a folder chooser starting at the given folder and returns the folder
/// the user chose, or `None` when they cancelled.
pub(super) type Chooser = fn(&Path) -> Option<PathBuf>;

/// Debug builds only: when this names a folder, the chooser returns it without
/// opening a window (an empty value is a cancel). It lets the real application
/// be driven on a display with no desktop portal, where a native chooser cannot
/// be clicked. Release builds do not read it.
#[cfg(debug_assertions)]
pub(super) const TEST_PICK_ENV: &str = "CYPRESS_WORKSPACE_TEST_PICK_FOLDER";

#[cfg(test)]
thread_local! {
    static OVERRIDE: std::cell::Cell<Option<Chooser>> = const { std::cell::Cell::new(None) };
}

/// The chooser to use now: a test's replacement, the debug hook, or the native one.
pub(super) fn chooser() -> Chooser {
    #[cfg(test)]
    if let Some(replacement) = OVERRIDE.with(std::cell::Cell::get) {
        return replacement;
    }
    #[cfg(debug_assertions)]
    if std::env::var_os(TEST_PICK_ENV).is_some() {
        return from_environment;
    }
    native
}

/// Replace the chooser on this thread (tests). `None` restores the default.
#[cfg(test)]
pub(super) fn set_chooser(replacement: Option<Chooser>) {
    OVERRIDE.with(|cell| cell.set(replacement));
}

#[cfg(debug_assertions)]
fn from_environment(_start: &Path) -> Option<PathBuf> {
    environment_pick(std::env::var_os(TEST_PICK_ENV).as_deref())
}

#[cfg(debug_assertions)]
fn environment_pick(value: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    value.filter(|value| !value.is_empty()).map(PathBuf::from)
}

/// The system's folder chooser. Blocks until it is closed.
fn native(start: &Path) -> Option<PathBuf> {
    use fltk::dialog::{FileDialogOptions, FileDialogType, NativeFileChooser};
    let mut dialog = NativeFileChooser::new(FileDialogType::BrowseDir);
    dialog.set_title("Choose a project folder");
    dialog.set_option(FileDialogOptions::NewFolder);
    if start.is_dir() {
        let _ = dialog.set_directory(&start);
    }
    // `show` rather than `try_show`: the latter unwraps the error message of a
    // failed chooser, and a failed chooser is just a cancel here.
    dialog.show();
    let chosen = dialog.filename();
    (!chosen.as_os_str().is_empty()).then_some(chosen)
}

/// Where the chooser starts: the parent folder of the project opened most
/// recently, or the home folder when no project was ever opened or that parent
/// is gone. `None` leaves the choice to the system.
pub(super) fn start_directory(records: &[LauncherRecord], home: Option<&Path>) -> Option<PathBuf> {
    records
        .iter()
        .filter(|record| !record.hidden)
        .filter_map(|record| Some((record.last_opened?, record.path.parent()?)))
        .filter(|(_, parent)| parent.is_dir())
        .max_by_key(|(opened, _)| *opened)
        .map(|(_, parent)| parent.to_owned())
        .or_else(|| home.filter(|home| home.is_dir()).map(Path::to_owned))
}

/// Where the chooser starts to relocate `old`: the folder that held it when that
/// still exists, otherwise the usual start.
pub(super) fn relocate_start(old: &Path, usual: Option<PathBuf>) -> Option<PathBuf> {
    old.parent()
        .filter(|parent| parent.is_dir())
        .map(Path::to_owned)
        .or(usual)
}

/// The chosen path as the text the registration form takes, or why it cannot be.
pub(super) fn picked_text(path: &Path) -> Result<String, &'static str> {
    path.to_str()
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .ok_or("The chosen folder's path is not valid text. Choose another folder.")
}

/// What came of asking for a folder.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    /// The user closed the chooser without choosing. Nothing changes.
    Cancelled,
    /// A folder was chosen, as the text the registration form takes. It is only
    /// a name: registering it validates it like a typed path.
    Chosen(String),
    /// A folder was chosen that cannot be used as text; the reason to show.
    Unusable(&'static str),
}

/// Ask for a folder with the current chooser, keeping window ownership while
/// the modal chooser is up and calling `restore_focus` when it has closed.
/// Run from the event loop with no state borrowed.
///
/// The system chooser's own fields copy to CLIPBOARD where no app hook can
/// reach, so opening it counts as a user copy: it moves the copy epoch first,
/// cancelling a deferred program copy (SPEC-0002 §7.5
/// USER_COPY_OUTSIDE_THE_COPY_EPOCH, the third writer).
pub(super) fn pick(
    focus: &super::Focus,
    start: Option<PathBuf>,
    restore_focus: impl FnOnce(),
) -> Outcome {
    let choose = chooser();
    let start = start.unwrap_or_default();
    crate::terminal_paste::prepare_copy();
    match focus.with_modal_dialog(|| choose(&start), restore_focus) {
        None => Outcome::Cancelled,
        Some(path) => match picked_text(&path) {
            Ok(text) => Outcome::Chosen(text),
            Err(message) => Outcome::Unusable(message),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(path: &Path, opened: Option<u64>, hidden: bool) -> LauncherRecord {
        let mut record = LauncherRecord::new(path.to_path_buf());
        record.last_opened = opened;
        record.hidden = hidden;
        record
    }

    fn scratch(name: &str) -> PathBuf {
        let mut random = [0u8; 8];
        crate::fsid::random_bytes(&mut random).expect("random bytes");
        let tag: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
        let path = std::env::temp_dir().join(format!("cypress-picker-{name}-{tag}"));
        std::fs::create_dir_all(&path).expect("scratch directory");
        path
    }

    #[test]
    fn the_chooser_starts_at_the_parent_of_the_last_opened_project() {
        let older = scratch("older");
        let newer = scratch("newer");
        let hidden = scratch("hidden");
        let home = scratch("home");
        let records = [
            record(&older.join("a"), Some(10), false),
            record(&newer.join("b"), Some(99), false),
            // Hidden records and records never opened do not decide it.
            record(&hidden.join("c"), Some(500), true),
            record(&home.join("d"), None, false),
        ];
        assert_eq!(start_directory(&records, Some(&home)), Some(newer.clone()));
        // Nothing opened yet: the home folder.
        assert_eq!(start_directory(&[], Some(&home)), Some(home.clone()));
        assert_eq!(
            start_directory(&[record(&home.join("d"), None, false)], Some(&home)),
            Some(home.clone())
        );
        // A parent that no longer exists falls back to home, then to the system.
        let gone = [record(&newer.join("missing").join("project"), Some(7), false)];
        assert_eq!(start_directory(&gone, Some(&home)), Some(home.clone()));
        assert_eq!(start_directory(&gone, None), None);
    }

    #[test]
    fn relocating_starts_where_the_folder_used_to_be() {
        let parent = scratch("parent");
        let usual = scratch("usual");
        let old = parent.join("moved-away");
        assert_eq!(relocate_start(&old, Some(usual.clone())), Some(parent));
        let orphan = usual.join("gone").join("project");
        assert_eq!(relocate_start(&orphan, Some(usual.clone())), Some(usual));
    }

    // The hook exists in debug builds only; the Windows job builds the tests in release.
    #[cfg(debug_assertions)]
    #[test]
    fn the_debug_hook_picks_a_folder_or_cancels() {
        use std::ffi::OsStr;
        assert_eq!(
            environment_pick(Some(OsStr::new("/somewhere"))),
            Some(PathBuf::from("/somewhere"))
        );
        assert_eq!(environment_pick(Some(OsStr::new(""))), None);
        assert_eq!(environment_pick(None), None);
    }

    #[test]
    fn a_test_replacement_wins_and_can_be_removed() {
        fn fake(_: &Path) -> Option<PathBuf> {
            Some(PathBuf::from("/fake"))
        }
        set_chooser(Some(fake));
        assert_eq!(chooser()(Path::new("/")), Some(PathBuf::from("/fake")));
        set_chooser(None);
        assert_ne!(chooser() as *const () as usize, fake as *const () as usize);
    }

    #[test]
    fn a_chosen_path_becomes_form_text_unchanged() {
        assert_eq!(picked_text(Path::new("/home/a b/project")).unwrap(), "/home/a b/project");
        assert!(picked_text(Path::new("")).is_err());
    }
}
