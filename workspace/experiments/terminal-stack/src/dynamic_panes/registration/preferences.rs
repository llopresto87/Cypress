use super::{
    bookmark_prefs::{self, BookmarkEdit, BookmarkRecord},
    harness::HarnessKind,
    registry::{durable_device, saved_identity, Project, SavedIdentity},
    topology::{LayoutEdit, LayoutRevision},
};
use crate::dynamic_panes::{scrollback::Limit, ssh};
use crate::{
    terminal_geometry::TextSize,
    terminal_palette::{Mode as PaletteMode, Overrides as PaletteOverrides, Token as PaletteToken},
    theme::{format_hex, parse_hex, Theme, UiOverrides},
};
#[cfg(unix)]
use rustix::fs::{open, openat, renameat, unlinkat, AtFlags, Mode, OFlags};
use serde_json::{json, Value};
use std::{
    fs::File,
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
};

const LIMIT: usize = 256 * 1024;
const NUMERIC_LAYOUT_VERSION: u64 = 3;
const OPAQUE_LAYOUT_VERSION: u64 = 4;
const APPEARANCE_VERSION: u64 = 5;
const SCROLLBACK_VERSION: u64 = 6;
/// Adds `appearance.ui_colors` (the optional surface, text and accent overrides)
/// and `appearance.sidebar` (the left sidebar's collapsed state and width).
const UI_COLORS_VERSION: u64 = 7;
/// Adds the plain-terminal pane node (`{"terminal": true}`) to the saved layout.
/// Written only once a plain terminal is saved, so a layout without one stays
/// readable by the previous build; the previous build refuses a version it does
/// not know instead of reading a node it cannot place.
const TERMINAL_VERSION: u64 = 8;
/// Older builds must refuse a file containing SSH folders or pane snapshots.
const SSH_VERSION: u64 = 9;
const NAME: &str = "workspace.json";
const LEGACY_NAME: &str = "projects-v1.json";

pub(in crate::dynamic_panes) struct Preferences(Dir);

#[cfg(unix)]
fn default_folder() -> io::Result<PathBuf> {
    let home = std::env::var_os("HOME").ok_or_else(|| io::Error::other("HOME is unset"))?;
    Ok(PathBuf::from(home).join(".cypress-workspace"))
}

#[cfg(windows)]
fn default_folder() -> io::Result<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .ok_or_else(|| io::Error::other("LOCALAPPDATA and USERPROFILE are unset"))?;
    Ok(PathBuf::from(base).join("cypress-workspace"))
}

/// The private preferences directory. Unix keeps a descriptor and works
/// relative to it, so a replaced path cannot redirect later opens; Windows
/// works by path inside a folder it created and checked.
#[cfg(unix)]
struct Dir(File);

#[cfg(unix)]
impl Dir {
    fn open_private(folder: &Path) -> io::Result<Self> {
        let base = folder
            .parent()
            .ok_or_else(|| io::Error::other("Invalid workspace config directory"))?;
        let name = folder
            .file_name()
            .ok_or_else(|| io::Error::other("Invalid workspace config directory"))?;
        let mut parent = open(Path::new("/"), directory_flags(), Mode::empty())?;
        for component in base.components() {
            match component {
                Component::RootDir => {}
                Component::Normal(name) => {
                    parent = openat(&parent, name, directory_flags(), Mode::empty())?;
                }
                _ => {
                    return Err(io::Error::other(
                        "Workspace config path must have ordinary components",
                    ));
                }
            }
        }
        match rustix::fs::mkdirat(&parent, name, Mode::from_bits_truncate(0o700)) {
            Ok(()) | Err(rustix::io::Errno::EXIST) => {}
            Err(error) => return Err(error.into()),
        }
        let directory = File::from(openat(
            &parent,
            name,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )?);
        private(&directory)?;
        Ok(Self(directory))
    }

    fn open_existing(&self, name: &str) -> io::Result<File> {
        let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        Ok(File::from(openat(&self.0, name, flags, Mode::empty())?))
    }

    fn create_new(&self, name: &str) -> io::Result<File> {
        Ok(File::from(openat(
            &self.0,
            name,
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::from_bits_truncate(0o600),
        )?))
    }

    fn replace(&self, from: &str, to: &str) -> io::Result<()> {
        renameat(&self.0, from, &self.0, to)?;
        self.0.sync_all()
    }

    fn remove(&self, name: &str) {
        let _ = unlinkat(&self.0, name, AtFlags::empty());
    }
}

#[cfg(windows)]
struct Dir {
    path: PathBuf,
    // Held open so the folder cannot be removed or replaced while in use.
    _handle: File,
}

#[cfg(windows)]
impl Dir {
    fn open_private(folder: &Path) -> io::Result<Self> {
        use std::os::windows::fs::OpenOptionsExt;
        let mut walked = PathBuf::new();
        let components: Vec<_> = folder.components().collect();
        let last = components.len().saturating_sub(1);
        for (index, component) in components.into_iter().enumerate() {
            match component {
                Component::Prefix(_) | Component::RootDir => walked.push(component.as_os_str()),
                Component::Normal(name) => {
                    walked.push(name);
                    match std::fs::symlink_metadata(&walked) {
                        Ok(metadata) => {
                            if !metadata.is_dir() || crate::winsys::is_reparse_point(&metadata) {
                                return Err(io::Error::other(
                                    "Workspace config path contains a link or a non-directory",
                                ));
                            }
                        }
                        // As on Unix, only the final folder may be created;
                        // every ancestor must already exist.
                        Err(error) if error.kind() == io::ErrorKind::NotFound && index == last => {
                            std::fs::create_dir(&walked)?;
                        }
                        Err(error) => return Err(error),
                    }
                }
                _ => {
                    return Err(io::Error::other(
                        "Workspace config path must have ordinary components",
                    ));
                }
            }
        }
        let handle = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(crate::winsys::FILE_FLAG_BACKUP_SEMANTICS)
            .open(&walked)?;
        Ok(Self {
            path: walked,
            _handle: handle,
        })
    }

    fn open_existing(&self, name: &str) -> io::Result<File> {
        let file = File::open(self.path.join(name))?;
        let metadata = std::fs::symlink_metadata(self.path.join(name))?;
        if crate::winsys::is_reparse_point(&metadata) {
            return Err(io::Error::other("Workspace preferences are a link"));
        }
        Ok(file)
    }

    fn create_new(&self, name: &str) -> io::Result<File> {
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(self.path.join(name))
    }

    fn replace(&self, from: &str, to: &str) -> io::Result<()> {
        // std::fs::rename replaces an existing destination on Windows.
        std::fs::rename(self.path.join(from), self.path.join(to))
    }

    fn remove(&self, name: &str) {
        let _ = std::fs::remove_file(self.path.join(name));
    }
}

/// Last status-change time where the platform has one, else the write time.
#[cfg(unix)]
fn change_time(meta: &std::fs::Metadata) -> (i64, i64) {
    use std::os::unix::fs::MetadataExt;
    (meta.ctime(), meta.ctime_nsec())
}

#[cfg(windows)]
fn change_time(meta: &std::fs::Metadata) -> (i64, i64) {
    use std::os::windows::fs::MetadataExt;
    // 100 ns intervals since 1601.
    let ticks = meta.last_write_time();
    ((ticks / 10_000_000) as i64, ((ticks % 10_000_000) * 100) as i64)
}

type PreferenceStamp = (u64, u64, u64, i64, i64);

fn preference_stamp(file: &File) -> io::Result<PreferenceStamp> {
    let meta = file.metadata()?;
    let (device, inode) = crate::fsid::file_identity(file)?;
    let (changed, changed_nanos) = change_time(&meta);
    Ok((device, inode, meta.len(), changed, changed_nanos))
}

pub(in crate::dynamic_panes) struct ForgetPermit {
    // An open descriptor keeps the acknowledged inode alive across atomic
    // replacements, including a remove-and-register cycle at the same path.
    _file: File,
    stamp: PreferenceStamp,
    path: PathBuf,
    identity: SavedIdentity,
}

pub(in crate::dynamic_panes) struct ForgetResult {
    pub(in crate::dynamic_panes) prior_revision: u128,
    pub(in crate::dynamic_panes) revision: u128,
    pub(in crate::dynamic_panes) layout_written: Option<LayoutEdit>,
}

pub(in crate::dynamic_panes) struct SavedProject {
    pub(in crate::dynamic_panes) path: PathBuf,
    pub(in crate::dynamic_panes) identity: Option<SavedIdentity>,
}

/// What the Projects launcher remembers about one project folder: only
/// workspace preferences, never anything inside the project and never a
/// command line. `harness` is a kind, resolved to an executable at launch time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::dynamic_panes) struct LauncherRecord {
    pub(in crate::dynamic_panes) path: PathBuf,
    /// A display name chosen by the user; the folder name when absent.
    pub(in crate::dynamic_panes) name: Option<String>,
    pub(in crate::dynamic_panes) harness: Option<HarnessKind>,
    pub(in crate::dynamic_panes) pinned: bool,
    /// Seconds since the Unix epoch of the last successful opening.
    pub(in crate::dynamic_panes) last_opened: Option<u64>,
    /// Removed from the launcher's history. The folder itself, and any console
    /// still open in it, are untouched.
    pub(in crate::dynamic_panes) hidden: bool,
}

impl LauncherRecord {
    /// The most records kept; the same ceiling as registered projects.
    pub(in crate::dynamic_panes) const MAX: usize = 64;
    const NAME_LIMIT: usize = 64;
    const PATH_LIMIT: usize = 4096;

    pub(in crate::dynamic_panes) fn new(path: PathBuf) -> Self {
        Self {
            path,
            name: None,
            harness: None,
            pinned: false,
            last_opened: None,
            hidden: false,
        }
    }
}

#[derive(Default)]
pub(in crate::dynamic_panes) struct SavedWorkspace {
    pub(in crate::dynamic_panes) projects: Vec<SavedProject>,
    pub(in crate::dynamic_panes) window: Option<(i32, i32)>,
    /// The launcher's per-project records.
    pub(in crate::dynamic_panes) launcher: Vec<LauncherRecord>,
    /// The Bookmarks list: folders without a plant that a plain terminal can
    /// reopen in. Optional in the file; never changes the schema version.
    pub(in crate::dynamic_panes) bookmarks: Vec<BookmarkRecord>,
    pub(in crate::dynamic_panes) ssh_folders: Vec<ssh::Row>,
    /// The keyboard shortcut overrides, id and chord text (`shortcut_prefs`).
    /// Optional in the file; never changes the schema version.
    pub(in crate::dynamic_panes) shortcuts: Vec<(String, String)>,
    appearance: SavedAppearance,
    pub(in crate::dynamic_panes) layout: LayoutRevision,
    layout_damaged: bool,
    schema_version: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::dynamic_panes) struct SavedAppearance {
    pub(in crate::dynamic_panes) theme: Option<Theme>,
    pub(in crate::dynamic_panes) text: Option<TextSize>,
    pub(in crate::dynamic_panes) scrollback: Option<Limit>,
    /// The interface colour overrides (surface, text, accent). Each is optional;
    /// the interface theme preset itself is `theme`.
    #[allow(dead_code)] // read when the settings panel and chrome consume it
    pub(in crate::dynamic_panes) ui_colors: UiOverrides,
    /// The left sidebar's collapsed state and expanded width.
    pub(in crate::dynamic_panes) sidebar: SidebarPrefs,
    /// The right document inspector's collapsed state and width.
    pub(in crate::dynamic_panes) reader: super::reader_prefs::ReaderPrefs,
    /// The terminal palette: which preset and the per-colour overrides. It is a
    /// separate setting from the interface theme above.
    pub(in crate::dynamic_panes) terminal: TerminalPrefs,
    /// "Resume coding sessions when starting a restored pane". `None` is the
    /// default, which is on; only `false` is ever written.
    pub(in crate::dynamic_panes) resume_sessions: Option<bool>,
    /// Power saving mode (the Settings switch). Absent means off; anything but
    /// a boolean in the file is ignored.
    pub(in crate::dynamic_panes) power_saving: Option<bool>,
    /// The multiline-paste warning (Settings › Behaviour), saved as
    /// `appearance.confirm_multiline_paste` (SPEC-0002
    /// PASTE_WARNING_CHOICE_IS_KEPT_ACROSS_A_RESTART). Off is the default:
    /// only JSON `true` reads as on, and the key is written only while on.
    pub(in crate::dynamic_panes) confirm_multiline_paste: bool,
    /// Every pane's header bar at half height (Settings › Interface), saved as
    /// `appearance.pane_bar_height` (SPEC-0002
    /// PANE_BAR_HEIGHT_CHOICE_IS_KEPT_ACROSS_A_RESTART). Full is the default:
    /// only `"half"` reads as Half, and the key is written only while Half.
    pub(in crate::dynamic_panes) pane_bar_half: bool,
}

/// The saved terminal palette. The mode is optional so a file written before it
/// existed loads as "match the interface theme", and every override is optional
/// and validated on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::dynamic_panes) struct TerminalPrefs {
    pub(in crate::dynamic_panes) mode: Option<PaletteMode>,
    pub(in crate::dynamic_panes) overrides: PaletteOverrides,
}

impl Default for TerminalPrefs {
    fn default() -> Self {
        Self {
            mode: None,
            overrides: PaletteOverrides::NONE,
        }
    }
}

impl TerminalPrefs {
    pub(in crate::dynamic_panes) fn is_default(self) -> bool {
        self == Self::default()
    }
}

/// The left sidebar's saved layout. Each field is optional so a file written
/// before the sidebar existed, or with one field damaged, still loads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::dynamic_panes) struct SidebarPrefs {
    pub(in crate::dynamic_panes) collapsed: Option<bool>,
    /// The expanded width in logical pixels, always within `WIDTH_RANGE`.
    pub(in crate::dynamic_panes) width: Option<i32>,
}

impl SidebarPrefs {
    /// The widths a saved file may name. The sidebar clamps live drags to its
    /// own range; this only rejects nonsense read from disk.
    /// The top leaves room for 45 percent of a window wider than 3440 px.
    pub(in crate::dynamic_panes) const WIDTH_RANGE: std::ops::RangeInclusive<i32> = 150..=4000;

    fn is_default(self) -> bool {
        self == Self::default()
    }
}

#[derive(Clone, Copy, Debug)]
pub(in crate::dynamic_panes) enum AppearanceEdit {
    Theme(Theme),
    Text(TextSize),
    Scrollback(Limit),
    /// Replaces all three overrides at once; the default value resets them.
    #[allow(dead_code)] // sent by the settings panel
    UiColors(UiOverrides),
    /// Replaces the saved sidebar layout.
    Sidebar(SidebarPrefs),
    /// Replaces the saved document inspector layout.
    Reader(super::reader_prefs::ReaderPrefs),
    /// Replaces the saved terminal palette (mode and every override at once).
    Terminal(TerminalPrefs),
    /// Whether a restored pane resumes the coding session it had.
    ResumeSessions(bool),
    /// Replaces the saved power saving mode switch.
    PowerSaving(bool),
    /// Replaces the saved multiline-paste warning switch.
    ConfirmMultilinePaste(bool),
    /// Replaces the saved terminal bar height: `true` for Half.
    PaneBarHalf(bool),
}

impl Preferences {
    pub(in crate::dynamic_panes) fn open() -> io::Result<Self> {
        let folder = if let Some(path) = std::env::var_os("CYPRESS_WORKSPACE_CONFIG_DIR") {
            PathBuf::from(path)
        } else {
            default_folder()?
        };
        Self::open_at(&folder)
    }

    fn open_at(folder: &Path) -> io::Result<Self> {
        if !folder.is_absolute() {
            return Err(io::Error::other(
                "Workspace config directory must be absolute",
            ));
        }
        Ok(Self(Dir::open_private(folder)?))
    }

    fn open_saved(&self) -> io::Result<Option<File>> {
        let file = match self.0.open_existing(NAME).or_else(|error| {
            if error.kind() == io::ErrorKind::NotFound {
                self.0.open_existing(LEGACY_NAME)
            } else {
                Err(error)
            }
        }) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        private(&file)?;
        if !file.metadata()?.is_file() {
            return Err(io::Error::other(
                "Workspace preferences are not a regular file",
            ));
        }
        Ok(Some(file))
    }

    pub(in crate::dynamic_panes) fn load(&self) -> io::Result<SavedWorkspace> {
        match self.open_saved()? {
            Some(file) => Self::read_saved(&file),
            None => Ok(SavedWorkspace::default()),
        }
    }

    fn read_saved(file: &File) -> io::Result<SavedWorkspace> {
        let mut bytes = Vec::new();
        file.take((LIMIT + 1) as u64).read_to_end(&mut bytes)?;
        if bytes.len() > LIMIT {
            return Err(io::Error::other(
                "Workspace preferences exceed the size limit",
            ));
        }
        let value: Value = serde_json::from_slice(&bytes)?;
        let version = supported_version(&value, SSH_VERSION)?;
        let list = value["projects"]
            .as_array()
            .filter(|list| list.len() <= 64)
            .ok_or_else(|| io::Error::other("Invalid workspace projects list"))?;
        let projects = list
            .iter()
            .map(|record| {
                let invalid = || io::Error::other("Invalid saved project");
                let path = record["path"]
                    .as_str()
                    .filter(|path| !path.chars().any(char::is_control))
                    .map(PathBuf::from)
                    .filter(|path| path.is_absolute())
                    .ok_or_else(invalid)?;
                let device = record["device"].as_u64().ok_or_else(invalid)?;
                let inode = record["inode"].as_u64().ok_or_else(invalid)?;
                let identity = if version == 1 || record["created_seconds"].is_null() {
                    None
                } else {
                    let seconds = record["created_seconds"].as_u64().ok_or_else(invalid)?;
                    let nanos = record["created_nanos"]
                        .as_u64()
                        .filter(|nanos| *nanos < 1_000_000_000)
                        .ok_or_else(invalid)?;
                    Some((durable_device(device), inode, seconds, nanos as u32))
                };
                Ok(SavedProject { path, identity })
            })
            .collect::<io::Result<Vec<_>>>()?;
        let width = value["window"]["width"]
            .as_i64()
            .filter(|width| (730..=4096).contains(width));
        let height = value["window"]["height"]
            .as_i64()
            .filter(|height| (200..=4096).contains(height));
        let window = width
            .zip(height)
            .map(|(width, height)| (width as i32, height as i32));
        let (layout, layout_damaged) = if version >= 3 {
            let value = &value["layout"];
            match LayoutRevision::decode(value) {
                Ok(layout) => (layout, false),
                Err(_) => {
                    let mut layout = LayoutRevision::default();
                    layout.revision = LayoutRevision::decode_revision(&value["revision"])
                        .unwrap_or_else(|| {
                            if version >= OPAQUE_LAYOUT_VERSION {
                                u128::from(u64::MAX)
                            } else {
                                0
                            }
                        });
                    (layout, true)
                }
            }
        } else {
            (LayoutRevision::default(), false)
        };
        let appearance = SavedAppearance {
            theme: value["appearance"]["theme"].as_str().and_then(Theme::parse),
            text: value["appearance"]["terminal_text_points"]
                .as_u64()
                .and_then(|points| u8::try_from(points).ok())
                .and_then(TextSize::from_points),
            scrollback: value["appearance"]["scrollback_lines"]
                .as_u64()
                .and_then(Limit::from_lines),
            ui_colors: decode_ui_colors(&value["appearance"]["ui_colors"]),
            sidebar: decode_sidebar(&value["appearance"]["sidebar"]),
            reader: super::reader_prefs::decode(&value["appearance"]["reader"]),
            terminal: decode_terminal(&value["appearance"]["terminal"]),
            resume_sessions: value["appearance"]["resume_sessions"].as_bool().filter(|enabled| !enabled),
            power_saving: value["appearance"]["power_saving"].as_bool(),
            confirm_multiline_paste: value["appearance"]["confirm_multiline_paste"].as_bool() == Some(true),
            pane_bar_half: value["appearance"]["pane_bar_height"].as_str() == Some("half"),
        };
        Ok(SavedWorkspace {
            projects,
            window,
            launcher: decode_launcher(&value["launcher"]),
            bookmarks: bookmark_prefs::decode(&value["bookmarks"]),
            ssh_folders: super::ssh_prefs::decode(&value["ssh_folders"]),
            shortcuts: super::shortcut_prefs::decode(&value["shortcuts"]),
            appearance,
            layout,
            layout_damaged,
            schema_version: version,
        })
    }

    pub(in crate::dynamic_panes) fn save_project(&self, entry: &Project) -> io::Result<()> {
        let _lock = DirectoryLock::acquire(&self.0)?;
        let mut saved = self.load()?;
        let identity = entry.persistent_identity()?;
        // A queued edit can outlive its path. Re-open it under the same lock
        // used for comparing and replacing the saved record.
        Project::restore(entry.path.clone(), identity)?;
        let identity = Some(identity);
        if let Some(previous) = saved
            .projects
            .iter_mut()
            .find(|saved| saved.identity == identity)
        {
            // A second instance may already have saved the same directory's
            // moved path. Keep that valid location unless it is now stale.
            if previous.path != entry.path && stale_record(previous) {
                previous.path.clone_from(&entry.path);
            }
        } else {
            saved.projects.retain(|record| record.path != entry.path);
            saved.projects.push(SavedProject {
                path: entry.path.clone(),
                identity,
            });
        }
        self.write(&saved)
    }

    /// Save one launcher record under the same lock and atomic replace as every
    /// other edit, leaving everything else in the file as it was.
    pub(in crate::dynamic_panes) fn save_launcher(&self, record: LauncherRecord) -> io::Result<()> {
        let _lock = DirectoryLock::acquire(&self.0)?;
        let mut saved = self.load()?;
        upsert_launcher(&mut saved.launcher, record);
        self.write(&saved)
    }

    /// Apply one bookmark change under the same lock and atomic replace.
    pub(in crate::dynamic_panes) fn save_bookmark(&self, edit: BookmarkEdit) -> io::Result<()> {
        let _lock = DirectoryLock::acquire(&self.0)?;
        let mut saved = self.load()?;
        edit.apply(&mut saved.bookmarks);
        self.write(&saved)
    }

    fn save_ssh(&self, edit: ssh::Edit) -> io::Result<Vec<ssh::Row>> {
        let _lock = DirectoryLock::acquire(&self.0)?;
        let mut saved = self.load()?;
        edit.apply(&mut saved.ssh_folders)?;
        self.write(&saved)?;
        Ok(saved.ssh_folders)
    }

    pub(in crate::dynamic_panes) fn save_window(
        &self,
        window: impl Into<Option<(i32, i32)>>,
        edit: Option<LayoutEdit>,
    ) -> io::Result<()> {
        let window = window.into();
        if window.is_none() && edit.is_none() {
            return Ok(());
        }
        let _lock = DirectoryLock::acquire(&self.0)?;
        let mut saved = self.load()?;
        let layout_result = edit.map_or(Ok(()), |edit| {
            saved.layout.apply(edit)?;
            saved.layout_damaged = false;
            Ok(())
        });
        if let Some(window) = window {
            saved.window = Some(window);
        }
        self.write(&saved)?;
        layout_result
    }

    /// Replace the stored shortcut overrides under the same lock and atomic
    /// replace as every other edit.
    pub(in crate::dynamic_panes) fn save_shortcuts(&self, overrides: Vec<(String, String)>) -> io::Result<()> {
        let _lock = DirectoryLock::acquire(&self.0)?;
        let mut saved = self.load()?;
        saved.shortcuts = overrides;
        self.write(&saved)
    }

    pub(in crate::dynamic_panes) fn save_appearance(&self, edit: AppearanceEdit) -> io::Result<()> {
        let _lock = DirectoryLock::acquire(&self.0)?;
        let mut saved = self.load()?;
        match edit {
            AppearanceEdit::Theme(theme) => saved.appearance.theme = Some(theme),
            AppearanceEdit::Text(text) => saved.appearance.text = Some(text),
            AppearanceEdit::Scrollback(limit) => saved.appearance.scrollback = Some(limit),
            AppearanceEdit::UiColors(colors) => saved.appearance.ui_colors = colors,
            AppearanceEdit::Sidebar(sidebar) => saved.appearance.sidebar = sidebar,
            AppearanceEdit::Reader(reader) => saved.appearance.reader = reader,
            AppearanceEdit::Terminal(terminal) => saved.appearance.terminal = terminal,
            AppearanceEdit::ResumeSessions(enabled) => {
                saved.appearance.resume_sessions = (!enabled).then_some(false);
            }
            AppearanceEdit::PowerSaving(on) => saved.appearance.power_saving = Some(on),
            AppearanceEdit::ConfirmMultilinePaste(on) => saved.appearance.confirm_multiline_paste = on,
            AppearanceEdit::PaneBarHalf(half) => saved.appearance.pane_bar_half = half,
        }
        self.write(&saved)
    }

    fn verify_forget_record(
        saved: &SavedWorkspace,
        path: &Path,
        identity: SavedIdentity,
    ) -> io::Result<usize> {
        let mut matches = saved
            .projects
            .iter()
            .enumerate()
            .filter(|(_, record)| record.path == path || record.identity == Some(identity));
        let Some((index, record)) = matches.next() else {
            return Err(io::Error::other(
                "The saved registration is unavailable. Reopen the workspace and try again.",
            ));
        };
        if record.path != path || record.identity != Some(identity) || matches.next().is_some() {
            return Err(io::Error::other(
                "The saved registration changed. Reopen the workspace and try again.",
            ));
        }
        Ok(index)
    }

    fn prepare_forget(&self, path: PathBuf, identity: SavedIdentity) -> io::Result<ForgetPermit> {
        let _lock = DirectoryLock::acquire(&self.0)?;
        let file = self
            .open_saved()?
            .ok_or_else(|| io::Error::other("Workspace preferences are unavailable"))?;
        let stamp = preference_stamp(&file)?;
        let saved = Self::read_saved(&file)?;
        if preference_stamp(&file)? != stamp {
            return Err(io::Error::other(
                "Workspace preferences changed. Try again.",
            ));
        }
        Self::verify_forget_record(&saved, &path, identity)?;
        if saved.layout_damaged {
            return Err(io::Error::other(
                "The saved pane layout is unreadable. Repair it before forgetting a project.",
            ));
        }
        Project::restore(path.clone(), identity)?;
        Ok(ForgetPermit {
            _file: file,
            stamp,
            path,
            identity,
        })
    }

    fn forget_project(
        &self,
        permit: ForgetPermit,
        edit: Option<LayoutEdit>,
    ) -> io::Result<ForgetResult> {
        let _lock = DirectoryLock::acquire(&self.0)?;
        let stale = || {
            io::Error::other("Workspace preferences changed. Review the project and confirm again.")
        };
        let file = self.open_saved()?.ok_or_else(stale)?;
        if preference_stamp(&file)? != permit.stamp {
            return Err(stale());
        }
        let mut saved = Self::read_saved(&file)?;
        if preference_stamp(&file)? != permit.stamp || saved.layout_damaged {
            return Err(stale());
        }
        let index = Self::verify_forget_record(&saved, &permit.path, permit.identity)?;
        Project::restore(permit.path, permit.identity)?;
        let prior_revision = saved.layout.revision;
        let layout_written = edit.clone();
        if let Some(edit) = edit {
            if edit.saved.contains_project(permit.identity) {
                return Err(io::Error::other(
                    "Close the project's saved panes before forgetting the folder.",
                ));
            }
            // Commit this window's valid dirty layout even if the previous
            // layout did not refer to the project. Window close may follow
            // immediately, before the GUI observes the new revision.
            saved.layout.apply(edit)?;
        } else {
            if saved.layout.saved.contains_project(permit.identity) {
                return Err(io::Error::other(
                    "Close the project's saved panes before forgetting the folder.",
                ));
            }
            // Invalidate a previously opened window's pending layout edit.
            // It must not restore references to the forgotten registration.
            saved.layout.apply(LayoutEdit {
                expected_revision: saved.layout.revision,
                saved: saved.layout.saved.clone(),
            })?;
        }
        saved.projects.remove(index);
        self.write(&saved)?;
        Ok(ForgetResult {
            prior_revision,
            revision: saved.layout.revision,
            layout_written,
        })
    }

    pub(in crate::dynamic_panes) fn forget_unavailable(&self) -> io::Result<usize> {
        let _lock = DirectoryLock::acquire(&self.0)?;
        let mut saved = self.load()?;
        let count = saved.projects.len();
        saved.projects.retain(|record| !stale_record(record));
        let removed = count - saved.projects.len();
        if removed != 0 {
            self.write(&saved)?;
        }
        Ok(removed)
    }

    fn write(&self, saved: &SavedWorkspace) -> io::Result<()> {
        let records = &saved.projects;
        if records.len() > 64 {
            return Err(io::Error::other(
                "Workspace preferences exceed the project limit",
            ));
        }
        let items: Vec<_> = records
            .iter()
            .map(|record| {
                json!({
                    "path": record.path, "device": record.identity.map_or(0, |id| id.0), "inode": record.identity.map_or(0, |id| id.1),
                    "created_seconds": record.identity.map(|id| id.2), "created_nanos": record.identity.map(|id| id.3),
                })
            })
            .collect();
        let window = saved.window.map(|(width, height)| {
            json!({
                "width": width.clamp(730, 4096), "height": height.clamp(200, 4096),
            })
        });
        // An older writer checks the file version before attempting to
        // repair a layout it cannot decode. Never downgrade a newer file.
        let version = if saved.schema_version >= SSH_VERSION
            || !saved.ssh_folders.is_empty()
            || saved.layout.saved.has_ssh()
        {
            SSH_VERSION
        } else if saved.schema_version >= TERMINAL_VERSION
            || (!saved.layout_damaged && saved.layout.saved.has_terminal())
        {
            TERMINAL_VERSION
        } else if saved.schema_version >= UI_COLORS_VERSION
            || !saved.appearance.ui_colors.is_default()
            || !saved.appearance.sidebar.is_default()
            || !saved.appearance.terminal.is_default()
            || !saved.launcher.is_empty()
        {
            UI_COLORS_VERSION
        } else if saved.schema_version >= SCROLLBACK_VERSION
            || saved.appearance.scrollback.is_some()
        {
            SCROLLBACK_VERSION
        } else if saved.schema_version >= APPEARANCE_VERSION
            || saved.appearance != SavedAppearance::default()
        {
            APPEARANCE_VERSION
        } else if saved.schema_version >= OPAQUE_LAYOUT_VERSION
            || saved.layout.revision > u128::from(u64::MAX)
        {
            OPAQUE_LAYOUT_VERSION
        } else {
            NUMERIC_LAYOUT_VERSION
        };
        let mut document = json!({
            "version": version,
            "projects": items,
            "window": window,
            "launcher": encode_launcher(&saved.launcher),
            "appearance": {
                "theme": saved.appearance.theme.map(Theme::name),
                "terminal_text_points": saved.appearance.text.map(TextSize::points),
                "scrollback_lines": saved.appearance.scrollback.map(Limit::lines),
                "ui_colors": encode_ui_colors(saved.appearance.ui_colors),
                "sidebar": encode_sidebar(saved.appearance.sidebar),
                "reader": super::reader_prefs::encode(saved.appearance.reader),
                "terminal": encode_terminal(saved.appearance.terminal),
                "power_saving": saved.appearance.power_saving,
            },
            "layout": if saved.layout_damaged {
                json!({"revision": saved.layout.encode_revision(), "unavailable": true})
            } else {
                saved.layout.encode()
            },
        });
        // Omitted, not null, when empty: an untouched file is what it was.
        if saved.appearance.resume_sessions == Some(false) {
            document["appearance"]["resume_sessions"] = json!(false);
        }
        if saved.appearance.confirm_multiline_paste {
            document["appearance"]["confirm_multiline_paste"] = json!(true);
        }
        if saved.appearance.pane_bar_half {
            document["appearance"]["pane_bar_height"] = json!("half");
        }
        if !saved.ssh_folders.is_empty() {
            document["ssh_folders"] = super::ssh_prefs::encode(&saved.ssh_folders);
        }
        if !saved.bookmarks.is_empty() {
            document["bookmarks"] = bookmark_prefs::encode(&saved.bookmarks);
        }
        if let Some(shortcuts) = super::shortcut_prefs::encode(&saved.shortcuts) {
            document["shortcuts"] = shortcuts;
        }
        let data = serde_json::to_vec(&document)?;
        if data.len() > LIMIT {
            return Err(io::Error::other(
                "Workspace preferences exceed the size limit",
            ));
        }
        let mut seed = [0; 16];
        crate::fsid::random_bytes(&mut seed)?;
        let name: String = seed.iter().map(|byte| format!("{byte:02x}")).collect();
        let mut output = self.0.create_new(name.as_str())?;
        let result = (|| {
            output.write_all(&data)?;
            output.sync_all()?;
            self.0.replace(name.as_str(), NAME)?;
            Ok(())
        })();
        if result.is_err() {
            self.0.remove(name.as_str());
        }
        result
    }
}

/// A saved override is a `#rrggbb` string. Anything else (wrong type, shorthand,
/// extra text) is ignored for that one colour; the others still apply.
fn decode_ui_colors(value: &Value) -> UiOverrides {
    let colour = |name: &str| value[name].as_str().and_then(parse_hex);
    UiOverrides {
        surface: colour("surface"),
        text: colour("text"),
        accent: colour("accent"),
        link: colour("link"),
        title: colour("title"),
        outline: colour("outline"),
    }
}

/// `null` when nothing is overridden, so a file without edits stays as small as before.
fn encode_ui_colors(colors: UiOverrides) -> Value {
    if colors.is_default() {
        return Value::Null;
    }
    json!({
        "surface": colors.surface.map(format_hex),
        "text": colors.text.map(format_hex),
        "accent": colors.accent.map(format_hex),
        "link": colors.link.map(format_hex),
        "title": colors.title.map(format_hex),
        "outline": colors.outline.map(format_hex),
    })
}

/// A saved terminal palette. An unknown mode or a malformed colour is ignored on
/// its own; the rest still applies.
fn decode_terminal(value: &Value) -> TerminalPrefs {
    let colour = |item: &Value| item.as_str().and_then(parse_hex);
    let colors = &value["colors"];
    let mut overrides = PaletteOverrides::NONE;
    overrides.set(PaletteToken::Foreground, colour(&colors["foreground"]));
    overrides.set(PaletteToken::Background, colour(&colors["background"]));
    overrides.set(PaletteToken::Cursor, colour(&colors["cursor"]));
    overrides.set(PaletteToken::SelectionBackground, colour(&colors["selection"]));
    overrides.set(PaletteToken::Link, colour(&colors["link"]));
    if let Some(items) = colors["ansi"].as_array() {
        for (index, item) in items.iter().take(16).enumerate() {
            overrides.set(PaletteToken::Ansi(index as u8), colour(item));
        }
    }
    TerminalPrefs {
        mode: value["mode"].as_str().and_then(PaletteMode::parse),
        overrides,
    }
}

/// `null` when nothing is chosen, so an untouched file stays as small as before.
fn encode_terminal(terminal: TerminalPrefs) -> Value {
    if terminal.is_default() {
        return Value::Null;
    }
    let hex = |token| terminal.overrides.get(token).map(format_hex);
    let ansi: Vec<Option<String>> = (0..16u8)
        .map(|index| hex(PaletteToken::Ansi(index)))
        .collect();
    let colors = if terminal.overrides.is_empty() {
        Value::Null
    } else {
        json!({
            "foreground": hex(PaletteToken::Foreground),
            "background": hex(PaletteToken::Background),
            "cursor": hex(PaletteToken::Cursor),
            "selection": hex(PaletteToken::SelectionBackground),
            "link": hex(PaletteToken::Link),
            "ansi": ansi,
        })
    };
    json!({
        "mode": terminal.mode.map(PaletteMode::name),
        "colors": colors,
    })
}

/// A saved sidebar layout. A field of the wrong type, or a width outside
/// `SidebarPrefs::WIDTH_RANGE`, is ignored on its own.
fn decode_sidebar(value: &Value) -> SidebarPrefs {
    SidebarPrefs {
        collapsed: value["collapsed"].as_bool(),
        width: value["width"]
            .as_i64()
            .and_then(|width| i32::try_from(width).ok())
            .filter(|width| SidebarPrefs::WIDTH_RANGE.contains(width)),
    }
}

/// `null` when nothing is saved, so an untouched file stays as small as before.
fn encode_sidebar(sidebar: SidebarPrefs) -> Value {
    if sidebar.is_default() {
        return Value::Null;
    }
    json!({"collapsed": sidebar.collapsed, "width": sidebar.width})
}

/// Saved launcher records. A record that is damaged (no absolute path, control
/// characters, an unknown harness) is dropped on its own; the others still load.
fn decode_launcher(value: &Value) -> Vec<LauncherRecord> {
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    let mut records: Vec<LauncherRecord> = Vec::new();
    for item in items {
        let Some(path) = item["path"].as_str() else {
            continue;
        };
        let path = PathBuf::from(path);
        if !path.is_absolute()
            || path.as_os_str().len() > LauncherRecord::PATH_LIMIT
            || path.to_string_lossy().chars().any(char::is_control)
            || records.iter().any(|record| record.path == path)
        {
            continue;
        }
        let name = item["name"]
            .as_str()
            .filter(|name| {
                !name.is_empty()
                    && name.chars().count() <= LauncherRecord::NAME_LIMIT
                    && !name.chars().any(char::is_control)
            })
            .map(str::to_owned);
        records.push(LauncherRecord {
            path,
            name,
            harness: item["harness"].as_str().and_then(HarnessKind::parse),
            pinned: item["pinned"].as_bool().unwrap_or(false),
            last_opened: item["last_opened"].as_u64(),
            hidden: item["hidden"].as_bool().unwrap_or(false),
        });
        if records.len() == LauncherRecord::MAX {
            break;
        }
    }
    records
}

/// The launcher's records plus one default record for every saved project
/// folder that has none, so a project saved before the launcher existed, or one
/// whose folder is missing now, still appears in the list. Nothing is written
/// for the added records until the user changes one.
fn launcher_with_saved_projects(saved: &SavedWorkspace) -> Vec<LauncherRecord> {
    let mut records = saved.launcher.clone();
    for project in &saved.projects {
        if records.len() >= LauncherRecord::MAX {
            break;
        }
        if !records.iter().any(|record| record.path == project.path) {
            records.push(LauncherRecord::new(project.path.clone()));
        }
    }
    records
}

/// `null` when there are no records, so an untouched file stays as small as before.
fn encode_launcher(records: &[LauncherRecord]) -> Value {
    if records.is_empty() {
        return Value::Null;
    }
    Value::Array(
        records
            .iter()
            .map(|record| {
                json!({
                    "path": record.path,
                    "name": record.name,
                    "harness": record.harness.map(HarnessKind::key),
                    "pinned": record.pinned,
                    "last_opened": record.last_opened,
                    "hidden": record.hidden,
                })
            })
            .collect(),
    )
}

/// Insert or replace the record for `record.path`. At the limit the least
/// recently opened record that is not pinned goes; when every record is pinned
/// the file refuses to grow past the limit.
fn upsert_launcher(records: &mut Vec<LauncherRecord>, record: LauncherRecord) {
    if let Some(existing) = records.iter_mut().find(|saved| saved.path == record.path) {
        *existing = record;
        return;
    }
    if records.len() >= LauncherRecord::MAX {
        let evict = records
            .iter()
            .enumerate()
            .filter(|(_, saved)| !saved.pinned)
            .min_by_key(|(_, saved)| saved.last_opened.unwrap_or(0))
            .map(|(index, _)| index);
        match evict {
            Some(index) => {
                records.remove(index);
            }
            None => return,
        }
    }
    records.push(record);
}

fn supported_version(value: &Value, maximum: u64) -> io::Result<u64> {
    value["version"]
        .as_u64()
        .filter(|version| (1..=maximum).contains(version))
        .ok_or_else(|| io::Error::other("Unsupported workspace preferences version"))
}

#[cfg(unix)]
fn directory_flags() -> OFlags {
    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC
}

fn stale_record(record: &SavedProject) -> bool {
    let Some(expected) = record.identity else {
        return true;
    };
    match std::fs::symlink_metadata(&record.path) {
        Ok(metadata) => {
            let identity = crate::fsid::path_identity(&record.path);
            if !metadata.is_dir()
                || identity.map(|identity| saved_identity(&metadata, identity)).ok().flatten()
                    != Some(expected)
            {
                return true;
            }
        }
        Err(error) => return unavailable_path(&error),
    }
    match crate::fsid::canonicalize(&record.path) {
        Ok(path) => path != record.path,
        Err(error) => unavailable_path(&error),
    }
}

fn unavailable_path(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    ) || is_link_loop(error)
}

#[cfg(unix)]
fn is_link_loop(error: &io::Error) -> bool {
    error.raw_os_error() == Some(rustix::io::Errno::LOOP.raw_os_error())
}

#[cfg(windows)]
fn is_link_loop(_error: &io::Error) -> bool {
    false
}

#[cfg(unix)]
fn private(file: &File) -> io::Result<()> {
    use std::os::unix::fs::MetadataExt;
    let owner = rustix::process::geteuid().as_raw();
    let metadata = file.metadata()?;
    if metadata.uid() != owner || metadata.mode() & 0o077 != 0 {
        return Err(io::Error::other(
            "Workspace preferences must be private and user-owned",
        ));
    }
    Ok(())
}

/// Windows has no mode bits to check. The folder lives under the user's
/// profile and inherits its ACL; this build does not verify that ACL.
#[cfg(windows)]
fn private(_file: &File) -> io::Result<()> {
    Ok(())
}

#[cfg(unix)]
struct DirectoryLock<'a>(&'a File);

#[cfg(unix)]
impl<'a> DirectoryLock<'a> {
    fn acquire(directory: &'a Dir) -> io::Result<Self> {
        use rustix::fs::{flock, FlockOperation};
        let directory = &directory.0;
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(250);
        loop {
            match flock(directory, FlockOperation::NonBlockingLockExclusive) {
                Ok(()) => return Ok(Self(directory)),
                Err(rustix::io::Errno::WOULDBLOCK) if std::time::Instant::now() < deadline => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                Err(error) => return Err(error.into()),
            }
        }
    }
}

#[cfg(unix)]
impl Drop for DirectoryLock<'_> {
    fn drop(&mut self) {
        let _ = rustix::fs::flock(self.0, rustix::fs::FlockOperation::Unlock);
    }
}

/// Windows: an exclusive lock on a file inside the folder (a directory handle
/// cannot be locked). It is released when the file closes.
#[cfg(windows)]
struct DirectoryLock<'a>(File, std::marker::PhantomData<&'a Dir>);

#[cfg(windows)]
impl<'a> DirectoryLock<'a> {
    fn acquire(directory: &'a Dir) -> io::Result<Self> {
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.path.join(".lock"))?;
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(250);
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Self(file, std::marker::PhantomData)),
                Err(std::fs::TryLockError::WouldBlock)
                    if std::time::Instant::now() < deadline =>
                {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                Err(std::fs::TryLockError::WouldBlock) => {
                    return Err(io::Error::new(io::ErrorKind::WouldBlock, "Workspace preferences are locked"));
                }
                Err(std::fs::TryLockError::Error(error)) => return Err(error),
            }
        }
    }
}

#[cfg(test)]
#[path = "preferences_tests.rs"]
mod persisted_settings_tests;

#[cfg(test)]
mod tests {
    use super::super::Registry;
    use super::*;
    use std::fs;
    #[cfg(unix)]
    use std::os::unix::fs::{symlink, MetadataExt, OpenOptionsExt, PermissionsExt};

    #[test]
    fn writer_disconnect_reports_unavailable_with_work_already_in_flight() {
        let (send, input) = std::sync::mpsc::sync_channel(2);
        let (result, completed) = std::sync::mpsc::sync_channel(1);
        let mut writes = Writes {
            worker: Some((send, completed)),
            ..Writes::default()
        };
        writes
            .submit(PreferenceEdit::Appearance(
                1,
                AppearanceEdit::Theme(Theme::Light),
            ))
            .unwrap();
        writes
            .submit(PreferenceEdit::Appearance(
                2,
                AppearanceEdit::Text(TextSize::DEFAULT),
            ))
            .unwrap();
        assert!(writes.poll().is_empty());
        assert_eq!(input.try_iter().count(), 2);
        // No queued writes remain from which to synthesize an error.
        drop(result);
        assert!(writes.poll().is_empty());
        assert!(writes.is_unavailable());
        assert!(writes.submit(PreferenceEdit::Forget(3)).is_err());
    }

    #[test]
    fn appearance_edits_merge_by_field_and_preserve_older_preferences() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(
            &std::env::temp_dir().canonicalize()?,
        )?;
        let directory = scratch
            .working_directory(false)?
            .join("appearance-preferences");
        let first = Preferences::open_at(&directory)?;
        let second = Preferences::open_at(&directory)?;
        first.save_window((1000, 680), None)?;
        assert_eq!(first.load()?.appearance, SavedAppearance::default());

        first.save_appearance(AppearanceEdit::Theme(Theme::Light))?;
        let largest = TextSize::from_points(20).unwrap();
        second.save_appearance(AppearanceEdit::Text(largest))?;
        first.save_window((1180, 800), None)?;
        let stored = second.load()?;
        assert_eq!(stored.schema_version, APPEARANCE_VERSION);
        assert_eq!(stored.window, Some((1180, 800)));
        assert_eq!(
            stored.appearance,
            SavedAppearance {
                theme: Some(Theme::Light),
                text: Some(largest),
                scrollback: None,
                ui_colors: UiOverrides::default(),
                sidebar: SidebarPrefs::default(),
                reader: Default::default(),
                terminal: TerminalPrefs::default(),
                resume_sessions: None,
                power_saving: None,
                confirm_multiline_paste: false,
                pane_bar_half: false,
            },
        );
        Ok(())
    }

    #[test]
    fn power_saving_defaults_off_round_trips_and_ignores_a_damaged_value() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("power-saving")?;
        let store = Preferences::open_at(&directory)?;
        // A file that never saved it: absent, so off.
        assert_eq!(store.load()?.appearance.power_saving, None);
        store.save_appearance(AppearanceEdit::PowerSaving(true))?;
        assert_eq!(store.load()?.appearance.power_saving, Some(true));
        // The saved value is a plain optional boolean under appearance.
        let text = std::fs::read_to_string(directory.join("workspace.json"))?;
        let document: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(document["appearance"]["power_saving"], json!(true));
        // Other edits keep it, and Off is saved as Off.
        store.save_appearance(AppearanceEdit::Theme(Theme::Light))?;
        assert_eq!(store.load()?.appearance.power_saving, Some(true));
        store.save_appearance(AppearanceEdit::PowerSaving(false))?;
        assert_eq!(store.load()?.appearance.power_saving, Some(false));
        // Reopened (a restart) it is still there.
        assert_eq!(Preferences::open_at(&directory)?.load()?.appearance.power_saving, Some(false));
        // Malformed values are ignored.
        for damaged in [json!("yes"), json!(1), json!(null), json!([true])] {
            let mut edited = document.clone();
            edited["appearance"]["power_saving"] = damaged;
            std::fs::write(directory.join("workspace.json"), serde_json::to_vec(&edited).unwrap())?;
            assert_eq!(store.load()?.appearance.power_saving, None);
        }
        Ok(())
    }

    #[test]
    fn custom_pane_titles_survive_a_save_and_need_no_new_version() -> io::Result<()> {
        use super::super::topology::{SavedConsole, SavedLayout};
        use crate::pane_layout::{Axis, Layout};

        let (_scratch, directory) = scratch_store("custom-titles")?;
        let store = Preferences::open_at(&directory)?;
        store.save_appearance(AppearanceEdit::Theme(Theme::Light))?;
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, Axis::Vertical).unwrap();
        let before = store.load()?;
        let saved = SavedLayout::capture_titled(
            &layout,
            Some(first),
            |_| SavedConsole::Project(None),
            |id| Some(if id == second { "日本語 notes".into() } else { "x".repeat(300) }),
        )?;
        store.save_window(
            None,
            Some(LayoutEdit {
                expected_revision: before.layout.revision,
                saved: saved.clone(),
            }),
        )?;
        let after = store.load()?;
        // Project panes only: the version a build before titles reads is kept.
        assert_eq!(after.schema_version, before.schema_version);
        assert_eq!(after.layout.saved, saved);
        let titles = after.layout.saved.restore()?.titles;
        assert_eq!(titles.len(), 2);
        assert!(titles.iter().any(|(_, title)| title == "日本語 notes"));
        assert!(titles.iter().any(|(_, title)| title.chars().count() == 40));
        // The previous build's reader looks at revision, nodes and selected only.
        let raw: Value = serde_json::from_slice(&fs::read(directory.join(NAME))?)?;
        assert!(raw["layout"]["nodes"].is_array() && raw["layout"]["titles"].is_array());
        assert!(raw.to_string().len() < LIMIT);
        Ok(())
    }

    #[test]
    fn harness_sessions_and_the_resume_switch_survive_a_save_and_need_no_new_version(
    ) -> io::Result<()> {
        use super::super::topology::{SavedConsole, SavedLayout};
        use crate::dynamic_panes::harness_resume::{Harness, Record};
        use crate::pane_layout::{Axis, Layout};

        let (_scratch, directory) = scratch_store("harness-sessions")?;
        let store = Preferences::open_at(&directory)?;
        store.save_appearance(AppearanceEdit::Theme(Theme::Light))?;
        let before = store.load()?;
        // The switch is on until it is turned off, and nothing is written for on.
        assert_eq!(before.appearance.resume_sessions, None);
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        layout.split(first, Axis::Vertical).unwrap();
        let record = Record::new(Harness::Codex, Some("01a251be-4b1a-7cf3-b945-0da31753a472"), false);
        let saved = SavedLayout::capture_resumable(
            &layout,
            Some(first),
            |_| SavedConsole::Project(None),
            |_| None,
            |_| None,
            |id| (id == first).then(|| record.clone()),
        )?;
        store.save_window(
            None,
            Some(LayoutEdit {
                expected_revision: before.layout.revision,
                saved: saved.clone(),
            }),
        )?;
        let after = store.load()?;
        assert_eq!(after.schema_version, before.schema_version);
        assert_eq!(after.layout.saved, saved);
        assert_eq!(after.layout.saved.restore()?.sessions.len(), 1);
        let raw: Value = serde_json::from_slice(&fs::read(directory.join(NAME))?)?;
        assert_eq!(raw["layout"]["sessions"][0][1]["harness"], "codex");
        assert!(raw["appearance"].get("resume_sessions").is_none());
        // Off is written as false; on again removes the key.
        store.save_appearance(AppearanceEdit::ResumeSessions(false))?;
        assert_eq!(store.load()?.appearance.resume_sessions, Some(false));
        let raw: Value = serde_json::from_slice(&fs::read(directory.join(NAME))?)?;
        assert_eq!(raw["appearance"]["resume_sessions"], false);
        assert_eq!(store.load()?.schema_version, before.schema_version);
        store.save_appearance(AppearanceEdit::ResumeSessions(true))?;
        assert_eq!(store.load()?.appearance.resume_sessions, None);
        let raw: Value = serde_json::from_slice(&fs::read(directory.join(NAME))?)?;
        assert!(raw["appearance"].get("resume_sessions").is_none());
        Ok(())
    }

    #[test]
    fn a_v7_file_still_loads_and_only_a_saved_plain_terminal_makes_it_v8() -> io::Result<()> {
        use super::super::topology::{SavedConsole, SavedLayout};
        use crate::pane_layout::{Axis, Layout};

        let (_scratch, directory) = scratch_store("plain-terminal-migration")?;
        let store = Preferences::open_at(&directory)?;
        // A file as the previous build wrote it: version 7, project panes only.
        store.save_appearance(AppearanceEdit::Theme(Theme::Light))?;
        write_raw(
            &directory,
            &json!({
                "version": UI_COLORS_VERSION,
                "projects": [],
                "appearance": {"theme": "light"},
                "layout": {
                    "revision": 3,
                    "nodes": [
                        {"split": "vertical", "ratio": 5000},
                        {"project": null},
                        {"project": null},
                    ],
                    "selected": 0,
                },
            }),
        )?;
        let loaded = store.load()?;
        assert_eq!(loaded.schema_version, UI_COLORS_VERSION);
        assert!(!loaded.layout.saved.has_terminal());
        assert_eq!(loaded.layout.saved.restore()?.consoles.len(), 2);
        // Saving a window size alone keeps the file at v7.
        store.save_window((1000, 700), None)?;
        assert_eq!(store.load()?.schema_version, UI_COLORS_VERSION);

        // Saving a layout that holds a plain terminal moves it to v8.
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, Axis::Vertical).unwrap();
        let saved = SavedLayout::capture_with(&layout, Some(second), |id| {
            if id == second {
                SavedConsole::Terminal
            } else {
                SavedConsole::Project(None)
            }
        })?;
        store.save_window(
            None,
            Some(LayoutEdit {
                expected_revision: 3,
                saved: saved.clone(),
            }),
        )?;
        let after = store.load()?;
        assert_eq!(after.schema_version, TERMINAL_VERSION);
        assert_eq!(after.layout.saved, saved);
        assert_eq!(after.layout.saved.restore()?.terminals.len(), 1);
        // The rest of the file survived, and v8 is kept once written.
        assert_eq!(after.appearance.theme, Some(Theme::Light));
        store.save_window((1100, 700), None)?;
        assert_eq!(store.load()?.schema_version, TERMINAL_VERSION);
        // A version this build does not know is still refused.
        assert!(supported_version(&json!({"version": TERMINAL_VERSION + 1}), TERMINAL_VERSION).is_err());
        Ok(())
    }

    #[test]
    fn the_sidebar_layout_round_trips_and_only_a_saved_layout_makes_the_file_v7() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("sidebar-layout")?;
        let store = Preferences::open_at(&directory)?;
        store.save_appearance(AppearanceEdit::Theme(Theme::Light))?;
        let before = store.load()?;
        assert_eq!(before.appearance.sidebar, SidebarPrefs::default());
        assert!(before.schema_version < UI_COLORS_VERSION);

        let layout = SidebarPrefs {
            collapsed: Some(true),
            width: Some(312),
        };
        store.save_appearance(AppearanceEdit::Sidebar(layout))?;
        let after = store.load()?;
        assert_eq!(after.schema_version, UI_COLORS_VERSION);
        assert_eq!(after.appearance.sidebar, layout);
        // Nothing that was already saved is lost.
        assert_eq!(after.appearance.theme, Some(Theme::Light));

        // A later edit of another field keeps the layout.
        store.save_appearance(AppearanceEdit::Text(TextSize::DEFAULT))?;
        assert_eq!(store.load()?.appearance.sidebar, layout);

        // Resetting writes `null` and the file stays loadable at v7.
        store.save_appearance(AppearanceEdit::Sidebar(SidebarPrefs::default()))?;
        let reset = store.load()?;
        assert_eq!(reset.appearance.sidebar, SidebarPrefs::default());
        assert_eq!(reset.schema_version, UI_COLORS_VERSION);
        Ok(())
    }

    #[test]
    fn a_dragged_sidebar_width_comes_back_after_a_restart() -> io::Result<()> {
        use crate::dynamic_panes::sidebar;
        let (_scratch, directory) = scratch_store("sidebar-drag")?;
        let store = Preferences::open_at(&directory)?;
        // A drag on a 3440 px window to the widest the window allows.
        let mut state = sidebar::State::default();
        state.sync_window(3440);
        state.drag_width(sidebar::EXPANDED_WIDTH, 5000);
        assert_eq!(state.current_width(), 1548);
        store.save_appearance(AppearanceEdit::Sidebar(SidebarPrefs {
            collapsed: Some(state.user_collapsed),
            width: Some(state.width),
        }))?;
        // No schema change: a sidebar layout was already a version 7 field.
        let saved = store.load()?;
        assert_eq!(saved.schema_version, UI_COLORS_VERSION);
        let mut restored = sidebar::State::default();
        restored.sync_window(3440);
        restored.restore(saved.appearance.sidebar.collapsed, saved.appearance.sidebar.width);
        assert_eq!(restored.current_width(), 1548);
        assert!(!restored.collapsed);
        // A file without the field (written before the sidebar existed) loads
        // at the starting width.
        let mut fresh = sidebar::State::default();
        fresh.sync_window(3440);
        fresh.restore(None, decode_sidebar(&json!({"collapsed": false})).width);
        assert_eq!(fresh.current_width(), sidebar::EXPANDED_WIDTH);
        Ok(())
    }

    #[test]
    fn a_damaged_sidebar_field_is_ignored_on_its_own() {
        for (value, expected) in [
            (
                json!({"collapsed": true, "width": 300}),
                SidebarPrefs { collapsed: Some(true), width: Some(300) },
            ),
            // Wrong types and out-of-range widths drop only that field.
            (
                json!({"collapsed": "yes", "width": 300}),
                SidebarPrefs { collapsed: None, width: Some(300) },
            ),
            (
                json!({"collapsed": false, "width": 99999}),
                SidebarPrefs { collapsed: Some(false), width: None },
            ),
            (
                json!({"collapsed": false, "width": -5}),
                SidebarPrefs { collapsed: Some(false), width: None },
            ),
            (json!({"width": 1.5}), SidebarPrefs::default()),
            (Value::Null, SidebarPrefs::default()),
            (json!("text"), SidebarPrefs::default()),
        ] {
            assert_eq!(decode_sidebar(&value), expected, "{value}");
        }
        assert_eq!(encode_sidebar(SidebarPrefs::default()), Value::Null);
        // The encoded layout is tiny, far under the 256 KiB file limit.
        let layout = SidebarPrefs { collapsed: Some(false), width: Some(246) };
        assert!(encode_sidebar(layout).to_string().len() < 64);
        assert_eq!(decode_sidebar(&encode_sidebar(layout)), layout);
    }

    /// An absolute path on every platform: `/x/y` is relative on Windows, where a
    /// launcher record (which must be absolute) would be dropped as damaged.
    fn abs(path: &str) -> String {
        if cfg!(windows) {
            format!("C:{}", path.replace('/', "\\"))
        } else {
            path.to_owned()
        }
    }

    fn launcher_record(path: &str) -> LauncherRecord {
        LauncherRecord::new(PathBuf::from(abs(path)))
    }

    #[test]
    fn launcher_records_round_trip_and_leave_everything_else_alone() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("launcher-records")?;
        let store = Preferences::open_at(&directory)?;
        store.save_appearance(AppearanceEdit::Theme(Theme::Light))?;
        store.save_window((1180, 800), None)?;
        let before = store.load()?;
        assert!(before.launcher.is_empty());
        assert!(before.schema_version < UI_COLORS_VERSION);

        let mut alpha = launcher_record("/work/alpha");
        alpha.name = Some("Alpha app".into());
        alpha.harness = Some(HarnessKind::ClaudeCode);
        alpha.pinned = true;
        alpha.last_opened = Some(1_700_000_000);
        store.save_launcher(alpha.clone())?;
        let mut beta = launcher_record("/work/beta");
        beta.hidden = true;
        store.save_launcher(beta.clone())?;

        let after = store.load()?;
        assert_eq!(after.launcher, vec![alpha.clone(), beta]);
        // A saved record makes the file v7 so an older writer refuses it.
        assert_eq!(after.schema_version, UI_COLORS_VERSION);
        // Nothing saved earlier is lost.
        assert_eq!(after.appearance.theme, Some(Theme::Light));
        assert_eq!(after.window, Some((1180, 800)));

        // Saving the same path replaces its record and keeps its place.
        let mut again = alpha.clone();
        again.pinned = false;
        again.harness = Some(HarnessKind::OpenCode);
        store.save_launcher(again.clone())?;
        let replaced = store.load()?;
        assert_eq!(replaced.launcher.len(), 2);
        assert_eq!(replaced.launcher[0], again);

        // An edit of another field keeps the records.
        store.save_appearance(AppearanceEdit::Text(TextSize::DEFAULT))?;
        assert_eq!(store.load()?.launcher, replaced.launcher);
        Ok(())
    }

    #[test]
    fn damaged_launcher_records_are_dropped_one_at_a_time() {
        let value = json!([
            {"path": abs("/ok/one"), "harness": "shell", "pinned": true, "last_opened": 5},
            {"path": "relative/path"},
            {"path": format!("{}\u{7}control", abs("/with"))},
            {"harness": "shell"},
            {"path": 12},
            {"path": abs("/ok/one"), "name": "a duplicate path"},
            {"path": abs("/ok/two"), "name": "", "harness": "unknown-harness", "pinned": "yes"},
            {"path": abs("/ok/three"), "name": "x".repeat(65)},
            "not an object",
        ]);
        let records = decode_launcher(&value);
        let paths: Vec<_> = records
            .iter()
            .map(|record| record.path.to_string_lossy().into_owned())
            .collect();
        assert_eq!(paths, [abs("/ok/one"), abs("/ok/two"), abs("/ok/three")]);
        assert_eq!(records[0].harness, Some(HarnessKind::Shell));
        assert!(records[0].pinned);
        assert_eq!(records[0].last_opened, Some(5));
        // An empty name, an unknown harness and a wrong-typed flag are each
        // ignored on their own; the record still loads.
        assert_eq!(records[1].name, None);
        assert_eq!(records[1].harness, None);
        assert!(!records[1].pinned);
        // A name over the limit is dropped, not truncated.
        assert_eq!(records[2].name, None);
        for value in [Value::Null, json!("text"), json!({"path": abs("/a")}), json!(7)] {
            assert!(decode_launcher(&value).is_empty(), "{value}");
        }
        assert_eq!(encode_launcher(&[]), Value::Null);
    }

    #[test]
    fn the_launcher_never_keeps_more_than_the_limit_and_never_drops_a_pin() {
        let mut records: Vec<LauncherRecord> = (0..LauncherRecord::MAX)
            .map(|index| {
                let mut record = launcher_record(&format!("/p/{index}"));
                record.last_opened = Some(1000 + index as u64);
                record.pinned = index == 0;
                record
            })
            .collect();
        upsert_launcher(&mut records, launcher_record("/p/new"));
        assert_eq!(records.len(), LauncherRecord::MAX);
        assert!(records.iter().any(|record| record.path == Path::new(&abs("/p/0"))));
        assert!(!records.iter().any(|record| record.path == Path::new(&abs("/p/1"))));
        for record in &mut records {
            record.pinned = true;
        }
        upsert_launcher(&mut records, launcher_record("/p/extra"));
        assert_eq!(records.len(), LauncherRecord::MAX);
        assert!(!records.iter().any(|record| record.path == Path::new(&abs("/p/extra"))));
        // More than the limit in a file is cut at the limit on load.
        let items: Vec<Value> = (0..LauncherRecord::MAX + 10)
            .map(|index| json!({"path": abs(&format!("/q/{index}"))}))
            .collect();
        assert_eq!(decode_launcher(&Value::Array(items)).len(), LauncherRecord::MAX);
    }

    #[test]
    fn a_saved_project_without_a_launcher_record_still_gets_a_listing() {
        // A file written before the launcher existed has projects and no
        // launcher records: every saved folder must still be listed, whether or
        // not it can be reopened, with no write needed.
        let saved = SavedWorkspace {
            projects: vec![
                SavedProject { path: PathBuf::from(abs("/old/one")), identity: None },
                SavedProject { path: PathBuf::from(abs("/old/two")), identity: None },
                SavedProject { path: PathBuf::from(abs("/old/three")), identity: None },
            ],
            launcher: {
                let mut known = launcher_record("/old/two");
                known.pinned = true;
                vec![known]
            },
            ..SavedWorkspace::default()
        };
        let records = launcher_with_saved_projects(&saved);
        let paths: Vec<_> = records.iter().map(|record| record.path.to_string_lossy().into_owned()).collect();
        assert_eq!(paths, [abs("/old/two"), abs("/old/one"), abs("/old/three")]);
        assert!(records[0].pinned, "an existing record is kept as it was");
        assert!(!records[1].pinned && records[1].harness.is_none());
        // The seed never grows the list past the limit.
        let many = SavedWorkspace {
            projects: (0..LauncherRecord::MAX + 5)
                .map(|index| SavedProject {
                    path: PathBuf::from(abs(&format!("/old/{index}"))),
                    identity: None,
                })
                .collect(),
            ..SavedWorkspace::default()
        };
        assert_eq!(launcher_with_saved_projects(&many).len(), LauncherRecord::MAX);
    }

    #[test]
    fn the_launcher_records_stay_far_under_the_file_limit() {
        let records: Vec<LauncherRecord> = (0..LauncherRecord::MAX)
            .map(|index| {
                let mut record = launcher_record(&format!("/a/fairly/long/project/path/{index}"));
                record.name = Some("n".repeat(LauncherRecord::NAME_LIMIT));
                record.harness = Some(HarnessKind::ClaudeCode);
                record.pinned = true;
                record.last_opened = Some(u64::MAX);
                record
            })
            .collect();
        assert!(encode_launcher(&records).to_string().len() < LIMIT / 10);
    }

    /// Writes a hand-made preferences file the way the store would leave it.
    fn write_raw(directory: &Path, value: &Value) -> io::Result<()> {
        let path = directory.join(NAME);
        fs::write(&path, serde_json::to_vec(value)?)?;
        #[cfg(unix)]
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
        Ok(())
    }

    fn scratch_store(name: &str) -> io::Result<(crate::dynamic_panes::SyntheticProjects, PathBuf)> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(
            &std::env::temp_dir().canonicalize()?,
        )?;
        let directory = scratch.working_directory(false)?.join(name);
        Ok((scratch, directory))
    }

    #[test]
    fn a_v6_file_migrates_losslessly_and_only_becomes_v7_when_colours_are_set() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("ui-colors-migration")?;
        let store = Preferences::open_at(&directory)?;
        let limit = Limit::from_lines(2000).unwrap();
        store.save_appearance(AppearanceEdit::Theme(Theme::Light))?;
        store.save_appearance(AppearanceEdit::Scrollback(limit))?;
        store.save_window((1180, 800), None)?;
        let before = store.load()?;
        assert_eq!(before.schema_version, SCROLLBACK_VERSION);
        assert!(before.appearance.ui_colors.is_default());
        // Other edits do not upgrade the file while no colour is set.
        store.save_appearance(AppearanceEdit::Text(TextSize::DEFAULT))?;
        assert_eq!(store.load()?.schema_version, SCROLLBACK_VERSION);

        let colors = UiOverrides {
            surface: Some((0x10, 0x20, 0x30)),
            text: None,
            accent: Some((0x7a, 0xa8, 0xe0)),
            link: Some((0x3f, 0xf2, 0x3f)),
            title: Some((0x11, 0x22, 0x33)),
            outline: None,
        };
        store.save_appearance(AppearanceEdit::UiColors(colors))?;
        let after = store.load()?;
        assert_eq!(after.schema_version, UI_COLORS_VERSION);
        assert_eq!(after.appearance.ui_colors, colors);
        // Everything that was there is still there.
        assert_eq!(after.appearance.theme, Some(Theme::Light));
        assert_eq!(after.appearance.scrollback, Some(limit));
        assert_eq!(after.appearance.text, Some(TextSize::DEFAULT));
        assert_eq!(after.window, Some((1180, 800)));
        // A reader that stops at v6 refuses the v7 file instead of misreading it.
        assert!(
            supported_version(&json!({"version": UI_COLORS_VERSION}), SCROLLBACK_VERSION).is_err()
        );
        Ok(())
    }

    #[test]
    fn colour_overrides_round_trip_and_reset_without_downgrading_the_file() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("ui-colors-roundtrip")?;
        let store = Preferences::open_at(&directory)?;
        let colors = UiOverrides {
            surface: Some((0x00, 0x00, 0x00)),
            text: Some((0xff, 0xff, 0xff)),
            accent: Some((0x01, 0x02, 0x03)),
            link: Some((0x04, 0x05, 0x06)),
            title: Some((0x07, 0x08, 0x09)),
            outline: Some((0x0a, 0x0b, 0x0c)),
        };
        store.save_appearance(AppearanceEdit::UiColors(colors))?;
        assert_eq!(store.load()?.appearance.ui_colors, colors);
        let on_disk: Value = serde_json::from_slice(&fs::read(directory.join(NAME))?)?;
        assert_eq!(on_disk["appearance"]["ui_colors"]["surface"], "#000000");
        assert_eq!(on_disk["appearance"]["ui_colors"]["accent"], "#010203");

        store.save_appearance(AppearanceEdit::UiColors(UiOverrides::default()))?;
        let reset = store.load()?;
        assert!(reset.appearance.ui_colors.is_default());
        // An older writer was already refused at v7; keep it that way after a reset.
        assert_eq!(reset.schema_version, UI_COLORS_VERSION);
        let on_disk: Value = serde_json::from_slice(&fs::read(directory.join(NAME))?)?;
        assert!(on_disk["appearance"]["ui_colors"].is_null());
        Ok(())
    }

    fn terminal_prefs() -> TerminalPrefs {
        let mut overrides = PaletteOverrides::NONE;
        overrides.set(PaletteToken::Foreground, Some((0xee, 0xee, 0xee)));
        overrides.set(PaletteToken::Background, Some((0x10, 0x11, 0x12)));
        overrides.set(PaletteToken::Cursor, Some((0x01, 0xff, 0x80)));
        overrides.set(PaletteToken::SelectionBackground, Some((0x33, 0x44, 0x55)));
        overrides.set(PaletteToken::Ansi(1), Some((0xaa, 0x00, 0x00)));
        overrides.set(PaletteToken::Ansi(15), Some((0xfe, 0xdc, 0xba)));
        TerminalPrefs {
            mode: Some(PaletteMode::Reference),
            overrides,
        }
    }

    #[test]
    fn the_terminal_palette_round_trips_and_resets_without_downgrading_the_file() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("terminal-palette-roundtrip")?;
        let store = Preferences::open_at(&directory)?;
        // A file that never saved a palette loads as "match the interface".
        assert!(store.load()?.appearance.terminal.is_default());
        let prefs = terminal_prefs();
        store.save_appearance(AppearanceEdit::Terminal(prefs))?;
        let loaded = store.load()?;
        assert_eq!(loaded.appearance.terminal, prefs);
        assert_eq!(loaded.schema_version, UI_COLORS_VERSION);
        let on_disk: Value = serde_json::from_slice(&fs::read(directory.join(NAME))?)?;
        assert_eq!(on_disk["appearance"]["terminal"]["mode"], "reference");
        assert_eq!(on_disk["appearance"]["terminal"]["colors"]["cursor"], "#01ff80");
        assert_eq!(on_disk["appearance"]["terminal"]["colors"]["ansi"][1], "#aa0000");
        assert!(on_disk["appearance"]["terminal"]["colors"]["ansi"][2].is_null());
        // The interface theme and colours are separate settings: saving the
        // palette leaves them alone, and the reverse.
        store.save_appearance(AppearanceEdit::Theme(Theme::Light))?;
        assert_eq!(store.load()?.appearance.terminal, prefs);
        assert_eq!(store.load()?.appearance.theme, Some(Theme::Light));

        store.save_appearance(AppearanceEdit::Terminal(TerminalPrefs::default()))?;
        let reset = store.load()?;
        assert!(reset.appearance.terminal.is_default());
        assert_eq!(reset.schema_version, UI_COLORS_VERSION);
        let on_disk: Value = serde_json::from_slice(&fs::read(directory.join(NAME))?)?;
        assert!(on_disk["appearance"]["terminal"].is_null());
        Ok(())
    }

    #[test]
    fn a_damaged_terminal_palette_is_ignored_piece_by_piece_and_is_not_fatal() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("terminal-palette-invalid")?;
        let store = Preferences::open_at(&directory)?;
        write_raw(
            &directory,
            &json!({
                "version": UI_COLORS_VERSION,
                "projects": [],
                "appearance": {
                    "terminal": {
                        "mode": "neon",
                        "colors": {
                            "foreground": "#102030",
                            "background": "blue",
                            "cursor": "#12345",
                            "selection": 7,
                            "ansi": ["#010203", "nope", null, "#0a0b0c", "#1", "#222222",
                                     "#333333", "#444444", "#555555", "#666666", "#777777",
                                     "#888888", "#999999", "#aaaaaa", "#bbbbbb", "#cccccc",
                                     "#dddddd", "#eeeeee"],
                        },
                    },
                },
            }),
        )?;
        let loaded = store.load()?.appearance.terminal;
        assert_eq!(loaded.mode, None, "an unknown mode is ignored");
        let overrides = loaded.overrides;
        assert_eq!(overrides.get(PaletteToken::Foreground), Some((0x10, 0x20, 0x30)));
        assert_eq!(overrides.get(PaletteToken::Background), None);
        assert_eq!(overrides.get(PaletteToken::Cursor), None);
        assert_eq!(overrides.get(PaletteToken::SelectionBackground), None);
        assert_eq!(overrides.get(PaletteToken::Ansi(0)), Some((1, 2, 3)));
        assert_eq!(overrides.get(PaletteToken::Ansi(1)), None);
        assert_eq!(overrides.get(PaletteToken::Ansi(3)), Some((10, 11, 12)));
        assert_eq!(overrides.get(PaletteToken::Ansi(4)), None);
        assert_eq!(overrides.get(PaletteToken::Ansi(15)), Some((0xcc, 0xcc, 0xcc)));
        // Entries past sixteen are not read.
        let wrong_type = json!({"mode": 4, "colors": "red"});
        assert!(decode_terminal(&wrong_type).is_default());
        Ok(())
    }

    #[test]
    fn a_full_terminal_palette_stays_far_under_the_file_limit() {
        let mut overrides = PaletteOverrides::NONE;
        for index in 0..16u8 {
            overrides.set(PaletteToken::Ansi(index), Some((index, 255 - index, 7)));
        }
        let prefs = TerminalPrefs {
            mode: Some(PaletteMode::Light),
            overrides,
        };
        let size = serde_json::to_vec(&encode_terminal(prefs)).unwrap().len();
        assert!(size < 1024, "{size} bytes");
    }

    #[test]
    fn an_invalid_saved_colour_is_ignored_on_its_own_and_is_not_fatal() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("ui-colors-invalid")?;
        // Open once so the directory exists with the right permissions.
        let store = Preferences::open_at(&directory)?;
        write_raw(
            &directory,
            &json!({
                "version": UI_COLORS_VERSION,
                "projects": [],
                "appearance": {
                    "theme": "dark",
                    "ui_colors": {"surface": "#102030", "text": "red", "accent": "#12345"},
                },
            }),
        )?;
        let loaded = store.load()?;
        assert_eq!(loaded.appearance.theme, Some(Theme::Dark));
        assert_eq!(loaded.appearance.ui_colors.surface, Some((0x10, 0x20, 0x30)));
        assert_eq!(loaded.appearance.ui_colors.text, None);
        assert_eq!(loaded.appearance.ui_colors.accent, None);

        // Wrong types and a non-object value are ignored too.
        for bad in [
            json!(5),
            json!("#102030"),
            json!([1, 2]),
            json!({"surface": 7, "text": null, "accent": ["#ffffff"]}),
            json!({"surface": "#10203", "text": "#1020300", "accent": "#GGGGGG"}),
        ] {
            write_raw(
                &directory,
                &json!({
                    "version": UI_COLORS_VERSION, "projects": [],
                    "appearance": {"ui_colors": bad},
                }),
            )?;
            assert!(store.load()?.appearance.ui_colors.is_default(), "{bad}");
        }
        Ok(())
    }

    #[test]
    fn colour_overrides_stay_tiny_and_the_size_limit_still_applies() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("ui-colors-size")?;
        let store = Preferences::open_at(&directory)?;
        store.save_appearance(AppearanceEdit::UiColors(UiOverrides {
            surface: Some((255, 255, 255)),
            text: Some((255, 255, 255)),
            accent: Some((255, 255, 255)),
            link: Some((255, 255, 255)),
            title: Some((255, 255, 255)),
            outline: Some((255, 255, 255)),
        }))?;
        let written = fs::metadata(directory.join(NAME))?.len() as usize;
        assert!(written < 2048, "{written} bytes for an empty workspace with colours");
        assert!(written < LIMIT);
        // A file past the limit is refused whatever it contains.
        let padding = "x".repeat(LIMIT);
        write_raw(
            &directory,
            &json!({"version": UI_COLORS_VERSION, "projects": [], "pad": padding}),
        )?;
        assert!(store.load().is_err());
        Ok(())
    }

    #[test]
    fn committed_scrollback_survives_other_edits_and_rejects_old_writers() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(
            &std::env::temp_dir().canonicalize()?,
        )?;
        let directory = scratch
            .working_directory(false)?
            .join("scrollback-preferences");
        let store = Preferences::open_at(&directory)?;
        let limit = Limit::from_lines(2000).unwrap();
        store.save_appearance(AppearanceEdit::Scrollback(limit))?;
        store.save_appearance(AppearanceEdit::Text(TextSize::DEFAULT))?;
        store.save_window((1180, 800), None)?;
        let saved = store.load()?;
        assert_eq!(saved.schema_version, SCROLLBACK_VERSION);
        assert_eq!(saved.appearance.scrollback, Some(limit));
        assert_eq!(saved.appearance.text, Some(TextSize::DEFAULT));
        assert_eq!(saved.window, Some((1180, 800)));
        assert!(
            supported_version(&json!({"version": SCROLLBACK_VERSION}), APPEARANCE_VERSION).is_err()
        );
        assert!(Limit::from_lines(2001).is_none());
        Ok(())
    }

    #[test]
    fn shutdown_suppresses_only_an_exact_successful_forget_layout() {
        let written = LayoutEdit {
            expected_revision: 20,
            saved: super::super::SavedLayout::default(),
        };
        let success = ForgetResult {
            prior_revision: 20,
            revision: 21,
            layout_written: Some(written.clone()),
        };
        let mut same = Some(written.clone());
        suppress_committed_shutdown_layout(&mut same, Some(&success));
        assert!(same.is_none());

        let mut changed = Some(LayoutEdit {
            expected_revision: 21,
            saved: written.saved.clone(),
        });
        suppress_committed_shutdown_layout(&mut changed, Some(&success));
        assert!(changed.is_some());

        let mut failed = Some(written);
        suppress_committed_shutdown_layout(&mut failed, None);
        assert!(failed.is_some());
    }

    #[test]
    fn forgetting_a_project_preserves_files_and_checks_saved_panes_and_aba() -> io::Result<()> {
        use super::super::SavedLayout;
        use crate::pane_layout::{Axis, Layout};

        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(
            &std::env::temp_dir().canonicalize()?,
        )?;
        let root = scratch.working_directory(false)?;
        let config = root.join("config");
        let project_a = root.join("a");
        let project_b = root.join("b");
        fs::create_dir(&project_a)?;
        fs::create_dir(&project_b)?;
        fs::write(project_a.join("keep.txt"), "Keep this project file")?;
        let result = (|| {
            let store = Preferences::open_at(&config)?;
            let other = Preferences::open_at(&config)?;
            let mut registry = Registry::default();
            let (a, _) = registry.register(&project_a, |_, _| Ok(()))?;
            let (b, _) = registry.register(&project_b, |_, _| Ok(()))?;
            let a = registry.get(a).unwrap();
            let b = registry.get(b).unwrap();
            let aid = a.persistent_identity()?;
            let bid = b.persistent_identity()?;
            store.save_project(a)?;
            store.save_project(b)?;
            let mut layout = Layout::default();
            let first = layout.open_first().unwrap();
            let second = layout.split(first, Axis::Vertical).unwrap().0;
            let with_target = SavedLayout::capture(&layout, Some(second), |id| {
                Some(if id == first { aid } else { bid })
            })?;
            let with_survivor = SavedLayout::capture(
                &{
                    let mut layout = Layout::default();
                    layout.open_first().unwrap();
                    layout
                },
                Some(first),
                |_| Some(bid),
            )?;
            store.save_window(
                (1100, 620),
                Some(LayoutEdit {
                    expected_revision: 0,
                    saved: with_target.clone(),
                }),
            )?;
            let revision = store.load()?.layout.revision;
            let prepare = || store.prepare_forget(a.path.clone(), aid);
            let error = store.forget_project(prepare()?, None).err().unwrap();
            assert!(error.to_string().contains("Close"));
            assert!(store
                .forget_project(
                    prepare()?,
                    Some(LayoutEdit {
                        expected_revision: 0,
                        saved: with_survivor.clone(),
                    })
                )
                .is_err());
            assert_eq!(store.load()?.layout.saved, with_target);
            assert_eq!(store.load()?.projects.len(), 2);

            let stale_permit = prepare()?;
            let success = store.forget_project(
                prepare()?,
                Some(LayoutEdit {
                    expected_revision: revision,
                    saved: with_survivor.clone(),
                }),
            )?;
            assert!(success.layout_written.is_some());
            let saved = store.load()?;
            assert_eq!(saved.projects.len(), 1);
            assert_eq!(saved.projects[0].identity, Some(bid));
            assert_eq!(saved.layout.saved, with_survivor);
            assert_eq!(saved.window, Some((1100, 620)));
            assert_eq!(
                fs::read_to_string(project_a.join("keep.txt"))?,
                "Keep this project file"
            );

            assert!(other
                .save_window(
                    None,
                    Some(LayoutEdit {
                        expected_revision: revision,
                        saved: with_target.clone(),
                    })
                )
                .is_err());
            other.save_project(a)?;
            assert!(store.forget_project(stale_permit, None).is_err());
            assert!(store
                .load()?
                .projects
                .iter()
                .any(|entry| entry.identity == Some(aid)));
            // The re-registered project is absent from the saved topology.
            // A dirty edit to other panes still commits with Forget, even
            // when a closing window can only submit the old revision again.
            let before = store.load()?.layout.revision;
            let success = store.forget_project(
                prepare()?,
                Some(LayoutEdit {
                    expected_revision: before,
                    saved: SavedLayout::default(),
                }),
            )?;
            assert!(success.layout_written.is_some());
            assert!(other
                .save_window(
                    None,
                    Some(LayoutEdit {
                        expected_revision: before,
                        saved: with_survivor.clone(),
                    })
                )
                .is_err());
            assert_eq!(store.load()?.layout.saved, SavedLayout::default());
            Ok(())
        })();
        let _ = fs::remove_dir_all(config);
        let _ = fs::remove_dir_all(project_a);
        let _ = fs::remove_dir_all(project_b);
        result
    }

    #[cfg(unix)]
    #[test]
    fn private_preferences_merge_and_restore_only_matching_identities() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(
            &std::env::temp_dir().canonicalize()?,
        )?;
        let root = scratch.working_directory(false)?;
        let config = root.join("config");
        let project_a = root.join("a");
        let project_b = root.join("b");
        let moved = root.join("moved");
        fs::create_dir(&project_a)?;
        fs::create_dir(&project_b)?;
        let result = (|| {
            let store = Preferences::open_at(&config)?;
            let other = Preferences::open_at(&config)?;
            let mut first = Registry::default();
            let mut second = Registry::default();
            first.register(&project_a, |_, _| Ok(()))?;
            second.register(&project_b, |_, _| Ok(()))?;
            store.save_project(first.get(0).unwrap())?;
            store.save_window((1100, 620), None)?;
            other.save_project(second.get(0).unwrap())?;
            assert_eq!(fs::metadata(config.join(NAME))?.mode() & 0o777, 0o600);
            let restored = store.load()?;
            assert_eq!(restored.projects.len(), 2);
            assert_eq!(restored.window, Some((1100, 620)));
            fs::rename(&project_a, &moved)?;
            fs::create_dir(&project_a)?;
            let mut registry = Registry::default();
            let mut restored = restored.projects.into_iter();
            let first = restored.next().unwrap();
            let second = restored.next().unwrap();
            assert!(Project::restore(first.path, first.identity.unwrap()).is_err());
            registry.add_restored(
                Project::restore(second.path, second.identity.unwrap())?,
                |_, _| Ok(()),
            )?;
            assert!(registry.get(1).is_none());
            assert_eq!(store.forget_unavailable()?, 1);
            assert_eq!(store.load()?.projects.len(), 1);
            Ok(())
        })();
        let _ = fs::remove_file(config.join(NAME));
        let _ = fs::remove_dir(config);
        let _ = fs::remove_dir(project_a);
        let _ = fs::remove_dir(project_b);
        let _ = fs::remove_dir(moved);
        result
    }

    #[test]
    fn layout_revision_rejects_stale_edits_and_geometry_keeps_newer_topology() -> io::Result<()> {
        use super::super::topology::SavedLayout;
        use crate::pane_layout::{Axis, Layout};

        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(
            &std::env::temp_dir().canonicalize()?,
        )?;
        let root = scratch.working_directory(false)?;
        let config = root.join("config");
        let project_path = root.join("project");
        fs::create_dir(&project_path)?;
        let result = (|| {
            let store = Preferences::open_at(&config)?;
            let other = Preferences::open_at(&config)?;
            let mut registry = Registry::default();
            registry.register(&project_path, |_, _| Ok(()))?;
            let project = registry.get(0).unwrap();
            let identity = project.persistent_identity()?;
            let mut layout = Layout::default();
            let first = layout.open_first().unwrap();
            let (second, divider) = layout.split(first, Axis::Vertical).unwrap();
            assert!(layout.resize(divider, 0.64));
            let saved = SavedLayout::capture(&layout, Some(second), |_| Some(identity))?;

            store.save_window(
                (1000, 680),
                Some(LayoutEdit {
                    expected_revision: 0,
                    saved: saved.clone(),
                }),
            )?;
            other.save_project(project)?;
            other.save_window((1100, 700), None)?;
            assert!(other
                .save_window(
                    (1200, 720),
                    Some(LayoutEdit {
                        expected_revision: 0,
                        saved: SavedLayout::default(),
                    })
                )
                .is_err());
            let actual = store.load()?;
            assert_eq!(actual.window, Some((1200, 720)));
            assert_eq!(actual.layout.revision, 1);
            assert_eq!(actual.layout.saved, saved);
            assert_eq!(actual.projects.len(), 1);
            assert_eq!(actual.projects[0].identity, Some(identity));
            store.save_window(
                None,
                Some(LayoutEdit {
                    expected_revision: 1,
                    saved: SavedLayout::default(),
                }),
            )?;
            let actual = other.load()?;
            assert_eq!(actual.window, Some((1200, 720)));
            assert_eq!(actual.layout.revision, 2);
            Ok(())
        })();
        let _ = fs::remove_file(config.join(NAME));
        let _ = fs::remove_dir(config);
        let _ = fs::remove_dir(project_path);
        result
    }

    #[test]
    fn invalid_layout_does_not_discard_registrations_and_an_explicit_edit_repairs_it(
    ) -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(
            &std::env::temp_dir().canonicalize()?,
        )?;
        let root = scratch.working_directory(false)?;
        let config = root.join("config");
        let project_path = root.join("project");
        fs::create_dir(&project_path)?;
        let result = (|| {
            let store = Preferences::open_at(&config)?;
            let mut registry = Registry::default();
            registry.register(&project_path, |_, _| Ok(()))?;
            store.save_project(registry.get(0).unwrap())?;
            let config_file = config.join(NAME);
            let mut value: Value = serde_json::from_slice(&fs::read(&config_file)?)?;
            let damaged = json!({"revision": 7, "nodes": [{"split": "vertical", "ratio": 5000}]});
            value["layout"] = damaged.clone();
            fs::write(&config_file, serde_json::to_vec(&value)?)?;

            store.save_window((1000, 680), None)?;
            let actual = store.load()?;
            assert_eq!(actual.projects.len(), 1);
            assert_eq!(actual.window, Some((1000, 680)));
            assert!(actual.layout_damaged);
            assert_eq!(actual.layout.revision, 7);
            store.save_window(
                (1000, 680),
                Some(LayoutEdit {
                    expected_revision: 7,
                    saved: super::super::topology::SavedLayout::default(),
                }),
            )?;
            let repaired = store.load()?;
            assert_eq!(repaired.projects.len(), 1);
            assert_eq!(repaired.layout.revision, 8);
            assert!(!repaired.layout_damaged);
            Ok(())
        })();
        let _ = fs::remove_file(config.join(NAME));
        let _ = fs::remove_dir(config);
        let _ = fs::remove_dir(project_path);
        result
    }

    #[test]
    fn oversized_corrupt_layout_is_quarantined_and_maximum_revision_can_recover() -> io::Result<()>
    {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(
            &std::env::temp_dir().canonicalize()?,
        )?;
        let root = scratch.working_directory(false)?;
        let config = root.join("config");
        let project_path = root.join("project");
        fs::create_dir(&project_path)?;
        let result = (|| {
            let store = Preferences::open_at(&config)?;
            store.save_window((1000, 680), None)?;
            let config_file = config.join(NAME);
            let damaged = json!({
                "version": 3,
                "projects": [],
                "layout": {"revision": u64::MAX, "nodes": "x".repeat(LIMIT - 126)},
            });
            fs::write(&config_file, serde_json::to_vec(&damaged)?)?;

            let loaded = store.load()?;
            assert!(loaded.layout_damaged);
            assert_eq!(loaded.layout.revision, u128::from(u64::MAX));
            let mut registry = Registry::default();
            registry.register(&project_path, |_, _| Ok(()))?;
            store.save_project(registry.get(0).unwrap())?;
            assert!(fs::metadata(&config_file)?.len() < 2048);
            assert!(store.load()?.layout_damaged);

            store.save_window(
                (1000, 680),
                Some(LayoutEdit {
                    expected_revision: u128::from(u64::MAX),
                    saved: super::super::topology::SavedLayout::default(),
                }),
            )?;
            let repaired = store.load()?;
            assert!(repaired.layout.revision > u128::from(u64::MAX));
            assert!(!repaired.layout_damaged);
            assert_eq!(repaired.projects.len(), 1);
            Ok(())
        })();
        let _ = fs::remove_file(config.join(NAME));
        let _ = fs::remove_dir(config);
        let _ = fs::remove_dir(project_path);
        result
    }

    #[test]
    fn exhausted_revision_preserves_cas_for_valid_and_quarantined_layouts() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(
            &std::env::temp_dir().canonicalize()?,
        )?;
        let root = scratch.working_directory(false)?;
        let config = root.join("config");
        let result = (|| {
            let store = Preferences::open_at(&config)?;
            let other = Preferences::open_at(&config)?;
            store.save_window((1000, 680), None)?;
            let file = config.join(NAME);
            let numeric: Value = serde_json::from_slice(&fs::read(&file)?)?;
            assert_eq!(supported_version(&numeric, 3)?, 3);
            for (revision, damaged, nodes) in [
                (u64::MAX - 1, false, json!([{"project": null}])),
                (u64::MAX - 1, true, json!("broken")),
                (u64::MAX, false, json!([{"project": null}])),
                (u64::MAX, true, json!("broken")),
            ] {
                fs::write(
                    &file,
                    serde_json::to_vec(&json!({
                        "version": 3,
                        "projects": [],
                        "layout": {"revision": revision, "nodes": nodes},
                    }))?,
                )?;
                let original = store.load()?;
                let baseline = original.layout.revision;
                assert_eq!(baseline, u128::from(revision));
                assert_eq!(original.layout_damaged, damaged);

                let before_geometry: Value = serde_json::from_slice(&fs::read(&file)?)?;
                other.save_window((1050, 680), None)?;
                let geometry_only: Value = serde_json::from_slice(&fs::read(&file)?)?;
                assert_eq!(supported_version(&geometry_only, 3)?, 3);
                if !damaged {
                    assert_eq!(
                        geometry_only["layout"]["nodes"],
                        before_geometry["layout"]["nodes"]
                    );
                    assert_eq!(geometry_only["layout"]["revision"], revision);
                } else {
                    assert_eq!(geometry_only["layout"]["unavailable"], true);
                    assert_eq!(geometry_only["layout"]["revision"], revision);
                }
                store.save_window(
                    (1000, 680),
                    Some(LayoutEdit {
                        expected_revision: baseline,
                        saved: super::super::topology::SavedLayout::default(),
                    }),
                )?;
                let recovered = other.load()?;
                assert!(!recovered.layout_damaged);
                assert!(recovered.layout.revision > u128::from(u64::MAX));
                let opaque: Value = serde_json::from_slice(&fs::read(&file)?)?;
                assert_eq!(supported_version(&opaque, 4)?, 4);
                assert!(supported_version(&opaque, 3).is_err());
                other.save_window((1000, 680), None)?;
                let geometry_only: Value = serde_json::from_slice(&fs::read(&file)?)?;
                assert_eq!(geometry_only["layout"], opaque["layout"]);
                assert!(supported_version(&geometry_only, 3).is_err());

                for stale in [0, baseline] {
                    assert!(other
                        .save_window(
                            (1100, 700),
                            Some(LayoutEdit {
                                expected_revision: stale,
                                saved: super::super::topology::SavedLayout::default(),
                            })
                        )
                        .is_err());
                    assert_eq!(store.load()?.layout.revision, recovered.layout.revision);
                }
                other.save_window(
                    (1100, 700),
                    Some(LayoutEdit {
                        expected_revision: recovered.layout.revision,
                        saved: super::super::topology::SavedLayout::default(),
                    }),
                )?;
                let next = store.load()?.layout.revision;
                assert!(next > u128::from(u64::MAX));
                assert_ne!(next, recovered.layout.revision);
            }
            Ok(())
        })();
        let _ = fs::remove_file(config.join(NAME));
        let _ = fs::remove_dir(config);
        result
    }

    #[test]
    fn queued_replaced_identity_cannot_overwrite_a_newer_valid_record() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(
            &std::env::temp_dir().canonicalize()?,
        )?;
        let root = scratch.working_directory(false)?;
        let config = root.join("config");
        let project = root.join("project");
        let moved = root.join("retired");
        fs::create_dir(&project)?;
        let result = (|| {
            let store = Preferences::open_at(&config)?;
            let mut older = Registry::default();
            older.register(&project, |_, _| Ok(()))?;
            fs::rename(&project, &moved)?;
            fs::create_dir(&project)?;
            let mut newer = Registry::default();
            newer.register(&project, |_, _| Ok(()))?;
            let current = newer.get(0).unwrap();
            store.save_project(current)?;
            assert!(store.save_project(older.get(0).unwrap()).is_err());
            let saved = store.load()?;
            assert_eq!(saved.projects.len(), 1);
            assert_eq!(
                saved.projects[0].identity,
                Some(current.persistent_identity()?)
            );
            Ok(())
        })();
        let _ = fs::remove_file(config.join(NAME));
        let _ = fs::remove_dir(config);
        let _ = fs::remove_dir(project);
        let _ = fs::remove_dir(moved);
        result
    }

    #[cfg(unix)]
    #[test]
    fn legacy_projects_are_recoverable_without_weak_identity_restore() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(
            &std::env::temp_dir().canonicalize()?,
        )?;
        let root = scratch.working_directory(false)?;
        let config = root.join("config");
        let project = root.join("manual");
        fs::create_dir(&project)?;
        let result = (|| {
            let store = Preferences::open_at(&config)?;
            let mut legacy = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(config.join(LEGACY_NAME))?;
            writeln!(
                legacy,
                "{}",
                json!({"version": 1, "projects": [{"path": project, "device": 1, "inode": 1}]})
            )?;
            assert!(store.load()?.projects[0].identity.is_none());
            let mut registry = Registry::default();
            registry.register(&project, |_, _| Ok(()))?;
            store.save_project(registry.get(0).unwrap())?;
            let saved = store.load()?;
            assert_eq!(saved.projects.len(), 1);
            assert!(saved.projects[0].identity.is_some());
            Ok(())
        })();
        let _ = fs::remove_file(config.join(NAME));
        let _ = fs::remove_file(config.join(LEGACY_NAME));
        let _ = fs::remove_dir(config);
        let _ = fs::remove_dir(project);
        result
    }

    #[test]
    fn unavailable_ancestor_file_is_forgettable() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(
            &std::env::temp_dir().canonicalize()?,
        )?;
        let root = scratch.working_directory(false)?;
        let parent = root.join("file");
        File::create(&parent)?;
        let stale = SavedProject {
            path: parent.join("project"),
            identity: Some((1, 1, 1, 0)),
        };
        assert!(stale_record(&stale));
        fs::remove_file(parent)
    }

    #[cfg(unix)]
    #[test]
    fn intermediate_symlink_loop_is_skipped_individually_and_forgettable() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(
            &std::env::temp_dir().canonicalize()?,
        )?;
        let root = scratch.working_directory(false)?;
        let looped = root.join("loop");
        symlink("loop", &looped)?;
        let stale = SavedProject {
            path: looped.join("project"),
            identity: Some((1, 1, 1, 0)),
        };
        assert!(stale_record(&stale));
        assert!(matches!(restore_outcome(stale), RestoreUpdate::Skipped(..)));
        fs::remove_file(looped)
    }

    #[test]
    fn shutdown_geometry_has_a_reserved_slot_after_all_pending_edits() -> io::Result<()> {
        let mut writes = Writes::default();
        for _ in 0..64 {
            writes.submit(PreferenceEdit::Forget(1))?;
        }
        assert!(writes.submit(PreferenceEdit::Forget(1)).is_err());
        writes.queue_window_for_shutdown(Some((1000, 680)), None);
        for _ in 0..64 {
            assert!(matches!(
                writes.pending.pop_front(),
                Some(PreferenceEdit::Forget(1))
            ));
        }
        assert!(matches!(
            writes.pending.pop_front(),
            Some(PreferenceEdit::Window(Some((1000, 680)), None))
        ));
        assert!(writes.pending.is_empty());
        Ok(())
    }

    #[test]
    fn the_high_contrast_theme_round_trips_without_a_version_bump() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("theme-high-contrast")?;
        let store = Preferences::open_at(&directory)?;
        let before = store.load()?.schema_version;
        store.save_appearance(AppearanceEdit::Theme(Theme::HighContrast))?;
        let after = store.load()?;
        assert_eq!(after.appearance.theme, Some(Theme::HighContrast));
        // The same version a Light choice writes: an older build reads the file.
        assert_eq!(after.schema_version, APPEARANCE_VERSION.max(before));
        let on_disk: Value = serde_json::from_slice(&fs::read(directory.join(NAME))?)?;
        assert_eq!(on_disk["appearance"]["theme"], "high-contrast");
        store.save_appearance(AppearanceEdit::Theme(Theme::Light))?;
        assert_eq!(store.load()?.appearance.theme, Some(Theme::Light));
        Ok(())
    }

    #[test]
    fn an_unknown_theme_name_loads_as_no_choice_instead_of_failing_the_file() -> io::Result<()> {
        // This is what an older build does with "high-contrast": its parser does
        // not know the name, so the theme falls back to the default and the rest of
        // the file (colours, layout) still loads.
        let (_scratch, directory) = scratch_store("theme-unknown")?;
        let store = Preferences::open_at(&directory)?;
        for name in ["high-contrast-2", "sepia", "", "HIGH-CONTRAST"] {
            write_raw(
                &directory,
                &json!({
                    "version": UI_COLORS_VERSION, "projects": [],
                    "appearance": {"theme": name, "ui_colors": {"accent": "#112233"}},
                }),
            )?;
            let loaded = store.load()?;
            assert_eq!(loaded.appearance.theme, None, "{name:?}");
            assert_eq!(loaded.appearance.ui_colors.accent, Some((0x11, 0x22, 0x33)));
        }
        write_raw(
            &directory,
            &json!({"version": UI_COLORS_VERSION, "projects": [], "appearance": {"theme": 7}}),
        )?;
        assert_eq!(store.load()?.appearance.theme, None);
        Ok(())
    }

    #[test]
    fn the_link_colours_persist_and_a_damaged_one_falls_back_alone() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("link-colours")?;
        let store = Preferences::open_at(&directory)?;
        let mut terminal = PaletteOverrides::NONE;
        terminal.set(PaletteToken::Link, Some((0x3f, 0xf2, 0x3f)));
        store.save_appearance(AppearanceEdit::UiColors(UiOverrides {
            link: Some((0x3f, 0xf2, 0x3f)),
            ..UiOverrides::default()
        }))?;
        store.save_appearance(AppearanceEdit::Terminal(TerminalPrefs {
            mode: None,
            overrides: terminal,
        }))?;
        let loaded = store.load()?;
        assert_eq!(loaded.appearance.ui_colors.link, Some((0x3f, 0xf2, 0x3f)));
        assert_eq!(
            loaded.appearance.terminal.overrides.get(PaletteToken::Link),
            Some((0x3f, 0xf2, 0x3f))
        );
        write_raw(
            &directory,
            &json!({
                "version": UI_COLORS_VERSION, "projects": [],
                "appearance": {
                    "ui_colors": {"link": "green", "text": "#ffffff"},
                    "terminal": {"colors": {"link": 5, "foreground": "#eeeeee"}},
                },
            }),
        )?;
        let loaded = store.load()?;
        assert_eq!(loaded.appearance.ui_colors.link, None);
        assert_eq!(loaded.appearance.ui_colors.text, Some((255, 255, 255)));
        assert_eq!(loaded.appearance.terminal.overrides.get(PaletteToken::Link), None);
        assert_eq!(
            loaded.appearance.terminal.overrides.get(PaletteToken::Foreground),
            Some((0xee, 0xee, 0xee))
        );
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn refuses_public_or_linked_preference_paths() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(
            &std::env::temp_dir().canonicalize()?,
        )?;
        let root = scratch.working_directory(false)?;
        let real = root.join("real");
        let link = root.join("link");
        fs::create_dir(&real)?;
        fs::set_permissions(&real, fs::Permissions::from_mode(0o755))?;
        symlink(&real, &link)?;
        assert!(Preferences::open_at(&real).is_err());
        assert!(Preferences::open_at(&link).is_err());
        fs::set_permissions(&real, fs::Permissions::from_mode(0o700))?;
        symlink("/dev/null", real.join(NAME))?;
        assert!(Preferences::open_at(&real)?.load().is_err());
        fs::remove_file(real.join(NAME))?;
        fs::remove_file(link)?;
        fs::remove_dir(real)
    }

    fn bookmark(path: &str, last_opened: u64) -> BookmarkRecord {
        BookmarkRecord::new(PathBuf::from(abs(path)), last_opened)
    }

    #[test]
    fn bookmarks_round_trip_need_no_version_and_leave_everything_else_alone() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("bookmarks")?;
        let store = Preferences::open_at(&directory)?;
        store.save_appearance(AppearanceEdit::Theme(Theme::Light))?;
        store.save_window((1180, 800), None)?;
        let before = store.load()?;
        assert!(before.bookmarks.is_empty());
        let raw = |_store: &Preferences| -> io::Result<Value> {
            let bytes = std::fs::read(directory.join("workspace.json"))?;
            serde_json::from_slice(&bytes).map_err(io::Error::other)
        };
        // Nothing saved yet: the key is absent, not null.
        assert!(raw(&store)?.get("bookmarks").is_none());

        let mut notes = bookmark("/work/notes-site", 1_700_000_000);
        notes.pinned = true;
        notes.name = "Site notes".into();
        store.save_bookmark(BookmarkEdit::Upsert(notes.clone()))?;
        let scratch = bookmark("/work/scratch", 1_700_000_500);
        store.save_bookmark(BookmarkEdit::Upsert(scratch.clone()))?;
        let after = store.load()?;
        assert_eq!(after.bookmarks, vec![notes.clone(), scratch.clone()]);
        // The file keeps the version it had: a build without bookmarks loads it.
        assert_eq!(after.schema_version, before.schema_version);
        assert_eq!(raw(&store)?["version"], json!(before.schema_version));
        assert_eq!(after.appearance.theme, Some(Theme::Light));
        assert_eq!(after.window, Some((1180, 800)));

        // The same folder replaces its record in place.
        let mut again = notes.clone();
        again.pinned = false;
        store.save_bookmark(BookmarkEdit::Upsert(again.clone()))?;
        assert_eq!(store.load()?.bookmarks, vec![again, scratch.clone()]);
        // Another edit keeps the list, a removal takes one away, and an empty
        // list leaves the key out again.
        store.save_appearance(AppearanceEdit::Text(TextSize::DEFAULT))?;
        assert_eq!(store.load()?.bookmarks.len(), 2);
        store.save_bookmark(BookmarkEdit::Remove(notes.path.clone()))?;
        assert_eq!(store.load()?.bookmarks, vec![scratch.clone()]);
        store.save_bookmark(BookmarkEdit::Remove(scratch.path))?;
        assert!(store.load()?.bookmarks.is_empty());
        assert!(raw(&store)?.get("bookmarks").is_none());
        Ok(())
    }

    #[test]
    fn shortcut_overrides_round_trip_need_no_version_and_survive_other_edits() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("shortcuts")?;
        let store = Preferences::open_at(&directory)?;
        store.save_appearance(AppearanceEdit::Theme(Theme::Light))?;
        let before = store.load()?;
        assert!(before.shortcuts.is_empty());
        let raw = || -> io::Result<Value> {
            let bytes = std::fs::read(directory.join("workspace.json"))?;
            serde_json::from_slice(&bytes).map_err(io::Error::other)
        };
        assert!(raw()?.get("shortcuts").is_none());
        let overrides = vec![("console.close".to_owned(), "Ctrl+Shift+J".to_owned())];
        store.save_shortcuts(overrides.clone())?;
        let after = store.load()?;
        assert_eq!(after.shortcuts, overrides);
        assert_eq!(after.schema_version, before.schema_version);
        assert_eq!(raw()?["shortcuts"]["console.close"], json!("Ctrl+Shift+J"));
        store.save_appearance(AppearanceEdit::Text(TextSize::DEFAULT))?;
        assert_eq!(store.load()?.shortcuts, overrides);
        // A damaged value loads as no overrides, never as a failed load.
        let mut value = raw()?;
        value["shortcuts"] = json!(["Ctrl+Shift+J"]);
        std::fs::write(directory.join("workspace.json"), serde_json::to_vec(&value)?)?;
        assert!(store.load()?.shortcuts.is_empty());
        store.save_shortcuts(Vec::new())?;
        assert!(raw()?.get("shortcuts").is_none());
        Ok(())
    }

    #[test]
    fn a_damaged_bookmarks_value_drops_entries_never_the_file() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("bookmarks-damaged")?;
        let store = Preferences::open_at(&directory)?;
        store.save_appearance(AppearanceEdit::Theme(Theme::Light))?;
        let mut value: Value =
            serde_json::from_slice(&std::fs::read(directory.join("workspace.json"))?)
                .map_err(io::Error::other)?;
        for damaged in [json!("text"), json!(7), json!({"path": "/a"}), json!([1, "x", null])] {
            value["bookmarks"] = damaged;
            std::fs::write(directory.join("workspace.json"), serde_json::to_vec(&value)?)?;
            let loaded = store.load()?;
            assert!(loaded.bookmarks.is_empty());
            assert_eq!(loaded.appearance.theme, Some(Theme::Light));
        }
        value["bookmarks"] = json!([
            {"path": abs("/ok/one"), "name": "One", "pinned": true, "last_opened": 5},
            {"path": "relative"},
            {"path": 3},
        ]);
        std::fs::write(directory.join("workspace.json"), serde_json::to_vec(&value)?)?;
        let loaded = store.load()?;
        assert_eq!(loaded.bookmarks.len(), 1);
        assert_eq!(loaded.bookmarks[0].name, "One");
        Ok(())
    }

    #[test]
    fn the_bookmark_list_never_grows_past_the_limit_in_the_file_and_keeps_pins() -> io::Result<()> {
        let (_scratch, directory) = scratch_store("bookmarks-limit")?;
        let store = Preferences::open_at(&directory)?;
        for index in 0..BookmarkRecord::MAX + 5 {
            let mut record = bookmark(&format!("/w/{index}"), 100 + index as u64);
            record.pinned = index == 0;
            store.save_bookmark(BookmarkEdit::Upsert(record))?;
        }
        let loaded = store.load()?.bookmarks;
        assert_eq!(loaded.len(), BookmarkRecord::MAX);
        assert!(loaded.iter().any(|record| record.pinned && record.path == PathBuf::from(abs("/w/0"))));
        // The newest are kept, the oldest unpinned went.
        assert!(loaded.iter().any(|record| record.path == PathBuf::from(abs("/w/68"))));
        assert!(!loaded.iter().any(|record| record.path == PathBuf::from(abs("/w/1"))));
        Ok(())
    }
}

pub(in crate::dynamic_panes) enum RestoreUpdate {
    Opened {
        store: Preferences,
        geometry: Option<(i32, i32)>,
        appearance: SavedAppearance,
        layout: LayoutRevision,
        layout_damaged: bool,
        checking: std::collections::HashSet<SavedIdentity>,
        launcher: Vec<LauncherRecord>,
        bookmarks: Vec<BookmarkRecord>,
        ssh_folders: Vec<ssh::Row>,
        shortcuts: Vec<(String, String)>,
    },
    Project(Project),
    /// The saved project could not be restored: its identity, and the path it was
    /// saved under (the name the unavailable pane keeps showing).
    Skipped(Option<SavedIdentity>, PathBuf),
    Finished,
    Unavailable(String),
}

pub(in crate::dynamic_panes) fn start_restore(
) -> io::Result<std::sync::mpsc::Receiver<RestoreUpdate>> {
    let (send, receive) = std::sync::mpsc::sync_channel(2);
    std::thread::Builder::new()
        .name("workspace-preferences".into())
        .spawn(move || {
            let publish = move |update| {
                let sent = send.send(update).is_ok();
                if sent {
                    fltk::app::awake();
                }
                sent
            };
            let (store, saved) = match Preferences::open()
                .and_then(|store| store.load().map(|saved| (store, saved)))
            {
                Ok(state) => state,
                Err(error) => {
                    publish(RestoreUpdate::Unavailable(error.to_string()));
                    return;
                }
            };
            let checking = saved
                .projects
                .iter()
                .filter_map(|record| record.identity)
                .collect();
            let launcher = launcher_with_saved_projects(&saved);
            let bookmarks = saved.bookmarks.clone();
            let shortcuts = saved.shortcuts.clone();
            if !publish(RestoreUpdate::Opened {
                store,
                geometry: saved.window,
                appearance: saved.appearance,
                layout: saved.layout,
                layout_damaged: saved.layout_damaged,
                checking,
                launcher,
                bookmarks,
                ssh_folders: saved.ssh_folders,
                shortcuts,
            }) {
                return;
            }
            let records = std::sync::Arc::new(std::sync::Mutex::new(
                std::collections::VecDeque::from(saved.projects),
            ));
            let stopped = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let restore = || {
                let records = records.clone();
                let stopped = stopped.clone();
                let publish = publish.clone();
                move || {
                    while !stopped.load(std::sync::atomic::Ordering::Acquire) {
                        let record = records.lock().unwrap().pop_front();
                        let Some(record) = record else { break };
                        if !publish(restore_outcome(record)) {
                            stopped.store(true, std::sync::atomic::Ordering::Release);
                            break;
                        }
                    }
                }
            };
            let second = std::thread::Builder::new()
                .name("workspace-project-restore".into())
                .spawn(restore());
            restore()();
            if let Ok(worker) = second {
                let _ = worker.join();
            }
            publish(RestoreUpdate::Finished);
        })?;
    Ok(receive)
}

fn restore_outcome(record: SavedProject) -> RestoreUpdate {
    match record
        .identity
        .and_then(|identity| Project::restore(record.path.clone(), identity).ok())
    {
        Some(project) => RestoreUpdate::Project(project),
        None => RestoreUpdate::Skipped(record.identity, record.path),
    }
}

pub(in crate::dynamic_panes) enum PreferenceEdit {
    Project(u64, Project),
    Forget(u64),
    PrepareForget(u64, PathBuf, SavedIdentity),
    ForgetProject(u64, ForgetPermit, Option<LayoutEdit>),
    Appearance(u64, AppearanceEdit),
    Window(Option<(i32, i32)>, Option<LayoutEdit>),
    Launcher(u64, LauncherRecord),
    Bookmark(u64, BookmarkEdit),
    Ssh(u64, ssh::Edit),
    /// Replace the shortcut overrides.
    Shortcuts(u64, Vec<(String, String)>),
}

pub(in crate::dynamic_panes) enum PreferenceResult {
    Project(u64, PathBuf, io::Result<()>),
    Forget(u64, io::Result<usize>),
    PrepareForget(u64, io::Result<ForgetPermit>),
    ForgetProject(u64, io::Result<ForgetResult>),
    Appearance(u64, io::Result<()>),
    Window(io::Result<()>),
    Launcher(u64, io::Result<()>),
    Bookmark(u64, io::Result<()>),
    Ssh(u64, io::Result<Vec<ssh::Row>>),
    Shortcuts(u64, io::Result<()>),
}

fn suppress_committed_shutdown_layout(
    edit: &mut Option<LayoutEdit>,
    result: Option<&ForgetResult>,
) {
    if let Some(written) = result.and_then(|result| result.layout_written.as_ref()) {
        if edit.as_ref() == Some(written) {
            edit.take();
        }
    }
}

#[derive(Default)]
pub(in crate::dynamic_panes) struct Writes {
    pending: std::collections::VecDeque<PreferenceEdit>,
    worker: Option<(
        std::sync::mpsc::SyncSender<PreferenceEdit>,
        std::sync::mpsc::Receiver<PreferenceResult>,
    )>,
    unavailable: bool,
}

impl Writes {
    pub(in crate::dynamic_panes) fn attach(&mut self, store: Preferences) -> io::Result<()> {
        let (send, receive) = std::sync::mpsc::sync_channel(1);
        let (result, completed) = std::sync::mpsc::sync_channel(1);
        struct WakeOnExit;
        impl Drop for WakeOnExit {
            fn drop(&mut self) {
                fltk::app::awake();
            }
        }
        std::thread::Builder::new()
            .name("workspace-preference-writes".into())
            .spawn(move || {
                let _wake_on_exit = WakeOnExit;
                // Close the results channel before the exit wake.
                let result = result;
                while let Ok(edit) = receive.recv() {
                    let outcome = match edit {
                        PreferenceEdit::Project(request, project) => {
                            let outcome = store.save_project(&project);
                            PreferenceResult::Project(request, project.path, outcome)
                        }
                        PreferenceEdit::Forget(request) => {
                            PreferenceResult::Forget(request, store.forget_unavailable())
                        }
                        PreferenceEdit::PrepareForget(request, path, identity) => {
                            PreferenceResult::PrepareForget(
                                request,
                                store.prepare_forget(path, identity),
                            )
                        }
                        PreferenceEdit::ForgetProject(request, permit, edit) => {
                            PreferenceResult::ForgetProject(
                                request,
                                store.forget_project(permit, edit),
                            )
                        }
                        PreferenceEdit::Appearance(request, edit) => {
                            PreferenceResult::Appearance(request, store.save_appearance(edit))
                        }
                        PreferenceEdit::Window(size, edit) => {
                            PreferenceResult::Window(store.save_window(size, edit))
                        }
                        PreferenceEdit::Launcher(request, record) => {
                            PreferenceResult::Launcher(request, store.save_launcher(record))
                        }
                        PreferenceEdit::Ssh(request, edit) => {
                            PreferenceResult::Ssh(request, store.save_ssh(edit))
                        }
                        PreferenceEdit::Bookmark(request, edit) => {
                            PreferenceResult::Bookmark(request, store.save_bookmark(edit))
                        }
                        PreferenceEdit::Shortcuts(request, overrides) => {
                            PreferenceResult::Shortcuts(request, store.save_shortcuts(overrides))
                        }
                    };
                    if result.send(outcome).is_err() {
                        break;
                    }
                    fltk::app::awake();
                }
            })?;
        self.worker = Some((send, completed));
        Ok(())
    }

    pub(in crate::dynamic_panes) fn unavailable(&mut self) {
        self.unavailable = true;
        self.pending.clear();
    }

    pub(in crate::dynamic_panes) fn is_unavailable(&self) -> bool {
        self.unavailable
    }

    pub(in crate::dynamic_panes) fn submit(&mut self, edit: PreferenceEdit) -> io::Result<()> {
        if self.unavailable {
            return Err(io::Error::other("Workspace preferences are unavailable"));
        }
        if self.pending.len() >= 64 {
            return Err(io::Error::other("Workspace preference queue is full"));
        }
        self.pending.push_back(edit);
        Ok(())
    }

    pub(in crate::dynamic_panes) fn poll(&mut self) -> Vec<PreferenceResult> {
        let mut outcomes = Vec::new();
        if let Some((send, receive)) = &self.worker {
            loop {
                match receive.try_recv() {
                    Ok(outcome) => outcomes.push(outcome),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        self.unavailable();
                        return outcomes;
                    }
                }
            }
            while let Some(edit) = self.pending.pop_front() {
                match send.try_send(edit) {
                    Ok(()) => {}
                    Err(std::sync::mpsc::TrySendError::Full(edit)) => {
                        self.pending.push_front(edit);
                        break;
                    }
                    Err(std::sync::mpsc::TrySendError::Disconnected(edit)) => {
                        self.unavailable();
                        let result = io::Error::other("Workspace preference worker stopped");
                        outcomes.push(match edit {
                            PreferenceEdit::Project(request, project) => {
                                PreferenceResult::Project(request, project.path, Err(result))
                            }
                            PreferenceEdit::Forget(request) => {
                                PreferenceResult::Forget(request, Err(result))
                            }
                            PreferenceEdit::PrepareForget(request, _, _) => {
                                PreferenceResult::PrepareForget(request, Err(result))
                            }
                            PreferenceEdit::ForgetProject(request, _, _) => {
                                PreferenceResult::ForgetProject(request, Err(result))
                            }
                            PreferenceEdit::Appearance(request, _) => {
                                PreferenceResult::Appearance(request, Err(result))
                            }
                            PreferenceEdit::Window(..) => PreferenceResult::Window(Err(result)),
                            PreferenceEdit::Launcher(request, _) => {
                                PreferenceResult::Launcher(request, Err(result))
                            }
                            PreferenceEdit::Ssh(request, _) => {
                                PreferenceResult::Ssh(request, Err(result))
                            }
                            PreferenceEdit::Bookmark(request, _) => {
                                PreferenceResult::Bookmark(request, Err(result))
                            }
                            PreferenceEdit::Shortcuts(request, _) => {
                                PreferenceResult::Shortcuts(request, Err(result))
                            }
                        });
                        break;
                    }
                }
            }
        }
        outcomes
    }

    fn queue_window_for_shutdown(&mut self, size: Option<(i32, i32)>, edit: Option<LayoutEdit>) {
        // Reserve one final slot for geometry. Earlier project edits still drain
        // in order even when the ordinary queue is at capacity.
        self.pending.push_back(PreferenceEdit::Window(size, edit));
    }

    pub(in crate::dynamic_panes) fn finish(
        &mut self,
        size: Option<(i32, i32)>,
        mut edit: Option<LayoutEdit>,
        mut pending_forget: Option<u64>,
        deadline: std::time::Instant,
    ) {
        if self.worker.is_none() {
            if !self.pending.is_empty() {
                eprintln!(
                    "Workspace preferences did not open before shutdown; pending changes were not saved"
                );
            }
            return;
        }
        let mut queued_window = false;
        while std::time::Instant::now() < deadline {
            if pending_forget.is_none() && !queued_window {
                self.queue_window_for_shutdown(size, edit.take());
                queued_window = true;
            }
            for outcome in self.poll() {
                match outcome {
                    PreferenceResult::Window(result) => {
                        if let Err(error) = result {
                            eprintln!("Could not save workspace window preferences: {error}");
                        }
                        return;
                    }
                    PreferenceResult::Project(_, _, Err(error)) => {
                        eprintln!("Could not save project preferences: {error}")
                    }
                    PreferenceResult::Forget(_, Err(error)) => {
                        eprintln!("Could not forget unavailable projects: {error}")
                    }
                    PreferenceResult::ForgetProject(request, result) => {
                        if pending_forget == Some(request) {
                            pending_forget = None;
                            suppress_committed_shutdown_layout(&mut edit, result.as_ref().ok());
                        }
                        if let Err(error) = result {
                            eprintln!("Could not forget the project: {error}");
                        }
                    }
                    PreferenceResult::Appearance(_, Err(error)) => {
                        eprintln!("Could not save workspace appearance: {error}")
                    }
                    _ => {}
                }
            }
            if self.unavailable {
                eprintln!("Workspace preference worker stopped before shutdown writes completed");
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        eprintln!("Workspace preference writes did not finish before shutdown");
    }
}
