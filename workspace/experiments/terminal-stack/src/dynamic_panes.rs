//! Native workspace and explicit dynamic trial modes.
mod accessibility;
mod inspector;
mod multiline_paste;
mod chrome;
mod bookmarks;
mod launcher;
mod menu_popup;
mod overlay;
mod settings;
mod shortcuts;
mod pane_controls;
mod pane_drag;
mod pane_move_menu;
pub(crate) mod pane_header;
mod pane_menu;
mod pane_rename;
mod drill;
mod folder_picker;
#[cfg(feature = "geometry-dump")]
mod geometry_dump;
mod sidebar;
mod status_bar;
mod top_bar;
mod work_area;
mod workspace_switch;
#[cfg(all(feature = "plant-link-check", any(target_os = "macos", target_os = "linux", windows)))]
mod project_sync;
mod reader;
#[cfg(feature = "plant-link-check")]
mod reader_resume;
mod confirm;
mod harness_resume;
mod registration;
mod ssh;
mod ssh_dialog;
pub(super) mod scrollback;
mod stop_terminal;
mod terminal_attention;
mod terminal_find;
mod terminal_menu;
mod text_edit_menu;
mod terminal_review;
#[cfg(test)]
mod keyboard_owner_tests;
#[cfg(unix)]
pub(crate) use registration::{exec_registered, EXEC_ARG};

use crate::{
    clipboard_copy_shortcut, clipboard_paste_shortcut, encode_terminal_key,
    pane_layout::{Axis, Close, ConsoleId, Layout, MoveTarget, NodeId, Order, SplitId, Workspaces},
    terminal_focus,
    terminal_geometry::{TerminalSize, TextSize},
    terminal_pointer::{Action as PointerAction, Input as PointerInput, Pointer},
    terminal_palette,
    terminal_selection::Viewport,
    theme, ClipboardInput, ClipboardPaste, PointerQueue, Session, SessionCleanup, SyncWakeup,
    TerminalRetirement, SESSION_SHUTDOWN_TIMEOUT,
};
use fltk::{
    app,
    button::Button,
    draw,
    enums::{Align, CallbackReason, Event, FrameType, Key, Shortcut},
    frame::Frame,
    group::{Flex, Group, Tile},
    prelude::*,
    window::Window,
};
use pane_controls::{Arrange, Command as PaneCommand, WorkspaceCommand, ARRANGE_HEIGHT};
use workspace_switch::WorkspaceAction;
use pane_header::{
    console_viewport, draw_console_header, HeaderButton, HeaderView, VIEWPORT_INSET_X,
    viewport_top,
};
pub(crate) use pane_header::{harness_label, launched_program};
use work_area::launch_bounds;
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    fmt::Write as _,
    fs,
    io,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        atomic::{AtomicU64, AtomicUsize, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

const MIN_WIDTH: i32 = 180;
const MIN_HEIGHT: i32 = 138;
const WINDOW_MIN_WIDTH: i32 = 730;
const WINDOW_MIN_HEIGHT: i32 = 400;
/// The largest side border or title bar, in logical px, a window frame is
/// taken to have; a larger one is a frame not yet resized to the window.
const FRAME_DECORATION_LIMIT: i32 = 64;
/// Roomy enough for the sidebar, a few consoles and the document inspector.
/// `fit_window` clamps it to the screen, and the saved size wins once there is one.
const DEFAULT_WINDOW_SIZE: (i32, i32) = (1440, 900);
const TOOLBAR_HEIGHT: i32 = 38;
const LIFECYCLE_HEIGHT: i32 = 32;
const CHROME_INSET: i32 = 4;
const CHROME_GAP: i32 = 4;

fn review_shortcut(key: Key, state: Shortcut) -> bool {
    key == Key::F7
        && state.contains(Shortcut::Ctrl | Shortcut::Shift)
        && !state.intersects(Shortcut::Alt | Shortcut::Meta)
}

fn references_shortcut(key: Key, state: Shortcut) -> bool {
    key == Key::F8
        && state.contains(Shortcut::Ctrl | Shortcut::Shift)
        && !state.intersects(Shortcut::Alt | Shortcut::Meta)
}

fn inspector_shortcut(key: Key, state: Shortcut) -> bool {
    key == Key::F9
        && state.contains(Shortcut::Ctrl | Shortcut::Shift)
        && !state.intersects(Shortcut::Alt | Shortcut::Meta)
}

/// Whole seconds since the Unix epoch, for the launcher's "last opened".
fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// Queue a launcher record for the preferences writer. The text is shown in the
/// launcher on failure.
fn queue_launcher_record(
    preferences: &mut registration::Writes,
    request: &mut u64,
    record: registration::LauncherRecord,
) -> Result<(), String> {
    *request = request.wrapping_add(1);
    preferences
        .submit(registration::PreferenceEdit::Launcher(*request, record))
        .map_err(|error| format!("Could not save the project list: {error}"))
}

/// Queue a bookmark change for the preferences writer.
fn queue_bookmark_edit(
    preferences: &mut registration::Writes,
    request: &mut u64,
    edit: registration::BookmarkEdit,
) -> Result<(), String> {
    *request = request.wrapping_add(1);
    preferences
        .submit(registration::PreferenceEdit::Bookmark(*request, edit))
        .map_err(|error| format!("Could not save the bookmarks: {error}"))
}

/// Keep the saved list authoritative. A failed write must not leave a
/// launchable row which disappears on the next restore.
fn queue_ssh_edit(
    preferences: &mut registration::Writes,
    request: &mut u64,
    outstanding: &mut HashMap<u64, Option<ssh::Target>>,
    edit: ssh::Edit,
) -> Result<(), String> {
    let selected = match &edit {
        ssh::Edit::Add(row) => Some(row.target.clone()),
        _ => None,
    };
    *request = request.wrapping_add(1);
    preferences
        .submit(registration::PreferenceEdit::Ssh(*request, edit))
        .map_err(|error| format!("Could not save the SSH folder: {error}"))?;
    outstanding.insert(*request, selected);
    Ok(())
}

fn folder_error(
    launcher: &mut Option<launcher::Launcher>,
    bookmarks: &mut Option<bookmarks::Bookmarks>,
    notice: &mut Option<(String, Instant)>,
    message: String,
) {
    if let Some(panel) = launcher.as_mut().filter(|panel| panel.is_open()) {
        panel.set_banner(launcher::Banner::Error(message));
    } else if let Some(panel) = bookmarks.as_mut().filter(|panel| panel.is_open()) {
        panel.set_banner(launcher::Banner::Error(message));
    } else {
        *notice = Some((message, Instant::now()));
    }
}

/// The folders of the registered projects: the ones Bookmarks never lists.
/// Runs `work` inside its own Cocoa autorelease pool on macOS (a plain call
/// elsewhere). FLTK empties its pool only inside `wait()`; the flush and the
/// accessibility update run between waits, so what AppKit and Core Animation
/// autorelease there (layer backing images included) was kept until the next
/// wait, and for as long as the loop spun without one, for good.
#[cfg(target_os = "macos")]
fn pooled<R>(work: impl FnOnce() -> R) -> R {
    objc2::rc::autoreleasepool(|_| work())
}

#[cfg(not(target_os = "macos"))]
fn pooled<R>(work: impl FnOnce() -> R) -> R {
    work()
}

/// How many short event turns a popup menu lets through after it closes, for the
/// system's focus report to arrive (see `Focus::with_popup_menu`).
const POPUP_SETTLE_TURNS: usize = 8;

fn registered_folders(registry: &registration::Registry) -> Vec<PathBuf> {
    registry
        .iter()
        .map(|(_, project)| project.path.clone())
        .collect()
}

/// The Bookmarks panel's rows for the saved records, each folder looked at once
/// (this runs when the panel opens or changes, never on a timer).
fn bookmark_rows(
    registry: &registration::Registry,
    records: &[registration::BookmarkRecord],
    remote: &[ssh::Row],
) -> Vec<bookmarks::Row> {
    let mut rows = bookmarks::build_rows(records, &registered_folders(registry), &bookmarks::folder_exists);
    bookmarks::append_ssh(&mut rows, remote);
    rows
}

/// A plain terminal's folder, asked of its shell now (never on a timer): the
/// answer is kept as the last known one. A shell that has ended answers with
/// the last known folder, if there was one.
fn read_terminal_folder(pane: &mut Pane) -> Option<PathBuf> {
    if pane.kind != PaneKind::Terminal {
        return None;
    }
    let session = pane.session.clone()?;
    let answer = session
        .try_borrow()
        .ok()
        .map(|session| session.shell_working_directory());
    if let Some(Ok(folder)) = answer {
        pane.last_cwd = Some(folder);
    }
    pane.last_cwd.clone()
}

/// Record a plain terminal's last known folder as a recent bookmark: unpinned,
/// bounded, never the home folder or a registered project's folder.
fn note_recent_folder(
    records: &mut Vec<registration::BookmarkRecord>,
    folder: &Path,
    registry: &registration::Registry,
    preferences: &mut registration::Writes,
    request: &mut u64,
) {
    let home = registration::harness::user_home();
    let edit = bookmarks::recent_edit(
        records,
        folder,
        home.as_deref(),
        &registered_folders(registry),
        unix_now(),
    );
    if let Some(edit) = edit {
        if let Err(message) = queue_bookmark_edit(preferences, request, edit) {
            eprintln!("{message}");
        }
    }
}

/// Where the next plain terminal starts and what it is called: set by the
/// Bookmarks panel, consumed by the New terminal handling that follows it.
struct TerminalStart {
    dir: PathBuf,
    title: String,
}

/// The launcher's rows from the session's registered projects, the saved
/// records and the consoles open now. A console counts while its program runs.
fn launcher_rows(
    registry: &registration::Registry,
    records: &[registration::LauncherRecord],
    panes: &HashMap<ConsoleId, Pane>,
    missing: &HashSet<PathBuf>,
) -> Vec<launcher::Row> {
    let registered: Vec<(usize, PathBuf)> = registry
        .iter()
        .map(|(id, project)| (id, project.path.clone()))
        .collect();
    let active = |id: usize| {
        panes
            .values()
            .filter(|pane| {
                pane.kind == PaneKind::Project && pane.project == Some(ProjectId::Registered(id))
            })
            .filter(|pane| {
                pane.session
                    .as_ref()
                    .is_some_and(|session| session.borrow().exit_status.is_none())
            })
            .count()
    };
    let mut rows = launcher::build_rows(&registered, records, &active);
    for row in &mut rows {
        row.available &= !row.key.local().is_some_and(|key| missing.contains(key));
    }
    rows
}

/// The Projects panel combines local availability and remote snapshots.
/// Local relocation checks use only the registered rows above.
fn project_rows(
    registry: &registration::Registry,
    records: &[registration::LauncherRecord],
    panes: &HashMap<ConsoleId, Pane>,
    missing: &HashSet<PathBuf>,
    remote: &[ssh::Row],
) -> Vec<launcher::Row> {
    let mut rows = launcher_rows(registry, records, panes, missing);
    launcher::append_ssh(&mut rows, remote);
    for row in &mut rows {
        if let ssh_dialog::Folder::Ssh(target) = &row.key {
            row.active = panes.values().filter(|pane| {
                pane.remote.as_ref().is_some_and(|r| r.snapshot.target == *target) && pane.is_running()
            }).count();
        }
    }
    rows
}

/// Whether the project of `row` is still in its folder, so Relocate refuses
/// (SPEC-0002 §4.6). `skipped` holds the saved identity of each folder whose
/// restore was skipped, by path.
fn relocate_still_in_place(
    row: &launcher::Row,
    registry: &registration::Registry,
    skipped: &HashMap<PathBuf, registration::SavedIdentity>,
) -> bool {
    match row.project {
        Some(id) => registry.get(id).is_some_and(|project| project.still_in_place()),
        None => row
            .key
            .local()
            .is_some_and(|folder| registration::folder_still_there(folder, skipped.get(folder).copied())),
    }
}

#[cfg(test)]
mod relocate_tests {
    use super::*;

    #[test]
    fn a_history_only_row_keeps_its_records_while_its_folder_is_there() {
        let scratch = SyntheticProjects::create_in(&std::env::temp_dir()).unwrap();
        // The app's own canonical form, which on Windows has no `\\?\` prefix.
        let folder = crate::fsid::canonicalize(&scratch.working_directory(false).unwrap()).unwrap();
        let mut registry = registration::Registry::default();
        let (id, _) = registry.register(&folder, |_, _| Ok(())).unwrap();
        let saved = registry.get(id).unwrap().persistent_identity().unwrap();
        // An open folder handle would stop the rename below on Windows.
        drop(registry);
        let history = launcher::build_rows(&[], &[registration::LauncherRecord::new(folder.clone())], &|_| 0)
            .remove(0);
        assert_eq!(history.project, None);
        let none = registration::Registry::default();
        let mut skipped = HashMap::new();
        assert!(relocate_still_in_place(&history, &none, &skipped), "never registered, folder there");
        skipped.insert(folder.clone(), saved);
        assert!(relocate_still_in_place(&history, &none, &skipped), "the saved folder itself");
        skipped.insert(folder.clone(), (saved.0, saved.1.wrapping_add(1), saved.2, saved.3));
        assert!(!relocate_still_in_place(&history, &none, &skipped), "a replaced folder");
        std::fs::rename(&folder, folder.with_extension("moved")).unwrap();
        skipped.clear();
        assert!(!relocate_still_in_place(&history, &none, &skipped), "a missing folder");
        std::fs::rename(folder.with_extension("moved"), &folder).unwrap();
    }
}

/// Opens "Search project" in the sidebar: Ctrl+Shift+K (Command+Shift+K on
/// macOS), the shortcut the top bar's search field shows. Plain Ctrl+K stays with
/// the terminal program.
fn search_shortcut(key: Key, state: Shortcut) -> bool {
    let command = if cfg!(target_os = "macos") {
        Shortcut::Meta
    } else {
        Shortcut::Ctrl
    };
    let other = if cfg!(target_os = "macos") {
        Shortcut::Ctrl
    } else {
        Shortcut::Meta
    };
    (key == Key::from_char('k') || key == Key::from_char('K'))
        && state.contains(command | Shortcut::Shift)
        && !state.intersects(Shortcut::Alt | other)
}

/// The project the frame shows (SPEC-0002 §6.9 `frame_context`): the selected
/// console's own; with a plain terminal or nothing selected, the project last
/// carried (`carried`, kept here). The carried project outlives the console it
/// came from, so closing that console or its workspace leaves the bars where a
/// plain switch away would (CLOSING_A_WORKSPACE_KEEPS_THE_SIDEBAR_A_SWITCH_KEEPS);
/// only forgetting the project drops it. A workspace with no console shown
/// (new, emptied, or every console minimized) gives the sidebar, the reader and
/// the status bar no project: the carried context is kept, unused, for the
/// return.
fn frame_context(
    focus: &Focus,
    panes: &HashMap<ConsoleId, Pane>,
    carried: &mut Option<reader::Context>,
    workspace_shows_console: bool,
) -> Option<reader::Context> {
    focus.framed_epoch.set(focus.selection_epoch.get());
    let own = focus.reader_context(panes);
    let selected_without_project = focus
        .selected
        .get()
        .map_or(true, |id| panes.get(&id).map_or(true, |pane| pane.kind == PaneKind::Terminal));
    if own.is_some() {
        *carried = own;
    } else if !selected_without_project {
        // A project console whose project is not known yet: show nothing
        // rather than a stale project.
        *carried = None;
    }
    own.or_else(|| carried.filter(|_| selected_without_project))
        .filter(|_| workspace_shows_console)
}

/// Where a pane's built-in chords send their requests: the reader, the
/// inspector (each absent when the window has none) and the window; `review`
/// says whether the window has the terminal review (accessibility on).
#[derive(Clone, Copy)]
struct ChordRoutes {
    reader: Option<app::Sender<Action>>,
    inspector: Option<app::Sender<Action>>,
    workspace: app::Sender<Action>,
    review: bool,
}

/// The built-in chords that need no running program, answered alike by a
/// running pane and a stopped one (SPEC-0002 §6.4 `stopped_pane_rule`): the
/// appearance settings, the terminal references, the plant navigation and the
/// search. Returns whether the key was one of them and was answered.
fn panel_chord(
    key: Key,
    state: Shortcut,
    id: ConsoleId,
    project: Option<ProjectId>,
    focus: &Focus,
    routes: ChordRoutes,
) -> bool {
    // The appearance chord belongs to every registered-mode console: a
    // project's, and a plain terminal (which has no project).
    if matches!(project, None | Some(ProjectId::Registered(_)))
        && key == Key::F10
        && state.contains(Shortcut::Ctrl | Shortcut::Shift)
        && !state.intersects(Shortcut::Alt | Shortcut::Meta)
    {
        if focus.observe_window() && focus.launch.get().is_none() {
            routes.workspace.send(Action::Appearance(
                AppearanceAction::Focus,
                focus.ownership.begin_navigation_action(),
            ));
        }
        return true;
    }
    if references_shortcut(key, state) && focus.is_plain_terminal(id) {
        routes.workspace.send(Action::ConsoleNotice(NO_PROJECT_REFERENCES.into()));
        return true;
    }
    if references_shortcut(key, state) && focus.reference_console.get() == Some(id) {
        if let Some(send) = routes.reader {
            if let Some(stamp) = focus.gate_reader(id) {
                send.send(Action::Reader(Some(stamp), None, None, reader::Event::FindReferences));
            }
            return true;
        }
    }
    if inspector_shortcut(key, state) {
        if let Some(send) = routes.inspector {
            if let Some(stamp) = focus.gate_reader(id) {
                send.send(Action::Inspector(Some(stamp), None, inspector::Event::Toggle));
            }
            return true;
        }
    }
    if search_shortcut(key, state) {
        if let Some(send) = routes.inspector {
            // The chord is the top bar's search field (SPEC-0002
            // SEARCH_CHORD_EQUALS_THE_SEARCH_FIELD): Search project for the
            // project the sidebar shows, the console's own or the one a plain
            // terminal carries. With none shown there is nothing to search:
            // nothing opens and the keyboard stays here (§7.8 Q7).
            if focus.shows_project.get() {
                if let Some(stamp) = focus.gate_reader(id) {
                    send.send(Action::Inspector(
                        Some(stamp),
                        None,
                        inspector::Event::Open(inspector::Section::Search),
                    ));
                }
            }
            return true;
        }
    }
    false
}

#[derive(Clone)]
enum Action {
    PaneCommand(PaneCommand, u64, bool),
    /// The header's "more" button asked for the console's control menu.
    PaneMenu(pane_menu::MenuRequest),
    TerminalMenu(ConsoleId, i32, i32),
    /// Open the title editor over this console's header.
    RenamePane(ConsoleId),
    /// The title editor ended: whether to keep the text, and whether the keyboard
    /// goes back to the console (Enter and Escape do; clicking elsewhere does not).
    RenameEnd(bool, bool),
    /// The top bar's "more" button asked for its overflow menu at this window
    /// position.
    TopBarMenu(i32, i32),
    /// Ctrl+Shift+E: the keyboard goes to the sidebar's destination list.
    SidebarKeyboard,
    /// Up/Down on a drill-in page during a keyboard session: select the next or
    /// previous section of the destination.
    DrillStep(i32),
    /// The registration form (a typed folder path and an executable).
    New,
    /// "New console": another console in the project of the selected console,
    /// or the Projects launcher when there is no such project.
    NewConsole,
    /// "New terminal": the user's shell in the home folder, in no project.
    NewTerminal,
    /// Something the user should read in the notice strip, from a place that
    /// owns no notice of its own (a click in a plain terminal).
    ConsoleNotice(String),
    /// The folder chooser returned this path: register it in the form as if it
    /// had been typed. Queued behind the `New` that opens the form.
    RegisterPicked(String),
    /// The Projects tab or its shortcut asked for the launcher.
    OpenLauncher,
    /// Open Projects on the row of a stopped console's saved folder.
    LocateFolder(ConsoleId),
    /// The launcher asked for something.
    Launcher(launcher::Event),
    /// The Bookmarks pill, the top bar's menu or Ctrl+Shift+B asked for the
    /// Bookmarks panel.
    OpenBookmarks,
    /// The Bookmarks panel asked for something.
    Bookmarks(bookmarks::Event),
    SshFolder(ssh::Kind, ssh_dialog::Event),
    OpenSsh(ssh::Target, launcher::Placement),
    RestartSsh(ConsoleId),
    /// "Bookmark this folder" in a plain terminal's menu.
    BookmarkTerminal(ConsoleId),
    /// The gear, the sidebar row or Ctrl+Shift+S asked for the Settings panel.
    OpenSettings,
    /// The Settings panel asked for something.
    Settings(settings::Event),
    /// Turn power saving mode on or off: the Settings switch, the top bar's
    /// battery button and its overflow entry all come here, so each shows what
    /// the others set.
    PowerSaving(bool),
    StartExisting(FocusStamp),
    /// "Restart terminal" in a plain terminal's menu: a new shell in the same
    /// pane, after a confirmation when the old one still runs.
    RestartTerminal(ConsoleId),
    /// A console started with its harness resuming a saved session failed at
    /// once: it becomes a plain terminal in this folder.
    ResumeFallback(ConsoleId, PathBuf),
    ApplyConsoleControl(ConsoleControl, u64),
    ResolveConsoleConfirmation(u64, bool),
    ResolveMultilinePaste(u64, bool),
    Split(Axis),
    Launch(ProjectId),
    ProjectForm(registration::Request),
    CancelLaunch,
    Resize(SplitId, f64),
    Zoom,
    /// Minimize the selected console to the dock.
    Minimize,
    /// A click on the dock in the status bar.
    Dock(status_bar::DockClick),
    SelectOrder(Order),
    SelectAttention,
    SelectDirection(crate::pane_layout::Direction),
    MoveConsole(Order),
    /// Move this console to a new place in the tiling tree (a drop, or a pick
    /// in the header's layout menu).
    MoveTo(ConsoleId, MoveTarget),
    /// The pointer carried a header far enough to pick the pane up, at this
    /// window position.
    PaneDragBegin(ConsoleId, (i32, i32)),
    /// The header's layout button asked for its menu.
    LayoutMenu(pane_menu::MenuRequest),
    ToggleArrange,
    CloseConsole(ConsoleId),
    Accessibility(accesskit::ActionRequest, Option<u64>),
    FocusPane(ConsoleId),
    Review(terminal_review::Event),
    /// A reader request. Its stamp is the selected console's; with none
    /// selected every event is sent unstamped and the handler acts only on the
    /// panel's own layout events (expand, collapse), as on the sidebar's toggle.
    Reader(
        Option<FocusStamp>,
        Option<reader::Ticket>,
        Option<u64>,
        reader::Event,
    ),
    Inspector(Option<FocusStamp>, Option<u64>, inspector::Event),
    /// Ctrl+Shift+K in a panel's field, which holds no stamp: the loop stamps
    /// it as the console's chord would and sends the same Search project
    /// request (SPEC-0002 SEARCH_OVER_AN_OPEN_PANEL_CLOSES_THE_PANEL).
    SearchProject,
    Appearance(AppearanceAction, u64),
    TerminalFind(FocusStamp, terminal_find::Command, Option<String>),
    Capture,
    /// The workspace switcher asked for something (see `workspace_switch`).
    Workspace(WorkspaceAction),
}

impl Action {
    fn allowed_while_reviewing(&self) -> bool {
        matches!(
            self,
            Action::Review(_)
                | Action::Accessibility(..)
                // These actions must reach dispatch to release their input gate.
                | Action::Appearance(..)
                | Action::ApplyConsoleControl(..)
                | Action::PaneCommand(..)
        )
    }
}

/// A workspace menu waiting for the main loop to show it.
#[derive(Clone, Copy)]
enum WorkspaceMenu {
    /// The folded switcher's menu, at this window position.
    Folded(i32, i32),
    /// The list of workspaces a console can move to.
    Move(ConsoleId, i32, i32),
}

#[derive(Clone, Copy)]
enum AppearanceAction {
    Focus,
    ToggleTheme,
    /// Choose the interface preset (the Settings panel).
    SetTheme(theme::Theme),
    /// Replace the interface colour overrides (surface, text, accent).
    UiColors(theme::UiOverrides),
    /// Choose the terminal palette preset.
    TerminalMode(terminal_palette::Mode),
    /// Set or clear one terminal colour.
    TerminalColor(terminal_palette::Token, Option<theme::Rgb>),
    /// Put the interface colours, the terminal colours, or both back to the presets.
    ResetColours(settings::ResetKind),
    StepText(i8),
    Scrollback(scrollback::Limit),
}

/// What the Settings panel shows of the values `run()` owns.
fn settings_values(
    text: TextSize,
    limit: scrollback::Limit,
    scrollback_busy: bool,
    hide_inspector: bool,
    resume_sessions: bool,
    power_saving: bool,
    paste_warning: bool,
    pane_bar_half: bool,
) -> settings::Values {
    settings::Values {
        text_points: text.points(),
        can_smaller: text.step(-1).is_some(),
        can_larger: text.step(1).is_some(),
        scrollback: limit,
        scrollback_busy,
        hide_inspector,
        resume_sessions,
        power_saving,
        paste_warning,
        pane_bar_half,
    }
}

/// The terminal palette as it is saved: the default mode is stored as absent, so
/// an untouched palette leaves the file as small as before.
fn terminal_prefs() -> registration::TerminalPrefs {
    let mode = terminal_palette::mode();
    registration::TerminalPrefs {
        mode: (mode != terminal_palette::Mode::MatchInterface).then_some(mode),
        overrides: terminal_palette::overrides(),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum ProjectId {
    Alpha,
    Beta,
    Registered(usize),
}

impl ProjectId {
    fn label(self) -> &'static str {
        match self {
            Self::Alpha => "Synthetic Alpha",
            Self::Beta => "Synthetic Beta",
            Self::Registered(_) => "Registered project",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Alpha => 0,
            Self::Beta => 1,
            Self::Registered(index) => index + 2,
        }
    }

    #[cfg(feature = "plant-link-check")]
    fn reader_index(self) -> usize {
        self.index()
    }
}

#[derive(Clone, Copy)]
enum LaunchTarget {
    First,
    Existing(ConsoleId),
    Split { console: ConsoleId, axis: Axis },
}

struct RegisteredLaunchIntent {
    target: LaunchTarget,
    project: usize,
    executable: PathBuf,
    arguments: Vec<std::ffi::OsString>,
    owner_epoch: u64,
    size: TerminalSize,
}

struct PendingRetirement {
    console: ConsoleId,
    deadline: Instant,
    intent: RegisteredLaunchIntent,
}

impl RegisteredLaunchIntent {
    fn start(
        self,
        registry: &registration::Registry,
        focus: &Focus,
        admission: &crate::terminal_admission::Budget,
    ) -> Result<PendingRegisteredLaunch, String> {
        let project = registry
            .get(self.project)
            .ok_or("The original project is unavailable")?;
        let lease = admission.reserve()?;
        let job =
            registration::Job::start(project, self.executable, self.arguments, self.size, lease)
                .map_err(|error| error.to_string())?;
        focus.pending_startup.replace(Some(job.cancellation()));
        let label = project.path.file_name().unwrap_or(project.path.as_os_str());
        Ok(PendingRegisteredLaunch {
            job,
            target: self.target,
            project: self.project,
            label: label.to_string_lossy().into_owned(),
            owner_epoch: self.owner_epoch,
            initial_size: self.size,
            approved: false,
            geometry_changed: false,
        })
    }
}

enum ProjectForget {
    Preparing {
        request: u64,
        project: usize,
    },
    Confirming {
        project: usize,
        permit: registration::ForgetPermit,
    },
    Saving {
        request: u64,
        project: usize,
    },
}

struct PendingRegisteredLaunch {
    job: registration::Job,
    target: LaunchTarget,
    project: usize,
    label: String,
    owner_epoch: u64,
    initial_size: TerminalSize,
    approved: bool,
    geometry_changed: bool,
}

#[derive(Default)]
struct Focus {
    selected: Cell<Option<ConsoleId>>,
    input: Cell<Option<ConsoleId>>,
    focus_targets: RefCell<HashMap<ConsoleId, FocusTarget>>,
    projected_focus_before: Cell<Option<ConsoleId>>,
    /// The keyboard surface that claimed the keyboard (see `claim`).
    claim: RefCell<Option<fltk::widget::Widget>>,
    reader_blocks_input: Cell<bool>,
    review_blocks_input: Cell<bool>,
    arrangement_enabled: bool,
    arranging: Cell<bool>,
    /// A pane is being carried by its header (see `pane_drag`).
    pane_drag: pane_drag::PaneDrag,
    confirming_dialog: Cell<bool>,
    review_pending: Cell<Option<FocusStamp>>,
    find_pending: Cell<Option<FocusStamp>>,
    find_owner: Cell<Option<ConsoleId>>,
    find_hit: Cell<Option<(ConsoleId, u64, terminal_find::Hit)>>,
    attention_available: Cell<bool>,
    launch: Cell<Option<LaunchTarget>>,
    paste: ClipboardPaste<ConsoleId>,
    selection_epoch: Cell<u64>,
    /// The selection epoch the sidebar's page was last given its context at
    /// (`frame_context`): the carried context keeps the epoch of its own console.
    framed_epoch: Cell<u64>,
    /// The console a paste question is asking about (`multiline_paste::Pending`):
    /// a press in it leaves the keyboard on the question (`focus_pane`), and its
    /// ring is drawn in `warning` while the question shows.
    paste_asking: Cell<Option<ConsoleId>>,
    /// The ownership epoch the current selection began at (`select`,
    /// `clear_selection`): a later move is window activity alone.
    selected_at: Cell<u64>,
    /// A click landed in a terminal pane since the loop last looked. It only
    /// carries that fact: noting it never moves selection, ownership or a launch.
    terminal_clicked: Cell<bool>,
    /// The consoles whose references may be marked and opened: every console
    /// whose plant the reader can read and whose session is running. Unlike
    /// `reference_console` (the selected console, for the keyboard picker) this
    /// is per pane, so hover and a first click work in an unfocused pane too.
    link_consoles: RefCell<Vec<ConsoleId>>,
    /// The consoles that are plain terminals (no project): a click on a
    /// reference in one says so instead of doing nothing.
    plain_terminals: RefCell<Vec<ConsoleId>>,
    /// Per console with a project folder: the look-up that tells which printed
    /// paths are files of that project (kept while the folder is the same, so
    /// its short memory of answers survives a rescan).
    #[cfg(feature = "plant-link-check")]
    path_probes: RefCell<HashMap<ConsoleId, Rc<crate::project_paths::Probe>>>,
    ownership: Arc<Ownership>,
    window_inactive: Cell<bool>,
    /// A blocking window-modal dialog (the folder chooser) is open: the system
    /// moves keyboard focus to it, which is not the user leaving the window, so
    /// window activity is not re-read until it has closed (see
    /// `with_modal_dialog`).
    modal_dialog: Cell<bool>,
    pending_startup: RefCell<Option<std::sync::Weak<registration::Cancellation>>>,
    reference_console: Cell<Option<ConsoleId>>,
    /// The frame shows a project: the selected console's own, or the one a
    /// plain terminal carries (SPEC-0002 §6.9 `frame_context`).
    shows_project: Cell<bool>,
    #[cfg(target_os = "macos")]
    native_window: RefCell<Option<objc2::rc::Retained<objc2_app_kit::NSWindow>>>,
    /// Elsewhere the toolkit reports window activity: set once the window is shown.
    #[cfg(not(target_os = "macos"))]
    toolkit_window: Cell<bool>,
}

/// Window activity on Linux and Windows, read from FLTK itself.
///
/// FLTK sets `fl_xfocus` when the operating system gives one of the
/// application's windows keyboard focus (X11 FocusIn, Wayland keyboard enter,
/// WM_SETFOCUS) and clears it when the system takes focus away. The focus
/// widget, `app::focus()`, is not the same signal: deactivating or hiding the
/// focused widget clears it, and FLTK then re-focuses inside the still-focused
/// window in the same call, delivering FL_FOCUS to widgets whose handlers run
/// while it is still empty. Read as activity, that hand-off flipped the window
/// inactive and back, advancing the ownership epoch twice and cancelling the
/// launch whose own busy state had deactivated the Launch button.
///
/// `fl_xfocus` is a plain global of the FLTK built into the pinned `fltk-sys`;
/// should a later FLTK drop it, the build fails at link time rather than
/// silently changing the gate.
#[cfg(not(target_os = "macos"))]
mod toolkit_focus {
    extern "C" {
        static fl_xfocus: *mut std::ffi::c_void;
    }

    pub(super) fn window_has_focus() -> bool {
        // FLTK reads and writes it only on the UI thread, which is this one.
        !unsafe { std::ptr::addr_of!(fl_xfocus).read() }.is_null()
    }

    /// Tests: the raw record, and a way to play the system moving keyboard focus
    /// to a dialog (null) and back.
    #[cfg(test)]
    pub(super) fn raw() -> usize {
        unsafe { std::ptr::addr_of!(fl_xfocus).read() as usize }
    }

    #[cfg(test)]
    pub(super) fn set_raw(value: usize) {
        unsafe { (std::ptr::addr_of!(fl_xfocus) as *mut *mut std::ffi::c_void).write(value as _) }
    }
}

#[derive(Clone)]
struct FocusTarget {
    session: std::rc::Weak<RefCell<Session>>,
    negotiation: Arc<terminal_focus::Negotiation>,
}

/// The one widget that receives the next typed key once an event-loop turn
/// ends (SPEC-0002 §6.1): a console, a keyboard surface that claimed it, a
/// button of the empty-workspace card (the first, unless the keyboard is
/// already on one of them), or whatever holds it now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyboardOwner {
    Console(ConsoleId),
    Surface,
    EmptyCard,
    Unchanged,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct FocusStamp {
    console: ConsoleId,
    ownership_epoch: u64,
}

#[derive(Default)]
struct Ownership {
    epoch: AtomicU64,
    navigation_actions: AtomicUsize,
    review_epoch: AtomicU64,
}

impl Ownership {
    fn epoch(&self) -> u64 {
        self.epoch.load(Ordering::Acquire)
    }

    fn begin_navigation_action(&self) -> u64 {
        let epoch = self.epoch();
        self.navigation_actions.fetch_add(1, Ordering::AcqRel);
        epoch
    }

    fn end_navigation_action(&self) {
        self.navigation_actions.fetch_sub(1, Ordering::AcqRel);
    }

    fn review_blocks_input(&self) -> bool {
        self.epoch()
            .checked_add(1)
            .is_some_and(|epoch| self.review_epoch.load(Ordering::Acquire) == epoch)
    }

    fn blocks_input(&self) -> bool {
        self.navigation_actions.load(Ordering::Acquire) != 0
    }
}

impl Focus {
    #[cfg(target_os = "macos")]
    fn attach_window(&self, window: &Window) {
        let handle = window.raw_handle().cast::<objc2_app_kit::NSWindow>();
        // A shown FLTK window's macOS raw handle is its NSWindow.
        *self.native_window.borrow_mut() = unsafe { objc2::rc::Retained::retain(handle) };
        self.observe_window();
    }

    /// On Linux and Windows the activity signal is FLTK's record of the window
    /// the operating system gave keyboard focus to (`toolkit_focus`).
    #[cfg(not(target_os = "macos"))]
    fn attach_window(&self, _window: &Window) {
        self.toolkit_window.set(true);
        self.observe_window();
    }

    /// Run a blocking dialog that takes the system's keyboard focus (the folder
    /// chooser) without that counting as the window going inactive and back.
    ///
    /// Reading the window as inactive advances the ownership epoch, which
    /// cancels a launch in flight and drops terminal input. Opening a chooser
    /// must do neither, so the activity the window had before is kept while the
    /// dialog is up. Afterwards the toolkit is given a short, bounded time to
    /// report the window focused again (X11 and Wayland deliver that late); only
    /// if it never does is the window genuinely inactive and read as such.
    /// `restore_focus` then puts the keyboard back where it was.
    ///
    /// Call it from the event loop with no `RefCell` borrowed: the dialog runs
    /// FLTK's event loop, which can dispatch any handler.
    fn with_modal_dialog<R>(&self, dialog: impl FnOnce() -> R, restore_focus: impl FnOnce()) -> R {
        let was_open = self.modal_dialog.replace(true);
        let result = dialog();
        for _ in 0..20 {
            if self.window_focused_now().unwrap_or(true) {
                break;
            }
            let _ = app::wait_for(0.01);
        }
        self.modal_dialog.set(was_open);
        restore_focus();
        result
    }

    /// Run a popup menu without its keyboard-focus hand-off counting as the
    /// window going inactive and back. The system reports the focus change
    /// after the menu has returned, so the pending events are let through
    /// (briefly) while the window's activity is still held; a command queued
    /// after this is stamped with an epoch nothing advances afterwards.
    fn with_popup_menu<R>(&self, menu: impl FnOnce() -> R) -> R {
        self.with_modal_dialog(
            || {
                let picked = menu();
                for _ in 0..POPUP_SETTLE_TURNS {
                    let _ = app::wait_for(0.01);
                }
                picked
            },
            || {},
        )
    }

    /// Ask an in-app confirmation card (`confirm::ask`). The card holds the
    /// keyboard while it is up (`confirming_dialog`), and its nested event loop
    /// runs as a modal dialog: the card taking the system's keyboard focus is
    /// not the window going inactive, and no turn inside it judges a keyboard
    /// claim (SPEC-0002 §6.1 `judged`), so the surface that asked keeps the
    /// keyboard once it is answered. A card asked while another question
    /// holds the flag (the paste question) leaves the flag as it found it, so
    /// answering the card does not lift the outer question's hold.
    fn confirm(&self, question: &str, keep: &str, act: &str) -> bool {
        let was = self.confirming_dialog.replace(true);
        let confirmed = self.with_modal_dialog(|| confirm::ask(question, keep, act), || {});
        self.confirming_dialog.set(was);
        confirmed
    }

    /// The toolkit's current answer to "does the window have keyboard focus",
    /// or `None` before a window is attached.
    fn window_focused_now(&self) -> Option<bool> {
        #[cfg(target_os = "macos")]
        {
            self.native_window
                .borrow()
                .as_ref()
                .map(|window| window.isKeyWindow())
        }
        #[cfg(not(target_os = "macos"))]
        {
            self.toolkit_window
                .get()
                .then(toolkit_focus::window_has_focus)
        }
    }

    fn observe_window(&self) -> bool {
        if self.modal_dialog.get() {
            return !self.window_inactive.get();
        }
        #[cfg(target_os = "macos")]
        if let Some(window) = self.native_window.borrow().as_ref() {
            self.set_window_active(window.isKeyWindow());
        }
        #[cfg(not(target_os = "macos"))]
        if self.toolkit_window.get() {
            self.set_window_active(toolkit_focus::window_has_focus());
        }
        !self.window_inactive.get()
    }

    fn set_window_active(&self, active: bool) {
        if self.window_inactive.replace(!active) != !active {
            self.advance_owner();
            if !active {
                self.finish_focus_projection();
                self.clear_input();
            }
        }
    }

    /// Record that the user clicked inside a terminal pane (see
    /// `terminal_clicked`). Callers use it for the "hide the document
    /// inspector when a terminal is clicked" preference only.
    /// Whether references in this console's output may be marked and opened.
    fn links_enabled_for(&self, id: ConsoleId) -> bool {
        self.link_consoles.borrow().contains(&id)
    }

    fn is_plain_terminal(&self, id: ConsoleId) -> bool {
        self.plain_terminals.borrow().contains(&id)
    }

    /// What this console accepts as a link: references, and (with a project
    /// folder) the files of the project that a printed path names.
    fn pane_links(&self, id: ConsoleId, read_only: bool) -> PaneLinks {
        #[cfg(feature = "plant-link-check")]
        {
            let probe = if read_only {
                self.path_probes.borrow().get(&id).cloned()
            } else {
                None
            };
            if let Some(probe) = &probe {
                probe.begin_scan();
            }
            PaneLinks { read_only, probe }
        }
        #[cfg(not(feature = "plant-link-check"))]
        {
            let _ = id;
            PaneLinks { read_only }
        }
    }

    /// Whether the hover affordance (highlight and hand) may run over a pane.
    /// It is read-only, so it needs neither keyboard focus nor selection, but it
    /// must not run while a launch, a confirmation, the terminal review or a
    /// navigation action owns the input, or while the window is inactive.
    fn hover_allowed(&self) -> bool {
        self.launch.get().is_none()
            && !self.confirming_dialog.get()
            && !self.review_blocks_input.get()
            && !self.ownership.blocks_input()
            && !self.window_inactive.get()
    }

    fn note_terminal_click(&self) {
        self.terminal_clicked.set(true);
    }

    fn take_terminal_click(&self) -> bool {
        self.terminal_clicked.replace(false)
    }

    fn advance_owner(&self) {
        if let Some(startup) = self
            .pending_startup
            .borrow()
            .as_ref()
            .and_then(std::sync::Weak::upgrade)
        {
            startup.cancel();
        }
        self.ownership.epoch.fetch_add(1, Ordering::AcqRel);
    }

    fn select(&self, id: ConsoleId) {
        self.reader_blocks_input.set(false);
        if self.selected.replace(Some(id)) != Some(id) {
            self.selection_epoch
                .set(self.selection_epoch.get().wrapping_add(1));
        }
        self.advance_owner();
        self.selected_at.set(self.ownership.epoch());
    }

    fn clear_selection(&self) {
        if self.selected.take().is_some() {
            self.selection_epoch
                .set(self.selection_epoch.get().wrapping_add(1));
        }
        self.advance_owner();
        self.selected_at.set(self.ownership.epoch());
    }

    fn launch_focus_is_current(&self, owner_epoch: u64, form_owns_widget: bool) -> bool {
        form_owns_widget
            && self.observe_window()
            && self.launch.get().is_some()
            && self.ownership.epoch() == owner_epoch
    }

    fn gate_reader(&self, console: ConsoleId) -> Option<FocusStamp> {
        if !self.observe_window()
            || self.launch.get().is_some()
            || self.confirming_dialog.get()
            || self.selected.get() != Some(console)
        {
            return None;
        }
        // Stop accepting new input immediately. Keep the prior owner until
        // dispatch so its held terminal button can be released in queue order.
        self.reader_blocks_input.set(true);
        self.paste.cancel_pastes();
        Some(FocusStamp {
            console,
            ownership_epoch: self.ownership.epoch(),
        })
    }

    /// The gate of a request from the sidebar's page (SPEC-0002 §6.9
    /// `page_request`): the selected console's, whatever its project, since
    /// beside a plain terminal the page shows the project it carries. A page
    /// drawn before the selection changed sends nothing.
    fn gate_page(&self) -> Option<FocusStamp> {
        (self.framed_epoch.get() == self.selection_epoch.get())
            .then(|| self.selected.get())
            .flatten()
            .and_then(|id| self.gate_reader(id))
    }

    /// The gate of a side-bar request that also acts with no console selected
    /// (a toggle, the reader's collapse): the selected console's reader gate,
    /// or with none selected no stamp, while the window is active and no launch
    /// runs. The outer `None` refuses the request.
    fn gate_side_bar(&self) -> Option<Option<FocusStamp>> {
        match self.selected.get() {
            Some(id) => self.gate_reader(id).map(Some),
            None => (self.observe_window() && self.launch.get().is_none()).then_some(None),
        }
    }

    /// A keyboard surface took the keyboard on purpose (SPEC-0002 §6.1 `claim`):
    /// the opener of a surface, or a press or a navigation key into a
    /// single-line field. A newer claim replaces it. FLTK's fallback focus never
    /// claims, which is what tells it apart from the user's choice.
    fn claim(&self, root: &impl WidgetExt) {
        *self.claim.borrow_mut() = Some(root.as_base_widget());
    }

    /// The surface was left (Escape, Enter, Cancel, Keep, Done, Back to
    /// console): the keyboard goes back by the end-of-turn rule.
    fn end_claim(&self) {
        self.claim.borrow_mut().take();
    }

    /// Whether the last claim recorded is `root`'s, holding or not.
    fn claimed_by(&self, root: &impl WidgetExt) -> bool {
        self.claim
            .borrow()
            .as_ref()
            .is_some_and(|claimed| claimed.as_widget_ptr() == root.as_widget_ptr())
    }

    /// Whether this turn decides the keyboard's owner (SPEC-0002 §6.1
    /// `judged`): the window is active and no modal dialog runs.
    fn judges_turn(&self) -> bool {
        !self.modal_dialog.get() && self.observe_window()
    }

    /// Whether the claim still holds: the root is shown and the keyboard is on
    /// it or inside it. It is decided only on a judged turn: on any other it is
    /// kept as it is and reads false, because FLTK refocuses the field on
    /// return with no key that could record a new claim. On a judged turn, one
    /// that does not hold is dropped, so a later fallback onto the same widget
    /// never revives it.
    fn claim_holds(&self) -> bool {
        if !self.judges_turn() {
            return false;
        }
        let holds = self.claim.borrow().as_ref().is_some_and(|root| {
            !root.was_deleted()
                && root.visible_r()
                && app::focus().is_some_and(|focused| focused.inside(root))
        });
        if !holds {
            self.end_claim();
        }
        holds
    }

    /// A surface handed the keyboard back this turn: its claim ends, and the
    /// reader gate the hand-back set to stop input until the end of the turn
    /// is released with it.
    fn hand_back(&self) {
        self.end_claim();
        self.reader_blocks_input.set(false);
    }

    /// The keyboard owner this turn ends with (SPEC-0002 §6.1), first match
    /// wins. `run()` applies it once per event-loop turn; no hand-back stamp
    /// and no FLTK fallback decides it.
    fn end_turn(&self, surface_claimed: bool, console_shown: bool) -> KeyboardOwner {
        if !self.judges_turn() {
            return KeyboardOwner::Unchanged;
        }
        // The launch card, the confirmation cards and the terminal review hold
        // the keyboard by their own state, whatever has FLTK's focus in them.
        if surface_claimed
            || self.launch.get().is_some()
            || self.confirming_dialog.get()
            || self.review_blocks_input.get()
        {
            return KeyboardOwner::Surface;
        }
        // A gated reader request is dispatched in the turn that gated it, and
        // dispatching releases the gate, so one still set here was refused or
        // never sent (a plain terminal, nothing to open): it is cleared and the
        // keyboard handed back (SPEC-0002 §7.1 READER_GATE_NOT_DISPATCHED).
        self.reader_blocks_input.set(false);
        // `run()` passes `console_shown` as "the selected console is shown"
        // (with none selected, "a console is shown"), so the console arm needs
        // the selected one itself on screen. Consoles shown with none selected
        // keep the keyboard where it is. The selected console hidden while
        // another is shown reads as no console: `run()` applies the empty card
        // only to a card `project` built, which exists with no console shown,
        // so that case changes nothing either (a provisional reading of
        // SPEC-0002 §6.1's last rule row, which this signature cannot carry).
        match self.selected.get() {
            Some(id) if console_shown => KeyboardOwner::Console(id),
            _ if !console_shown => KeyboardOwner::EmptyCard,
            _ => KeyboardOwner::Unchanged,
        }
    }

    fn owns(&self, stamp: FocusStamp) -> bool {
        self.observe_window()
            && self.launch.get().is_none()
            && self.selected.get() == Some(stamp.console)
            && self.ownership.epoch() == stamp.ownership_epoch
    }

    /// Whether a surface opened over `stamp`'s console still belongs to it: no
    /// selection change and no launch since, whatever the window did. A window
    /// deactivation moves the epoch `owns` reads, and a surface holding the
    /// keyboard outlives it (SPEC-0002 WINDOW_DEACTIVATION_KEEPS_A_CLAIMED_FIELD).
    fn keeps_selection(&self, stamp: FocusStamp) -> bool {
        self.launch.get().is_none()
            && self.selected.get() == Some(stamp.console)
            && stamp.ownership_epoch >= self.selected_at.get()
    }

    fn resize_input_stamp(&self) -> Option<FocusStamp> {
        let console = self.input.get()?;
        (self.observe_window() && !self.confirming_dialog.get() && self.accepts_input(console))
            .then(|| FocusStamp {
                console,
                ownership_epoch: self.ownership.epoch(),
            })
    }

    fn can_restore_resize_input(&self, stamp: FocusStamp) -> bool {
        self.owns(stamp)
            && !self.confirming_dialog.get()
            && !self.review_intent_blocks_input()
            && !self.review_blocks_input.get()
            && !self.reader_blocks_input.get()
            && !self.ownership.blocks_input()
    }

    fn reader_context(&self, panes: &HashMap<ConsoleId, Pane>) -> Option<reader::Context> {
        let console = self.selected.get()?;
        Some(reader::Context {
            console,
            project: panes.get(&console)?.project?,
            selection_epoch: self.selection_epoch.get(),
        })
    }

    fn register_focus_target(&self, id: ConsoleId, session: &Rc<RefCell<Session>>) {
        let mut targets = self.focus_targets.borrow_mut();
        targets.retain(|_, target| target.session.strong_count() != 0);
        targets.insert(
            id,
            FocusTarget {
                session: Rc::downgrade(session),
                negotiation: session.borrow().focus_negotiation.clone(),
            },
        );
    }

    fn set_input(&self, desired: Option<ConsoleId>) -> Option<ConsoleId> {
        let desired =
            desired.filter(|id| self.selected.get() == Some(*id) && self.observe_window());
        let previous = self.input.replace(desired);
        if self.projected_focus_before.get().is_none() {
            self.report_input_transition(previous, desired);
        }
        previous
    }

    fn finish_focus_projection(&self) {
        if let Some(previous) = self.projected_focus_before.take() {
            self.report_input_transition(Some(previous), self.input.get());
        }
    }

    fn report_input_transition(&self, previous: Option<ConsoleId>, desired: Option<ConsoleId>) {
        if previous == desired {
            return;
        }
        if let Some(id) = previous {
            self.queue_focus_report(id, terminal_focus::Change::Lost);
        }
        if let Some(id) = desired {
            self.queue_focus_report(id, terminal_focus::Change::Gained);
        }
    }

    fn queue_focus_report(&self, id: ConsoleId, change: terminal_focus::Change) {
        let Some(target) = self.focus_targets.borrow().get(&id).cloned() else {
            return;
        };
        let Some(observed) = target.negotiation.current() else {
            return;
        };
        let endpoint = target.session;
        if !self.paste.queue_focus_report(id, move || {
            if let Some(session) = endpoint.upgrade() {
                session.borrow_mut().write_focus_report(change, observed);
            }
        }) {
            target.negotiation.note_overflow();
        }
        app::awake();
    }

    fn clear_input(&self) -> Option<ConsoleId> {
        let previous = self.set_input(None);
        self.reader_blocks_input.set(false);
        self.paste.cancel_pastes();
        previous
    }

    fn request_review(&self, console: ConsoleId) {
        if self.observe_window() {
            self.request_review_at(FocusStamp {
                console,
                ownership_epoch: self.ownership.epoch(),
            });
        }
    }

    fn request_review_at(&self, stamp: FocusStamp) {
        if !self.review_blocks_input.get()
            && self.review_pending.get().is_none()
            && self.owns(stamp)
        {
            // Gate the native callback itself, before FLTK can deliver more
            // input in this event batch.
            self.review_pending.set(Some(stamp));
            app::awake();
        }
    }

    fn take_ready_review(&self, older_input_drained: bool) -> Option<FocusStamp> {
        if !older_input_drained {
            return None;
        }
        self.review_pending.take().filter(|stamp| {
            self.owns(*stamp) && !self.confirming_dialog.get() && !self.reader_blocks_input.get()
        })
    }

    fn request_terminal_find(&self, console: ConsoleId) {
        if self.observe_window()
            && self.selected.get() == Some(console)
            && !self.confirming_dialog.get()
            && !self.review_intent_blocks_input()
        {
            self.find_pending.set(Some(FocusStamp {
                console,
                ownership_epoch: self.ownership.epoch(),
            }));
            app::awake();
        }
    }

    fn yield_terminal_find(&self) {
        self.find_pending.set(None);
        self.find_owner.set(None);
        self.find_hit.set(None);
    }

    fn find_blocks_new_input(&self, console: ConsoleId) -> bool {
        self.find_owner.get() == Some(console)
            || self
                .find_pending
                .get()
                .is_some_and(|stamp| stamp.console == console)
    }

    fn can_claim_native_input(&self, id: ConsoleId) -> bool {
        self.selected.get() == Some(id)
            && self.observe_window()
            && self.launch.get().is_none()
            && !self.confirming_dialog.get()
            && !self.ownership.blocks_input()
            && !self.reader_blocks_input.get()
            && !self.review_blocks_input.get()
            && !self.review_intent_blocks_input()
            && !self.find_blocks_new_input(id)
    }

    fn accepts_input(&self, id: ConsoleId) -> bool {
        !crate::terminal_drop::panel_open()
            && !self.review_intent_blocks_input()
            && !self.find_blocks_new_input(id)
            && self.accepts_pointer_replay(id)
    }

    fn review_intent_blocks_input(&self) -> bool {
        self.review_pending.get().is_some() || self.ownership.review_blocks_input()
    }

    fn accepts_pointer_replay(&self, id: ConsoleId) -> bool {
        self.launch.get().is_none()
            && !self.confirming_dialog.get()
            && !self.reader_blocks_input.get()
            && !self.review_blocks_input.get()
            && !self.ownership.blocks_input()
            && self.selected.get() == Some(id)
            && self.input.get() == Some(id)
    }
}

struct OwnedDir {
    path: PathBuf,
    dev: u64,
    ino: u64,
}

impl OwnedDir {
    fn create(path: PathBuf) -> io::Result<Self> {
        crate::fsid::create_private_dir(&path)?;
        let (dev, ino) = crate::fsid::path_identity(&path)?;
        Ok(Self { path, dev, ino })
    }

    fn verified_path(&self) -> io::Result<&Path> {
        let metadata = fs::symlink_metadata(&self.path)?;
        if !metadata.is_dir() || crate::fsid::path_identity(&self.path)? != (self.dev, self.ino) {
            return Err(io::Error::other("Synthetic project directory was replaced"));
        }
        Ok(&self.path)
    }
}

impl Drop for OwnedDir {
    fn drop(&mut self) {
        match self.verified_path().and_then(fs::remove_dir) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                eprintln!(
                    "Retained synthetic directory {} · {error}",
                    self.path.display()
                );
            }
        }
    }
}

pub(crate) struct SyntheticProjects {
    alpha: OwnedDir,
    beta: OwnedDir,
    root: OwnedDir,
}

impl SyntheticProjects {
    pub(crate) fn create() -> io::Result<Self> {
        // Use the system temporary directory directly, independently of any
        // caller-controlled TMPDIR that may point into a registered plant.
        Self::create_in(&crate::shell_scratch_base())
    }

    fn create_in(base: &Path) -> io::Result<Self> {
        let root = loop {
            let mut bytes = [0; 16];
            crate::fsid::random_bytes(&mut bytes)?;
            let mut name = String::from("cypress-synthetic-projects-");
            for byte in bytes {
                write!(name, "{byte:02x}").expect("formatting into String");
            }
            let candidate = base.join(name);
            match OwnedDir::create(candidate) {
                Ok(dir) => break dir,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        };
        let alpha = OwnedDir::create(root.path.join("synthetic-alpha"))?;
        let beta = OwnedDir::create(root.path.join("synthetic-beta"))?;
        Ok(Self { alpha, beta, root })
    }

    fn path(&self, project: ProjectId) -> io::Result<&Path> {
        self.root.verified_path()?;
        match project {
            ProjectId::Alpha => self.alpha.verified_path(),
            ProjectId::Beta => self.beta.verified_path(),
            ProjectId::Registered(_) => {
                Err(io::Error::other("Registered project is not a fixture"))
            }
        }
    }

    #[cfg(any(feature = "plant-link-check", test))]
    pub(crate) fn working_directory(&self, secondary: bool) -> io::Result<&Path> {
        self.path(if secondary {
            ProjectId::Beta
        } else {
            ProjectId::Alpha
        })
    }
}

fn pane_tooltip(location: Option<&Path>, name: &str, diagnostic: &str) -> String {
    let details = location.map_or_else(|| name.to_owned(), |path| path.display().to_string());
    if diagnostic.is_empty() {
        details
    } else {
        format!("{details}\n{diagnostic}")
    }
}

struct ActiveTerminalFind {
    stamp: FocusStamp,
    revision: u64,
    query: String,
    search: Option<terminal_find::Search>,
    first_move: terminal_find::Command,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ConsoleControl {
    Stop,
    ClearHistory,
    RetryResize,
    ReturnLive,
}

struct ConsoleControlRequest {
    kind: ConsoleControl,
    serial: u64,
    stamp: FocusStamp,
    session: std::rc::Weak<RefCell<Session>>,
}

struct PendingClearHistory {
    request: Rc<ConsoleControlRequest>,
    confirmed: bool,
}

impl ConsoleControlRequest {
    /// The session this request still acts on. The menu sends a request only
    /// while it owns the console (`pane_menu::apply`); from then on the request,
    /// and the Stop or Clear question it opens, belongs to that console while it
    /// stays selected and no launch intervened, whatever the window did
    /// (`Focus::keeps_selection`, SPEC-0002 §6.3 inline questions): a window
    /// deactivation moves the epoch `Focus::owns` reads, and the question
    /// outlives it.
    fn session(
        &self,
        focus: &Focus,
        panes: &HashMap<ConsoleId, Pane>,
    ) -> Option<Rc<RefCell<Session>>> {
        if !focus.keeps_selection(self.stamp) || focus.review_blocks_input.get() {
            return None;
        }
        let current = panes.get(&self.stamp.console)?.session.as_ref()?;
        let eligible = self.matches_session(current)
            && match self.kind {
                ConsoleControl::Stop => current.borrow().can_stop(),
                ConsoleControl::ClearHistory => scrollback::can_clear(&current.borrow().term),
                ConsoleControl::RetryResize => current.borrow().can_retry_resize(),
                ConsoleControl::ReturnLive => current.borrow().can_return_live(),
            };
        eligible.then(|| current.clone())
    }

    fn matches_session(&self, current: &Rc<RefCell<Session>>) -> bool {
        self.session.ptr_eq(&Rc::downgrade(current))
    }

    fn can_return_focus(
        &self,
        focus: &Focus,
        current: Option<&Rc<RefCell<Session>>>,
        confirmation_owns_focus: bool,
    ) -> bool {
        confirmation_owns_focus
            && focus.keeps_selection(self.stamp)
            && !focus.ownership.blocks_input()
            && !focus.review_intent_blocks_input()
            && !focus.review_blocks_input.get()
            && !focus.reader_blocks_input.get()
            && current.is_some_and(|session| self.matches_session(session))
    }
}

#[derive(Default)]
struct PaneProjectLabel {
    project: Option<ProjectId>,
    path: Option<PathBuf>,
    name: String,
    diagnostic: String,
    /// The user's own part of the pane title (sanitised); empty when there is none.
    custom: String,
    /// The custom text the tooltip was last composed for.
    tip_custom: String,
    /// A plain terminal: its title carries no number and no project name.
    plain: bool,
    /// The title editor is open over this pane's header.
    editing: bool,
}

/// What a console belongs to. The association is immutable for a pane's life.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum PaneKind {
    /// A console of a project (or, when `Pane::project` is `None`, of a project
    /// whose folder could not be verified at restore).
    #[default]
    Project,
    /// A plain terminal: the user's shell in the home folder, in no project. It
    /// has no plant, resolves no ADR or SPEC reference, and is never written to
    /// the project history. `Pane::project` is always `None` for it.
    Terminal,
    /// A remote terminal. The pane owns its snapshot even when its row goes away.
    Ssh,
}

/// The snapshot survives row removal. Its origin survives a failed start so
/// an explicit retry of a restored pane can still request the latest session.
struct RemotePane {
    snapshot: ssh::Pane,
    restored: bool,
}

impl RemotePane {
    fn restart(
        &self,
        id: ConsoleId,
        panes: &HashMap<ConsoleId, Pane>,
        resume_sessions: bool,
    ) -> io::Result<(Self, bool)> {
        let target = &self.snapshot.target;
        let multiplex = matches!(target.program, ssh::Program::Tmux | ssh::Program::Screen);
        // The global pane map includes stopped panes and hidden workspaces.
        let resume = resume_sessions && (multiplex || (self.restored && !panes.iter().any(|(other, pane)| {
            *other != id && pane.remote.as_ref().is_some_and(|remote| {
                let other = &remote.snapshot.target;
                other.same_folder(target) && other.program == target.program
            })
        })));
        let snapshot = if multiplex && !resume_sessions {
            ssh::Pane::new(target.clone())?
        } else {
            self.snapshot.clone()
        };
        Ok((Self { snapshot, restored: self.restored }, resume))
    }
}

/// Shown when a reference is clicked in a plain terminal.
const NO_PROJECT_REFERENCES: &str =
    "This terminal is not in a project, so ADR/SPEC references cannot be resolved";

struct Pane {
    frame: Frame,
    attention: Rc<Cell<terminal_attention::Attention>>,
    session: Option<Rc<RefCell<Session>>>,
    pointer: Rc<RefCell<Pointer>>,
    pointer_queue: Rc<PointerQueue>,
    kind: PaneKind,
    remote: Option<RemotePane>,
    project: Option<ProjectId>,
    project_label: Rc<RefCell<PaneProjectLabel>>,
    saved_project: Option<registration::SavedIdentity>,
    /// Where the saved project lived, kept when its folder could not be found so
    /// the pane still names it and Locate folder opens Projects on its row.
    saved_path: Option<PathBuf>,
    checking_project: bool,
    fixture_retry: Option<&'static str>,
    title: String,
    /// Output arrived while the pane was minimized: the dock chip's activity dot.
    dock_activity: bool,
    /// A plain terminal: the folder its shell was started in when that was not
    /// home (a bookmark's), saved with the layout and used again when the
    /// stopped terminal is started.
    start_dir: Option<PathBuf>,
    /// A plain terminal: the folder last read from its shell (an explicit
    /// bookmark, a close, or the window closing), kept for the recents.
    last_cwd: Option<PathBuf>,
}

impl Pane {
    /// The state the dock chip shows.
    fn dock_state(&self) -> status_bar::ChipState {
        use status_bar::ChipState;
        match &self.session {
            None => ChipState::Stopped,
            Some(session) => {
                let session = session.borrow();
                if session.user_stop_requested {
                    ChipState::Stopped
                } else if session.exit_status.is_some()
                    || session.connection_closed
                    || self.fixture_retry.is_some()
                {
                    ChipState::Exited
                } else {
                    ChipState::Running
                }
            }
        }
    }

    /// Whether the pane holds the keyboard already: FLTK's focus is on it and,
    /// with a session, its input is open.
    fn holds_keyboard(&self, id: ConsoleId, focus: &Focus) -> bool {
        self.frame.has_focus() && (self.session.is_none() || focus.input.get() == Some(id))
    }

    /// Whether a program runs in the pane (a stopped or restored placeholder, or
    /// a console whose program has exited, does not).
    fn is_running(&self) -> bool {
        self.session.as_ref().is_some_and(|session| {
            let session = session.borrow();
            !session.user_stop_requested
                && !session.connection_closed
                && session.exit_status.is_none()
        })
    }

    fn retries_session(&self) -> bool {
        self.fixture_retry.is_some()
            || self
                .session
                .as_ref()
                .is_some_and(|session| session.borrow().can_retry())
    }

    fn start_label(&self, enable_retry: bool) -> Option<&'static str> {
        if self.kind == PaneKind::Ssh {
            return self.session.as_ref().is_none_or(|session| {
                session.borrow().retirement() == TerminalRetirement::Confirmed
            }).then_some("Start console");
        }
        if self.kind == PaneKind::Terminal {
            // A plain terminal restarts only from a placeholder or after the
            // user stopped it and the stop is confirmed; an exited shell is
            // replaced by opening a new terminal.
            return match &self.session {
                None => Some("Start console"),
                Some(session) => {
                    let session = session.borrow();
                    (session.user_stop_requested
                        && session.retirement() == TerminalRetirement::Confirmed)
                        .then_some("Start console")
                }
            };
        }
        if let Some(session) = self.session.as_ref().map(|session| session.borrow()) {
            if session.user_stop_requested {
                return (session.retirement() == TerminalRetirement::Confirmed)
                    .then_some("Start console");
            }
        }
        if enable_retry && self.retries_session() {
            Some("Retry console")
        } else if self.session.is_none() {
            Some("Start console")
        } else {
            None
        }
    }

    fn status(&self) -> String {
        if let Some(status) = self.fixture_retry {
            return status.into();
        }
        match (&self.session, self.project) {
            (Some(session), _) => session.borrow().status_label(),
            (None, _) if self.kind == PaneKind::Ssh => {
                "Stopped · Start console to connect over SSH".into()
            }
            (None, _) if self.kind == PaneKind::Terminal => {
                "Stopped · Start console to open a terminal".into()
            }
            (None, Some(_)) => "Stopped · Start console to open a terminal".into(),
            (None, None) if self.checking_project => {
                "Stopped · Checking original project folder…".into()
            }
            (None, None) => "Stopped · Original project folder unavailable".into(),
        }
    }

    /// The pane's title as the header shows it (`01  Application`, `Terminal`,
    /// or with the user's text `01  fix login Application`).
    fn display_title(&self) -> String {
        let label = self.project_label.borrow();
        pane_header::heading(&self.title, &label.name, &label.custom, label.plain)
    }

    fn custom_title(&self) -> String {
        self.project_label.borrow().custom.clone()
    }

    /// Stores the user's title text (sanitised; empty restores the default) and
    /// returns whether it changed.
    fn set_custom_title(&mut self, raw: &str) -> bool {
        let text = registration::sanitize_title(raw);
        let changed = {
            let mut label = self.project_label.borrow_mut();
            let changed = label.custom != text;
            label.custom = text;
            changed
        };
        if changed {
            self.frame.redraw();
        }
        changed
    }

    fn sync_project_label(&mut self, location: Option<&Path>) {
        let diagnostic = self
            .session
            .as_ref()
            .map_or_else(String::new, |session| session.borrow().status_label());
        let mut label = self.project_label.borrow_mut();
        label.plain = self.kind == PaneKind::Terminal;
        let same_identity = !label.name.is_empty()
            && label.project == self.project
            && label.path.as_deref() == location
            && label.tip_custom == label.custom;
        if same_identity && label.diagnostic == diagnostic {
            return;
        }
        if !same_identity {
            label.project = self.project;
            label.path = location.map(Path::to_owned);
            let folder_name = |path: &Path| {
                path.file_name()
                    .unwrap_or(path.as_os_str())
                    .to_string_lossy()
                    .replace(char::is_control, " ")
            };
            label.name = if let Some(remote) = &self.remote {
                let target = &remote.snapshot.target;
                format!("SSH {} · {} · {}", target.destination, target.program.label(), target.folder)
            } else if let Some(path) = location {
                folder_name(path)
            } else if self.kind == PaneKind::Terminal {
                "Terminal".to_owned()
            } else if let Some(path) = self.saved_path.as_deref().filter(|_| self.project.is_none()) {
                folder_name(path)
            } else {
                self.project
                    .map_or("Project unavailable", ProjectId::label)
                    .to_owned()
            };
        }
        label.diagnostic = diagnostic;
        label.tip_custom = label.custom.clone();
        // A plain terminal's tooltip names it as its title does.
        let tip_name = if label.plain && !label.custom.is_empty() {
            label.custom.clone()
        } else {
            label.name.clone()
        };
        let details = pane_tooltip(location, &tip_name, &label.diagnostic);
        self.frame.set_tooltip(&details);
        self.frame.redraw();
    }

    fn redraw_stopped(&mut self) {
        self.frame
            .set_label(&format!("{}\n\n{}", self.title, self.status()));
        self.frame.redraw();
    }

    fn remove_frame(mut self) -> Option<Rc<RefCell<Session>>> {
        self.pointer_queue.reset();
        self.pointer.borrow_mut().cancel();
        self.frame.hide();
        if let Some(mut parent) = self.frame.parent() {
            parent.remove(&self.frame);
        }
        app::delete_widget(self.frame);
        self.session.take()
    }
}

/// The event that opens `token` when it is a printed path of a project file
/// (and not a record reference): the file's path in the project and its line.
#[cfg(feature = "plant-link-check")]
fn project_file_event(links: &PaneLinks, token: &str) -> Option<reader::Event> {
    if !links.read_only || reader::plant_reference(token) {
        return None;
    }
    let target = links.probe.as_ref()?.resolve(token)?;
    Some(reader::Event::OpenProjectFile(target.relative, target.line))
}

#[cfg(not(feature = "plant-link-check"))]
fn project_file_event(_links: &PaneLinks, _token: &str) -> Option<reader::Event> {
    None
}

/// The acceptance the marking, the hover and the click of one console share.
struct PaneLinks {
    read_only: bool,
    #[cfg(feature = "plant-link-check")]
    probe: Option<Rc<crate::project_paths::Probe>>,
}

impl crate::hit_test::Include for PaneLinks {
    fn whole(&self, text: &str) -> bool {
        if !self.read_only {
            return reader::fixture_reference(text);
        }
        if reader::plant_reference(text) {
            return true;
        }
        #[cfg(feature = "plant-link-check")]
        if let Some(probe) = &self.probe {
            return probe.accepts(text);
        }
        false
    }

    fn piece(&self, text: &str) -> bool {
        if self.read_only {
            reader::plant_reference(text)
        } else {
            reader::fixture_reference(text)
        }
    }
}

#[cfg(all(test, feature = "plant-link-check"))]
mod pane_links_tests {
    use super::*;
    use crate::hit_test::Include;

    #[test]
    fn a_console_without_a_project_folder_accepts_no_path() {
        // A plain terminal, or a console whose folder cannot be resolved, has
        // no probe: no file-system look-up runs for it at all.
        let none = PaneLinks {
            read_only: true,
            probe: None,
        };
        assert!(!none.whole("src/lib.rs"));
        assert!(!none.whole("./docs/a.md"));
        assert!(none.whole("ADR-0024"));
        // The fixture backend never reads files.
        let fixture = PaneLinks {
            read_only: false,
            probe: None,
        };
        assert!(!fixture.whole("src/lib.rs"));
    }

    #[test]
    fn a_path_is_a_link_only_as_a_whole_token() {
        let root = std::env::temp_dir().join(format!("cypress-pane-links-{}", std::process::id()));
        std::fs::create_dir_all(root.join("a/b")).unwrap();
        std::fs::write(root.join("a/b/c.md"), "x").unwrap();
        std::fs::write(root.join("c.md"), "x").unwrap();
        let links = PaneLinks {
            read_only: true,
            probe: crate::project_paths::Probe::new(&root).map(Rc::new),
        };
        assert!(links.whole("a/b/c.md"));
        assert!(!links.piece("c.md"));
        assert!(!links.whole("a/x/c.md"));
        let event = project_file_event(&links, "a/b/c.md:7").unwrap();
        assert!(matches!(
            event,
            reader::Event::OpenProjectFile(path, Some(7)) if path == Path::new("a/b/c.md")
        ));
        assert!(project_file_event(&links, "ADR-0024").is_none());
        let _ = std::fs::remove_dir_all(root);
    }
}

fn pane_references(pane: &Pane, read_only: bool) -> crate::hit_test::VisibleReferences {
    let include = if read_only {
        reader::plant_reference
    } else {
        reader::fixture_reference
    };
    pane.session
        .as_ref()
        .map_or_else(Default::default, |session| {
            let session = session.borrow();
            crate::hit_test::visible_references_in_viewport(
                &session.term,
                console_viewport(&pane.frame, session.geometry.actual.text),
                include,
            )
        })
}

fn pane_reference_is_visible(pane: &Pane, token: &str) -> bool {
    pane.session.as_ref().is_some_and(|session| {
        let session = session.borrow();
        console_viewport(&pane.frame, session.geometry.actual.text).fits_grid(&session.term)
            && crate::hit_test::contains_visible_reference(&session.term, token)
    })
}

/// The terminal grid's rectangle inside a pane frame, as the draw passes it.
fn grid_rect(frame: &Frame) -> crate::grid_damage::GridRect {
    (
        frame.x() + VIEWPORT_INSET_X,
        frame.y() + viewport_top(),
        (frame.w() - crate::terminal_geometry::FRAME_HORIZONTAL).max(0),
        (frame.h() - crate::terminal_geometry::frame_vertical()).max(0),
    )
}

/// The console pane takes the pointer: its console is the one the Workspace
/// routes input to, nothing modal stands over it, and its frame holds the
/// keyboard focus and is shown and active. Every pointer event and every
/// autoscroll tick pass this one gate; when it fails the pane's gesture ends
/// (`finish_pointer`).
fn pane_takes_pointer(focus: &Focus, id: ConsoleId, frame: &Frame) -> bool {
    focus.accepts_pointer_replay(id) && frame.has_focus() && frame.visible_r() && frame.active_r()
}

/// How often a drag held past a pane's edge scrolls one more line.
const AUTOSCROLL_INTERVAL: f64 = 0.05;

/// The repeating tick of a selection drag held past the grid's top or bottom
/// edge (SPEC-0002 §6.7 `autoscroll`). It stops itself once the pointer says
/// the drag is no longer there (release, focus loss, a drag back inside) and
/// when the pane, its session or its pointer is gone. Each tick first applies
/// the pointer gate (`pane_takes_pointer`): a pane that stopped taking the
/// pointer with no release reaching it (a card deactivating the host) ends the
/// gesture there, and the selection stays as last extended.
fn start_autoscroll(
    frame: Frame,
    id: ConsoleId,
    focus: std::rc::Weak<Focus>,
    session: std::rc::Weak<RefCell<Session>>,
    pointer: std::rc::Weak<RefCell<crate::terminal_pointer::Pointer>>,
    running: Rc<Cell<bool>>,
    attention: Rc<Cell<terminal_attention::Attention>>,
) {
    app::add_timeout3(AUTOSCROLL_INTERVAL, move |handle| {
        let mut frame = frame.clone();
        let held = !frame.was_deleted()
            && session.upgrade().zip(pointer.upgrade()).is_some_and(|(session, pointer)| {
                let (Ok(mut session), Ok(mut pointer)) =
                    (session.try_borrow_mut(), pointer.try_borrow_mut())
                else {
                    // Busy with an event this instant: try again next tick.
                    return true;
                };
                let Some(focus) = focus.upgrade() else {
                    return false;
                };
                if !pane_takes_pointer(&focus, id, &frame) {
                    if focus.paste.finish_pointer(id, &mut session, &mut pointer) {
                        frame.redraw();
                    }
                    return false;
                }
                let viewport = console_viewport(&frame, session.geometry.actual.text);
                if !pointer.autoscroll(&mut session.term, viewport) {
                    return false;
                }
                request_grid_repaint(&mut frame, &mut session, attention.get());
                true
            });
        if held {
            app::repeat_timeout3(AUTOSCROLL_INTERVAL, handle);
        } else {
            running.set(false);
        }
    });
}

/// The pane's terminal content changed: repaint the rows that differ, or the
/// whole pane when that cannot be told (`grid_damage`).
fn request_grid_repaint(frame: &mut Frame, session: &mut Session, attention: terminal_attention::Attention) {
    let status = crate::grid_damage::status_key(&attention.header_status(&session.status_label()));
    let text = session.geometry.actual.text;
    session
        .grid_memo
        .get_mut()
        .request_content(&mut session.term, grid_rect(frame), text, status)
        .apply(frame);
}

/// Repaint the viewport rows of a hover that moved between references.
fn request_hover_repaint(
    frame: &mut Frame,
    session: &Session,
    before: Option<crate::hit_test::LinkSpan>,
    after: Option<crate::hit_test::LinkSpan>,
) {
    let rows: Vec<i32> = [before, after]
        .into_iter()
        .flatten()
        .map(|span| crate::grid_damage::GridMemo::viewport_row(&session.term, span.line))
        .collect();
    let text = session.geometry.actual.text;
    session
        .grid_memo
        .borrow_mut()
        .request_rows(&session.term, grid_rect(frame), text, &rows)
        .apply(frame);
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Bounds {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Bounds {
    fn of(widget: &impl WidgetExt) -> Self {
        Self {
            x: widget.x(),
            y: widget.y(),
            w: widget.w(),
            h: widget.h(),
        }
    }

    fn divide(self, axis: Axis, ratio: f64, first: (i32, i32), second: (i32, i32)) -> [Self; 2] {
        match axis {
            Axis::Vertical => {
                let w = ((self.w as f64 * ratio).round() as i32).clamp(first.0, self.w - second.0);
                [
                    Self { w, ..self },
                    Self {
                        x: self.x + w,
                        w: self.w - w,
                        ..self
                    },
                ]
            }
            Axis::Horizontal => {
                let h = ((self.h as f64 * ratio).round() as i32).clamp(first.1, self.h - second.1);
                [
                    Self { h, ..self },
                    Self {
                        y: self.y + h,
                        h: self.h - h,
                        ..self
                    },
                ]
            }
        }
    }

    fn apply(self, widget: &mut impl WidgetExt) {
        widget.resize(self.x, self.y, self.w, self.h);
    }
}

fn fit_window_content(
    origin: (i32, i32),
    requested: (i32, i32),
    work: Bounds,
    side_border: i32,
    title_bar: i32,
) -> Bounds {
    let fit_axis = |position: i32, size: i32, start: i32, available: i32, before: i32, after: i32, minimum: i32| {
        // Keep the content and its decorations in the work area when the
        // display can accommodate the workspace's minimum usable size.
        let first = start + before;
        let capacity = available - before - after;
        let extent = size.min(capacity).max(minimum);
        let last = first.saturating_add((capacity - extent).max(0));
        // `clamp` panics when min > max; saturating arithmetic or a bogus work
        // area must never invert the range.
        (position.max(first).min(last.max(first)), extent)
    };
    let (x, w) = fit_axis(
        origin.0,
        requested.0,
        work.x,
        work.w,
        side_border,
        side_border,
        WINDOW_MIN_WIDTH,
    );
    let (y, h) = fit_axis(
        origin.1,
        requested.1,
        work.y,
        work.h,
        title_bar,
        0,
        WINDOW_MIN_HEIGHT,
    );
    Bounds { x, y, w, h }
}

/// Whether a reported screen work area can be trusted. A compositor with no
/// output (a headless Wayland session) makes FLTK report an empty or absurd
/// rectangle (for example a position of `i32::MAX`); using it panicked at start.
fn work_area_is_plausible(x: i32, y: i32, w: i32, h: i32) -> bool {
    const LIMIT: i32 = 1 << 20;
    w > 0 && h > 0 && w <= LIMIT && h <= LIMIT && x.abs() <= LIMIT && y.abs() <= LIMIT
}

/// The minimum size the window asks the window manager for: the workspace's
/// usable minimum, never more than the screen's work area. At a system scale
/// the minimum grows with it (730 logical px is 1460 at 2x), and a hint wider
/// than the screen let the window manager place the window below it
/// (SPEC-0002 WINDOW_OPENS_WITH_ITS_TOP_BAR_ON_SCREEN, §7.6
/// WINDOW_HINT_WIDER_THAN_THE_SCREEN). The content keeps its own minimum
/// (`fit_window_content`), so only right or bottom content passes the edge.
fn window_size_hint_minimum((x, y, w, h): (i32, i32, i32, i32)) -> (i32, i32) {
    if work_area_is_plausible(x, y, w, h) {
        (WINDOW_MIN_WIDTH.min(w), WINDOW_MIN_HEIGHT.min(h))
    } else {
        (WINDOW_MIN_WIDTH, WINDOW_MIN_HEIGHT)
    }
}

fn fit_window(window: &mut Window, requested: (i32, i32)) -> (i32, i32) {
    let (x, y, w, h) = app::screen_work_area(window.screen_num());
    if !work_area_is_plausible(x, y, w, h) {
        window.set_size(requested.0, requested.1);
        return requested;
    }
    let side_border = (window.decorated_w() - window.w()).max(0) / 2;
    let title_bar = (window.decorated_h() - window.h()).max(0);
    // A frame the window manager has not yet resized to the window reports the
    // old size as its decoration: at 2x a 401 px "title bar" placed the window
    // below the screen (SPEC-0002 WINDOW_OPENS_WITH_ITS_TOP_BAR_ON_SCREEN). Such
    // a measurement fits the size only and leaves the position where it is.
    let measured = side_border <= FRAME_DECORATION_LIMIT && title_bar <= FRAME_DECORATION_LIMIT;
    let fitted = fit_window_content(
        (window.x(), window.y()),
        requested,
        Bounds { x, y, w, h },
        if measured { side_border } else { 0 },
        if measured { title_bar } else { 0 },
    );
    let fitted = if measured {
        fitted
    } else {
        Bounds {
            x: window.x(),
            y: window.y(),
            ..fitted
        }
    };
    if Bounds::of(window) != fitted {
        fitted.apply(window);
    }
    (fitted.w, fitted.h)
}

fn pane_minimum(text: TextSize) -> (i32, i32) {
    let (width, height) = TerminalSize::pane_dimensions(16, 4, text);
    (width.max(MIN_WIDTH), height.max(MIN_HEIGHT))
}

fn minimums(
    layout: &Layout,
    root: NodeId,
    split_target: Option<(ConsoleId, Axis)>,
    text: TextSize,
) -> HashMap<NodeId, (i32, i32)> {
    let (pane_w, pane_h) = pane_minimum(text);
    let mut sizes: HashMap<_, (i32, i32)> = HashMap::new();
    let mut pending = vec![(root, false)];
    while let Some((id, children_ready)) = pending.pop() {
        let minimum = match id {
            NodeId::Console(id) => match split_target.filter(|(target, _)| *target == id) {
                Some((_, Axis::Vertical)) => (2 * pane_w, pane_h),
                Some((_, Axis::Horizontal)) => (pane_w, 2 * pane_h),
                None => (pane_w, pane_h),
            },
            NodeId::Split(id) => {
                let branch = layout.branch(id).expect("existing split");
                if !children_ready {
                    pending.push((NodeId::Split(id), true));
                    pending.push((branch.second, false));
                    pending.push((branch.first, false));
                    continue;
                }
                let (aw, ah) = sizes[&branch.first];
                let (bw, bh) = sizes[&branch.second];
                match branch.axis {
                    Axis::Vertical => (aw.saturating_add(bw), ah.max(bh)),
                    Axis::Horizontal => (aw.max(bw), ah.saturating_add(bh)),
                }
            }
        };
        sizes.insert(id, minimum);
    }
    sizes
}

fn projected_neighbor(
    layout: &Layout,
    bounds: Bounds,
    console: ConsoleId,
    direction: crate::pane_layout::Direction,
    text: TextSize,
) -> Option<ConsoleId> {
    // Minimized consoles are not tiled: navigate the tree as it is shown.
    let layout = &layout.visible();
    let root = layout.root()?;
    if layout.zoomed().is_some() {
        return layout.adjacent(console, direction);
    }
    let sizes = minimums(layout, root, None, text);
    let (min_w, min_h) = sizes[&root];
    if bounds.w < min_w || bounds.h < min_h {
        return layout.adjacent(console, direction);
    }
    let mut ratios = HashMap::new();
    let mut pending = vec![(root, bounds)];
    while let Some((node, bounds)) = pending.pop() {
        let NodeId::Split(id) = node else { continue };
        let branch = layout.branch(id).expect("existing split");
        let [first, second] = bounds.divide(
            branch.axis,
            branch.ratio,
            sizes[&branch.first],
            sizes[&branch.second],
        );
        let ratio = match branch.axis {
            Axis::Vertical => f64::from(first.w) / f64::from(bounds.w),
            Axis::Horizontal => f64::from(first.h) / f64::from(bounds.h),
        };
        ratios.insert(id, ratio);
        pending.push((branch.first, first));
        pending.push((branch.second, second));
    }
    layout.adjacent_with(console, direction, |id, _| ratios[&id])
}

fn initial_console_size(
    layout: &Layout,
    target: LaunchTarget,
    bounds: Bounds,
    text: TextSize,
) -> Option<TerminalSize> {
    // A new or restored console is sized in the tree as it is shown, without
    // the minimized consoles.
    let layout = &layout.visible();
    let size = |bounds: Bounds| TerminalSize::for_text(bounds.w, bounds.h, text);
    let (console, split_axis) = match target {
        LaunchTarget::First => return layout.root().is_none().then(|| size(bounds)),
        LaunchTarget::Split { console, axis } => (console, Some(axis)),
        LaunchTarget::Existing(console) if layout.zoomed() == Some(console) => {
            return Some(size(bounds));
        }
        LaunchTarget::Existing(console) => (console, None),
    };
    let root = layout.root()?;
    let sizes = minimums(layout, root, split_axis.map(|axis| (console, axis)), text);
    if !sizes.contains_key(&NodeId::Console(console)) {
        return None;
    }
    let (min_w, min_h) = sizes[&root];
    if bounds.w < min_w || bounds.h < min_h {
        // A newly selected console owns the whole host in compact view.
        return Some(size(bounds));
    }
    let mut pending = vec![(root, bounds)];
    while let Some((node, bounds)) = pending.pop() {
        match node {
            NodeId::Console(id) if id == console => {
                let min = pane_minimum(text);
                return Some(size(
                    split_axis.map_or(bounds, |axis| bounds.divide(axis, 0.5, min, min)[1]),
                ));
            }
            NodeId::Split(id) => {
                let branch = layout.branch(id).expect("existing split");
                let [first, second] = bounds.divide(
                    branch.axis,
                    branch.ratio,
                    sizes[&branch.first],
                    sizes[&branch.second],
                );
                pending.push((branch.second, second));
                pending.push((branch.first, first));
            }
            NodeId::Console(_) => {}
        }
    }
    None
}

/// Where a menu opened from the dock starts: above the bar, whose chips sit at
/// the window's bottom edge, for `entries` rows (a row is about 24 px).
fn dock_menu_top(bar_y: i32, entries: usize) -> i32 {
    (bar_y - entries as i32 * 24 - 16).max(0)
}

fn workspace_notice(explicit: Option<&str>, compact: bool, has_project: bool) -> Option<&str> {
    explicit.or((compact && has_project).then_some(
        "Use Next console (the \u{2026} menu or Ctrl+Shift+Page Down) to switch panes",
    ))
}

fn new_pane(
    session: Session,
    id: ConsoleId,
    kind: PaneKind,
    project: Option<ProjectId>,
    title: String,
    focus: Rc<Focus>,
    pane_actions: app::Sender<Action>,
    reader_actions: Option<app::Sender<Action>>,
    review_enabled: bool,
    inspector_actions: Option<app::Sender<Action>>,
    read_only_reader: bool,
    workspace_actions: app::Sender<Action>,
) -> Pane {
    let session = Rc::new(RefCell::new(session));
    focus.register_focus_target(id, &session);
    let routes = ChordRoutes {
        reader: reader_actions,
        inspector: inspector_actions,
        workspace: workspace_actions,
        review: review_enabled,
    };
    let mut frame = Frame::default();
    let draw_session = Rc::downgrade(&session);
    let draw_focus = focus.clone();
    let draw_title = title.clone();
    let project_label = Rc::new(RefCell::new(PaneProjectLabel {
        plain: kind == PaneKind::Terminal,
        ..PaneProjectLabel::default()
    }));
    let draw_project = project_label.clone();
    let attention = Rc::new(Cell::new(terminal_attention::Attention::default()));
    let draw_attention = attention.clone();
    // Header buttons: which one the pointer is over or pressing (see pane_header.rs).
    let header_hover = Rc::new(Cell::new(None::<HeaderButton>));
    let header_pressed = Rc::new(Cell::new(None::<HeaderButton>));
    let draw_header_hover = header_hover.clone();
    let draw_header_pressed = header_pressed.clone();
    let header_ink = Rc::new(Cell::new(0));
    let draw_header_ink = header_ink.clone();
    let header_pointer = pane_menu::HeaderPointer {
        hover: header_hover,
        pressed: header_pressed,
        ink: header_ink,
        grab: Rc::default(),
        rename: Rc::default(),
    };
    // Link affordance (see terminal_links.rs): the draw closure styles the
    // references the click path would open; the pointer owns the hover state.
    let pointer = Rc::new(RefCell::new(Pointer::default()));
    let draw_pointer = pointer.clone();
    let link_cache = Rc::new(RefCell::new(crate::terminal_links::LinkCache::default()));
    let links_enabled = reader_actions.is_some();
    frame.draw(move |frame| {
        let bounds = Bounds::of(frame);
        let Bounds { x, y, w, h } = bounds;
        let Some(session) = draw_session.upgrade() else {
            return;
        };
        // The whole pane draw, header included (`--bench` pane_paint_*).
        let _pane_paint = crate::bench::PanePaintTimer::start();
        let session = session.borrow();
        let input = draw_focus.accepts_input(id)
            && !session.user_stop_requested
            && !session.connection_closed
            && session.exit_status.is_none();
        let status = session.status_label();
        let status = draw_attention.get().header_status(&status);
        let project = draw_project.borrow();
        let header = HeaderView {
            title: &draw_title,
            project: &project.name,
            custom: &project.custom,
            plain: project.plain,
            editing: project.editing,
            status: &status,
            harness: &session.harness,
            selected: draw_focus.selected.get() == Some(id),
            running: !session.user_stop_requested
                && !session.connection_closed
                && session.exit_status.is_none(),
            placeholder: false,
            input,
            asking: draw_focus.paste_asking.get() == Some(id),
            buttons: true,
            hover: draw_header_hover.get(),
            pressed: draw_header_pressed.get(),
            ink: Some(&draw_header_ink),
        };
        let header_key = crate::grid_damage::header_key(
            &[
                header.title,
                header.project,
                header.status,
                header.harness,
                header.custom,
                &format!("{:?}{:?}", header.hover, header.pressed),
            ],
            &[
                header.plain,
                header.editing,
                header.selected,
                header.running,
                header.input,
                header.asking,
                // The find outline is drawn over the grid: when it comes or
                // goes, a row repaint would not reach all of it.
                draw_focus.find_hit.get().is_some_and(|(console, revision, _)| {
                    console == id && revision == session.terminal_revision
                }),
                // The drop outline is drawn over the pane the same way.
                crate::terminal_drop::hovering(id.serial()),
            ],
        );
        // Same condition as the click path: only the console whose references
        // can be opened is styled. A program that owns the mouse (a full-screen
        // TUI) is styled too: the mark says "this is a reference"; opening it
        // there a plain click opens it and is also the program's.
        let links_active = links_enabled && draw_focus.links_enabled_for(id);
        let mut cache = link_cache.borrow_mut();
        let spans: &[crate::hit_test::LinkSpan] = if links_active {
            let links = draw_focus.pane_links(id, read_only_reader);
            cache.spans_with(&session.term, session.terminal_revision, &links)
        } else {
            &[]
        };
        let hover = links_active
            .then(|| draw_pointer.try_borrow().ok().and_then(|p| p.link_hover()))
            .flatten();
        // Only the rows owed a repaint when the damage is the row damage of
        // `grid_damage`; the header and every row otherwise.
        let later = frame.clone();
        let started = Instant::now();
        crate::grid_damage::paint(
            &session.grid_memo,
            frame.damage_type(),
            (x, y, w, h),
            &session.term,
            grid_rect(frame),
            session.geometry.actual.text,
            input && session.cursor_blink.visible(),
            &crate::terminal_links::Overlay { spans, hover },
            crate::grid_damage::status_key(&status),
            header_key,
            || draw_console_header(bounds, &header),
            move || {
                let mut later = later;
                app::add_timeout3(0.0, move |_| later.redraw());
            },
        );
        crate::redraw_gate::note_paint(id, started.elapsed());
        drop(cache);
        if let Some((console, revision, hit)) = draw_focus.find_hit.get() {
            if console == id && revision == session.terminal_revision {
                let text = session.geometry.actual.text;
                hit.outline(
                    &session.term,
                    (x + VIEWPORT_INSET_X, y + viewport_top()),
                    (
                        w - crate::terminal_geometry::FRAME_HORIZONTAL,
                        h - crate::terminal_geometry::frame_vertical(),
                    ),
                    (text.cell_width(), text.cell_height()),
                );
            }
        }
        if crate::terminal_drop::hovering(id.serial()) {
            let t = theme::tokens();
            draw::set_draw_color(theme::color(t.accent_bright));
            draw::draw_rect(x, y, w, h);
            draw::draw_rect(x + 1, y + 1, w - 2, h - 2);
        }
    });
    let event_session = Rc::downgrade(&session);
    let event_pointer = pointer.clone();
    let pointer_state = event_pointer.clone();
    let pointer_session = event_session.clone();
    let pointer_focus = Rc::downgrade(&focus);
    let pointer_attention = attention.clone();
    // The repeating tick of a drag held past the grid's edge is running.
    let autoscrolling = Rc::new(Cell::new(false));
    let route_pointer = Rc::new(move |frame: &mut Frame, input: PointerInput| {
        let Some(focus) = pointer_focus.upgrade() else {
            return;
        };
        let Some(session) = pointer_session.upgrade() else {
            return;
        };
        let mut session = session.borrow_mut();
        let mut pointer = pointer_state.borrow_mut();
        if input.event == Event::Leave {
            let hover = pointer.link_hover();
            pointer.leave();
            crate::terminal_links::set_shift_hint(false);
            if hover.is_some() {
                request_hover_repaint(frame, &session, hover, None);
            }
            // The arrow comes back only if a terminal pane set the hand.
            crate::terminal_links::update_hand_cursor(frame, false);
            return;
        }
        if !pane_takes_pointer(&focus, id, frame) {
            if focus.paste.finish_pointer(id, &mut session, &mut pointer) {
                frame.redraw();
            }
            // Hover (the highlight and the hand) does not need keyboard focus,
            // the selection, or the reader being closed, so it runs here for
            // any visible pane. It is read-only and starts no gesture.
            if input.event == Event::Move
                && reader_actions.is_some()
                && focus.links_enabled_for(id)
                && focus.hover_allowed()
                && frame.visible_r()
                && frame.active_r()
            {
                let viewport = console_viewport(frame, session.geometry.actual.text);
                let before = (pointer.link_hover(), pointer.link_pointed());
                let links = focus.pane_links(id, read_only_reader);
                pointer.hover_only(&session.term, viewport, input, |term, position, explicit| {
                    crate::hit_test::viewport_link_candidate_with(
                        term, viewport, position, explicit,
                    )
                    .and_then(|candidate| {
                        candidate.accepted_with(position.point.column.0, &links)
                    })
                    .map(|candidate| candidate.text)
                });
                let after = (pointer.link_hover(), pointer.link_pointed());
                if after.0 != before.0 {
                    request_hover_repaint(frame, &session, before.0, after.0);
                }
                crate::terminal_links::set_shift_hint(pointer.link_under_tracking());
                crate::terminal_links::update_hand_cursor(frame, after.1.is_some());
            }
            return;
        }
        let viewport = console_viewport(frame, session.geometry.actual.text);
        let input = if session.user_stop_requested {
            input.for_stopped_terminal()
        } else {
            input
        };
        let hover_before = (pointer.link_hover(), pointer.link_pointed());
        let links = focus.pane_links(id, read_only_reader);
        let selection_ends = pointer.ends_local_gesture(input);
        let action = pointer.route(
            &mut session.term,
            viewport,
            input,
            |term, position, explicit| {
                reader_actions
                    // A plain terminal has no plant: no detection runs for it at all.
                    .filter(|_| focus.links_enabled_for(id))
                    .and_then(|_| {
                        crate::hit_test::viewport_link_candidate_with(
                            term, viewport, position, explicit,
                        )
                        .and_then(|candidate| {
                            candidate.accepted_with(position.point.column.0, &links)
                        })
                        .map(|candidate| candidate.text)
                    })
            },
        );
        let opened = action.opens_reference();
        if selection_ends {
            // The end of the user's own selection is what a middle click
            // pastes next (SPEC-0002 §6.5 `workspace_selection`).
            focus
                .paste
                .select(id, crate::terminal_selection::copy_text(&session.term));
        }
        // A plain click on a reference under mouse tracking also goes to the
        // program: send its release, then open as a plain `Open` would.
        let action = match action {
            PointerAction::ReleaseOpen(bytes, token) => {
                if session.write_mouse_release(&bytes) {
                    frame.redraw();
                }
                PointerAction::Open(token)
            }
            other => other,
        };
        match action {
            PointerAction::Report(bytes) => {
                if session.write_mouse_report(&bytes).is_err() {
                    if input.event == Event::Push {
                        pointer.cancel();
                    }
                    frame.redraw();
                }
            }
            PointerAction::Release(bytes) => {
                if session.write_mouse_release(&bytes) {
                    frame.redraw();
                }
            }
            PointerAction::Redraw => {
                // A selection or a scroll: the rows that changed.
                request_grid_repaint(frame, &mut session, pointer_attention.get());
            }
            PointerAction::Autoscroll => {
                request_grid_repaint(frame, &mut session, pointer_attention.get());
                if !autoscrolling.replace(true) {
                    start_autoscroll(
                        frame.clone(),
                        id,
                        pointer_focus.clone(),
                        pointer_session.clone(),
                        Rc::downgrade(&pointer_state),
                        autoscrolling.clone(),
                        pointer_attention.clone(),
                    );
                }
            }
            PointerAction::PastePrimary => {
                // The same queue, read and rules as Shift+Insert, of PRIMARY.
                if terminal_menu::can_paste(&session)
                    && !focus.paste.request_primary_paste(id, &mut session)
                {
                    frame.redraw();
                }
            }
            PointerAction::Open(_) if focus.is_plain_terminal(id) => {
                // No plant to resolve against: say so, and search nothing.
                workspace_actions.send(Action::ConsoleNotice(NO_PROJECT_REFERENCES.into()));
            }
            PointerAction::Open(token) => {
                if let Some(send) = reader_actions {
                    if let Some(stamp) = focus.gate_reader(id) {
                        focus.paste.cancel_later_terminal_keys(id);
                        let event = project_file_event(&links, &token)
                            .unwrap_or(reader::Event::Open(token));
                        send.send(Action::Reader(Some(stamp), None, None, event));
                    }
                }
            }
            _ => {}
        }
        // The hover highlight and the pointing hand follow the reference under
        // the pointer. Redraw only when the span changes, but assert the hand on
        // every move: FLTK has one cursor per window and other widgets reset it.
        let hover_after = (pointer.link_hover(), pointer.link_pointed());
        if hover_after.0 != hover_before.0 {
            request_hover_repaint(frame, &session, hover_before.0, hover_after.0);
        }
        if matches!(input.event, Event::Move | Event::Enter) || hover_after != hover_before {
            crate::terminal_links::set_shift_hint(pointer.link_under_tracking());
            crate::terminal_links::update_hand_cursor(frame, hover_after.1.is_some());
        }
        // A plain click in the terminal (no reference opened, no selection) is
        // what hides a docked document inspector, when that preference is on.
        // It is noted on release, so a click on a reference opens it instead.
        if input.event == Event::Released
            && !opened
            && session.term.renderable_content().selection.is_none()
        {
            focus.note_terminal_click();
        }
    });
    let pointer_queue = Rc::new(PointerQueue::default());
    let event_pointer_queue = pointer_queue.clone();
    let menu_press = Cell::new(None);
    frame.handle(move |frame, event| {
        let queue_pointer = |frame: &mut Frame| {
            let Some(session) = event_session.upgrade() else {
                return false;
            };
            let offset = session.borrow().term.grid().display_offset();
            let input = PointerInput::capture(event, offset);
            if !focus
                .paste
                .queue_pointer(frame, input, &event_pointer_queue, &route_pointer)
            {
                session.borrow_mut().input_notice =
                    Some("Terminal pointer action queue is full".into());
                frame.redraw();
            }
            true
        };
        if pane_drag::swallow_key(&focus.pane_drag, event) {
            return true;
        }
        if matches!(
            event,
            Event::Push | Event::Drag | Event::Move | Event::MouseWheel | Event::Leave
        ) && (focus.review_intent_blocks_input() || focus.find_blocks_new_input(id))
        {
            return true;
        }
        // Keep both halves of a local menu gesture out of terminal mouse
        // reporting and the inspector's click-to-dismiss path.
        match event {
            Event::Push | Event::Hide | Event::Unfocus => menu_press.set(None),
            Event::Drag if menu_press.get().is_some() => return true,
            Event::Released if menu_press.get().is_some() => {
                let (x, y) = menu_press.take().unwrap();
                if app::event_inside_widget(frame) {
                    pane_actions.send(Action::TerminalMenu(id, x, y));
                }
                return true;
            }
            _ => {}
        }
        let harness_width = || {
            event_session
                .upgrade()
                .and_then(|session| {
                    session
                        .try_borrow()
                        .ok()
                        .map(|session| pane_header::measure_harness(&session.harness))
                })
                .unwrap_or(0)
        };
        if let Some(handled) = pane_menu::header_event(
            frame,
            event,
            id,
            &focus,
            &header_pointer,
            harness_width,
            pane_actions,
            workspace_actions,
        ) {
            return handled;
        }
        match event {
            Event::Push => {
                if !focus_pane(frame, id, &focus, true) {
                    return false;
                }
                if app::event_y() >= frame.y() + pane_header::viewport_top()
                    && terminal_menu::secondary_click(app::event_button(), app::event_state())
                    && event_session.upgrade().is_some_and(|session| {
                        let session = session.borrow();
                        event_pointer.borrow().allows_menu(
                            &session.term,
                            session.user_stop_requested,
                            app::event_state(),
                        )
                    })
                {
                    menu_press.set(Some((app::event_x(), app::event_y())));
                    return true;
                }
                queue_pointer(frame);
                true
            }
            Event::Enter => true,
            // A file dropped on a terminal pane is typed like a paste.
            Event::DndEnter | Event::DndDrag => {
                let accept = drop_accepts(frame, id, &focus, &event_session);
                let hover = accept.then_some(id.serial());
                if (accept || crate::terminal_drop::hovering(id.serial()))
                    && crate::terminal_drop::set_hover(hover)
                {
                    frame.redraw();
                }
                accept
            }
            Event::DndLeave => {
                if crate::terminal_drop::hovering(id.serial()) {
                    crate::terminal_drop::set_hover(None);
                    frame.redraw();
                }
                crate::terminal_drop::disarm();
                true
            }
            Event::DndRelease => {
                if crate::terminal_drop::hovering(id.serial()) {
                    crate::terminal_drop::set_hover(None);
                    frame.redraw();
                }
                crate::terminal_drop::disarm();
                if drop_accepts(frame, id, &focus, &event_session)
                    && focus_pane(frame, id, &focus, true)
                {
                    crate::terminal_drop::arm(id.serial());
                    true
                } else {
                    false
                }
            }
            Event::Paste if crate::terminal_drop::take_armed(id.serial()) => {
                let length = usize::try_from(app::event_length()).unwrap_or(0);
                let payload = (length <= crate::terminal_drop::MAX_PAYLOAD_BYTES)
                    .then(app::event_text)
                    .filter(|text| text.len() == length);
                if let Some(session) = event_session.upgrade() {
                    if let Ok(mut session) = session.try_borrow_mut() {
                        let prepared = match payload {
                            Some(text) => crate::terminal_drop::prepare(
                                &text,
                                session.drop_shell,
                                cfg!(windows),
                            ),
                            None => Err(crate::terminal_drop::Reject::TooLarge),
                        };
                        match prepared {
                            Ok(text) => {
                                focus.paste.request_drop(id, &mut session, text);
                            }
                            Err(reject) => session.input_notice = Some(reject.notice().into()),
                        }
                    }
                    frame.redraw();
                }
                true
            }
            // Clipboard replies have a separate receiver. Ignore late
            // drop data after the gesture expired or was cancelled.
            Event::Paste => true,
            Event::Leave => {
                queue_pointer(frame);
                false
            }
            Event::Move | Event::Drag | Event::Released | Event::MouseWheel => queue_pointer(frame),
            Event::Focus => {
                // AppKit/FLTK restores the actual pane widget after app
                // activation. A selected pane without this event is not
                // enough to claim keyboard input or send a focus report. A
                // pane whose program has exited claims it too, for copying and
                // the other chords: the session itself writes nothing once its
                // input has stopped, focus reports included.
                if focus.can_claim_native_input(id) && event_session.upgrade().is_some() {
                    focus.set_input(Some(id));
                    frame.redraw();
                }
                true
            }
            Event::Unfocus | Event::Hide => {
                event_pointer_queue.reset();
                focus.paste.cancel(id);
                if let Some(session) = event_session.upgrade() {
                    if focus.paste.finish_pointer(
                        id,
                        &mut session.borrow_mut(),
                        &mut event_pointer.borrow_mut(),
                    ) {
                        frame.redraw();
                    }
                }
                // Read before observing the window: a window that lost the
                // system's focus clears the input there, and the pane must
                // still repaint its cursor as unfocused.
                let had_input = focus.input.get() == Some(id);
                focus.observe_window();
                if had_input {
                    focus.set_input(None);
                    frame.redraw();
                }
                event == Event::Unfocus
            }
            Event::KeyDown if focus.accepts_input(id) => {
                // The Settings recorder owns every key while it listens: none
                // reaches this terminal's program or runs a command.
                if shortcuts::recording() {
                    return true;
                }
                let Some(session) = event_session.upgrade() else {
                    return false;
                };
                let key = app::event_key();
                let state = app::event_state();
                if key == Key::F11
                    && state.contains(Shortcut::Ctrl | Shortcut::Shift)
                    && !state.intersects(Shortcut::Alt | Shortcut::Meta)
                {
                    focus.request_terminal_find(id);
                    return true;
                }
                if let Some(command) = PaneCommand::from_shortcut(
                    key,
                    state,
                    focus.arrangement_enabled,
                    focus.arranging.get(),
                )
                .filter(|command| command.available(&focus))
                {
                    command.queue(&focus, pane_actions, true);
                    return true;
                }
                if panel_chord(key, state, id, project, &focus, routes) {
                    return true;
                }
                if !read_only_reader
                    && key == Key::F12
                    && std::env::var_os("CYPRESS_TERMINAL_FIXTURE_CAPTURE_DIR").is_some()
                {
                    if let Some(send) = reader_actions.or(inspector_actions) {
                        send.send(Action::Capture);
                        return true;
                    }
                }
                if routes.review && review_shortcut(key, state) {
                    focus.request_review(id);
                    return true;
                }
                if terminal_menu::menu_key(key, state) && frame.has_focus() {
                    pane_actions.send(Action::TerminalMenu(
                        id,
                        frame.x() + 16,
                        frame.y() + pane_header::viewport_top(),
                    ));
                    return true;
                }
                if let Some(edit) = terminal_menu::shortcut(key, state) {
                    if !frame.has_focus() {
                        return false;
                    }
                    edit.apply(frame, id, &focus, &mut session.borrow_mut());
                    return true;
                }
                let mut session = session.borrow_mut();
                if let Some(delta) = session.scrollback_key(key, state) {
                    if focus.paste.scroll(id, &mut session, delta) {
                        event_pointer.borrow_mut().leave();
                        frame.redraw();
                    }
                    return true;
                }
                // A registered chord no handler above took is unavailable here
                // (its command does not apply, its handler's precondition does
                // not hold): it is swallowed, never sent to the program
                // (SPEC-0002 §6.4, UNAVAILABLE_REGISTERED_CHORD_REACHES_NO_PROGRAM).
                // The history keys are the exception: in the alternate screen,
                // where `scrollback_key` declines them, Shift+Page Up and
                // Shift+Page Down are the program's (§6.4
                // `history_keys_in_the_alternate_screen`).
                let modifiers =
                    Shortcut::Meta | Shortcut::Ctrl | Shortcut::Alt | Shortcut::Shift;
                let programs_history_key = matches!(key, Key::PageUp | Key::PageDown)
                    && state & modifiers == Shortcut::Shift
                    && session.term.mode().contains(alacritty_terminal::term::TermMode::ALT_SCREEN);
                if session.user_stop_requested
                    || (shortcuts::registered(key, state) && !programs_history_key)
                {
                    return true;
                }
                if let Some(bytes) =
                    encode_terminal_key(key, state, &app::event_text(), *session.term.mode())
                {
                    if focus.paste.write_key(id, &mut session, bytes) {
                        event_pointer.borrow_mut().leave();
                        frame.redraw();
                    }
                }
                true
            }
            _ => false,
        }
    });
    Pane {
        frame,
        attention,
        session: Some(session),
        pointer,
        pointer_queue,
        kind,
        project,
        project_label,
        remote: None,
        saved_project: None,
        saved_path: None,
        checking_project: false,
        fixture_retry: None,
        title,
        dock_activity: false,
        start_dir: None,
        last_cwd: None,
    }
}

/// An operating-system error in words a reader of the sidebar can act on: no
/// error number, and the common causes named. A plant error already in words
/// (such as `plant::MISSING_SEED_MARKER`) reads as itself, lowercased to follow
/// the colon.
fn plain_records_error(error: &str) -> String {
    let lower = error.to_ascii_lowercase();
    if lower.contains("no such file") || lower.contains("not found") {
        return "its records folder was not found".to_owned();
    }
    if lower.contains("permission denied") {
        return "CYPRESS may not read it".to_owned();
    }
    let cut = error.find(" (os error").map_or(error, |at| &error[..at]);
    let cut = cut.trim().trim_end_matches('.');
    let mut chars = cut.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_lowercase().collect::<String>() + chars.as_str()
    })
}

/// The colours of a stopped pane's status text and button: from the terminal
/// palette, because the pane's surface is the terminal background, which can be
/// dark under a light interface theme (or the reverse).
#[derive(Clone, Copy, Debug, PartialEq)]
struct StoppedColours {
    text: theme::Rgb,
    muted: theme::Rgb,
    button: theme::Rgb,
    button_hover: theme::Rgb,
    button_line: theme::Rgb,
}

fn stopped_colours(palette: &crate::terminal_palette::TerminalPalette) -> StoppedColours {
    use crate::terminal_palette::contrast;
    let bg = palette.background;
    // The ink is the terminal's own foreground while it reads on the background
    // (7:1); a custom foreground that does not falls back to black or white,
    // whichever reads better. Nothing here comes from the interface theme.
    let ink = {
        let best = [palette.foreground, (0, 0, 0), (255, 255, 255)]
            .into_iter()
            .fold(palette.foreground, |best, candidate| {
                if contrast(candidate, bg) > contrast(best, bg) {
                    candidate
                } else {
                    best
                }
            });
        if contrast(palette.foreground, bg) >= 7.0 {
            palette.foreground
        } else {
            best
        }
    };
    // `amount` of the way from one colour to another, in sixteenths.
    let toward = |from: theme::Rgb, to: theme::Rgb, amount: u16| -> theme::Rgb {
        let channel =
            |a: u8, b: u8| ((u16::from(a) * (16 - amount) + u16::from(b) * amount + 8) / 16) as u8;
        (
            channel(from.0, to.0),
            channel(from.1, to.1),
            channel(from.2, to.2),
        )
    };
    // Muted text: as far toward the background as still reads at 4.5:1.
    let muted = (1..=6)
        .rev()
        .map(|amount| toward(ink, bg, amount))
        .find(|colour| contrast(*colour, bg) >= 4.5)
        .unwrap_or(ink);
    // A button fill that keeps the label (the ink) at 4.5:1 or better: the
    // wanted step toward the ink, reduced as far as it takes (to the background
    // itself, where the outline alone carries the button).
    let fill = |wanted: u16| {
        (0..=wanted)
            .rev()
            .map(|amount| toward(bg, ink, amount))
            .find(|colour| contrast(ink, *colour) >= 4.5)
            .unwrap_or(bg)
    };
    // The outline is a non-text mark: at least 3:1 against the body.
    let line = (1..=16)
        .map(|amount| toward(bg, ink, amount))
        .find(|colour| contrast(*colour, bg) >= 3.0)
        .unwrap_or(ink);
    StoppedColours {
        text: ink,
        muted,
        button: fill(2),
        button_hover: fill(3),
        button_line: line,
    }
}

/// Horizontal padding between a stopped pane's edge and its status text.
const STOPPED_TEXT_PAD: i32 = 16;
/// Below this inner width the long "Stopped · Start console to ..." hint is cut
/// to "Stopped": the button already says how to start.
const STOPPED_SHORT_BELOW: i32 = 200;
const STOPPED_HINT: &str = "Stopped · Start console to open a terminal";

/// The status text of a stopped pane as the lines to draw: every line measures at
/// most `width`. A narrow pane shows only "Stopped" for the long hint, words wrap
/// at spaces, and a single word wider than the width is cut with an ellipsis.
fn stopped_label_lines(status: &str, width: i32, measure: impl Fn(&str) -> i32) -> Vec<String> {
    let status = if status == STOPPED_HINT && width + 2 * STOPPED_TEXT_PAD < STOPPED_SHORT_BELOW {
        "Stopped"
    } else {
        status
    };
    let mut lines: Vec<String> = Vec::new();
    for word in status.split_whitespace() {
        let mut word = word.to_owned();
        if measure(&word) > width {
            while word.chars().count() > 1 && measure(&format!("{word}…")) > width {
                word.pop();
            }
            word.push('…');
        }
        match lines.last_mut() {
            Some(last) if measure(&format!("{last} {word}")) <= width => {
                last.push(' ');
                last.push_str(&word);
            }
            _ => lines.push(word),
        }
    }
    lines.truncate(4);
    lines
}

/// Where a stopped pane's "Start console" button sits, centred in the lower part
/// of the card: (x, y, width, height) in window coordinates.
fn stopped_start_button(bounds: &Bounds) -> (i32, i32, i32, i32) {
    let (w, h) = (150.min(bounds.w - 8).max(0), 34);
    let y = bounds.y + viewport_top() + (bounds.h - viewport_top()) / 2 + 12;
    (bounds.x + (bounds.w - w) / 2, y, w, h)
}

fn stopped_pane(
    id: ConsoleId,
    project: Option<ProjectId>,
    title: String,
    focus: Rc<Focus>,
    pane_actions: app::Sender<Action>,
    routes: ChordRoutes,
) -> Pane {
    let palette = theme::selected();
    let mut frame = Frame::default();
    palette.style_frame(&mut frame, theme::Role::TerminalBackground, 14);
    // The label only stores the status text the draw callback reads; FLTK must
    // never paint it itself.
    frame.set_label_type(fltk::enums::LabelType::None);
    let draw_focus = focus.clone();
    let draw_title = title.clone();
    let project_label = Rc::new(RefCell::new(PaneProjectLabel::default()));
    let draw_project = project_label.clone();
    // A stopped or restored pane has the same header buttons as a live one: its
    // "more" menu is where Start (or Retry) and Close live, so without them
    // nothing could start it.
    let header_hover = Rc::new(Cell::new(None::<HeaderButton>));
    let header_pressed = Rc::new(Cell::new(None::<HeaderButton>));
    let draw_header_hover = header_hover.clone();
    let draw_header_pressed = header_pressed.clone();
    let header_ink = Rc::new(Cell::new(0));
    let draw_header_ink = header_ink.clone();
    let header_pointer = pane_menu::HeaderPointer {
        hover: header_hover,
        pressed: header_pressed,
        ink: header_ink,
        grab: Rc::default(),
        rename: Rc::default(),
    };
    // The "Start console" action drawn under the status text, so a stopped pane
    // offers its way back without opening the "more" menu.
    let start_hover = Rc::new(Cell::new(false));
    let draw_start_hover = start_hover.clone();
    frame.draw(move |frame| {
        let bounds = Bounds::of(frame);
        let selected = draw_focus.selected.get() == Some(id);
        let label = draw_project.borrow();
        draw_console_header(
            bounds,
            &HeaderView {
                title: &draw_title,
                project: &label.name,
                custom: &label.custom,
                plain: label.plain,
                editing: label.editing,
                status: "",
                harness: "",
                selected,
                running: false,
                placeholder: true,
                input: false,
                asking: false,
                buttons: true,
                hover: draw_header_hover.get(),
                pressed: draw_header_pressed.get(),
                ink: Some(&draw_header_ink),
            },
        );
        drop(label);
        let label = frame.label();
        let status = label
            .split_once("\n\n")
            .map_or(label.as_str(), |(_, status)| status);
        let inset = 12;
        // The pane's surface is the terminal's, which can be dark under a light
        // interface: its text and button come from the terminal palette.
        let colours = stopped_colours(&crate::terminal_palette::current());
        draw::set_draw_color(theme::color(colours.muted));
        draw::set_font(theme::UI_FONT, 13);
        let (button_x, button_y, button_w, button_h) = stopped_start_button(&bounds);
        let text_w = (bounds.w - 2 * STOPPED_TEXT_PAD).max(0);
        let lines = stopped_label_lines(status, text_w, |text| draw::measure(text, false).0);
        let line_h = draw::height().max(14);
        let bottom = button_y - 6;
        let top = bounds.y + viewport_top();
        // Clipped to the frame, so no text can land in a neighbour's gutter.
        draw::push_clip(bounds.x, top, bounds.w, (bottom - top).max(0));
        for (index, line) in lines.iter().rev().enumerate() {
            let y = bottom - (index as i32 + 1) * line_h;
            draw::draw_text2(
                line,
                bounds.x + STOPPED_TEXT_PAD,
                y,
                text_w,
                line_h,
                Align::Center | Align::Clip,
            );
        }
        draw::pop_clip();
        // A folder that is gone cannot be started; the button leads to Projects,
        // where Relocate is, instead.
        let gone = status.contains("unavailable");
        let hot = draw_start_hover.get();
        draw::set_draw_color(theme::color(if hot { colours.button_hover } else { colours.button }));
        draw::draw_rounded_rectf(button_x, button_y, button_w, button_h, 6);
        draw::set_draw_color(theme::color(colours.button_line));
        draw::draw_rounded_rect(button_x, button_y, button_w, button_h, 6);
        draw::set_font(theme::UI_FONT, 13);
        draw::set_draw_color(theme::color(colours.text));
        draw::draw_text2(
            if gone { "Locate folder" } else { "Start console" },
            button_x,
            button_y,
            button_w,
            button_h,
            Align::Center,
        );
    });
    frame.handle(move |frame, event| {
        if pane_drag::swallow_key(&focus.pane_drag, event) {
            return true;
        }
        if let Some(handled) = pane_menu::header_event(
            frame,
            event,
            id,
            &focus,
            &header_pointer,
            || 0,
            pane_actions,
            pane_actions,
        ) {
            return handled;
        }
        if matches!(event, Event::Enter | Event::Move | Event::Leave | Event::Push) {
            let (bx, by, bw, bh) = stopped_start_button(&Bounds::of(frame));
            let (px, py) = (app::event_x(), app::event_y());
            let gone = frame.label().contains("unavailable");
            let inside = event != Event::Leave
                && px >= bx
                && px < bx + bw
                && py >= by
                && py < by + bh;
            if start_hover.replace(inside) != inside {
                frame.redraw();
            }
            if inside && event == Event::Push {
                let _ = focus_pane(frame, id, &focus, false);
                // The button opens another surface over the pane, which would
                // swallow the Leave: drop the hover now.
                start_hover.set(false);
                frame.redraw();
                if gone {
                    pane_actions.send(Action::LocateFolder(id));
                } else if focus.observe_window() {
                    pane_actions.send(Action::StartExisting(FocusStamp {
                        console: id,
                        ownership_epoch: focus.ownership.epoch(),
                    }));
                }
                return true;
            }
        }
        match event {
        Event::Push => {
            let focused = focus_pane(frame, id, &focus, false);
            if focused {
                focus.note_terminal_click();
            }
            focused
        }
        Event::Focus => true,
        Event::KeyDown if focus.selected.get() == Some(id) && !shortcuts::recording() => {
            // The same table as a running pane (SPEC-0002 §6.4
            // `stopped_pane_rule`): a command, a built-in that needs no
            // program, or for one that needs one a notice saying why it did
            // nothing. A built-in this window lacks for another reason (no
            // review, no reader, no inspector) is swallowed silently, as on a
            // running pane: the notice would state a false why.
            let key = app::event_key();
            let state = app::event_state();
            if let Some(command) = PaneCommand::from_shortcut(
                key,
                state,
                focus.arrangement_enabled,
                focus.arranging.get(),
            )
            .filter(|command| command.available(&focus))
            {
                command.queue(&focus, pane_actions, true);
                return true;
            }
            if panel_chord(key, state, id, project, &focus, routes) {
                return true;
            }
            if let Some(builtin) = shortcuts::builtin_row(key, state) {
                let needs_session = match builtin.id {
                    "terminal.find" | "clipboard.copy" | "clipboard.paste"
                    | "terminal.history-up" | "terminal.history-down" => true,
                    "terminal.review" => routes.review,
                    "panel.references" => routes.reader.is_some(),
                    _ => false,
                };
                if needs_session {
                    routes.workspace.send(Action::ConsoleNotice(format!(
                        "{} needs a running console: start this one first",
                        builtin.label
                    )));
                }
                return true;
            }
            false
        }
        Event::Unfocus | Event::Hide => {
            if focus.input.get() == Some(id) {
                focus.set_input(None);
            }
            event == Event::Unfocus
        }
        _ => false,
        }
    });
    let mut pane = Pane {
        frame,
        attention: Rc::new(Cell::new(terminal_attention::Attention::default())),
        session: None,
        pointer: Rc::new(RefCell::new(Pointer::default())),
        pointer_queue: Rc::new(PointerQueue::default()),
        kind: PaneKind::Project,
        project,
        project_label,
        remote: None,
        saved_project: None,
        saved_path: None,
        checking_project: false,
        fixture_retry: None,
        title,
        dock_activity: false,
        start_dir: None,
        last_cwd: None,
    };
    pane.redraw_stopped();
    pane
}

fn identify_stopped_project(
    panes: &mut HashMap<ConsoleId, Pane>,
    identity: registration::SavedIdentity,
    resolved: Option<usize>,
    saved_path: Option<&Path>,
) {
    for pane in panes
        .values_mut()
        .filter(|pane| pane.saved_project == Some(identity))
    {
        pane.checking_project = false;
        if let Some(index) = resolved {
            pane.project = Some(ProjectId::Registered(index));
        } else if let Some(path) = saved_path {
            pane.saved_path = Some(path.to_owned());
            // The header name is worked out again from the path.
            pane.project_label.borrow_mut().name.clear();
        }
        pane.redraw_stopped();
    }
}

/// The registered project folder a console belongs to, as (project, folder).
/// `None` for a plain terminal, a console whose project was not verified, and a
/// project that is no longer registered.
fn selected_project_folder(pane: &Pane, registry: &registration::Registry) -> Option<(usize, PathBuf)> {
    match (pane.kind, pane.project) {
        (PaneKind::Project, Some(ProjectId::Registered(id))) => {
            registry.get(id).map(|entry| (id, entry.path.clone()))
        }
        _ => None,
    }
}

/// The top bar's counter: how many plants the running consoles belong to, and
/// how many consoles run. A stopped pane is not a console yet (it is a place to
/// start one), and a plain terminal is a console but is in no plant.
fn console_counts<'a>(panes: impl Iterator<Item = &'a Pane>) -> (usize, usize) {
    count_consoles(
        panes
            .filter(|pane| pane.is_running())
            .map(|pane| (pane.kind, pane.project)),
    )
}

fn count_consoles(panes: impl Iterator<Item = (PaneKind, Option<ProjectId>)>) -> (usize, usize) {
    let mut plants: Vec<ProjectId> = Vec::new();
    let mut consoles = 0;
    for (kind, project) in panes {
        consoles += 1;
        if let Some(project) = project.filter(|_| kind == PaneKind::Project) {
            if !plants.contains(&project) {
                plants.push(project);
            }
        }
    }
    (plants.len(), consoles)
}

/// What a pane saves into the layout: a plain terminal as such, a project
/// console with the project's identity (the stored one when the project is not
/// registered in this session).
fn saved_console(pane: Option<&Pane>, registry: &registration::Registry) -> registration::SavedConsole {
    let Some(pane) = pane else {
        return registration::SavedConsole::Project(None);
    };
    if let Some(remote) = &pane.remote {
        return registration::SavedConsole::Ssh(remote.snapshot.clone());
    }
    if pane.kind == PaneKind::Terminal {
        return registration::SavedConsole::Terminal;
    }
    registration::SavedConsole::Project(match pane.project {
        Some(ProjectId::Registered(index)) => registry
            .get(index)
            .and_then(|project| project.persistent_identity().ok())
            .or(pane.saved_project),
        _ => pane.saved_project,
    })
}

/// Remove a console's pane, by any path: the Workspace selection forgets text
/// selected in it (SPEC-0002 CLOSING_THE_PANE_FORGETS_ITS_SELECTION_FOR_MIDDLE_CLICK).
fn remove_pane(
    focus: &Focus,
    panes: &mut HashMap<ConsoleId, Pane>,
    id: ConsoleId,
) -> Option<Pane> {
    focus.paste.forget_selection(id);
    panes.remove(&id)
}

fn clear_console_input(focus: &Focus, panes: &mut HashMap<ConsoleId, Pane>) {
    if let Some(id) = focus.input.get() {
        if let Some(pane) = panes.get_mut(&id) {
            pane.pointer_queue.reset();
            if let Some(session) = &pane.session {
                if focus.paste.finish_pointer(
                    id,
                    &mut session.borrow_mut(),
                    &mut pane.pointer.borrow_mut(),
                ) {
                    pane.frame.redraw();
                }
            }
        }
    }
    focus.clear_input();
}

/// A drag may land on this pane: a terminal with a running session, no panel
/// or dialog over it, and nothing holding input.
fn drop_accepts(
    frame: &Frame,
    id: ConsoleId,
    focus: &Focus,
    session: &std::rc::Weak<RefCell<Session>>,
) -> bool {
    !crate::terminal_drop::panel_open()
        && focus.launch.get().is_none()
        && !focus.confirming_dialog.get()
        && !focus.reader_blocks_input.get()
        && !focus.review_blocks_input.get()
        && !focus.review_intent_blocks_input()
        && !focus.find_blocks_new_input(id)
        && !focus.ownership.blocks_input()
        && frame.visible_r()
        && frame.active_r()
        && session.upgrade().is_some_and(|session| {
            session.try_borrow().is_ok_and(|session| terminal_menu::can_paste(&session))
        })
}

/// The window-level overlay `widget` sits in: a panel or a name editor, which
/// focuses its own field when it opens. `None` inside the main layout (`main`),
/// which is no surface of its own.
fn overlay_of(widget: &impl WidgetExt, window: &Window, main: &Flex) -> Option<fltk::widget::Widget> {
    let mut widget = widget.as_base_widget();
    loop {
        let parent = widget.parent()?;
        if parent.as_widget_ptr() == window.as_widget_ptr() {
            return (widget.as_widget_ptr() != main.as_widget_ptr()).then_some(widget);
        }
        widget = parent.as_base_widget();
    }
}

/// Closes whichever of Projects, Bookmarks and Settings is open, for an action
/// that replaces it, and says whether one was.
fn close_open_panel(
    launcher: &mut Option<launcher::Launcher>,
    bookmarks: &mut Option<bookmarks::Bookmarks>,
    settings: &mut Option<settings::Settings>,
) -> bool {
    let mut closed = false;
    if let Some(panel) = launcher.as_mut().filter(|panel| panel.is_open()) {
        panel.close();
        closed = true;
    }
    if let Some(panel) = bookmarks.as_mut().filter(|panel| panel.is_open()) {
        panel.close();
        closed = true;
    }
    if let Some(panel) = settings.as_mut().filter(|panel| panel.is_open()) {
        panel.close();
        closed = true;
    }
    closed
}

/// Puts the keyboard back in whichever of Projects, Bookmarks and Settings is
/// open, where its opener puts it, its typed text kept.
fn refocus_open_panel(
    launcher: &mut Option<launcher::Launcher>,
    bookmarks: &mut Option<bookmarks::Bookmarks>,
    settings: &mut Option<settings::Settings>,
) {
    if let Some(panel) = launcher {
        panel.focus_search();
    }
    if let Some(panel) = bookmarks {
        panel.focus_search();
    }
    if let Some(panel) = settings {
        panel.focus_canvas();
    }
}

/// The opener of a panel or a name editor claims the keyboard for the overlay
/// that has just focused its own field.
fn claim_focused_overlay(focus: &Focus, window: &Window, main: &Flex) {
    if let Some(overlay) = app::focus().and_then(|focused| overlay_of(&focused, window, main)) {
        focus.claim(&overlay);
    }
}

fn focus_pane(frame: &mut Frame, id: ConsoleId, focus: &Focus, live: bool) -> bool {
    if focus.launch.get().is_some() || !frame.visible_r() || !frame.active_r() {
        return false;
    }
    // A press in the pane a paste question asks about is no pane change: the
    // pane stays selected and the keyboard stays on the question's focused
    // button (SPEC-0002 PASTE_QUESTION_IS_WITHDRAWN_ONLY_BY_A_PANE_CHANGE_OR_END).
    if focus.paste_asking.get() == Some(id) && focus.selected.get() == Some(id) {
        return true;
    }
    if focus.input.get().is_some_and(|active| active != id) {
        let _ = focus.clear_input();
    }
    let already_focused = focus.selected.get() == Some(id)
        && focus.input.get() == Some(id)
        && frame.has_focus();
    focus.select(id);
    let input = (frame.take_focus().is_ok() && live).then_some(id);
    focus.set_input(input);
    if !already_focused || input.is_none() {
        app::redraw();
    }
    true
}

/// The empty-workspace card's buttons in order (Open a project or Restore all,
/// New terminal, Bookmarks): the buttons `project` placed in the host, which
/// holds no other, and none while a console is shown.
fn empty_card_buttons(host: &Group) -> Vec<Button> {
    (0..host.children())
        .filter_map(|index| host.child(index))
        .filter_map(|child| Button::from_dyn_widget(&child))
        .collect()
}

/// A key on an empty-workspace card button (design leaf Part 3): Enter
/// activates it as Space and a click do, Tab and Right move to the next of the
/// card's buttons, Shift+Tab and Left to the previous, wrapping at both ends.
/// Keys with Ctrl, Alt or Meta are left to the shortcuts.
fn empty_card_key(button: &mut Button) -> bool {
    use fltk::enums::Shortcut;
    if app::event_state().intersects(Shortcut::Ctrl | Shortcut::Alt | Shortcut::Meta) {
        return false;
    }
    let step = match app::event_key() {
        Key::Enter | Key::KPEnter => {
            button.do_callback();
            return true;
        }
        Key::Tab if app::is_event_shift() => -1,
        Key::Tab | Key::Right => 1,
        Key::Left => -1,
        _ => return false,
    };
    let Some(host) = button.parent() else {
        return false;
    };
    let buttons = empty_card_buttons(&host);
    let Some(index) = buttons
        .iter()
        .position(|other| other.as_widget_ptr() == button.as_widget_ptr())
    else {
        return false;
    };
    let count = buttons.len() as i32;
    let next = (index as i32 + step).rem_euclid(count) as usize;
    let _ = buttons[next].clone().take_focus();
    true
}

fn project(
    host: &mut Group,
    layout: &Layout,
    selected: Option<ConsoleId>,
    panes: &mut HashMap<ConsoleId, Pane>,
    actions: app::Sender<Action>,
    text: TextSize,
) -> bool {
    // Minimized consoles stay in the tree but are not tiled; every one of them
    // is hidden here with the rest, and only the shown tree is placed.
    let minimized = layout.minimized().len();
    let layout = &layout.visible();
    for pane in panes.values_mut() {
        if let Some(mut parent) = pane.frame.parent() {
            parent.remove(&pane.frame);
        }
        pane.frame.hide();
    }
    host.clear();
    let bounds = Bounds::of(host);
    let Some(root) = layout.root() else {
        // The empty workspace says what to do and offers it: a card with the ways
        // to start, the Projects launcher, a plain terminal and the bookmarks.
        let all_minimized = minimized > 0;
        let (heading, hint): (&'static str, &'static str) = if all_minimized {
            (
                "All terminals are minimized",
                "Their sessions keep running. Restore one from the dock below, or all of them.",
            )
        } else {
            (
                "No consoles open",
                "Open a project folder, start a plain terminal, or reopen a bookmarked folder.",
            )
        };
        let mut empty = Frame::new(bounds.x, bounds.y, bounds.w, bounds.h, heading);
        let palette = theme::selected();
        palette.style_frame(&mut empty, theme::Role::Window, 18);
        empty.set_label_type(fltk::enums::LabelType::None);
        empty.draw(move |empty| {
            let t = theme::tokens();
            let (cx, cy) = (empty.x() + empty.w() / 2, empty.y() + empty.h() / 2);
            draw::set_draw_color(theme::color(t.window));
            draw::draw_rectf(empty.x(), empty.y(), empty.w(), empty.h());
            draw::set_font(theme::fonts::chrome_bold_font(), 18);
            draw::set_draw_color(theme::color(t.text_strong));
            draw::draw_text2(heading, cx - 240, cy - 62, 480, 28, Align::Center);
            draw::set_font(theme::fonts::chrome_font(), 13);
            draw::set_draw_color(theme::color(t.muted));
            draw::draw_text2(
                hint,
                cx - 240,
                cy - 30,
                480,
                20,
                Align::Center,
            );
        });
        host.add(&empty);
        let (cx, cy) = (bounds.x + bounds.w / 2, bounds.y + bounds.h / 2);
        let starts = [
            if all_minimized {
                ("Restore all", Action::Dock(status_bar::DockClick::RestoreAll))
            } else {
                ("Open a project", Action::OpenLauncher)
            },
            ("New terminal", Action::NewTerminal),
            ("Bookmarks", Action::OpenBookmarks),
        ];
        // Centred as a row of 150 px buttons 12 px apart.
        let row_left = cx - (starts.len() as i32 * 162 - 12) / 2;
        for (index, (label, action)) in starts.into_iter().enumerate() {
            let mut button = Button::new(row_left + index as i32 * 162, cy + 4, 150, 34, None);
            button.set_label(label);
            theme::outlined::style_default(&mut button, theme::outlined::Face::Label, theme::outlined::Backdrop::Sidebar);
            button.handle(|button, event| {
                theme::outlined::hover(button, event);
                event == Event::KeyDown && empty_card_key(button)
            });
            button.set_callback(move |_| actions.send(action.clone()));
            host.add(&button);
        }
        host.init_sizes();
        host.redraw();
        return false;
    };
    let sizes = minimums(layout, root, None, text);
    let (min_w, min_h) = sizes[&root];
    let compact = bounds.w < min_w || bounds.h < min_h;
    let visible_root = match (layout.zoomed(), compact) {
        (Some(id), _) => NodeId::Console(id),
        (None, true) => NodeId::Console(
            selected
                .or_else(|| layout.consoles().first().copied())
                .expect("a shown console"),
        ),
        (None, false) => root,
    };

    let mut pending = vec![(visible_root, host.clone(), bounds)];
    let mut tiles = Vec::new();
    while let Some((node, mut parent, bounds)) = pending.pop() {
        match node {
            NodeId::Console(id) => {
                let frame = &mut panes.get_mut(&id).expect("registered console").frame;
                bounds.apply(frame);
                parent.add(frame);
                frame.show();
            }
            NodeId::Split(id) => {
                let branch = *layout.branch(id).expect("existing split");
                let first = sizes[&branch.first];
                let second = sizes[&branch.second];
                let [a, b] = bounds.divide(branch.axis, branch.ratio, first, second);
                let mut tile = Tile::new(bounds.x, bounds.y, bounds.w, bounds.h, None);
                tile.end();
                parent.add(&tile);
                tile.set_clip_children(true);
                let group = tile.as_group().expect("tile group");
                pending.push((branch.second, group.clone(), b));
                pending.push((branch.first, group, a));
                tiles.push((tile, id, branch.axis, first, second));
            }
        }
    }

    for (mut tile, id, axis, first, second) in tiles.into_iter().rev() {
        let a = tile.child(0).expect("first tile child");
        let b = tile.child(1).expect("second tile child");
        tile.size_range_by_child(&a, first.0, first.1, 0, 0);
        tile.size_range_by_child(&b, second.0, second.1, 0, 0);
        tile.init_sizes();
        tile.set_callback(move |tile| {
            if app::callback_reason() == CallbackReason::Changed {
                if let Some(first) = tile.child(0) {
                    let ratio = match axis {
                        Axis::Vertical => first.w() as f64 / tile.w() as f64,
                        Axis::Horizontal => first.h() as f64 / tile.h() as f64,
                    };
                    actions.send(Action::Resize(id, ratio));
                }
            }
        });
    }
    host.init_sizes();
    host.redraw();
    compact
}

fn launch_console(
    layout: &mut Layout,
    projects: &SyntheticProjects,
    target: LaunchTarget,
    project: ProjectId,
    size: TerminalSize,
) -> Result<(ConsoleId, Session), Box<dyn std::error::Error>> {
    let path = projects.path(project)?;
    allocate_console(layout, target, || {
        Session::open_project_shell_sized(path, size)
    })
}

fn allocate_console(
    layout: &mut Layout,
    target: LaunchTarget,
    launch: impl FnOnce() -> Result<Session, Box<dyn std::error::Error>>,
) -> Result<(ConsoleId, Session), Box<dyn std::error::Error>> {
    let previous_zoom = layout.zoomed();
    let id = allocate_slot(layout, target).ok_or("Unable to allocate another console")?;
    match launch() {
        Ok(session) => Ok((id, session)),
        Err(error) => {
            layout.close(id);
            if let Some(id) = previous_zoom {
                layout.zoom(id);
            }
            Err(error)
        }
    }
}

fn allocate_slot(layout: &mut Layout, target: LaunchTarget) -> Option<ConsoleId> {
    match target {
        LaunchTarget::First => layout.open_first().or_else(|| {
            // Every console is minimized: the new one takes the first one's
            // place beside it and fills the work area alone.
            let all = layout.consoles();
            all.iter()
                .all(|id| layout.is_minimized(*id))
                .then(|| all.first().copied())
                .flatten()
                .and_then(|first| layout.split(first, Axis::Vertical))
                .map(|(id, _)| id)
        }),
        LaunchTarget::Existing(_) => None,
        LaunchTarget::Split { console, axis } => layout.split(console, axis).map(|(id, _)| id),
    }
}

/// Whether another console fits: all workspaces together keep the saved limit.
/// `hidden` counts the consoles of the workspaces not shown.
fn registered_console_capacity(
    layout: &Layout,
    hidden: usize,
    target: LaunchTarget,
) -> Result<(), String> {
    if matches!(target, LaunchTarget::Existing(_))
        || layout.consoles().len() + hidden < registration::MAX_SAVED_CONSOLES
    {
        return Ok(());
    }
    Err(format!(
        "{} console panes maximum. Close a pane before adding another.",
        registration::MAX_SAVED_CONSOLES
    ))
}

fn console_capacity_fixture() {
    let mut layout = Layout::default();
    let first = layout.open_first().unwrap();
    let split = LaunchTarget::Split {
        console: first,
        axis: Axis::Vertical,
    };
    for _ in 1..registration::MAX_SAVED_CONSOLES - 1 {
        assert!(registered_console_capacity(&layout, 0, split).is_ok());
        allocate_slot(&mut layout, split).unwrap();
    }
    assert!(registered_console_capacity(&layout, 0, split).is_ok());
    let last = allocate_slot(&mut layout, split).unwrap();
    assert!(registered_console_capacity(&layout, 0, LaunchTarget::Existing(first)).is_ok());
    registration::Form::capacity_fixture(&registered_console_capacity(&layout, 0, split).unwrap_err());
    assert_eq!(layout.consoles().len(), registration::MAX_SAVED_CONSOLES);
    layout.close(last).unwrap();
    assert!(registered_console_capacity(&layout, 0, split).is_ok());
}

fn pty_admission_fixture() -> Result<(), Box<dyn std::error::Error>> {
    let budget = crate::terminal_admission::Budget::new(1);
    registration::Form::capacity_fixture(crate::terminal_admission::CAPACITY_NOTICE);
    let projects = SyntheticProjects::create()?;
    let mut registry = registration::Registry::default();
    let (project, _) = registry.register(projects.working_directory(false)?, |_, _| Ok(()))?;
    let pending = registration::Job::start(
        registry.get(project).expect("fixture registration"),
        PathBuf::from("/bin/sleep"),
        vec!["15".into()],
        TerminalSize::DEFAULT,
        budget.reserve()?,
    )?;
    assert!(budget.reserve().is_err(), "pending startup owns admission");
    pending.cancel();
    let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
    loop {
        if let Some(result) = pending.poll() {
            assert!(
                result.is_err(),
                "cancelled startup did not authorize execution"
            );
            break;
        }
        if Instant::now() >= deadline {
            return Err("Cancelled registered startup did not resolve".into());
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    while budget.reserve().is_err() {
        if Instant::now() >= deadline {
            return Err("Cancelled registered startup did not return admission".into());
        }
        std::thread::sleep(Duration::from_millis(1));
    }

    let run = |program, arguments: &[&str]| {
        let mut command = portable_pty::CommandBuilder::new(program);
        command.args(arguments);
        Session::open_command_with_admission(
            command,
            projects.working_directory(false)?,
            true,
            TerminalSize::DEFAULT,
            Some(budget.reserve()?),
        )
    };
    let launch = registration::Job::start(
        registry.get(project).expect("fixture registration"),
        PathBuf::from("/usr/bin/printf"),
        vec!["CAPACITY_FINAL\r\n".into()],
        TerminalSize::DEFAULT,
        budget.reserve()?,
    )?;
    let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
    let mut exited = loop {
        launch.approve();
        if let Some(result) = launch.poll() {
            break result?;
        }
        if Instant::now() >= deadline {
            return Err("Registered admission launch did not resolve".into());
        }
        std::thread::sleep(Duration::from_millis(1));
    };
    assert!(matches!(
        budget.reserve(),
        Err(crate::terminal_admission::CAPACITY_NOTICE)
    ));
    let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
    loop {
        exited.receive();
        if let Ok(lease) = budget.reserve() {
            assert!(exited.rows().join("").contains("CAPACITY_FINAL"));
            assert!(exited.connection_closed && exited.exit_status.is_some());
            drop(lease);
            break;
        }
        if Instant::now() >= deadline {
            return Err("Natural PTY exit did not return its admission slot".into());
        }
        std::thread::sleep(Duration::from_millis(1));
    }

    let mut closing = run("/bin/sleep", &["15"])?;
    let late_worker = closing
        .admission
        .as_ref()
        .expect("registered lease")
        .clone();
    let (closed, reader_finished) = std::sync::mpsc::sync_channel(1);
    closing.reader_finished = Some(reader_finished);
    let deadline = Instant::now() + Duration::from_millis(50);
    closing
        .begin_shutdown(deadline)
        .ok_or("Missing disposable terminal cleanup")?
        .wait(deadline);
    assert!(closing.retirement() == TerminalRetirement::Unconfirmed);
    assert!(
        budget.reserve().is_err(),
        "late worker must retain admission"
    );
    drop(closed);
    drop(late_worker);
    let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
    while budget.reserve().is_err() {
        if Instant::now() >= deadline {
            return Err("Retired PTY did not return its admission slot".into());
        }
        std::thread::sleep(Duration::from_millis(1));
    }

    // Inject the exact wait/recovery outcome used by the observer rather than
    // forcing a failure against a live PID. An unrecoverable result keeps its
    // slot even after the last resource reference has dropped.
    let budget = crate::terminal_admission::Budget::new(1);
    let recovered = budget.reserve()?;
    crate::require_child_cleanup(Ok(()), Some(&recovered))?;
    drop(recovered);
    let failed = budget.reserve()?;
    let worker = failed.clone();
    assert!(crate::require_child_cleanup::<()>(
        Err(io::Error::other("Fixture unconfirmed wait")),
        Some(&worker),
    )
    .is_err());
    worker.quarantine();
    drop(failed);
    drop(worker);
    assert!(budget.has_quarantined_slot());
    assert!(matches!(
        budget.reserve(),
        Err(crate::terminal_admission::QUARANTINED_CAPACITY_NOTICE)
    ));
    registration::Form::capacity_fixture(crate::terminal_admission::QUARANTINED_CAPACITY_NOTICE);
    Ok(())
}

fn output_turns_fixture() -> Result<(), Box<dyn std::error::Error>> {
    let window = Window::new(0, 0, 360, 160, "Output responsiveness");
    let mut select = Button::new(12, 12, 140, 32, "Select quiet pane");
    let status = Frame::new(12, 54, 336, 30, "Busy pane selected");
    window.end();
    let mut updated_status = status.clone();
    select.set_callback(move |_| updated_status.set_label("Quiet pane selected"));

    let mut layout = Layout::default();
    let busy = layout.open_first().unwrap();
    let (quiet, _) = layout.split(busy, Axis::Vertical).unwrap();
    let (hidden, _) = layout.split(quiet, Axis::Horizontal).unwrap();
    let mut turns = OutputTurns::default();
    let ready = || [hidden, busy, quiet].into_iter();
    assert_eq!(turns.next(ready(), Some(busy)), (Some(busy), true));
    select.do_callback();
    assert_eq!(status.label(), "Quiet pane selected");
    assert_eq!(turns.next(ready(), Some(quiet)), (Some(quiet), true));
    assert_eq!(turns.next(ready(), Some(quiet)), (Some(hidden), true));
    assert_eq!(turns.next(ready(), Some(quiet)), (Some(busy), true));
    assert_eq!(turns.next(std::iter::empty(), Some(quiet)), (None, false));
    assert_eq!(turns.next(ready(), Some(quiet)), (Some(quiet), true));
    assert!(!window.shown());

    // Both commands are system-shell builtins in disposable fixture sessions.
    // Saturate one reader while the other waits for a later input/event.
    let shell = |script| {
        let mut command = portable_pty::CommandBuilder::new("/bin/sh");
        command.args(["-c", script]);
        Session::open_command(command)
    };
    let mut busy_session = shell(
        "i=0; while [ \"$i\" -lt 96 ]; do printf '%8192s' ''; i=$((i + 1)); done; printf '\\r\\nBUSY_FINAL\\r\\n'",
    )?;
    let mut quiet_session = shell("IFS= read -r line; printf '\\r\\nQUIET_FINAL\\r\\n'")?;
    let deadline = Instant::now() + Duration::from_secs(5);
    while !busy_session
        .output_backpressured
        .load(std::sync::atomic::Ordering::Acquire)
    {
        if Instant::now() >= deadline {
            return Err("Busy fixture did not fill its PTY output queue".into());
        }
        std::thread::sleep(Duration::from_millis(1));
    }

    let mut turns = OutputTurns::default();
    assert_eq!(
        turns.next([busy, quiet].into_iter(), Some(busy)),
        (Some(busy), true)
    );
    busy_session.receive();
    assert!(!busy_session.rows().join("").contains("BUSY_FINAL"));
    assert!(busy_session.master.is_some());
    quiet_session.receive(); // Consume initial readiness before the later wake.
                             // Queue overflow must redraw even an idle pane with no PTY wake.
    assert!(!quiet_session.output_turn_ready(Instant::now()));
    quiet_session.focus_negotiation.note_overflow();
    assert!(quiet_session.output_turn_ready(Instant::now()));
    assert!(quiet_session.receive());
    assert_eq!(
        quiet_session.input_notice.as_deref(),
        Some(crate::FOCUS_REPORT_QUEUE_FULL)
    );
    assert!(!quiet_session.output_turn_ready(Instant::now()));
    quiet_session.write(b"continue\n")?;
    while !quiet_session.output_turn_ready(Instant::now()) {
        if Instant::now() >= deadline {
            return Err("Quiet fixture did not publish its late PTY wake".into());
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    let ready = [
        busy_session
            .output_turn_ready(Instant::now())
            .then_some(busy),
        Some(quiet),
    ];
    assert_eq!(
        turns.next(ready.into_iter().flatten(), Some(busy)).0,
        Some(quiet)
    );
    quiet_session.receive();
    assert!(!busy_session.rows().join("").contains("BUSY_FINAL"));

    loop {
        let now = Instant::now();
        let ready = [
            busy_session.output_turn_ready(now).then_some(busy),
            quiet_session.output_turn_ready(now).then_some(quiet),
        ];
        match turns.next(ready.into_iter().flatten(), Some(busy)).0 {
            Some(id) if id == busy => {
                busy_session.receive();
            }
            Some(_) => {
                quiet_session.receive();
            }
            None => std::thread::sleep(Duration::from_millis(1)),
        }
        let quiet_finished = quiet_session.rows().join("").contains("QUIET_FINAL");
        let busy_finished = busy_session.rows().join("").contains("BUSY_FINAL");
        if quiet_finished
            && busy_finished
            && quiet_session.connection_closed
            && busy_session.connection_closed
            && quiet_session.exit_status.is_some()
            && busy_session.exit_status.is_some()
        {
            assert!(busy_session.master.is_none());
            assert!(quiet_session.master.is_none());
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err("PTY output or exit did not complete through the turn scheduler".into());
        }
    }
}

#[derive(Default)]
struct OutputTurns {
    last: Option<ConsoleId>,
}

impl OutputTurns {
    fn next(
        &mut self,
        ready: impl Iterator<Item = ConsoleId>,
        selected: Option<ConsoleId>,
    ) -> (Option<ConsoleId>, bool) {
        let mut multiple = false;
        let mut seen = false;
        let next = ready
            .inspect(|_| {
                multiple |= seen;
                seen = true;
            })
            .min_by_key(|id| {
                (
                    self.last.is_some_and(|last| *id <= last),
                    self.last.is_none() && Some(*id) != selected,
                    *id,
                )
            });
        self.last = next;
        (next, multiple)
    }
}

/// Keep the earliest deadline across panes. Rebuild it on every pass so
/// cancelled paints do not leave a timer behind or delay a faster pane.
fn redraw_deadline(current: Option<Instant>, now: Instant, wait: Duration) -> Option<Instant> {
    let next = now.checked_add(wait).unwrap_or(now);
    Some(current.map_or(next, |old| old.min(next)))
}

/// One pass of the `--bench` driver (see bench.rs): launch the next pane,
/// scroll, resize, send a latency probe or finish. No borrow outlives a call.
fn bench_step(
    driver: &mut crate::bench::Driver,
    slots: &mut Vec<ConsoleId>,
    panes: &mut HashMap<ConsoleId, Pane>,
    focus: &Focus,
    send: &app::Sender<Action>,
    window: &mut Window,
) {
    use crate::bench::Step;
    let mut fresh: Vec<ConsoleId> = panes.keys().copied().filter(|id| !slots.contains(id)).collect();
    fresh.sort();
    slots.extend(fresh);
    let (screen_w, screen_h) = app::screen_size();
    driver.set_screen(
        (screen_w as i32, screen_h as i32),
        (window.w(), window.h()),
    );
    match driver.step(slots.len()) {
        Step::Wait => {}
        Step::Launch(slot) => {
            if slots.is_empty() {
                window.resize(0, 0, screen_w as i32, screen_h as i32 - 40);
            }
            let target = match slot.parent {
                None => LaunchTarget::First,
                Some(parent) => LaunchTarget::Split {
                    console: slots[parent],
                    axis: slot.axis,
                },
            };
            focus.launch.set(Some(target));
            send.send(Action::Launch(ProjectId::Alpha));
        }
        Step::Scroll(lines) => {
            for pane in panes.values_mut() {
                if let Some(session) = &pane.session {
                    session
                        .borrow_mut()
                        .term
                        .scroll_display(alacritty_terminal::grid::Scroll::Delta(lines));
                    request_grid_repaint(
                        &mut pane.frame,
                        &mut session.borrow_mut(),
                        pane.attention.get(),
                    );
                }
            }
        }
        Step::Resize(width, height) => {
            let (x, y) = (window.x(), window.y());
            window.resize(x, y, width.max(730), height.max(400));
        }
        Step::Probe => {
            let wrote = slots
                .first()
                .and_then(|id| panes.get(id))
                .and_then(|pane| pane.session.as_ref())
                .is_some_and(|session| session.borrow_mut().write(b"x").is_ok());
            if !wrote {
                driver.probe_failed();
            }
        }
        Step::ClearHistory => {
            for pane in panes.values() {
                if let Some(session) = &pane.session {
                    scrollback::clear(&mut session.borrow_mut().term);
                }
            }
        }
        Step::Unfocus => {
            // Another application's window takes the keyboard: the
            // compositor's own focus change, not a synthetic event.
            crate::bench::open_decoy();
        }
        Step::MinimizeAll => {
            for &id in slots.iter() {
                send.send(Action::FocusPane(id));
                send.send(Action::Minimize);
            }
        }
        Step::OpenDocument => {
            if let Some(stamp) = slots.first().and_then(|&id| focus.gate_reader(id)) {
                send.send(Action::Reader(
                    Some(stamp),
                    None,
                    None,
                    reader::Event::Open("ADR-001".into()),
                ));
            }
        }
        Step::Finish => {
            let size = (window.w(), window.h());
            driver.report(size, || repaint_check(panes, window));
            window.hide();
        }
    }
}

/// The benchmark's last word on partial repaint, in the real window: bring
/// every pane's owed rows up to date as a held repaint would, capture the
/// window, repaint every pane in full, capture again, and count the pixels
/// that differ (None when the window cannot be read). Nothing is parsed in
/// between, so any difference is a row the partial repaint left stale.
fn repaint_check(panes: &mut HashMap<ConsoleId, Pane>, window: &mut Window) -> Option<usize> {
    let mut capture = |window: &mut Window| {
        pooled(app::flush);
        window.make_current();
        fltk::draw::capture_window(window).ok().map(|image| image.to_rgb_data())
    };
    for pane in panes.values_mut().filter(|pane| pane.frame.visible_r()) {
        if let Some(session) = pane.session.clone() {
            request_grid_repaint(&mut pane.frame, &mut session.borrow_mut(), pane.attention.get());
        }
    }
    let partial = capture(window)?;
    for pane in panes.values_mut() {
        pane.frame.redraw();
    }
    let full = capture(window)?;
    let differ = partial
        .chunks_exact(3)
        .zip(full.chunks_exact(3))
        .filter(|(a, b)| a != b)
        .count();
    Some(differ + partial.len().abs_diff(full.len()) / 3)
}

pub(crate) fn run(
    app: app::App,
    enable_accessibility: bool,
    allow_trials: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Taken before any console starts, so no program inherits the variable.
    #[cfg(feature = "geometry-dump")]
    let geometry_dump = geometry_dump::Dumper::from_env();
    let enabled = |variable| allow_trials && std::env::var(variable).as_deref() == Ok("1");
    if enabled("CYPRESS_DYNAMIC_TERMINAL_STYLE_FIXTURE") {
        crate::render::offscreen_font_style_fixture()?;
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_FAST_PAINT_FIXTURE") {
        crate::render::offscreen_fast_paint_fixture()?;
        pane_header::offscreen_header_fixture()?;
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_POINTER_VIEWPORT_FIXTURE") {
        crate::terminal_pointer::offscreen_viewport_fixture();
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_SYNC_PAINT_FIXTURE") {
        crate::render::sync_paint_fixture()?;
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_RETURN_LIVE_FIXTURE") {
        scrollback::return_live_fixture()?;
        println!("Offscreen terminal return-to-live fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_RESIZE_RECOVERY_FIXTURE") {
        scrollback::resize_recovery_fixture()?;
        println!("Offscreen terminal resize recovery fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_PTY_ADMISSION_FIXTURE") {
        pty_admission_fixture()?;
        println!("Offscreen terminal PTY admission fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_REFERENCE_ROW_FIXTURE") {
        crate::hit_test::offscreen_pointer_fixture();
        println!("Offscreen terminal reference row fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_INPUT_BACKPRESSURE_FIXTURE") {
        stop_terminal::input_backpressure_fixture()?;
        println!("Offscreen terminal input backpressure fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_CLEAR_HISTORY_FIXTURE") {
        scrollback::clear_history_fixture()?;
        println!("Offscreen clear scrollback fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_EXIT_OUTPUT_FIXTURE") {
        stop_terminal::exit_output_fixture()?;
        println!("Offscreen terminal exit output fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_STOP_OUTPUT_FIXTURE") {
        stop_terminal::output_fixture()?;
        println!("Offscreen Stop output fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_CONSOLE_CAPACITY_FIXTURE") {
        console_capacity_fixture();
        println!("Offscreen console capacity fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_OUTPUT_TURNS_FIXTURE") {
        output_turns_fixture()?;
        println!("Offscreen terminal output responsiveness fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_RESUME_LAYOUT_FIXTURE") {
        inspector::resume_layout_fixture();
        println!("Offscreen Resume Reader fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_EVIDENCE_RECORDS_LAYOUT_FIXTURE") {
        inspector::evidence_records_layout_fixture();
        println!("Offscreen evidence records fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_CYCLE_READINESS_LAYOUT_FIXTURE") {
        inspector::cycle_readiness_layout_fixture();
        println!("Offscreen cycle readiness fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_RECORDED_BATCH_LAYOUT_FIXTURE") {
        inspector::recorded_batch_layout_fixture();
        println!("Offscreen recorded batch rows fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_PLAN_ISSUES_LAYOUT_FIXTURE") {
        inspector::plan_issues_layout_fixture();
        println!("Offscreen plan risks and questions fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_PLAN_DECISIONS_LAYOUT_FIXTURE") {
        inspector::plan_decisions_layout_fixture();
        println!("Offscreen plan decisions fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_PLAN_DESIGN_LAYOUT_FIXTURE") {
        inspector::plan_design_layout_fixture();
        println!("Offscreen plan design fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_PLAN_HANDOFF_LAYOUT_FIXTURE") {
        inspector::plan_handoff_layout_fixture();
        println!("Offscreen plan handoff fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_SPEC_VALUES_LAYOUT_FIXTURE") {
        inspector::spec_values_layout_fixture();
        println!("Offscreen specification values fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_SPEC_CRITERIA_LAYOUT_FIXTURE") {
        inspector::spec_criteria_layout_fixture();
        println!("Offscreen specification criteria fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_SPEC_RELATED_LAYOUT_FIXTURE") {
        inspector::spec_related_layout_fixture();
        println!("Offscreen specification related-records fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_CONTRACT_MAPPINGS_LAYOUT_FIXTURE") {
        inspector::contract_mappings_layout_fixture();
        println!("Offscreen contract mappings fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_SPEC_CONTRACTS_LAYOUT_FIXTURE") {
        inspector::spec_contracts_layout_fixture();
        println!("Offscreen specification contracts fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_DOCUMENT_STRUCTURE_LAYOUT_FIXTURE") {
        inspector::document_structure_layout_fixture();
        println!("Offscreen API, architecture, data, and evaluation structure fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_VERIFICATION_RECORDS_LAYOUT_FIXTURE") {
        inspector::verification_records_layout_fixture();
        println!("Offscreen verification records fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_VERIFICATION_GATES_LAYOUT_FIXTURE") {
        inspector::verification_gates_layout_fixture();
        println!("Offscreen verification gates fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_SESSION_HANDOFF_LAYOUT_FIXTURE") {
        inspector::session_handoff_layout_fixture();
        println!("Offscreen session handoff fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_DECISION_REFS_LAYOUT_FIXTURE") {
        inspector::decision_refs_layout_fixture();
        println!("Offscreen decision references fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_PLAN_ROWS_LAYOUT_FIXTURE") {
        inspector::plan_rows_layout_fixture();
        println!("Offscreen authored plan rows fixture passed");
        return Ok(());
    }
    if enabled("CYPRESS_DYNAMIC_SEARCH_SCOPE_LAYOUT_FIXTURE") {
        inspector::search_scope_layout_fixture();
        println!("Offscreen Search in fixture passed");
        return Ok(());
    }
    let scrollback_fixture = enabled("CYPRESS_DYNAMIC_SCROLLBACK_FIXTURE");
    let fixture_inspector = enabled("CYPRESS_DYNAMIC_INSPECTOR_FIXTURE");
    let real_inspector = enabled("CYPRESS_DYNAMIC_READONLY_INSPECTOR");
    let read_only_requested = enabled(reader::READ_ONLY_ENV);
    let inspector_enabled = fixture_inspector || real_inspector;
    if fixture_inspector && read_only_requested {
        return Err("The inspector fixture uses synthetic projects".into());
    }
    if real_inspector && !read_only_requested {
        return Err("The read-only inspector requires the read-only reader".into());
    }
    let stopped_fixture = allow_trials
        && std::env::var("CYPRESS_DYNAMIC_REGISTRATION_FIXTURE").as_deref() == Ok("stopped");
    let retry_fixture = allow_trials
        && std::env::var("CYPRESS_DYNAMIC_REGISTRATION_FIXTURE").as_deref() == Ok("retry");
    let arrange_fixture = allow_trials
        && std::env::var("CYPRESS_DYNAMIC_REGISTRATION_FIXTURE").as_deref() == Ok("arrange");
    let registration_fixture = stopped_fixture
        || retry_fixture
        || arrange_fixture
        || enabled("CYPRESS_DYNAMIC_REGISTRATION_FIXTURE");
    let reader_backend = if allow_trials {
        reader::Backend::configured()?
    } else {
        None
    };
    let read_only_reader = reader_backend
        .as_ref()
        .is_some_and(reader::Backend::is_real);
    let trial_projects = reader_backend.is_some() || inspector_enabled;
    let registered_mode = !trial_projects && !registration_fixture;
    #[cfg(feature = "plant-link-check")]
    let reader_backend = reader_backend.or_else(|| {
        registered_mode.then(|| reader::Backend::ReadOnly(crate::link_demo::LinkDemo::new([])))
    });
    let reader_enabled = reader_backend.is_some();
    let inspector_enabled =
        inspector_enabled || (registered_mode && cfg!(feature = "plant-link-check"));
    let document_reader = read_only_reader || registered_mode;
    let review_enabled = enable_accessibility;
    let arrangement_enabled = registered_mode || arrange_fixture;
    if trial_projects && registration_fixture {
        return Err(
            "The registration fixture is separate from the reader and inspector trials".into(),
        );
    }
    let projects = trial_projects.then(SyntheticProjects::create).transpose()?;
    let mut registry = registration::Registry::default();
    #[cfg(feature = "plant-link-check")]
    let mut metadata = registration::plant_loader::Loader::default();
    #[cfg(all(feature = "plant-link-check", any(target_os = "macos", target_os = "linux", windows)))]
    let mut project_watch = registered_mode
        .then(project_sync::Sync::new)
        .and_then(|watch| {
            watch
                .map_err(|error| eprintln!("Live project notices unavailable: {error}"))
                .ok()
        });
    #[cfg(all(feature = "plant-link-check", any(target_os = "macos", target_os = "linux", windows)))]
    #[allow(unused_mut)]
    let mut plant_revision = 0_u64;
    let palette = theme::selected();
    let mut layout = Layout::default();
    // The window's other workspaces wait here; `layout` is always the shown
    // one's, so every pane command keeps working on it unchanged. All panes of
    // all workspaces stay in `panes`, keep running and keep their output parsed
    // (see `workspace_switch`).
    let mut workspaces = Workspaces::default();
    let focus = Rc::new(Focus {
        arrangement_enabled,
        ..Focus::default()
    });
    let (send, receive) = app::channel::<Action>();

    let mut window = Window::default()
        .with_size(DEFAULT_WINDOW_SIZE.0, DEFAULT_WINDOW_SIZE.1)
        .with_label(if allow_trials {
            "CYPRESS dynamic terminal experiment"
        } else {
            "CYPRESS Workspace"
        });
    palette.style_window(&mut window);
    // The taskbar icon: Wayland takes it from the desktop entry named by this
    // application id (packaging/linux); X11 and Windows take the image.
    window.set_xclass(crate::app_icon::APP_ID);
    if let Ok(icon) = fltk::image::RgbImage::new(&crate::app_icon::rgba(64), 64, 64, fltk::enums::ColorDepth::Rgba8) {
        window.set_icon(Some(icon));
    }
    #[cfg(target_os = "macos")]
    crate::app_icon::set_dock_icon();
    // `root` pins the status bar to the bottom whatever `outer` shows: while the
    // launch form is open the console row is hidden and nothing in `outer` is
    // flexible, which would otherwise lift the bar to sit under the form.
    let mut root = Flex::default_fill().column();
    let mut outer = Flex::default().column();
    // The reference's top bar is the first child of `outer`. The toolbar row it
    // replaced is gone: New console is the bar's "+", Next console, Arrange and
    // Terminal references are its overflow menu, Split and Zoom are in each pane
    // header, and Hide sidebar is the bar's left-sidebar toggle.
    let mut top_bar = top_bar::TopBar::new(inspector_enabled);
    outer.fixed(&top_bar.widget, top_bar::TOP_BAR_HEIGHT);

    let mut arrange = Arrange::new(&focus, send);
    outer.fixed(&arrange.panel, ARRANGE_HEIGHT);

    let mut chooser = Flex::default().row();
    chooser.set_frame(FrameType::FlatBox);
    chooser.set_color(theme::Role::Header.color());
    chooser.set_margin(CHROME_INSET);
    chooser.set_pad(CHROME_GAP);
    let mut cancel = Button::default().with_label("Cancel");
    let mut alpha = Button::default().with_label(ProjectId::Alpha.label());
    let mut beta = Button::default().with_label(ProjectId::Beta.label());
    let mut prompt = Frame::default().with_label("Choose a project for the new disposable shell");
    if let Some(backend) = reader_backend.as_ref().filter(|_| read_only_reader) {
        let alpha_label = backend.project_label(ProjectId::Alpha);
        let beta_label = backend.project_label(ProjectId::Beta);
        alpha.set_tooltip(alpha_label);
        beta.set_tooltip(beta_label);
        prompt.set_label(&format!(
            "Read-only plants · Alpha: {alpha_label} · Beta: {beta_label} · Shells use temporary directories"
        ));
    }
    palette.style_frame(&mut prompt, theme::Role::Header, 12);
    prompt.set_align(Align::Inside | Align::Left | Align::Wrap);
    for button in [&mut cancel, &mut alpha, &mut beta] {
        palette.style_button(button);
    }
    chooser.fixed(&cancel, 111);
    chooser.fixed(&alpha, 143);
    chooser.fixed(&beta, 143);
    cancel.emit(send, Action::CancelLaunch);
    alpha.emit(send, Action::Launch(ProjectId::Alpha));
    beta.emit(send, Action::Launch(ProjectId::Beta));
    chooser.end();
    chooser.hide();

    let mut registration = (!trial_projects).then(|| registration::Form::new(send, focus.clone()));
    let mut preferences = registration::Writes::default();
    let mut preference_request = 0_u64;
    let mut skipped_restores = 0_usize;
    let mut restore = if registered_mode {
        let form = registration
            .as_mut()
            .expect("registered mode has launch form");
        match registration::start_restore() {
            Ok(restore) => {
                form.set_feedback("Checking saved project folders…");
                Some(restore)
            }
            Err(error) => {
                form.set_feedback(&format!("Workspace preferences unavailable: {error}"));
                preferences.unavailable();
                None
            }
        }
    } else {
        None
    };
    let mut work = Flex::default().row();
    // The inspector sits flush against its one edge line; the spacing around the
    // consoles comes from the host and the sidebar, not from the row.
    work.set_pad(0);
    let mut sidebar = inspector_enabled.then(sidebar::Sidebar::new);
    let mut inspector = inspector_enabled.then(|| {
        let focus = focus.clone();
        let watch_focus = focus.clone();
        let inspector = inspector::Inspector::new(
            move || {
                watch_focus.observe_window();
            },
            move |_, event| {
                if let Some(stamp) = focus.gate_page() {
                    send.send(Action::Inspector(Some(stamp), None, event));
                }
            },
        );
        #[cfg(feature = "plant-link-check")]
        let inspector = {
            let mut inspector = inspector;
            if registered_mode {
                inspector.registered_mode();
            } else if real_inspector {
                if let Some(plants) = reader_backend
                    .as_ref()
                    .and_then(reader::Backend::cloned_plants)
                {
                    inspector.use_plants(plants);
                }
            }
            inspector
        };
        inspector
    });
    let mut host = Group::default();
    host.set_frame(FrameType::FlatBox);
    host.set_color(theme::Role::Window.color());
    host.set_clip_children(true);
    host.end();
    let mut terminal_review = review_enabled.then(|| terminal_review::Review::new(send));
    // The drag handle on the document inspector's left edge. It reports the
    // requested width here; the loop below applies it in one place.
    let reader_drag: Rc<Cell<Option<i32>>> = Rc::new(Cell::new(None));
    let reader_drag_done = Rc::new(Cell::new(false));
    let mut reader_grip = reader_backend.is_some().then(|| {
        let mut grip = reader::grip::Grip::new(
            reader_drag.clone(),
            reader_drag_done.clone(),
            reader::binding::GRIP_WIDTH,
        );
        grip.widget.hide();
        grip
    });
    let mut reader = reader_backend.map(|backend| {
        let focus = focus.clone();
        let watch_focus = focus.clone();
        reader::Reader::new(
            backend,
            enable_accessibility,
            reader::SIDE_WIDTH.min(WINDOW_MIN_WIDTH - inspector::SIDEBAR_WIDTH),
            move || {
                watch_focus.observe_window();
            },
            move |ticket, event| {
                // An open document is bound to its own ticket (its source plant
                // and console), not to the focused console: a focus change
                // updates the sidebar but must not drop the document's events.
                // The input gate is still the console that holds the keyboard;
                // with none selected the panel's collapse still acts.
                if let Some(stamp) = focus.gate_side_bar() {
                    send.send(Action::Reader(stamp, ticket, None, event));
                }
            },
        )
    });
    work.end();
    if let Some(sidebar) = &sidebar {
        work.fixed(&sidebar.widget, sidebar.width());
    }
    let mut scrollback_limit = crate::bench::scrollback_override()
        .and_then(scrollback::Limit::from_lines)
        .unwrap_or(scrollback::Limit::DEFAULT);
    let chrome::Footer {
        mut lifecycle,
        mut footer_status,
        confirmation_serial,
        clear_target,
        resize_retry_target,
        return_live_target,
        stop_target,
        confirmation_target,
        mut pending_clear_history,
        mut text_size,
    } = chrome::build_footer(&palette);
    let mut stop_confirmation = stop_terminal::Confirmation::new();
    for (mut button, confirm) in [
        (stop_confirmation.keep.clone(), false),
        (stop_confirmation.stop.clone(), true),
    ] {
        let target = confirmation_target.clone();
        button.set_callback(move |_| {
            if let Some(request) = target.borrow().as_ref() {
                send.send(Action::ResolveConsoleConfirmation(request.serial, confirm));
            }
        });
        let target = confirmation_target.clone();
        let confirmation_focus = focus.clone();
        let strip = stop_confirmation.clone();
        button.handle(move |button, event| {
            theme::outlined::hover(button, event);
            if matches!(event, Event::Focus | Event::Unfocus | Event::Hide) {
                confirmation_focus.observe_window();
            }
            event == Event::KeyDown
                && strip.answer_key(button, || {
                    if let Some(request) = target.borrow().as_ref() {
                        send.send(Action::ResolveConsoleConfirmation(request.serial, false));
                    }
                })
        });
    }
    let find_dispatch_stamp = Rc::new(Cell::new(None));
    let find_callback_stamp = find_dispatch_stamp.clone();
    let find_focus = focus.clone();
    let mut find_bar = terminal_find::Bar::new(
        move |command, query| {
            if let Some(stamp) = find_callback_stamp.get() {
                send.send(Action::TerminalFind(stamp, command, query));
            }
        },
        move || {
            find_focus.observe_window();
        },
    );
    let mut active_find: Option<ActiveTerminalFind> = None;
    outer.fixed(&find_bar.panel, LIFECYCLE_HEIGHT);
    outer.fixed(&stop_confirmation.panel, LIFECYCLE_HEIGHT);
    // The notice strip is hidden until there is a notice. (FLTK reads a fixed
    // size of 0 as "not fixed", so it is shown and hidden, never sized to 0.)
    outer.fixed(&lifecycle, LIFECYCLE_HEIGHT);
    // Whether the Projects launcher is open, kept current by the event loop so
    // the top-bar callback can toggle it.
    let launcher_open = Rc::new(Cell::new(false));
    let bookmarks_open = Rc::new(Cell::new(false));
    let has_launcher = registration.is_some();
    {
        // Top-bar clicks forward to the existing controls and their gates, so
        // they never route keystrokes to a terminal and never cancel a launch
        // that is not already being cancelled by the user.
        let focus = focus.clone();
        let launcher_open = launcher_open.clone();
        let bookmarks_open = bookmarks_open.clone();
        let state = top_bar.state.clone();
        let switcher = top_bar.switcher.clone();
        top_bar.links.borrow_mut().activate = Box::new(move |item| {
            match item {
                top_bar::Item::Workspace => {
                    // Leave the launcher or the launch form and return to the
                    // consoles.
                    if launcher_open.get() {
                        send.send(Action::Launcher(launcher::Event::Dismiss));
                    } else if bookmarks_open.get() {
                        send.send(Action::Bookmarks(bookmarks::Event::Dismiss));
                    } else if focus.launch.get().is_some() {
                        send.send(Action::CancelLaunch);
                    }
                }
                top_bar::Item::Bookmarks => {
                    if bookmarks_open.get() {
                        // The pill toggles the panel.
                        send.send(Action::Bookmarks(bookmarks::Event::Dismiss));
                    } else if has_launcher {
                        send.send(Action::OpenBookmarks);
                    }
                }
                top_bar::Item::Projects => {
                    if launcher_open.get() {
                        // The tab toggles the panel.
                        send.send(Action::Launcher(launcher::Event::Dismiss));
                    } else if has_launcher {
                        send.send(Action::OpenLauncher);
                    } else {
                        // Without a launcher (a fixture) Projects is the
                        // existing New console flow.
                        PaneCommand::New.queue(&focus, send, false);
                    }
                }
                top_bar::Item::Theme => chrome::toggle_theme(&focus, send),
                top_bar::Item::NewConsole => {
                    // The same command Control+Shift+N queues, with the same
                    // gates: another console in the selected console's project.
                    PaneCommand::New.queue(&focus, send, false);
                }
                top_bar::Item::NewTerminal => {
                    // The same command Control+Shift+T queues.
                    PaneCommand::NewTerminal.queue(&focus, send, false);
                }
                top_bar::Item::More => {
                    send.send(Action::TopBarMenu(
                        app::event_x(),
                        top_bar::TOP_BAR_HEIGHT - 6,
                    ));
                }
                top_bar::Item::Settings => {
                    if has_launcher {
                        send.send(Action::OpenSettings);
                    }
                }
                top_bar::Item::Battery => {
                    // Flips the mode the Settings switch shows; a forced mode
                    // never gets here (the button takes no press then).
                    let state = state.borrow();
                    if !state.power_saving_forced
                        && focus.observe_window()
                        && focus.launch.get().is_none()
                    {
                        send.send(Action::PowerSaving(!state.power_saving));
                    }
                }
                top_bar::Item::LeftSidebar => chrome::toggle_inspector(&focus, send),
                top_bar::Item::RightInspector => {
                    if let Some(action) = chrome::right_bar_request(&focus, state.borrow().right_open)
                    {
                        send.send(action);
                    }
                }
                top_bar::Item::Search => {
                    // Open the existing "Search project" section for the
                    // project the sidebar shows, revealing the inspector first.
                    if let Some(stamp) = focus.gate_side_bar() {
                        send.send(Action::Inspector(
                            stamp,
                            None,
                            inspector::Event::Open(inspector::Section::Search),
                        ));
                    }
                }
                // The workspace switcher queues the commands its chords queue,
                // with the same gates.
                top_bar::Item::Space(index) => {
                    let command = if usize::from(index) == switcher.borrow().current {
                        // The shown workspace's chip renames it, as a click
                        // on a pane's title does.
                        WorkspaceCommand::Rename
                    } else {
                        WorkspaceCommand::Show(index)
                    };
                    PaneCommand::Workspace(command).queue(&focus, send, false);
                }
                top_bar::Item::AddSpace => {
                    PaneCommand::Workspace(WorkspaceCommand::New).queue(&focus, send, false);
                }
                top_bar::Item::CloseSpace => {
                    // The same command and gates as the menu's Close workspace,
                    // which asks before closing.
                    PaneCommand::Workspace(WorkspaceCommand::Close).queue(&focus, send, false);
                }
                top_bar::Item::SpaceMenu => {
                    if focus.observe_window() && focus.launch.get().is_none() {
                        send.send(Action::Workspace(WorkspaceAction::Menu(
                            app::event_x(),
                            top_bar::TOP_BAR_HEIGHT - 6,
                        )));
                    }
                }
            }
        });
    }
    let sidebar_persist = Rc::new(Cell::new(false));
    // Set by a click on the sidebar or its drill page, read by the next inspector
    // action: the keyboard goes into the inspector's filter only when the
    // keyboard asked for the page, never because the pointer chose a section.
    let pointer_nav = Rc::new(Cell::new(false));
    let sidebar_new_project: Rc<Cell<Option<ProjectId>>> = Rc::new(Cell::new(None));
    if let Some(sidebar) = &sidebar {
        // Sidebar clicks forward to the existing inspector events and their
        // gates, so they never route keystrokes to a terminal and never cancel
        // a launch that is not already being cancelled by the user.
        let focus = focus.clone();
        let state = sidebar.state.clone();
        let persist = sidebar_persist.clone();
        let pointer_nav = pointer_nav.clone();
        let mut row = work.clone();
        let mut widget = sidebar.widget.clone();
        sidebar.links.borrow_mut().activate = Box::new(move |click| {
            let stamp = || focus.selected.get().and_then(|id| focus.gate_reader(id));
            // The keyboard session was left: its claim ends and the keyboard
            // goes back to the terminal that was selected, or to the empty card.
            let leave_session = || {
                focus.end_claim();
                if let Some(id) = focus.selected.get() {
                    send.send(Action::FocusPane(id));
                }
            };
            match click {
                sidebar::Click::Destination(destination) => {
                    let (open, active) = {
                        let state = state.borrow();
                        (state.browser_open, state.active)
                    };
                    let stamp = stamp();
                    if stamp.is_none() {
                        return;
                    }
                    // The active destination closes the browser again.
                    let event = if open && active == destination {
                        inspector::Event::Close
                    } else {
                        inspector::Event::Open(destination.primary())
                    };
                    pointer_nav.set(true);
                    send.send(Action::Inspector(stamp, None, event));
                }
                sidebar::Click::Settings => send.send(Action::OpenSettings),
                sidebar::Click::Search => {
                    if let Some(stamp) = stamp() {
                        send.send(Action::Inspector(
                            Some(stamp),
                            None,
                            inspector::Event::Open(inspector::Section::Search),
                        ));
                    }
                }
                sidebar::Click::KeyboardExit => leave_session(),
                sidebar::Click::DrillStep(delta) => send.send(Action::DrillStep(delta)),
                sidebar::Click::PageStep(_) | sidebar::Click::PagePress => {
                    if let Some(stamp) = stamp() {
                        let event = match click {
                            sidebar::Click::PageStep(delta) => inspector::Event::Step(delta),
                            _ => inspector::Event::Press,
                        };
                        send.send(Action::Inspector(Some(stamp), None, event));
                    }
                }
                sidebar::Click::DrillBack => match stamp() {
                    Some(stamp) => {
                        send.send(Action::Inspector(Some(stamp), None, inspector::Event::Close));
                    }
                    // Back cannot act without a console: Escape leaves the session.
                    None => {
                        sidebar::end_keyboard(&mut widget, &state);
                        leave_session();
                    }
                },
                sidebar::Click::Layout => {
                    let width = state.borrow().current_width();
                    if widget.w() != width {
                        row.fixed(&widget, width);
                        row.layout();
                    }
                    app::redraw();
                }
                sidebar::Click::LayoutSettled => {
                    persist.set(true);
                    app::awake();
                }
            }
        });
    }
    outer.fixed(&chooser, TOOLBAR_HEIGHT);
    outer.end();
    // The reference's status bar closes the window. The footer row above it is a
    // temporary secondary strip (see the toolbar note).
    let mut status_bar = status_bar::StatusBar::new(send);
    root.fixed(&status_bar.widget, status_bar::STATUS_BAR_HEIGHT);
    // Swap the confirmation into the status bar's slot. Adding another
    // row would resize the PTY and invalidate the paste it is asking about.
    let mut paste_confirmation = multiline_paste::confirmation();
    let paste_confirmation_target = Rc::new(Cell::new(None));
    let mut pending_multiline: Option<multiline_paste::Pending> = None;
    let mut paste_confirmation_serial = 0u64;
    let paste_strip = paste_confirmation.clone();
    for (button, confirm) in [
        (&mut paste_confirmation.keep, false),
        (&mut paste_confirmation.stop, true),
    ] {
        let target = paste_confirmation_target.clone();
        button.set_callback(move |_| {
            if let Some(serial) = target.get() {
                send.send(Action::ResolveMultilinePaste(serial, confirm));
            }
        });
        let target = paste_confirmation_target.clone();
        let confirmation_focus = focus.clone();
        let strip = paste_strip.clone();
        button.handle(move |button, event| {
            theme::outlined::hover(button, event);
            if matches!(event, Event::Focus | Event::Unfocus | Event::Hide) {
                confirmation_focus.observe_window();
            }
            event == Event::KeyDown
                && strip.answer_key(button, || {
                    if let Some(serial) = target.get() {
                        send.send(Action::ResolveMultilinePaste(serial, false));
                    }
                })
        });
    }
    root.fixed(&paste_confirmation.panel, status_bar::STATUS_BAR_HEIGHT);
    root.end();
    // The left sidebar IS the inspector: its drill-in page and the inspector panel
    // (records, paging, query controls) are window-level widgets placed over the
    // sidebar's column each layout pass, not a second panel in the work row. The
    // page widget is created first so the panel draws on top of it.
    let mut drill = sidebar.is_some().then(drill::Drill::new);
    if let (Some(_), Some(inspector)) = (&drill, &mut inspector) {
        work.remove(&inspector.panel);
        window.add(&inspector.panel);
        inspector.embed();
    }
    // The page and the panel cover the sidebar's own grip, so the column's right
    // edge gets a handle of its own above both while the page is open.
    let mut sidebar_edge = match (&drill, &sidebar) {
        (Some(_), Some(sidebar)) => {
            let edge = sidebar::edge_handle(sidebar);
            window.add(&edge);
            Some(edge)
        }
        _ => None,
    };
    if let Some(drill) = &drill {
        // Back and the section rows forward to the existing inspector events
        // and their gates, like the sidebar's own clicks.
        let focus = focus.clone();
        let pointer_nav = pointer_nav.clone();
        drill.links.borrow_mut().activate = Box::new(move |click| {
            let stamp = focus.selected.get().and_then(|id| focus.gate_reader(id));
            if stamp.is_none() {
                return;
            }
            let event = match click {
                drill::Click::Back => inspector::Event::Close,
                // Its Search project row asks for Search project as the
                // sidebar's own row and the top bar's field do.
                drill::Click::Section(inspector::Section::Search) => {
                    inspector::Event::Open(inspector::Section::Search)
                }
                drill::Click::Section(section) => inspector::Event::Select(section),
                drill::Click::Resume(serial) => inspector::Event::ResumeReader(serial),
            };
            pointer_nav.set(true);
            send.send(Action::Inspector(stamp, None, event));
        });
    }
    {
        // The Search project rows (the sidebar's and its page's) reach their
        // request through an open panel, whose arm then closes the panel
        // (SPEC-0002 SEARCH_OVER_AN_OPEN_PANEL_CLOSES_THE_PANEL).
        let rail = sidebar.as_ref().map(|s| (s.widget.clone(), s.state.clone()));
        let page = drill.as_ref().map(|d| (d.widget.clone(), d.state.clone()));
        overlay::admit_presses(move |x, y| {
            rail.as_ref()
                .is_some_and(|(widget, state)| sidebar::search_at(widget, &state.borrow(), x, y))
                || page
                    .as_ref()
                    .is_some_and(|(widget, state)| drill::search_at(widget, &state.borrow(), x, y))
        });
    }
    window.end();
    // The Projects launcher is the window's topmost child, hidden until asked
    // for. It exists only where projects can be registered.
    let mut launcher = registration
        .as_ref()
        .map(|_| launcher::Launcher::new(&mut window, send));
    // The Bookmarks panel, built the same way and exclusive with the launcher.
    let mut bookmarks_panel = registration
        .as_ref()
        .map(|_| bookmarks::Bookmarks::new(&mut window, send));
    // The launch form is an overlay card too: the sidebar stays in view behind it.
    if let Some(form) = registration.as_mut() {
        form.attach(&mut window, send);
    }
    // The Settings panel, above the launcher. Only one of the two is open at a time.
    let mut settings_panel = registration
        .as_ref()
        .map(|_| settings::Settings::new(&mut window, send));
    // The inline title editor, above everything else in the window.
    let mut renamer = pane_rename::Renamer::new(&mut window, &focus, send);
    let mut workspace_editor = workspace_switch::NameEditor::new(
        &mut window,
        send,
        top_bar.switcher.clone(),
        top_bar.widget.clone(),
    );
    let mut launcher_records: Vec<registration::LauncherRecord> = Vec::new();
    // The Bookmarks list (folders without a plant), as saved.
    let mut bookmark_records: Vec<registration::BookmarkRecord> = Vec::new();
    let mut ssh_folders = Vec::new();
    let mut ssh_writes = HashMap::<u64, Option<ssh::Target>>::new();
    // Where the next plain terminal starts (a bookmark's folder) and its title.
    let mut next_terminal_start: Option<TerminalStart> = None;
    // The console that was selected last turn, and the plain terminals whose
    // ended shell already left a recent bookmark.
    let mut last_selected: Option<ConsoleId> = None;
    let mut recent_noted: HashSet<ConsoleId> = HashSet::new();
    // A launch the launcher started: the project it opens and the harness used,
    // so success can be recorded and failure shown inside the panel.
    let mut launcher_launch: Option<(PathBuf, registration::harness::HarnessKind)> = None;
    let mut launcher_result: Option<Result<(), String>> = None;
    // The saved record of a project the user chose to relocate. When the next
    // registration succeeds its settings move to the new path.
    let mut launcher_relocating: Option<PathBuf> = None;
    // The saved identity of each folder whose restore was skipped, by path.
    let mut skipped_identities: HashMap<PathBuf, registration::SavedIdentity> = HashMap::new();
    // A folder picked through "Open project directory…" opens straight away,
    // in the launcher's placement, once its registration succeeds; the
    // registration form never shows for it.
    let mut direct_open: Option<launcher::Placement> = None;
    // The folder of a console the registration form started, so a successful
    // start counts as an opening in the Projects history like any other.
    let mut form_launch: Option<PathBuf> = None;
    // Folders whose launch failed because they are gone: their rows show as
    // unavailable with the Relocate hint, until a registration names them again.
    let mut launcher_missing: HashSet<PathBuf> = HashSet::new();
    window.make_resizable(true);
    let inspector_resize_epoch = Rc::new(Cell::new(0_u64));
    let resize_epoch = inspector_resize_epoch.clone();
    let mut previous = (window.w(), window.h());
    window.resize_callback(move |_, _, _, width, height| {
        if previous != (width, height) {
            previous = (width, height);
            resize_epoch.set(resize_epoch.get().wrapping_add(1));
            app::awake();
        }
    });
    let (minimum_width, minimum_height) =
        window_size_hint_minimum(app::screen_work_area(window.screen_num()));
    window.size_range(minimum_width, minimum_height, 0, 0);
    let shortcut_focus = focus.clone();
    let shortcut_widgets = [
        &arrange.previous,
        &arrange.earlier,
        &arrange.later,
        &arrange.done,
    ]
    .map(WidgetExt::as_base_widget);
    // FLTK closes a window when an Escape shortcut reaches it unhandled (focus on
    // the sidebar, a panel or a chip), which ended every session of the
    // workspace at a stray key press. Escape is ignored here; a real close (the
    // window manager's close button) still hides the window.
    window.set_callback(|window| {
        if app::event() == Event::Shortcut && app::event_key() == Key::Escape {
            return;
        }
        window.hide();
    });
    #[cfg(unix)]
    if let Err(error) = crate::termination::close_on_signal(&window) {
        eprintln!("A logout or kill will not save the layout: {error}");
    }
    window.handle(move |_, event| {
        if pane_drag::swallow_key(&shortcut_focus.pane_drag, event) {
            return true;
        }
        // While the Settings recorder listens a key is its alone: no window
        // shortcut runs (the recorder itself takes every KeyDown first).
        if shortcuts::recording() && event == Event::Shortcut {
            return true;
        }
        // A foreground panel owns its own keys. In particular F2 and
        // navigation shortcuts must not send focus behind an editor.
        if event == Event::Shortcut
            && (crate::terminal_drop::panel_open()
                || shortcut_focus.find_owner.get().is_some()
                || shortcut_focus.confirming_dialog.get())
        {
            return false;
        }
        // Control+Shift+F8 (terminal references) and Control+Shift+F9 (toggle the
        // sidebar) belonged to the retired toolbar's buttons, so they worked from
        // any focus that did not consume them. They still do.
        if event == Event::Shortcut {
            let (key, state) = (app::event_key(), app::event_state());
            if references_shortcut(key, state) {
                top_bar::apply_more(
                    top_bar::MoreChoice::TerminalReferences,
                    &shortcut_focus,
                    send,
                );
                return true;
            }
            if inspector_shortcut(key, state) {
                chrome::toggle_inspector(&shortcut_focus, send);
                return true;
            }
        }
        // F2 renames the selected console when no program is taking the key:
        // a live terminal consumes F2 itself, so it only reaches here from a
        // stopped pane, another surface, or a console not holding the keyboard.
        if event == Event::Shortcut
            && app::event_key() == Key::F2
            && !app::event_state().intersects(
                Shortcut::Ctrl | Shortcut::Shift | Shortcut::Alt | Shortcut::Meta,
            )
        {
            PaneCommand::Rename.queue(&shortcut_focus, send, false);
            return true;
        }
        // A workspace switch and the inspector's chord run from any focus that
        // did not consume them (the reader, the sidebar); the other commands only with no console
        // selected or from a chrome control.
        if event == Event::Shortcut {
            let (key, state) = (app::event_key(), app::event_state());
            let command = PaneCommand::from_any_focus(key, state, &shortcut_focus).or_else(|| {
                (shortcut_focus.selected.get().is_none()
                    || app::focus().is_some_and(|widget| {
                        shortcut_widgets
                            .iter()
                            .any(|control| control.as_widget_ptr() == widget.as_widget_ptr())
                    }))
                .then(|| {
                    PaneCommand::from_shortcut(
                        key,
                        state,
                        shortcut_focus.arrangement_enabled,
                        shortcut_focus.arranging.get(),
                    )
                    .filter(|command| command.available(&shortcut_focus))
                })
                .flatten()
            });
            if let Some(command) = command {
                command.queue(&shortcut_focus, send, false);
                return true;
            }
        }
        if allow_trials
            && !document_reader
            && event == Event::KeyDown
            && app::event_key() == Key::F12
            && std::env::var_os("CYPRESS_TERMINAL_FIXTURE_CAPTURE_DIR").is_some()
        {
            send.send(Action::Capture);
            return true;
        }
        false
    });

    let mut panes = HashMap::new();
    // A stopped pane's built-in chords reach what a running one's do.
    let stopped_routes = ChordRoutes {
        reader: reader_enabled.then_some(send),
        inspector: inspector_enabled.then_some(send),
        workspace: send,
        review: review_enabled,
    };
    let mut number = 0u64;
    if stopped_fixture || retry_fixture || arrange_fixture {
        let first = layout.open_first().expect("fixture first pane");
        let (second, _) = layout
            .split(first, Axis::Vertical)
            .expect("fixture second pane");
        panes.insert(
            first,
            stopped_pane(
                first,
                Some(ProjectId::Registered(0)),
                "Example · Console 1".into(),
                focus.clone(),
                send,
                stopped_routes,
            ),
        );
        panes.insert(
            second,
            stopped_pane(second, None, "Console 2".into(), focus.clone(), send, stopped_routes),
        );
        if retry_fixture {
            for (id, status) in [
                (first, "Exited · Exit status 7"),
                (second, "Failed · Terminal input unavailable"),
            ] {
                let pane = panes.get_mut(&id).expect("fixture pane");
                pane.project = Some(ProjectId::Registered(0));
                pane.fixture_retry = Some(status);
                pane.redraw_stopped();
            }
        }
        if arrange_fixture {
            let (third, inner) = layout
                .split(second, Axis::Horizontal)
                .expect("nested fixture split");
            assert!(layout.resize(inner, 0.38));
            panes.insert(
                third,
                stopped_pane(third, None, "Console 3".into(), focus.clone(), send, stopped_routes),
            );
        }
        focus.select(first);
        number = panes.len() as u64;
        registration
            .as_mut()
            .expect("fixture form")
            .show_project(0, "/Example")?;
    }
    // `Focus::selected_at` as the last turn left it: a turn that finds it moved
    // had a console selected, or pressed again.
    let mut selection_seen = focus.selected_at.get();
    let mut previous_bounds = Bounds::of(&host);
    let mut compact = project(
        &mut host,
        &layout,
        focus.selected.get(),
        &mut panes,
        send,
        text_size,
    );
    let mut notice = None;
    let mut last_attention_count = 0;
    let mut appearance_request = 0_u64;
    // Fields: 0 theme, 1 text size, 2 scrollback, 3 sidebar layout, 4 document
    // inspector layout, 5 interface colours, 6 terminal palette, 7 power saving.
    let mut appearance_requests = [None; 8];
    let mut appearance_pending = [false; 8];
    let mut appearance_errors = [false; 8];
    // Power saving mode: the environment forces it on; otherwise the saved
    // Settings switch decides, once the preferences have loaded.
    let power_saving_forced = crate::redraw_gate::power_saving_forced();
    let mut power_saving = power_saving_forced;
    let mut pending_scrollback = None;
    let mut work_layout = None;
    // Height of the notice strip above the status bar: 0 until there is a notice.
    let mut notice_height = 0;
    // Whether the workspace shell (not a form, dialog or review) is showing.
    // The appearance gate reads it; the notice strip's own visibility says
    // nothing about it, because that strip hides whenever there is no notice.
    let mut shell_showing = true;
    // Where the next plain terminal opens: set by a pane's Split on a plain
    // terminal, consumed by the New terminal handling that follows it.
    let mut next_terminal_placement: Option<launcher::Placement> = None;
    // The last project the bars showed. Selecting a plain terminal (or nothing)
    // keeps the sidebar and the inspector on it, so the layout does not jump,
    // even after its console closes; selecting a console of another project
    // replaces it, and forgetting the project drops it.
    let mut sticky_context: Option<reader::Context> = None;
    let mut reader_width_applied = 0;
    // The sidebar state the drill-in page last drew over (see the placement below).
    let mut drill_seen_sidebar: Option<sidebar::State> = None;
    window.show();
    fit_window(&mut window, DEFAULT_WINDOW_SIZE);
    let startup_resize_epoch = inspector_resize_epoch.get();
    let mut last_projected_text = text_size;
    let mut last_projected_bar = pane_header::BarHeight::current();
    let mut fitted_saved_geometry = None;
    theme::Theme::current().style_native_chrome(&window);
    focus.attach_window(&window);
    let mut accessibility = enable_accessibility.then(|| {
        accessibility::WorkspaceAccessibility::attach(
            &window,
            [
                &cancel,
                &alpha,
                &beta,
                &arrange.previous,
                &arrange.earlier,
                &arrange.later,
                &arrange.done,
            ],
            [&prompt, &arrange.position],
            focus.ownership.clone(),
            send,
        )
    });
    let mut sync_wakeup = SyncWakeup::default();
    let mut output_turns = OutputTurns::default();
    let mut closing: Vec<SessionCleanup> = Vec::new();
    let mut cleanup_notice = None;
    let admission = crate::terminal_admission::Budget::new(registration::MAX_SAVED_CONSOLES);
    let mut pending_launch: Option<PendingRegisteredLaunch> = None;
    // A header "more" menu waits here until this iteration's footer state (the
    // availability of Stop, Start, Review and the scrollback actions for the
    // selected console) has been refreshed; the menu then opens from it.
    let mut pending_terminal_menu = None;
    let mut pending_pane_menu: Option<pane_menu::MenuRequest> = None;
    // The dock's menus (a chip's, and the `+N` chip's), shown after the actions
    // like the pane menu, and a rename that waits for its pane to be shown.
    let mut pending_dock_menu: Option<(ConsoleId, i32, i32)> = None;
    let mut pending_dock_overflow: Option<(i32, i32)> = None;
    let mut rename_after_restore: Option<ConsoleId> = None;
    let mut pending_layout_menu: Option<pane_menu::MenuRequest> = None;
    // A workspace menu (the folded switcher's, or a pane's move list), shown
    // after the actions like the other menus.
    let mut pending_workspace_menu: Option<WorkspaceMenu> = None;
    // Whether "Terminal references" can act now (a console that supports the
    // reader is open), for the top bar's overflow menu.
    let mut references_ready = false;
    let mut project_forget = None;
    let mut pending_retirement: Option<PendingRetirement> = None;
    let mut layout_changes = registration::LayoutChanges::default();
    let mut layout_notice = None;
    let mut return_from_review = false;
    let mut pending_layout: Option<(
        registration::LayoutRevision,
        HashSet<registration::SavedIdentity>,
    )> = None;
    // A line for the notice strip from something that owns no notice of its own
    // (a refused click, a failed New console), kept for a few seconds.
    let mut console_notice: Option<(String, Instant)> = None;
    // Which coding harness runs in each pane and its session (see
    // `harness_resume`), and whether a restored pane resumes it on start.
    let mut harness_watch = harness_resume::Watch::default();
    let mut resume_sessions = true;
    // The multiline-paste warning (Settings › Behaviour, SPEC-0002 §6.5): off
    // unless the saved preference or the switch turns it on. The send path
    // reads it for each paste; nothing else sets it.
    let mut paste_warning = false;
    // The height of every pane's header bar (Settings › Interface): Full until
    // the saved choice loads. `pane_header::BarHeight::current()` is what every
    // layout reads; the layout pass projects the panes again when it changed.
    let mut pane_bar_half = false;
    // Settings switches the user set this session: the preferences load, which
    // may still be running, does not overwrite them.
    let (mut resume_chosen, mut paste_warning_chosen, mut pane_bar_chosen) = (false, false, false);
    // Begin a console in a registered project: the one launch path, shared by the
    // launcher's Open and the top bar's New console. It checks the same gates,
    // starts the same job, and leaves `launcher_launch` set so the same result
    // handling records the opening. Expands to `Result<(), String>`.
    macro_rules! begin_project_console {
        ($key:expr, $project:expr, $harness:expr, $placement:expr) => {
            begin_project_console!($key, $project, $harness, $placement, None)
        };
        // The same path into a stopped pane's own slot: `$existing` names the
        // pane, which keeps its place, title and number.
        ($key:expr, $project:expr, $harness:expr, $placement:expr, $existing:expr) => {
            begin_project_console!($key, $project, $harness, $placement, $existing, Vec::<String>::new())
        };
        // `$extra` follows the harness's program: the resume arguments of a
        // restored pane (fixed words and a checked id, see `harness_resume`).
        ($key:expr, $project:expr, $harness:expr, $placement:expr, $existing:expr, $extra:expr) => {
            (|| -> Result<(), String> {
                let key: &PathBuf = &$key;
                let project: Option<usize> = $project;
                let harness: registration::harness::HarnessKind = $harness;
                let placement: launcher::Placement = $placement;
                let existing: Option<ConsoleId> = $existing;
                if pending_launch.is_some()
                    || pending_retirement.is_some()
                    || launcher_launch.is_some()
                    || focus.launch.get().is_some()
                {
                    return Err("Another console is still starting.".to_owned());
                }
                let id = project
                    .filter(|id| registry.get(*id).is_some())
                    .ok_or("This folder is unavailable. Use … › Relocate.")?;
                let mut resolved = registration::harness::resolve(
                    harness,
                    std::env::var_os("PATH").as_deref(),
                )?;
                let extra: Vec<String> = $extra;
                resolved.arguments.extend(extra.into_iter().map(std::ffi::OsString::from));
                let target = match existing {
                    Some(console) => LaunchTarget::Existing(console),
                    None => launcher::placement_target(placement, focus.selected.get()),
                };
                registered_console_capacity(&layout, workspaces.hidden_total(), target)?;
                let size = initial_console_size(
                    &layout,
                    target,
                    launch_bounds(
                        &window,
                        inspector.as_ref(),
                        sidebar.as_ref().map_or(0, sidebar::Sidebar::width),
                    ),
                    text_size,
                )
                .ok_or_else(|| match existing {
                    Some(_) => "Console layout changed before startup. Try again.".to_owned(),
                    None => launcher::infeasible_split(placement),
                })?;
                let intent = RegisteredLaunchIntent {
                    target,
                    project: id,
                    executable: resolved.executable,
                    arguments: resolved.arguments,
                    owner_epoch: focus.ownership.epoch(),
                    size,
                };
                // The launch keeps terminal input gated while it starts, as
                // every other launch does.
                pending_launch = Some(intent.start(&registry, &focus, &admission)?);
                focus.launch.set(Some(target));
                launcher_launch = Some((key.clone(), harness));
                Ok(())
            })()
        };
    }
    let mut bench_driver = crate::bench::driver();
    let mut bench_slots: Vec<ConsoleId> = Vec::new();
    let mut redraw_gate = crate::redraw_gate::RedrawGate::new();
    let mut redraw_due = None;
    // Program copies (SPEC-0002 §6.6): one 250 ms window for the app, and the
    // deadline its one-shot timeout was last armed for.
    let mut program_copies = crate::program_copy::RateWindow::<ConsoleId>::default();
    let program_copy_armed = Rc::new(Cell::new(false));
    // A pass woken after a wait for the window's frame takes the output of
    // every pane that has some (see `wait_ui`).
    let mut frame_pass: bool;
    // In power saving mode the window is flushed here, before the wait would
    // flush it, so that the redraw gate knows what painting costs.
    while {
        if redraw_gate.counts_flushes() {
            let started = Instant::now();
            pooled(app::flush);
            redraw_gate.note_flush(started, started.elapsed());
        } else if redraw_due.is_some() && window.damage() {
            // Account for drawing before converting the absolute deadline
            // to a relative wait. Waiting an entire frame *after* a slow
            // flush would add that paint time to every subsequent frame.
            pooled(app::flush);
        }
        let shown;
        (shown, frame_pass) =
            crate::wait_ui(&app, crate::frame_pending_after_flush(&window), redraw_due);
        shown
    } {
        if console_notice
            .as_ref()
            .is_some_and(|(_, shown)| shown.elapsed() > Duration::from_secs(10))
        {
            console_notice = None;
        }
        let mut reproject = false;
        let now = Instant::now();
        redraw_gate.set_frame_pending(crate::redraw_gate::frame_pending(&window), now);
        let (owed, wait) = redraw_gate.due(now);
        for id in owed {
            if let Some(pane) = panes.get_mut(&id).filter(|pane| pane.frame.visible_r()) {
                crate::bench::redraw_requested();
                match pane.session.clone() {
                    Some(session) => request_grid_repaint(
                        &mut pane.frame,
                        &mut session.borrow_mut(),
                        pane.attention.get(),
                    ),
                    None => pane.frame.redraw(),
                }
            }
        }
        redraw_due = wait.and_then(|delay| redraw_deadline(None, now, delay));
        if let Some(driver) = bench_driver.as_mut() {
            bench_step(
                driver,
                &mut bench_slots,
                &mut panes,
                &focus,
                &send,
                &mut window,
            );
        }
        closing.retain(|cleanup| {
            if cleanup.is_unconfirmed() {
                cleanup_notice = Some("Terminal cleanup could not be confirmed");
            }
            cleanup.is_pending()
        });
        if let (Some(worker), Some(form)) = (&restore, &mut registration) {
            let mut finished = false;
            while let Ok(update) = worker.try_recv() {
                use registration::RestoreUpdate;
                match update {
                    RestoreUpdate::Opened {
                        store,
                        geometry,
                        appearance,
                        layout: saved,
                        layout_damaged,
                        checking,
                        launcher: saved_launcher,
                        bookmarks: saved_bookmarks,
                        ssh_folders: saved_ssh,
                        shortcuts: saved_shortcuts,
                    } => {
                        launcher_records = saved_launcher;
                        // A saved chord that is unknown, unreadable, refused by the
                        // rules or now in conflict keeps that command's default.
                        for ignored in shortcuts::install(&saved_shortcuts) {
                            eprintln!("Ignored a saved shortcut: {ignored}");
                        }
                        bookmark_records = saved_bookmarks;
                        ssh_folders = saved_ssh;
                        if !resume_chosen {
                            resume_sessions = appearance.resume_sessions != Some(false);
                        }
                        if !paste_warning_chosen {
                            paste_warning = appearance.confirm_multiline_paste;
                        }
                        if !pane_bar_chosen {
                            pane_bar_half = appearance.pane_bar_half;
                        }
                        pane_header::BarHeight::from_half(pane_bar_half).set_current();
                        if appearance_requests[0].is_none() {
                            if let Some(theme) = appearance.theme {
                                theme.apply();
                                theme.style_native_chrome(&window);
                            }
                        }
                        // Interface colour edits and the terminal palette are saved
                        // separately from the theme preset. The environment switch
                        // CYPRESS_WORKSPACE_RESET_COLORS=1 ignores the saved colours
                        // and clears them from the file, the way back from a choice
                        // nobody can read.
                        let mut appearance = appearance;
                        if theme::reset_colours_requested() {
                            let had_ui = !appearance.ui_colors.is_default();
                            let had_terminal = !appearance.terminal.overrides.is_empty();
                            appearance.ui_colors = theme::UiOverrides::default();
                            appearance.terminal.overrides = terminal_palette::Overrides::NONE;
                            for (field, edit, had) in [
                                (
                                    5,
                                    registration::AppearanceEdit::UiColors(
                                        theme::UiOverrides::default(),
                                    ),
                                    had_ui,
                                ),
                                (
                                    6,
                                    registration::AppearanceEdit::Terminal(appearance.terminal),
                                    had_terminal,
                                ),
                            ] {
                                if !had || appearance_requests[field].is_some() {
                                    continue;
                                }
                                appearance_request = appearance_request.wrapping_add(1);
                                appearance_requests[field] = Some(appearance_request);
                                if preferences
                                    .submit(registration::PreferenceEdit::Appearance(
                                        appearance_request,
                                        edit,
                                    ))
                                    .is_ok()
                                {
                                    appearance_pending[field] = true;
                                } else {
                                    appearance_errors[field] = true;
                                }
                            }
                        }
                        if appearance_requests[5].is_none() {
                            let theme = theme::Theme::current();
                            theme::set_ui_overrides(theme::effective_overrides(
                                theme,
                                appearance.ui_colors,
                            ));
                            theme.apply();
                        }
                        if appearance_requests[6].is_none() {
                            terminal_palette::restore(
                                appearance.terminal.mode,
                                appearance.terminal.overrides,
                            );
                        }
                        if appearance_requests[1].is_none() {
                            if let Some(text) = appearance.text {
                                text_size = text;
                            }
                        }
                        if appearance_requests[2].is_none() {
                            if let Some(limit) = appearance.scrollback {
                                scrollback_limit = limit;
                            }
                        }
                        if appearance_requests[3].is_none() {
                            if let Some(sidebar) = &mut sidebar {
                                let saved = appearance.sidebar;
                                sidebar.set(|state| state.restore(saved.collapsed, saved.width));
                            }
                        }
                        if appearance_requests[7].is_none() {
                            power_saving =
                                power_saving_forced || appearance.power_saving == Some(true);
                            redraw_gate.set_power_saving(power_saving);
                        }
                        if appearance_requests[4].is_none() {
                            if let Some(reader) = &mut reader {
                                let saved = appearance.reader;
                                reader.restore_layout(
                                    saved.collapsed,
                                    saved.width,
                                    saved.hides_on_terminal_click(),
                                );
                            }
                        }
                        let apply_restored = layout_changes.observe(saved.revision);
                        if layout_damaged {
                            layout_notice = Some(
                                "Saved pane layout could not be read. Change the layout to replace it.",
                            );
                        }
                        if apply_restored {
                            pending_layout = Some((saved, checking));
                        }
                        if let Some((width, height)) = geometry {
                            if inspector_resize_epoch.get() == startup_resize_epoch
                                && focus.launch.get().is_none()
                            {
                                let requested = (width, height);
                                let fitted = fit_window(&mut window, requested);
                                if fitted != requested {
                                    fitted_saved_geometry = Some(fitted);
                                }
                            }
                        }
                        if let Err(error) = preferences.attach(store) {
                            preferences.unavailable();
                            form.set_feedback(&format!(
                                "Workspace preferences unavailable: {error}"
                            ));
                        }
                    }
                    RestoreUpdate::Project(project) => {
                        let identity = project.persistent_identity().ok();
                        let saved_path = project.path.clone();
                        let result = registry.add_restored(project, |id, path| {
                            form.restore_project(
                                id,
                                path.to_str().expect("preferences path is UTF-8"),
                            )
                        });
                        if let Some(identity) = identity {
                            if let Some((_, checking)) = &mut pending_layout {
                                checking.remove(&identity);
                            }
                            identify_stopped_project(
                                &mut panes,
                                identity,
                                result.as_ref().ok().copied(),
                                Some(&saved_path),
                            );
                        }
                        if let Err(error) = result {
                            form.set_feedback(&format!(
                                "Could not restore a saved project: {error}"
                            ));
                        }
                    }
                    RestoreUpdate::Skipped(identity, saved_path) => {
                        if let Some(identity) = identity {
                            skipped_identities.insert(saved_path.clone(), identity);
                            if let Some((_, checking)) = &mut pending_layout {
                                checking.remove(&identity);
                            }
                            identify_stopped_project(&mut panes, identity, None, Some(&saved_path));
                        }
                        skipped_restores += 1;
                        form.announce_skipped_project(skipped_restores);
                    }
                    RestoreUpdate::Finished => {
                        if skipped_restores == 0 {
                            form.finish_restore_notice(
                                "Choose a registered folder or enter a new folder path.",
                            );
                        }
                        finished = true;
                    }
                    RestoreUpdate::Unavailable(error) => {
                        preferences.unavailable();
                        form.set_feedback(&format!("Workspace preferences unavailable: {error}"));
                        finished = true;
                    }
                }
            }
            if finished {
                restore = None;
            }
        }
        if layout_changes.topology_changed() {
            pending_layout.take();
        } else if focus.launch.get().is_none() && layout.root().is_none() {
            if let Some((saved, checking)) = pending_layout.take() {
                match saved.saved.restore() {
                    Ok(mut first) => {
                        // Every workspace comes back with its panes stopped;
                        // the one that was showing is shown.
                        let others = std::mem::take(&mut first.workspaces);
                        let current = first.current;
                        let first_name = first
                            .name
                            .take()
                            .unwrap_or_else(|| crate::pane_layout::default_workspace_name(0));
                        let mut parts = vec![(first_name, first)];
                        parts.extend(others.into_iter().enumerate().map(|(index, (name, restored))| {
                            let name = if name.is_empty() {
                                crate::pane_layout::default_workspace_name(index + 1)
                            } else {
                                name
                            };
                            (name, restored)
                        }));
                        let mut spaces = Vec::with_capacity(parts.len());
                        for (name, restored) in parts {
                            for (id, identity) in restored.consoles {
                                number += 1;
                                let terminal = restored.terminals.contains(&id);
                                let project = identity
                                    .filter(|_| !terminal)
                                    .and_then(|id| registry.find_persistent(id))
                                    .map(ProjectId::Registered);
                                let mut pane = stopped_pane(
                                    id,
                                    project,
                                    format!("Console {number}"),
                                    focus.clone(),
                                    send,
                                    stopped_routes,
                                );
                                if let Some((_, remote)) = restored.ssh.iter().find(|(key, _)| *key == id) {
                                    pane.kind = PaneKind::Ssh;
                                    pane.remote = Some(RemotePane { snapshot: remote.clone(), restored: true });
                                } else if terminal {
                                    // A plain terminal comes back as a stopped
                                    // placeholder with no project to look for.
                                    pane.kind = PaneKind::Terminal;
                                }
                                if let Some((_, title)) =
                                    restored.titles.iter().find(|(console, _)| *console == id)
                                {
                                    pane.set_custom_title(title);
                                }
                                if terminal {
                                    pane.start_dir = restored
                                        .cwds
                                        .iter()
                                        .find(|(console, _)| *console == id)
                                        .map(|(_, dir)| dir.clone());
                                }
                                if let Some((_, record)) =
                                    restored.sessions.iter().find(|(console, _)| *console == id && pane.remote.is_none())
                                {
                                    harness_watch.restore(id, record.clone());
                                }
                                pane.saved_project = identity;
                                pane.checking_project = project.is_none()
                                    && identity.is_some_and(|id| checking.contains(&id));
                                pane.redraw_stopped();
                                panes.insert(id, pane);
                            }
                            spaces.push((name, restored.layout, restored.selected));
                        }
                        let (restored_spaces, shown, selected) = Workspaces::restore(spaces, current);
                        workspaces = restored_spaces;
                        layout = shown;
                        if let Some(id) = selected.or_else(|| layout.visible_consoles().into_iter().min()) {
                            focus.select(id);
                        }
                        layout_changes.restore_selection(focus.selected.get());
                        reproject = !panes.is_empty();
                    }
                    Err(error) => {
                        if let Some(form) = &mut registration {
                            form.set_feedback(&format!(
                                "Could not restore the pane layout: {error}"
                            ));
                        }
                    }
                }
            }
        }
        for outcome in preferences.poll() {
            if let Some(form) = &mut registration {
                use registration::PreferenceResult;
                match outcome {
                    PreferenceResult::Project(request, _, Ok(()))
                        if form.matches_preference_edit(request) =>
                    {
                        form.mark_preferences_saved();
                    }
                    PreferenceResult::Project(request, path, Err(error)) => {
                        if form.matches_preference_edit(request) {
                            form.show_forget(true);
                            form.set_feedback(&format!(
                                "Could not save workspace project: {error}"
                            ));
                        } else {
                            eprintln!("Could not save project {}: {error}", path.display());
                        }
                    }
                    PreferenceResult::PrepareForget(request, result) if matches!(project_forget, Some(ProjectForget::Preparing { request: expected, .. }) if expected == request) =>
                    {
                        let Some(ProjectForget::Preparing { project, .. }) = project_forget.take()
                        else {
                            unreachable!()
                        };
                        form.set_busy(false);
                        if form.matches_preference_edit(request) && focus.launch.get().is_some() {
                            match result {
                                Ok(permit) if form.selected_project() == Some(project) => {
                                    project_forget =
                                        Some(ProjectForget::Confirming { project, permit });
                                    form.arm_forget(project);
                                }
                                Ok(_) => form.set_feedback(
                                    "Project selection changed. Choose a folder again.",
                                ),
                                Err(error) => form.set_feedback(&format!(
                                    "Could not prepare to forget the project: {error}"
                                )),
                            }
                        }
                    }
                    PreferenceResult::ForgetProject(request, result) if matches!(project_forget, Some(ProjectForget::Saving { request: expected, .. }) if expected == request) =>
                    {
                        let Some(ProjectForget::Saving { project, .. }) = project_forget.take()
                        else {
                            unreachable!()
                        };
                        form.set_busy(false);
                        form.disarm_forget();
                        match result {
                            Ok(result) => {
                                // Only the recorded registration is removed. Existing
                                // consoles are checked before queueing this edit.
                                registry.remove(project);
                                if sticky_context
                                    .is_some_and(|carried| carried.project == ProjectId::Registered(project))
                                {
                                    sticky_context = None;
                                }
                                #[cfg(feature = "plant-link-check")]
                                {
                                    metadata.invalidate(project);
                                    let id = ProjectId::Registered(project);
                                    if let Some(reader) = &mut reader {
                                        reader.remove_plant(id);
                                    }
                                    if let Some(inspector) = &mut inspector {
                                        inspector.remove_registered_project(id);
                                    }
                                }
                                if result.layout_written.is_some() {
                                    layout_changes.committed(result.revision, focus.selected.get());
                                } else {
                                    layout_changes
                                        .advance_if_current(result.prior_revision, result.revision);
                                }
                                let message = if form.remove_project(project).is_ok() {
                                    String::from("Project forgotten. Its files were kept.")
                                } else {
                                    String::from(
                                        "Project forgotten. Reopen the workspace to refresh the chooser.",
                                    )
                                };
                                form.set_feedback(&message);
                            }
                            Err(error) => {
                                form.set_feedback(&format!("Could not forget the project: {error}"))
                            }
                        }
                    }
                    PreferenceResult::Forget(request, Ok(removed))
                        if form.matches_preference_edit(request) =>
                    {
                        form.show_forget(false);
                        form.set_feedback(&format!(
                            "Forgot {removed} unavailable saved project folders."
                        ));
                    }
                    PreferenceResult::Appearance(request, result) => {
                        if let Some(field) = appearance_requests
                            .iter()
                            .position(|id| *id == Some(request))
                        {
                            appearance_pending[field] = false;
                            appearance_errors[field] = result.is_err();
                            if field == 2 {
                                if let Some(limit) =
                                    pending_scrollback.take().filter(|_| result.is_ok())
                                {
                                    scrollback_limit = limit;
                                }
                            }
                        }
                        if let Err(error) = result {
                            eprintln!("Could not save workspace appearance: {error}");
                        }
                    }
                    PreferenceResult::Forget(request, Err(error)) => {
                        if form.matches_preference_edit(request) {
                            form.set_feedback(&format!(
                                "Could not forget unavailable projects: {error}"
                            ));
                        } else {
                            eprintln!("Could not forget unavailable projects: {error}");
                        }
                    }
                    PreferenceResult::Shortcuts(request, Err(error)) => {
                        let message = format!("Could not save the shortcuts: {error}");
                        match settings_panel.as_mut().filter(|panel| panel.is_open()) {
                            Some(panel) => panel.shortcuts_changed(Some(message)),
                            None => eprintln!("{message} (preference write {request})"),
                        }
                    }
                    PreferenceResult::Ssh(request, result) => {
                        let Some(selected) = ssh_writes.remove(&request) else { continue };
                        ssh_folders = match result {
                            Ok(rows) => rows,
                            Err(error) => {
                                folder_error(&mut launcher, &mut bookmarks_panel, &mut console_notice,
                                    format!("Could not save the SSH folder: {error}"));
                                continue;
                            }
                        };
                        let selected = selected.as_ref();
                        if let Some(panel) = launcher.as_mut().filter(|panel| panel.is_open()) {
                            panel.set_rows(project_rows(&registry, &launcher_records, &panes, &launcher_missing, &ssh_folders));
                            if let Some(target) = selected.filter(|t| t.kind == ssh::Kind::Project) {
                                panel.select_ssh(target);
                            }
                        }
                        if let Some(panel) = bookmarks_panel.as_mut().filter(|panel| panel.is_open()) {
                            panel.set_rows(bookmark_rows(&registry, &bookmark_records, &ssh_folders));
                            if let Some(target) = selected.filter(|t| t.kind == ssh::Kind::Bookmark) {
                                panel.select_ssh(target);
                            }
                        }
                    }
                    PreferenceResult::Bookmark(request, Err(error)) => {
                        let message = format!("Could not save the bookmarks: {error}");
                        match bookmarks_panel.as_mut().filter(|panel| panel.is_open()) {
                            Some(panel) => panel.set_banner(launcher::Banner::Error(message)),
                            None => eprintln!("{message} (preference write {request})"),
                        }
                    }
                    PreferenceResult::Launcher(request, Err(error)) => {
                        let message = format!("Could not save the project list: {error}");
                        match launcher.as_mut().filter(|panel| panel.is_open()) {
                            Some(panel) => panel.set_banner(launcher::Banner::Error(message)),
                            None => eprintln!("{message} (preference write {request})"),
                        }
                    }
                    _ => {}
                }
            }
        }
        if preferences.is_unavailable() {
            if !ssh_writes.is_empty() {
                ssh_writes.clear();
                folder_error(&mut launcher, &mut bookmarks_panel, &mut console_notice,
                    "Could not save SSH folders. Workspace preferences are unavailable.".into());
            }
            if project_forget.take().is_some() {
                if let Some(form) = &mut registration {
                    form.set_busy(false);
                    form.disarm_forget();
                    form.set_feedback(
                        "Could not forget the project: workspace preferences are unavailable.",
                    );
                }
            }
            pending_scrollback.take();
            for (failed, pending) in appearance_errors.iter_mut().zip(&mut appearance_pending) {
                *failed |= std::mem::take(pending);
            }
        }
        // A launch the Projects launcher started keeps terminal input gated
        // (`focus.launch`) but does not bring up the registration form.
        let was_choosing = focus.launch.get().is_some() && launcher_launch.is_none() && direct_open.is_none();
        let mut restore_console_focus = None;
        let mut focus_inspector = None;
        let mut restore_reader_focus = None;
        let mut picker_opened = None;
        if let Some(review) = &mut terminal_review {
            if review.console().is_some_and(|id| {
                focus.selected.get() != Some(id)
                    || !panes.contains_key(&id)
                    || !window.visible()
                    || !focus.observe_window()
            }) {
                review.clear();
                focus.review_blocks_input.set(false);
            }
        }
        while let Some(action) = receive.recv() {
            if focus.review_blocks_input.get() && !action.allowed_while_reviewing() {
                continue;
            }
            let mut keyboard_terminal_focus = false;
            let action = if let Action::PaneCommand(command, epoch, from_terminal) = action {
                focus.ownership.end_navigation_action();
                if !focus.observe_window()
                    || focus.ownership.epoch() != epoch
                    || focus.launch.get().is_some()
                    || focus.confirming_dialog.get()
                    || focus.review_blocks_input.get()
                {
                    continue;
                }
                keyboard_terminal_focus = from_terminal;
                match command {
                    // Without a launcher (a fixture) there is no project to
                    // pick from, so New console is the registration form.
                    PaneCommand::New if launcher.is_none() => Action::New,
                    PaneCommand::New => Action::NewConsole,
                    PaneCommand::NewTerminal => Action::NewTerminal,
                    PaneCommand::Projects => Action::OpenLauncher,
                    PaneCommand::Bookmarks => Action::OpenBookmarks,
                    PaneCommand::Settings => Action::OpenSettings,
                    PaneCommand::Sidebar => Action::SidebarKeyboard,
                    PaneCommand::Inspector => {
                        let request = reader.as_ref().and_then(|reader| {
                            chrome::right_bar_request(&focus, reader.panel_visible())
                        });
                        match request {
                            Some(action) => action,
                            None => continue,
                        }
                    }
                    PaneCommand::Rename => match focus.selected.get() {
                        Some(console) => Action::RenamePane(console),
                        None => continue,
                    },
                    PaneCommand::PaneMenu => {
                        // The keyboard path to the header's "..." menu: it opens
                        // for the selected console at the button's position.
                        let Some(console) = focus.selected.get() else {
                            continue;
                        };
                        let Some(pane) = panes.get(&console) else {
                            continue;
                        };
                        let harness_width = pane
                            .session
                            .as_ref()
                            .and_then(|session| {
                                session
                                    .try_borrow()
                                    .ok()
                                    .map(|session| pane_header::measure_harness(&session.harness))
                            })
                            .unwrap_or(0);
                        Action::PaneMenu(pane_menu::keyboard_request(
                            console,
                            (pane.frame.x(), pane.frame.y(), pane.frame.w()),
                            harness_width,
                        ))
                    }
                    PaneCommand::Split(axis) => Action::Split(axis),
                    PaneCommand::Zoom => Action::Zoom,
                    PaneCommand::Minimize => Action::Minimize,
                    PaneCommand::Close => match focus.selected.get() {
                        Some(console) => Action::CloseConsole(console),
                        None => continue,
                    },
                    PaneCommand::SelectOrder(order) => Action::SelectOrder(order),
                    PaneCommand::SelectAttention => Action::SelectAttention,
                    PaneCommand::SelectDirection(direction) => Action::SelectDirection(direction),
                    PaneCommand::Move(order) => Action::MoveConsole(order),
                    PaneCommand::MoveTo(console, target) => Action::MoveTo(console, target),
                    PaneCommand::ToggleArrange => Action::ToggleArrange,
                    PaneCommand::Workspace(command) => Action::Workspace(match command {
                        WorkspaceCommand::Show(index) => {
                            WorkspaceAction::Show(usize::from(index), None)
                        }
                        WorkspaceCommand::Next => WorkspaceAction::Step(true),
                        WorkspaceCommand::Previous => WorkspaceAction::Step(false),
                        WorkspaceCommand::New => WorkspaceAction::New,
                        WorkspaceCommand::Rename => WorkspaceAction::Rename,
                        WorkspaceCommand::Close => WorkspaceAction::Close,
                    }),
                    PaneCommand::MoveToWorkspace(console, target) => Action::Workspace(
                        WorkspaceAction::Move(console, target.map(usize::from)),
                    ),
                }
            } else {
                action
            };
            let action = match action {
                Action::Split(_) | Action::NewConsole => {
                    let remote = focus.selected.get().and_then(|id| panes.get(&id))
                        .and_then(|pane| pane.remote.as_ref());
                    if let Some(remote) = remote {
                        let placement = match action {
                            Action::Split(axis) => launcher::Placement::from_axis(axis),
                            _ => launcher::Placement::Automatic,
                        };
                        Action::OpenSsh(remote.snapshot.target.clone(), placement)
                    } else {
                        action
                    }
                }
                Action::StartExisting(stamp) if panes.get(&stamp.console).is_some_and(|p| p.kind == PaneKind::Ssh) => {
                    if !focus.owns(stamp) || !panes.get(&stamp.console)
                        .is_some_and(|pane| pane.start_label(registered_mode).is_some())
                    {
                        continue;
                    }
                    Action::RestartSsh(stamp.console)
                }
                Action::SshFolder(kind, event) => {
                    use ssh_dialog::Event;
                    let open = match kind {
                        ssh::Kind::Project => launcher.as_ref().is_some_and(launcher::Launcher::is_open),
                        ssh::Kind::Bookmark => bookmarks_panel.as_ref().is_some_and(bookmarks::Bookmarks::is_open),
                    };
                    if !open || !focus.observe_window() || focus.confirming_dialog.get() || focus.launch.get().is_some() {
                        continue;
                    }
                    let row = |target: &ssh::Target| {
                        ssh_folders.iter().find(|r| r.target == *target && target.kind == kind)
                    };
                    if let Event::Open(target, placement) = event {
                        if row(&target).is_none() {
                            continue;
                        }
                        Action::OpenSsh(target, placement)
                    } else {
                        let edit = match event {
                            Event::Add => {
                                let saved = focus.with_modal_dialog(
                                    || ssh_dialog::show(&mut window, kind),
                                    || refocus_open_panel(&mut launcher, &mut bookmarks_panel, &mut settings_panel),
                                );
                                claim_focused_overlay(&focus, &window, &root);
                                let Some(target) = saved else { continue };
                                if ssh_folders.iter().any(|r| target.matches_row(r)
                                    || (kind == ssh::Kind::Bookmark && target.same_folder(&r.target)))
                                {
                                    folder_error(&mut launcher, &mut bookmarks_panel, &mut console_notice,
                                        "This SSH folder is already saved. Remove it before changing its launch choice.".into());
                                    continue;
                                }
                                ssh::Edit::Add(ssh::Row::new(target))
                            }
                            Event::Open(..) => unreachable!(),
                            Event::TogglePin(target) => {
                                let Some(item) = row(&target) else { continue };
                                ssh::Edit::Pin(target, !item.pinned)
                            }
                            Event::Rename(target, name) => {
                                if row(&target).is_none() { continue; }
                                match kind {
                                    ssh::Kind::Project => launcher.as_mut().unwrap().end_rename(),
                                    ssh::Kind::Bookmark => bookmarks_panel.as_mut().unwrap().end_rename(),
                                }
                                ssh::Edit::Rename(target, name)
                            }
                            Event::Remove(target) => {
                                if row(&target).is_none() { continue; }
                                ssh::Edit::Remove(target)
                            }
                        };
                        if let Err(message) = queue_ssh_edit(&mut preferences, &mut preference_request,
                            &mut ssh_writes, edit)
                        {
                            folder_error(&mut launcher, &mut bookmarks_panel, &mut console_notice, message);
                        }
                        continue;
                    }
                }
                other => other,
            };
            match action {
                Action::OpenLauncher | Action::LocateFolder(_) => {
                    let Some(panel) = &mut launcher else {
                        continue;
                    };
                    if panel.is_open()
                        || focus.launch.get().is_some()
                        || !focus.observe_window()
                        || focus.confirming_dialog.get()
                        || focus.review_blocks_input.get()
                    {
                        continue;
                    }
                    if let Some(settings) = settings_panel.as_mut().filter(|s| s.is_open()) {
                        settings.close();
                    }
                    if let Some(other) = bookmarks_panel.as_mut().filter(|b| b.is_open()) {
                        other.close();
                    }
                    let rows = project_rows(&registry, &launcher_records, &panes, &launcher_missing, &ssh_folders);
                    let anchor = top_bar.projects_rect().map_or(12, |rect| rect.x);
                    panel.open(
                        (window.w(), window.h()),
                        top_bar::TOP_BAR_HEIGHT,
                        anchor,
                        rows,
                    );
                    if let Action::LocateFolder(id) = &action {
                        if let Some(path) = panes.get(id).and_then(|pane| pane.saved_path.clone()) {
                            panel.select_key(&path);
                        }
                    }
                    claim_focused_overlay(&focus, &window, &root);
                    continue;
                }
                Action::OpenSettings => {
                    let Some(panel) = &mut settings_panel else {
                        continue;
                    };
                    if panel.is_open() {
                        // The gear and the shortcut toggle the panel.
                        panel.close();
                        if let Some(id) = focus.selected.get() {
                            restore_console_focus = focus.gate_reader(id);
                        }
                        continue;
                    }
                    if focus.launch.get().is_some()
                        || !focus.observe_window()
                        || focus.confirming_dialog.get()
                        || focus.review_blocks_input.get()
                    {
                        continue;
                    }
                    if let Some(launcher) = launcher.as_mut().filter(|l| l.is_open()) {
                        launcher.close();
                    }
                    if let Some(other) = bookmarks_panel.as_mut().filter(|b| b.is_open()) {
                        other.close();
                    }
                    panel.open(
                        (window.w(), window.h()),
                        top_bar::TOP_BAR_HEIGHT,
                        settings_values(
                            text_size,
                            scrollback_limit,
                            pending_scrollback.is_some(),
                            reader.as_ref().is_none_or(|r| r.hides_on_terminal_click()),
                            resume_sessions,
                            power_saving,
                            paste_warning,
                            pane_bar_half,
                    ),
                    );
                    claim_focused_overlay(&focus, &window, &root);
                    continue;
                }
                Action::PowerSaving(enabled) => {
                    // Applied at once and saved; the environment switch keeps
                    // the mode on whatever the saved choice is. The top bar and
                    // an open Settings panel read `power_saving` every turn.
                    power_saving = enabled || power_saving_forced;
                    redraw_gate.set_power_saving(power_saving);
                    if registered_mode {
                        appearance_request = appearance_request.wrapping_add(1);
                        appearance_requests[7] = Some(appearance_request);
                        if preferences
                            .submit(registration::PreferenceEdit::Appearance(
                                appearance_request,
                                registration::AppearanceEdit::PowerSaving(enabled),
                            ))
                            .is_ok()
                        {
                            appearance_pending[7] = true;
                        } else {
                            appearance_pending[7] = false;
                            appearance_errors[7] = true;
                        }
                    }
                    if let Some(panel) = settings_panel.as_mut().filter(|panel| panel.is_open()) {
                        panel.set_values(settings_values(
                            text_size,
                            scrollback_limit,
                            pending_scrollback.is_some(),
                            reader.as_ref().is_none_or(|r| r.hides_on_terminal_click()),
                            resume_sessions,
                            power_saving,
                            paste_warning,
                            pane_bar_half,
                    ));
                    }
                    continue;
                }
                Action::Settings(event) => {
                    use settings::Event;
                    let Some(panel) = &mut settings_panel else {
                        continue;
                    };
                    if !panel.is_open() {
                        continue;
                    }
                    let appearance = match event {
                        Event::HideInspector(enabled) => {
                            // A preference, not an appearance change: the reader
                            // takes it and the layout save persists it.
                            if let Some(reader) = &mut reader {
                                reader.set_hide_on_terminal_click(enabled);
                            }
                            panel.set_values(settings_values(
                                text_size,
                                scrollback_limit,
                                pending_scrollback.is_some(),
                                enabled,
                                resume_sessions,
                                power_saving,
                                paste_warning,
                                pane_bar_half,
                        ));
                            continue;
                        }
                        Event::ResumeSessions(enabled) => {
                            // Saved at once, like an appearance choice; the
                            // panel's other values do not change.
                            resume_sessions = enabled;
                            resume_chosen = true;
                            if registered_mode {
                                appearance_request = appearance_request.wrapping_add(1);
                                if let Err(error) = preferences.submit(
                                    registration::PreferenceEdit::Appearance(
                                        appearance_request,
                                        registration::AppearanceEdit::ResumeSessions(enabled),
                                    ),
                                ) {
                                    eprintln!("Could not queue the resume setting: {error}");
                                }
                            }
                            panel.set_values(settings_values(
                                text_size,
                                scrollback_limit,
                                pending_scrollback.is_some(),
                                reader.as_ref().is_none_or(|r| r.hides_on_terminal_click()),
                                resume_sessions,
                                power_saving,
                                paste_warning,
                                pane_bar_half,
                        ));
                            continue;
                        }
                        Event::PowerSaving(enabled) => {
                            // The one path the top bar's battery button takes too.
                            send.send(Action::PowerSaving(enabled));
                            continue;
                        }
                        Event::PasteWarning(enabled) => {
                            // Saved at once; it decides from the next paste on
                            // and never answers, sends or withdraws a question
                            // already shown (SPEC-0002 §6.5 held_question).
                            paste_warning = enabled;
                            paste_warning_chosen = true;
                            if registered_mode {
                                appearance_request = appearance_request.wrapping_add(1);
                                if let Err(error) = preferences.submit(
                                    registration::PreferenceEdit::Appearance(
                                        appearance_request,
                                        registration::AppearanceEdit::ConfirmMultilinePaste(
                                            enabled,
                                        ),
                                    ),
                                ) {
                                    eprintln!("Could not queue the paste warning setting: {error}");
                                }
                            }
                            panel.set_values(settings_values(
                                text_size,
                                scrollback_limit,
                                pending_scrollback.is_some(),
                                reader.as_ref().is_none_or(|r| r.hides_on_terminal_click()),
                                resume_sessions,
                                power_saving,
                                paste_warning,
                                pane_bar_half,
                        ));
                            continue;
                        }
                        Event::PaneBarHalf(half) => {
                            // Applied at once: this turn's layout pass projects
                            // the panes again and each console gets one resize;
                            // saved like the other choices.
                            pane_bar_half = half;
                            pane_bar_chosen = true;
                            pane_header::BarHeight::from_half(half).set_current();
                            if registered_mode {
                                appearance_request = appearance_request.wrapping_add(1);
                                if let Err(error) = preferences.submit(
                                    registration::PreferenceEdit::Appearance(
                                        appearance_request,
                                        registration::AppearanceEdit::PaneBarHalf(half),
                                    ),
                                ) {
                                    eprintln!("Could not queue the terminal bar height setting: {error}");
                                }
                            }
                            panel.set_values(settings_values(
                                text_size,
                                scrollback_limit,
                                pending_scrollback.is_some(),
                                reader.as_ref().is_none_or(|r| r.hides_on_terminal_click()),
                                resume_sessions,
                                power_saving,
                                paste_warning,
                                pane_bar_half,
                            ));
                            continue;
                        }
                        Event::Shortcut(edit) => {
                            if edit == shortcuts::Edit::ResetAll {
                                let confirmed = focus.confirm(
                                    "Put every shortcut back to its default? The shortcuts you changed or cleared are forgotten.",
                                    "Keep my shortcuts",
                                    "Reset all shortcuts",
                                );
                                if !confirmed {
                                    panel.shortcuts_changed(None);
                                    continue;
                                }
                            }
                            let note = match shortcuts::apply(edit) {
                                Ok(()) => {
                                    preference_request = preference_request.wrapping_add(1);
                                    if registered_mode {
                                        preferences
                                            .submit(registration::PreferenceEdit::Shortcuts(
                                                preference_request,
                                                shortcuts::stored(),
                                            ))
                                            .err()
                                            .map(|error| {
                                                format!("Applied, but could not be saved: {error}")
                                            })
                                    } else {
                                        None
                                    }
                                }
                                Err(refusal) => Some(refusal.message()),
                            };
                            panel.shortcuts_changed(note);
                            continue;
                        }
                        Event::Dismiss => {
                            panel.close();
                            if let Some(id) = focus.selected.get() {
                                restore_console_focus = focus.gate_reader(id);
                            }
                            continue;
                        }
                        Event::Theme(theme) => AppearanceAction::SetTheme(theme),
                        Event::UiColors(colors) => AppearanceAction::UiColors(colors),
                        Event::ResetColours(kind) => AppearanceAction::ResetColours(kind),
                        Event::TerminalMode(mode) => AppearanceAction::TerminalMode(mode),
                        Event::TerminalColor(token, value) => {
                            AppearanceAction::TerminalColor(token, value)
                        }
                        Event::TextStep(direction) => AppearanceAction::StepText(direction),
                        Event::Scrollback(limit) => AppearanceAction::Scrollback(limit),
                    };
                    // The same gate, confirmation and persistence as the footer
                    // controls these replace.
                    send.send(Action::Appearance(
                        appearance,
                        focus.ownership.begin_navigation_action(),
                    ));
                    continue;
                }
                Action::Launcher(event) => {
                    use launcher::Event;
                    let Some(panel) = &mut launcher else {
                        continue;
                    };
                    if !panel.is_open() {
                        continue;
                    }
                    // `close`: dismiss the panel. `form`: then open the
                    // registration form, so the keyboard goes there instead of
                    // back to the console.
                    let mut close = false;
                    let mut form = false;
                    // A folder to choose: where the chooser starts, and the saved
                    // project it relocates (none for "Open project directory…").
                    let mut pick: Option<(Option<PathBuf>, Option<PathBuf>)> = None;
                    let mut picked_text: Option<String> = None;
                    match event {
                        Event::Ssh(event) => send.send(Action::SshFolder(ssh::Kind::Project, event)),
                        Event::Dismiss => {
                            if launcher_launch.take().is_some() {
                                // Escape during startup cancels that launch.
                                if let Some(pending) = &pending_launch {
                                    pending.job.cancel();
                                }
                                focus.launch.set(None);
                            }
                            close = true;
                        }
                        Event::SetHarness { key, harness } => {
                            let record =
                                launcher::update_record(&mut launcher_records, &key, |record| {
                                    record.harness = Some(harness)
                                });
                            if let Err(message) = queue_launcher_record(
                                &mut preferences,
                                &mut preference_request,
                                record,
                            ) {
                                panel.set_banner(launcher::Banner::Error(message));
                            }
                            panel.set_rows(project_rows(&registry, &launcher_records, &panes, &launcher_missing, &ssh_folders));
                        }
                        Event::TogglePin { key } => {
                            let pinned = !launcher_records
                                .iter()
                                .any(|record| record.path == key && record.pinned);
                            let record =
                                launcher::update_record(&mut launcher_records, &key, |record| {
                                    record.pinned = pinned
                                });
                            if let Err(message) = queue_launcher_record(
                                &mut preferences,
                                &mut preference_request,
                                record,
                            ) {
                                panel.set_banner(launcher::Banner::Error(message));
                            }
                            panel.set_rows(project_rows(&registry, &launcher_records, &panes, &launcher_missing, &ssh_folders));
                        }
                        Event::Remove { key } => {
                            // History only: the registration, any open console
                            // and the folder itself are untouched.
                            let record =
                                launcher::update_record(&mut launcher_records, &key, |record| {
                                    record.hidden = true;
                                    record.pinned = false;
                                });
                            if let Err(message) = queue_launcher_record(
                                &mut preferences,
                                &mut preference_request,
                                record,
                            ) {
                                panel.set_banner(launcher::Banner::Error(message));
                            }
                            panel.set_rows(project_rows(&registry, &launcher_records, &panes, &launcher_missing, &ssh_folders));
                        }
                        Event::Relocate { key } => {
                            let usual = folder_picker::start_directory(
                                &launcher_records,
                                registration::harness::user_home().as_deref(),
                            );
                            pick = Some((folder_picker::relocate_start(&key, usual), Some(key)));
                        }
                        Event::OtherExecutable { project } => {
                            close = true;
                            form = true;
                            sidebar_new_project.set(project.map(ProjectId::Registered));
                        }
                        Event::OpenDirectory => {
                            let usual = folder_picker::start_directory(
                                &launcher_records,
                                registration::harness::user_home().as_deref(),
                            );
                            pick = Some((usual, None));
                        }
                        Event::Open {
                            key,
                            project,
                            harness,
                            placement,
                        } => {
                            let attempt = begin_project_console!(key, project, harness, placement);
                            match attempt {
                                Ok(()) => panel.set_banner(launcher::Banner::Busy(format!(
                                    "Starting {} in {}…",
                                    harness.label(),
                                    launcher::folder_name(&key)
                                ))),
                                Err(message) => {
                                    panel.set_banner(launcher::Banner::Error(message))
                                }
                            }
                        }
                    }
                    if let Some((start, relocating)) = pick {
                        // The system's chooser names a folder; the registration
                        // flow below treats it as if it had been typed. It runs
                        // here, from the event loop, with no state borrowed, and
                        // keeps window ownership (`with_modal_dialog`).
                        match folder_picker::pick(&focus, start, || panel.focus_search()) {
                            // Cancelled: nothing changes and the launcher stays open.
                            folder_picker::Outcome::Cancelled => {}
                            folder_picker::Outcome::Unusable(message) => {
                                panel.set_banner(launcher::Banner::Error(message.into()))
                            }
                            folder_picker::Outcome::Chosen(text) => {
                                // Relocate finds a project whose folder is missing or
                                // was replaced. One whose folder is, as the chooser
                                // returns, still in place keeps its records as they
                                // are, whatever was chosen, even when a failed launch
                                // left its row marked unavailable (SPEC-0002 §4.6):
                                // the banner says so, the stale mark is cleared, and
                                // nothing else runs.
                                let present = relocating.as_ref().and_then(|key| {
                                    launcher_rows(&registry, &launcher_records, &panes, &launcher_missing)
                                        .into_iter()
                                        .find(|row| {
                                            row.key.local() == Some(key)
                                                && relocate_still_in_place(row, &registry, &skipped_identities)
                                        })
                                });
                                if let Some(row) = present {
                                    if let Some(key) = row.key.local() { launcher_missing.remove(key); }
                                    panel.set_rows(project_rows(&registry, &launcher_records, &panes, &launcher_missing, &ssh_folders));
                                    panel.set_banner(launcher::Banner::Error(
                                        launcher::relocate_refused_message(&row.name),
                                    ));
                                } else {
                                    if let Some(form) = &mut registration {
                                        form.set_feedback(&match &relocating {
                                            Some(key) => format!(
                                                "Relocate {}: registering the chosen folder…",
                                                launcher::folder_name(key)
                                            ),
                                            None => "Registering the chosen folder…".to_owned(),
                                        });
                                    }
                                    if relocating.is_none() {
                                        direct_open = Some(panel.placement());
                                    }
                                    launcher_relocating = relocating;
                                    picked_text = Some(text);
                                    close = true;
                                    form = true;
                                }
                            }
                        }
                    }
                    if close {
                        let _ = panel.close();
                        if form {
                            send.send(Action::New);
                            if let Some(text) = picked_text.take() {
                                send.send(Action::RegisterPicked(text));
                            }
                        } else if let Some(id) = focus.selected.get() {
                            restore_console_focus = focus.gate_reader(id);
                        }
                    }
                    continue;
                }
                Action::OpenBookmarks => {
                    let Some(panel) = &mut bookmarks_panel else {
                        continue;
                    };
                    if panel.is_open() {
                        // The pill and the shortcut toggle the panel.
                        panel.close();
                        if let Some(id) = focus.selected.get() {
                            restore_console_focus = focus.gate_reader(id);
                        }
                        continue;
                    }
                    if focus.launch.get().is_some()
                        || !focus.observe_window()
                        || focus.confirming_dialog.get()
                        || focus.review_blocks_input.get()
                    {
                        continue;
                    }
                    if let Some(other) = settings_panel.as_mut().filter(|s| s.is_open()) {
                        other.close();
                    }
                    if let Some(other) = launcher.as_mut().filter(|l| l.is_open()) {
                        other.close();
                    }
                    let rows = bookmark_rows(&registry, &bookmark_records, &ssh_folders);
                    let anchor = top_bar.bookmarks_rect().map_or(12, |rect| rect.x);
                    panel.open(
                        (window.w(), window.h()),
                        top_bar::TOP_BAR_HEIGHT,
                        anchor,
                        rows,
                    );
                    claim_focused_overlay(&focus, &window, &root);
                    continue;
                }
                Action::Bookmarks(event) => {
                    use bookmarks::Event;
                    let Some(panel) = &mut bookmarks_panel else {
                        continue;
                    };
                    if !panel.is_open() {
                        continue;
                    }
                    let mut close = false;
                    let mut pick = false;
                    match event {
                        Event::Ssh(event) => send.send(Action::SshFolder(ssh::Kind::Bookmark, event)),
                        Event::Dismiss => close = true,
                        Event::TogglePin { key } => {
                            if let Some(record) =
                                bookmark_records.iter_mut().find(|record| record.path == key)
                            {
                                record.pinned = !record.pinned;
                                let edit = registration::BookmarkEdit::Upsert(record.clone());
                                if let Err(message) = queue_bookmark_edit(
                                    &mut preferences,
                                    &mut preference_request,
                                    edit,
                                ) {
                                    panel.set_banner(launcher::Banner::Error(message));
                                }
                            }
                            panel.set_rows(bookmark_rows(&registry, &bookmark_records, &ssh_folders));
                        }
                        Event::Remove { key } => {
                            // The list only: the folder and any terminal in it
                            // are untouched.
                            if registration::remove_bookmark(&mut bookmark_records, &key) {
                                if let Err(message) = queue_bookmark_edit(
                                    &mut preferences,
                                    &mut preference_request,
                                    registration::BookmarkEdit::Remove(key),
                                ) {
                                    panel.set_banner(launcher::Banner::Error(message));
                                }
                            }
                            panel.set_rows(bookmark_rows(&registry, &bookmark_records, &ssh_folders));
                        }
                        Event::Rename { key, name } => {
                            // An empty name brings the folder's own name back.
                            let name = registration::clean_name(&name);
                            if let Some(record) =
                                bookmark_records.iter_mut().find(|record| record.path == key)
                            {
                                record.name = if name.is_empty() {
                                    registration::default_name(&key)
                                } else {
                                    name
                                };
                                let edit = registration::BookmarkEdit::Upsert(record.clone());
                                if let Err(message) = queue_bookmark_edit(
                                    &mut preferences,
                                    &mut preference_request,
                                    edit,
                                ) {
                                    panel.set_banner(launcher::Banner::Error(message));
                                }
                            }
                            panel.end_rename();
                            panel.set_rows(bookmark_rows(&registry, &bookmark_records, &ssh_folders));
                        }
                        Event::AddFolder => pick = true,
                        Event::Open {
                            key,
                            name,
                            placement,
                        } => {
                            if key.is_dir() {
                                // The same path as New terminal, started in the
                                // bookmark's folder and titled with its name.
                                next_terminal_placement = Some(placement);
                                next_terminal_start = Some(TerminalStart {
                                    dir: key,
                                    title: name,
                                });
                                send.send(Action::NewTerminal);
                            } else {
                                panel.set_banner(launcher::Banner::Error(
                                    bookmarks::unavailable_message(&name),
                                ));
                                panel.set_rows(bookmark_rows(&registry, &bookmark_records, &ssh_folders));
                            }
                        }
                    }
                    if pick {
                        let usual = bookmark_records
                            .iter()
                            .max_by_key(|record| record.last_opened)
                            .and_then(|record| record.path.parent())
                            .filter(|parent| parent.is_dir())
                            .map(Path::to_owned)
                            .or_else(registration::harness::user_home);
                        match folder_picker::pick(&focus, usual, || panel.focus_search()) {
                            folder_picker::Outcome::Cancelled => {}
                            folder_picker::Outcome::Unusable(message) => {
                                panel.set_banner(launcher::Banner::Error(message.into()))
                            }
                            folder_picker::Outcome::Chosen(text) => {
                                let outcome = bookmarks::add_folder(
                                    &mut bookmark_records,
                                    Path::new(&text),
                                    &registered_folders(&registry),
                                    unix_now(),
                                );
                                match outcome {
                                    bookmarks::Added::New(edit) => {
                                        let key = match &edit {
                                            registration::BookmarkEdit::Upsert(record) => {
                                                Some(record.path.clone())
                                            }
                                            registration::BookmarkEdit::Remove(_) => None,
                                        };
                                        if let Err(message) = queue_bookmark_edit(
                                            &mut preferences,
                                            &mut preference_request,
                                            edit,
                                        ) {
                                            panel.set_banner(launcher::Banner::Error(message));
                                        }
                                        panel.set_rows(bookmark_rows(&registry, &bookmark_records, &ssh_folders));
                                        if let Some(key) = key {
                                            panel.select_key(&key);
                                        }
                                    }
                                    bookmarks::Added::Existing(key) => {
                                        panel.set_banner(launcher::Banner::Busy(format!(
                                            "{} is already bookmarked.",
                                            launcher::folder_name(&key)
                                        )));
                                        panel.select_key(&key);
                                    }
                                    bookmarks::Added::Refused(message) => {
                                        panel.set_banner(launcher::Banner::Error(message))
                                    }
                                }
                            }
                        }
                    }
                    if close {
                        panel.close();
                        if let Some(id) = focus.selected.get() {
                            restore_console_focus = focus.gate_reader(id);
                        }
                    }
                    continue;
                }
                Action::BookmarkTerminal(id) => {
                    // The terminal's folder is asked of its shell now, once.
                    let Some(pane) = panes
                        .get_mut(&id)
                        .filter(|pane| pane.kind == PaneKind::Terminal)
                    else {
                        continue;
                    };
                    let answer = pane
                        .session
                        .as_ref()
                        .and_then(|session| session.try_borrow().ok())
                        .map(|session| session.shell_working_directory());
                    let folder = match answer {
                        Some(Ok(folder)) => {
                            pane.last_cwd = Some(folder.clone());
                            Ok(folder)
                        }
                        Some(Err(reason)) => pane
                            .last_cwd
                            .clone()
                            .ok_or_else(|| reason.message().to_owned()),
                        None => Err("This terminal has no shell to ask.".to_owned()),
                    };
                    let message = match folder {
                        Err(message) => message,
                        Ok(folder) => match bookmarks::add_folder(
                            &mut bookmark_records,
                            &folder,
                            &registered_folders(&registry),
                            unix_now(),
                        ) {
                            bookmarks::Added::New(edit) => {
                                let name = match &edit {
                                    registration::BookmarkEdit::Upsert(record) => {
                                        record.name.clone()
                                    }
                                    registration::BookmarkEdit::Remove(_) => String::new(),
                                };
                                match queue_bookmark_edit(
                                    &mut preferences,
                                    &mut preference_request,
                                    edit,
                                ) {
                                    Ok(()) => match shortcuts::display(PaneCommand::Bookmarks) {
                                        Some(chord) => format!(
                                            "Bookmarked {name}. {chord} opens your bookmarks."
                                        ),
                                        None => format!("Bookmarked {name}."),
                                    },
                                    Err(message) => message,
                                }
                            }
                            bookmarks::Added::Existing(key) => {
                                format!("{} is already bookmarked.", launcher::folder_name(&key))
                            }
                            bookmarks::Added::Refused(message) => message,
                        },
                    };
                    console_notice = Some((message, Instant::now()));
                    continue;
                }
                Action::RegisterPicked(text) => {
                    // The form is open (the `New` queued before this opened it).
                    if focus.launch.get().is_some() {
                        if let Some(form) = &mut registration {
                            form.set_path(&text);
                            if let Some(request) = form.register_request(&focus) {
                                send.send(Action::ProjectForm(request));
                            }
                        }
                    }
                    continue;
                }
                Action::ConsoleNotice(text) => {
                    console_notice = Some((text, Instant::now()));
                    continue;
                }
                Action::NewConsole => {
                    // Another console in the project of the selected console,
                    // started the way the launcher's Open starts one (same
                    // validation, the project's stored harness, Automatic
                    // placement). With no such project there is nothing to
                    // continue from, so the Projects launcher opens instead.
                    let selected_project = focus
                        .selected
                        .get()
                        .and_then(|id| panes.get(&id))
                        .and_then(|pane| selected_project_folder(pane, &registry));
                    let launcher::NewConsole::Open {
                        key,
                        project,
                        harness,
                        placement,
                    } = launcher::new_console(selected_project, &launcher_records)
                    else {
                        send.send(Action::OpenLauncher);
                        continue;
                    };
                    // An open panel closes when the console opens (the launch
                    // result below); a launch that fails leaves it.
                    // No "starting" notice on success: a strip that appears and
                    // goes again would re-lay out the work area under the new
                    // console and take its keyboard focus with it.
                    if let Err(message) = begin_project_console!(key, project, harness, placement) {
                        console_notice = Some((message, Instant::now()));
                    }
                    continue;
                }
                // A pane's Split follows what the console is: a plain terminal
                // splits into another plain terminal, a project console into
                // another console of the same project (its stored harness). Any
                // other console keeps the launch form.
                Action::Split(axis)
                    if focus.selected.get().is_some_and(|id| {
                        focus.is_plain_terminal(id)
                            || panes
                                .get(&id)
                                .and_then(|pane| selected_project_folder(pane, &registry))
                                .is_some()
                    }) =>
                {
                    let placement = launcher::Placement::from_axis(axis);
                    let selected_id = focus.selected.get().expect("guarded above");
                    if focus.is_plain_terminal(selected_id) {
                        next_terminal_placement = Some(placement);
                        send.send(Action::NewTerminal);
                        continue;
                    }
                    let selected_project = panes
                        .get(&selected_id)
                        .and_then(|pane| selected_project_folder(pane, &registry));
                    let launcher::NewConsole::Open {
                        key,
                        project,
                        harness,
                        ..
                    } = launcher::new_console(selected_project, &launcher_records)
                    else {
                        continue;
                    };
                    if let Err(message) = begin_project_console!(key, project, harness, placement) {
                        console_notice = Some((message, Instant::now()));
                    }
                    continue;
                }
                Action::NewTerminal | Action::OpenSsh(..) | Action::RestartSsh(_) => {
                    // Local and SSH terminals share placement, capacity and PTY
                    // ownership. Only a local launch consumes a local bookmark.
                    let (start, placement, existing) = match &action {
                        Action::OpenSsh(_, placement) => (None, *placement, None),
                        Action::RestartSsh(id) => (None, launcher::Placement::Automatic, Some(*id)),
                        _ => (next_terminal_start.take(), next_terminal_placement.take()
                            .unwrap_or(launcher::Placement::Automatic), None),
                    };
                    let attempt = (|| -> Result<(ConsoleId, Session, Option<RemotePane>), String> {
                        if !registered_mode || registration.is_none() {
                            return Err("Terminals are not available here.".to_owned());
                        }
                        if pending_launch.is_some()
                            || pending_retirement.is_some()
                            || launcher_launch.is_some()
                            || focus.launch.get().is_some()
                        {
                            return Err("Another console is still starting.".to_owned());
                        }
                        let cwd = match &start {
                            // Never home in place of a folder that is gone.
                            Some(start) if start.dir.is_dir() => start.dir.clone(),
                            Some(start) => {
                                return Err(bookmarks::unavailable_message(&start.title))
                            }
                            None => registration::harness::user_home().ok_or(
                                "Your home folder could not be found. Set HOME and try again.",
                            )?,
                        };
                        let target = existing.map(LaunchTarget::Existing).unwrap_or_else(||
                            launcher::placement_target(placement, focus.selected.get()));
                        registered_console_capacity(&layout, workspaces.hidden_total(), target)?;
                        let size = initial_console_size(
                            &layout,
                            target,
                            launch_bounds(
                                &window,
                                inspector.as_ref(),
                                sidebar.as_ref().map_or(0, sidebar::Sidebar::width),
                            ),
                            text_size,
                        )
                        .ok_or_else(|| launcher::infeasible_split(placement))?;
                        if panes.try_reserve(1).is_err() {
                            return Err("Unable to allocate another console".to_owned());
                        }
                        let lease = admission.reserve().map_err(str::to_owned)?;
                        let (remote, resume) = match &action {
                            Action::OpenSsh(target, _) => {
                                let snapshot = ssh::Pane::new(target.clone()).map_err(|e| e.to_string())?;
                                (Some(RemotePane { snapshot, restored: false }), false)
                            }
                            Action::RestartSsh(id) => {
                                let previous = panes.get(id).and_then(|p| p.remote.as_ref())
                                    .ok_or("Missing SSH target")?;
                                let (remote, resume) = previous.restart(*id, &panes, resume_sessions)
                                    .map_err(|e| e.to_string())?;
                                (Some(remote), resume)
                            }
                            _ => (None, false),
                        };
                        let mut session = if let Some(remote) = &remote {
                            let command = ssh::command(&remote.snapshot, resume).map_err(|e| e.to_string())?;
                            let mut session = Session::open_command_with_admission(command, &cwd, false, size, Some(lease))
                                .map_err(|e| format!("Could not start SSH: {e}"))?;
                            session.harness = remote.snapshot.target.program.label().to_owned();
                            session
                        } else {
                            let shell = registration::harness::user_shell();
                            Session::open_plain_terminal(&shell, &cwd, size, lease)
                                .map_err(|error| format!("Could not start {}: {error}", shell.display()))?
                        };
                        let Some(id) = existing.or_else(|| allocate_slot(&mut layout, target)) else {
                            let _ = session.abort_registered_startup();
                            closing.extend(
                                session.begin_shutdown(Instant::now() + SESSION_SHUTDOWN_TIMEOUT),
                            );
                            return Err("Unable to allocate another console".to_owned());
                        };
                        Ok((id, session, remote))
                    })();
                    match attempt {
                        Ok((id, session, remote)) => {
                            close_open_panel(
                                &mut launcher,
                                &mut bookmarks_panel,
                                &mut settings_panel,
                            );
                            layout_changes.mark_topology_changed();
                            let (title, custom) = if existing.is_some() {
                                focus.paste.discard_session(id);
                                let previous = remove_pane(&focus, &mut panes, id).expect("SSH pane");
                                let labels = (previous.title.clone(), previous.custom_title());
                                if let Some(old) = previous.remove_frame() {
                                    closing.extend(old.borrow_mut().begin_shutdown(Instant::now() + SESSION_SHUTDOWN_TIMEOUT));
                                }
                                labels
                            } else {
                                number += 1;
                                (format!("Console {number}"), String::new())
                            };
                            let mut pane = new_pane(
                                session,
                                id,
                                if remote.is_some() { PaneKind::Ssh } else { PaneKind::Terminal },
                                None,
                                title,
                                focus.clone(),
                                send,
                                reader_enabled.then_some(send),
                                review_enabled,
                                inspector_enabled.then_some(send),
                                document_reader,
                                send,
                            );
                            pane.remote = remote;
                            pane.set_custom_title(&custom);
                            if let Action::OpenSsh(target, _) = &action {
                                // Split and New console can outlive the snapshot's saved row.
                                if ssh_folders.iter().any(|row| row.target == *target) {
                                    if let Err(message) = queue_ssh_edit(&mut preferences, &mut preference_request,
                                        &mut ssh_writes, ssh::Edit::Touch(target.clone(), unix_now()))
                                    {
                                        console_notice = Some((message, Instant::now()));
                                    }
                                }
                            }
                            if let Some(start) = start {
                                // The title is the user's text: they can edit or
                                // clear it. The folder is remembered with the
                                // layout, and the bookmark counts as opened now.
                                pane.set_custom_title(&start.title);
                                pane.last_cwd = Some(start.dir.clone());
                                if let Some(record) = bookmark_records
                                    .iter_mut()
                                    .find(|record| record.path == start.dir)
                                {
                                    record.last_opened = unix_now();
                                    let edit = registration::BookmarkEdit::Upsert(record.clone());
                                    if let Err(message) = queue_bookmark_edit(
                                        &mut preferences,
                                        &mut preference_request,
                                        edit,
                                    ) {
                                        eprintln!("{message}");
                                    }
                                }
                                pane.start_dir = Some(start.dir);
                            }
                            panes.insert(id, pane);
                            focus.select(id);
                            restore_console_focus = focus.gate_reader(id);
                            reproject = true;
                        }
                        Err(message) => {
                            folder_error(&mut launcher, &mut bookmarks_panel, &mut console_notice, message);
                        }
                    }
                    continue;
                }
                Action::TerminalFind(stamp, command, query) => {
                    let Some(find) = active_find.as_mut().filter(|find| {
                        find.stamp == stamp
                            && focus.find_owner.get() == Some(stamp.console)
                            && focus.observe_window()
                            && focus.keeps_selection(stamp)
                    }) else {
                        continue;
                    };
                    let Some(pane) = panes.get_mut(&stamp.console) else {
                        continue;
                    };
                    let Some(session) = &pane.session else {
                        continue;
                    };
                    match command {
                        terminal_find::Command::Done => {
                            active_find = None;
                            find_dispatch_stamp.set(None);
                            focus.find_owner.set(None);
                            focus.find_hit.set(None);
                            find_bar.clear();
                            pane.frame.redraw();
                            restore_console_focus = Some(stamp);
                        }
                        terminal_find::Command::Edit => {
                            find.search = None;
                            focus.find_hit.set(None);
                            find_bar.status.set_label("Enter to search");
                            pane.frame.redraw();
                        }
                        command => {
                            let Some(query) = query else { continue };
                            let mut session = session.borrow_mut();
                            if query != find.query
                                || find.search.is_none()
                                || find.revision != session.terminal_revision
                            {
                                find.query = query;
                                find.revision = session.terminal_revision;
                                find.first_move = command;
                                focus.find_hit.set(None);
                                match terminal_find::Search::new(&session.term, &find.query) {
                                    Ok(search) => {
                                        find_bar.status.set_label("Searching retained output…");
                                        find.search = Some(search);
                                        app::awake();
                                    }
                                    Err(message) => {
                                        find.search = None;
                                        find_bar.status.set_label(message);
                                    }
                                }
                                pane.frame.redraw();
                            } else if let Some(search) = find.search.as_mut() {
                                if let Some(hit) = search.step(command) {
                                    hit.show(&mut session.term);
                                    focus
                                        .find_hit
                                        .set(Some((stamp.console, find.revision, hit)));
                                    find_bar.status.set_label(&search.status());
                                    pane.frame.redraw();
                                }
                            }
                        }
                    }
                    continue;
                }
                Action::ResolveMultilinePaste(serial, confirm) => {
                    if pending_multiline
                        .as_ref()
                        .is_some_and(|pending| pending.serial == serial)
                    {
                        let pending = pending_multiline
                            .take()
                            .expect("matched paste confirmation");
                        paste_confirmation_target.set(None);
                        focus.confirming_dialog.set(false);
                        if let Some(session) = pending.session(&panes) {
                            let mut session = session.borrow_mut();
                            // P3: the captured text is encoded for the mode in
                            // effect after up to `OUTPUT_CHUNKS_PER_RECEIVE`
                            // pending output chunks. Cancel sends nothing and
                            // leaves Enter free (SPEC-0002
                            // CANCEL_OR_WITHDRAWAL_NEVER_BLOCKS_ENTER); a Paste
                            // anyway that sends nothing says why
                            // (`paste_anyway_notice`).
                            session.receive();
                            let current = paste_confirmation.panel.visible_r()
                                && pending.is_current(&focus, &session);
                            if confirm {
                                let input_held =
                                    session.keyboard_input_paused(session.keyboard_rejection_epoch);
                                let running =
                                    session.exit_status.is_none() && !session.connection_closed;
                                if current && !input_held {
                                    session.paste_clipboard(Ok(Some(pending.text)), pending.rejection_epoch);
                                } else if let Some(notice) =
                                    multiline_paste::paste_anyway_notice(current, input_held, running)
                                {
                                    session.input_notice = Some(notice.into());
                                }
                            }
                            if let Some(pane) = panes.get_mut(&pending.console) {
                                pane.frame.redraw();
                            }
                            // The console takes the keyboard back by the rule
                            // that kept the question up, not by ownership.
                            if current {
                                restore_console_focus = Some(FocusStamp {
                                    console: pending.console,
                                    ownership_epoch: focus.ownership.epoch(),
                                });
                            }
                        }
                    }
                    continue;
                }
                Action::ApplyConsoleControl(kind, serial) => {
                    focus.ownership.end_navigation_action();
                    if registered_mode && !focus.confirming_dialog.get() {
                        let target = match kind {
                            ConsoleControl::Stop => &stop_target,
                            ConsoleControl::ClearHistory => &clear_target,
                            ConsoleControl::RetryResize => &resize_retry_target,
                            ConsoleControl::ReturnLive => &return_live_target,
                        };
                        let request = target
                            .borrow()
                            .clone()
                            .filter(|request| request.serial == serial);
                        if let Some((request, session)) = request.and_then(|request| {
                            request
                                .session(&focus, &panes)
                                .map(|session| (request, session))
                        }) {
                            if kind == ConsoleControl::RetryResize {
                                let visible = panes
                                    .get(&request.stamp.console)
                                    .is_some_and(|pane| pane.frame.visible_r());
                                if visible && session.borrow_mut().retry_resize() {
                                    app::awake();
                                }
                                continue;
                            }
                            if kind == ConsoleControl::ReturnLive {
                                let id = request.stamp.console;
                                if let Some(pane) =
                                    panes.get_mut(&id).filter(|pane| pane.frame.visible_r())
                                {
                                    if focus.paste.scroll_viewport(
                                        id,
                                        &mut session.borrow_mut(),
                                        alacritty_terminal::grid::Scroll::Bottom,
                                    ) {
                                        pane.pointer.borrow_mut().leave();
                                        pane.frame.redraw();
                                    }
                                }
                                continue;
                            }
                            if kind == ConsoleControl::Stop {
                                let id = request.stamp.console;
                                let pane = panes.get_mut(&id).expect("validated stop pane");
                                pane.pointer_queue.reset();
                                focus.paste.finish_pointer(
                                    id,
                                    &mut session.borrow_mut(),
                                    &mut pane.pointer.borrow_mut(),
                                );
                                if focus.input.get() == Some(id) {
                                    focus.set_input(None);
                                }
                            }
                            stop_confirmation.configure(kind == ConsoleControl::ClearHistory);
                            focus.confirming_dialog.set(true);
                            confirmation_target.replace(Some(request));
                        }
                    }
                    continue;
                }
                Action::ResolveConsoleConfirmation(serial, confirm) => {
                    if confirmation_target
                        .borrow()
                        .as_ref()
                        .is_some_and(|target| target.serial == serial)
                    {
                        let request = confirmation_target
                            .replace(None)
                            .expect("matched confirmation");
                        if request.kind == ConsoleControl::ClearHistory {
                            pending_clear_history = Some(PendingClearHistory {
                                request,
                                confirmed: confirm,
                            });
                            continue;
                        }
                        focus.confirming_dialog.set(false);
                        if confirm {
                            if let Some(session) = request.session(&focus, &panes) {
                                let id = request.stamp.console;
                                focus.paste.discard_session(id);
                                let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
                                closing
                                    .extend(session.borrow_mut().stop_preserving_output(deadline));
                                if let Some(pane) = panes.get_mut(&id) {
                                    pane.frame.redraw();
                                }
                            }
                        }
                    }
                    continue;
                }
                Action::Appearance(action, epoch) => {
                    focus.ownership.end_navigation_action();
                    // An appearance change the gates refuse used to vanish. Say
                    // so in the Settings panel: the change was not applied.
                    let refusal = if !registered_mode {
                        Some("appearance changes are saved only in a registered workspace")
                    } else if !shell_showing {
                        Some("a form, find bar or dialog is open")
                    } else if !focus.observe_window() {
                        Some("the window is not active; click it and try again")
                    } else if focus.launch.get().is_some() {
                        Some("a console is being launched")
                    } else if focus.review_blocks_input.get() || focus.confirming_dialog.get() {
                        Some("a dialog or the terminal review is open")
                    } else {
                        None
                    };
                    if let (Some(reason), true) = (refusal, focus.ownership.epoch() == epoch) {
                        if let Some(panel) = &mut settings_panel {
                            // The note goes under the control that was used.
                            let scope = match action {
                                AppearanceAction::TerminalMode(_)
                                | AppearanceAction::ResetColours(settings::ResetKind::Terminal)
                                | AppearanceAction::TerminalColor(..) => settings::Scope::Terminal,
                                AppearanceAction::StepText(_) => settings::Scope::Text,
                                AppearanceAction::Scrollback(_) => settings::Scope::Scrollback,
                                _ => settings::Scope::Interface,
                            };
                            panel.set_message(Some(settings::Message {
                                scope,
                                applied: false,
                                text: format!("Not applied: {reason}."),
                            }));
                        }
                    }
                    if refusal.is_some() || focus.ownership.epoch() != epoch {
                        continue;
                    }
                    // The theme button leaves native keyboard focus alone.
                    // Keep the terminal's logical keyboard owner in sync.
                    if !matches!(action, AppearanceAction::ToggleTheme) {
                        clear_console_input(&focus, &mut panes);
                    }
                    let (field, edit) = match action {
                        AppearanceAction::Focus => {
                            // Ctrl+Shift+F10 used to focus the footer's theme button.
                            // Theme, text size and scrollback live in Settings now, so
                            // the same shortcut opens that panel.
                            if settings_panel.as_ref().is_some_and(|panel| !panel.is_open()) {
                                send.send(Action::OpenSettings);
                            }
                            continue;
                        }
                        AppearanceAction::ToggleTheme | AppearanceAction::SetTheme(_) => {
                            let theme = match action {
                                AppearanceAction::SetTheme(theme) => theme,
                                _ => theme::Theme::current().next(),
                            };
                            if theme == theme::Theme::current() {
                                continue;
                            }
                            // Choosing a theme card shows that theme's own colours, so the
                            // changed interface colours are cleared and saved. The sun
                            // button (a quick cycle) keeps them.
                            if matches!(action, AppearanceAction::SetTheme(_))
                                && theme::clear_ui_overrides()
                            {
                                appearance_request = appearance_request.wrapping_add(1);
                                appearance_requests[5] = Some(appearance_request);
                                if preferences
                                    .submit(registration::PreferenceEdit::Appearance(
                                        appearance_request,
                                        registration::AppearanceEdit::UiColors(
                                            theme::UiOverrides::default(),
                                        ),
                                    ))
                                    .is_ok()
                                {
                                    appearance_pending[5] = true;
                                } else {
                                    appearance_errors[5] = true;
                                }
                            }
                            theme.apply();
                            theme.style_native_chrome(&window);
                            // The terminal palette is its own setting; keep it
                            // readable on the new interface (Match mode follows it).
                            terminal_palette::restore(
                                Some(terminal_palette::mode()),
                                terminal_palette::overrides(),
                            );
                            (0, registration::AppearanceEdit::Theme(theme))
                        }
                        AppearanceAction::UiColors(colors) => {
                            let theme = theme::Theme::current();
                            let colors = theme::effective_overrides(theme, colors);
                            theme::set_ui_overrides(colors);
                            theme.apply();
                            (5, registration::AppearanceEdit::UiColors(colors))
                        }
                        AppearanceAction::ResetColours(kind) => {
                            use settings::ResetKind;
                            let theme = theme::Theme::current();
                            if kind == ResetKind::All {
                                // The terminal half goes through its own save; the
                                // interface half below is this arm's own edit.
                                terminal_palette::reset_overrides();
                                appearance_request = appearance_request.wrapping_add(1);
                                appearance_requests[6] = Some(appearance_request);
                                if preferences
                                    .submit(registration::PreferenceEdit::Appearance(
                                        appearance_request,
                                        registration::AppearanceEdit::Terminal(terminal_prefs()),
                                    ))
                                    .is_ok()
                                {
                                    appearance_pending[6] = true;
                                } else {
                                    appearance_errors[6] = true;
                                }
                            }
                            if kind == ResetKind::Terminal {
                                terminal_palette::reset_overrides();
                                (6, registration::AppearanceEdit::Terminal(terminal_prefs()))
                            } else {
                                theme::set_ui_overrides(theme::UiOverrides::default());
                                theme.apply();
                                (
                                    5,
                                    registration::AppearanceEdit::UiColors(
                                        theme::UiOverrides::default(),
                                    ),
                                )
                            }
                        }
                        AppearanceAction::TerminalMode(mode) => {
                            terminal_palette::restore(Some(mode), terminal_palette::overrides());
                            (6, registration::AppearanceEdit::Terminal(terminal_prefs()))
                        }
                        AppearanceAction::TerminalColor(token, value) => {
                            if terminal_palette::set_override(token, value).is_err() {
                                continue;
                            }
                            (6, registration::AppearanceEdit::Terminal(terminal_prefs()))
                        }
                        AppearanceAction::Scrollback(limit) => {
                            if limit == scrollback_limit || pending_scrollback.is_some() {
                                continue;
                            }
                            if limit.lines() < scrollback_limit.lines() {
                                let confirmed = focus.confirm(
                                    "Lowering the limit discards older terminal history in this window. Apply the lower limit?",
                                    "Keep current limit",
                                    "Lower limit",
                                );
                                if !confirmed {
                                    continue;
                                }
                            }
                            (2, registration::AppearanceEdit::Scrollback(limit))
                        }
                        AppearanceAction::StepText(direction) => {
                            let Some(text) = text_size.step(direction) else {
                                continue;
                            };
                            text_size = text;
                            (1, registration::AppearanceEdit::Text(text))
                        }
                    };
                    appearance_request = appearance_request.wrapping_add(1);
                    appearance_requests[field] = Some(appearance_request);
                    if let Err(error) = preferences.submit(
                        registration::PreferenceEdit::Appearance(appearance_request, edit),
                    ) {
                        eprintln!("Could not queue workspace appearance: {error}");
                        appearance_pending[field] = false;
                        appearance_errors[field] = true;
                    } else {
                        appearance_pending[field] = true;
                        if let registration::AppearanceEdit::Scrollback(limit) = edit {
                            pending_scrollback = Some(limit);
                        }
                    }
                    app::redraw();
                    continue;
                }
                Action::Capture => {
                    if !allow_trials || document_reader {
                        continue;
                    }
                    if let Some(directory) =
                        std::env::var_os("CYPRESS_TERMINAL_FIXTURE_CAPTURE_DIR")
                    {
                        match crate::capture::capture_window(
                            &mut window,
                            std::path::Path::new(&directory),
                        ) {
                            Ok(path) => {
                                eprintln!("Private fixture capture saved: {}", path.display())
                            }
                            Err(error) => eprintln!("Fixture capture failed: {error}"),
                        }
                    }
                    continue;
                }
                Action::Review(event) => {
                    let Some(review) = &mut terminal_review else {
                        continue;
                    };
                    match event {
                        terminal_review::Event::Refresh(revision)
                            if review.accepts(revision) && focus.observe_window() =>
                        {
                            if let Some(console) = review.console() {
                                if let Some(pane) = panes
                                    .get(&console)
                                    .filter(|_| focus.selected.get() == Some(console))
                                {
                                    review.capture(console, pane, true);
                                }
                            }
                        }
                        terminal_review::Event::Close(revision) if review.accepts(revision) => {
                            review.clear();
                            focus.review_blocks_input.set(false);
                            return_from_review = true;
                        }
                        _ => {}
                    }
                    continue;
                }
                Action::Accessibility(request, action_epoch) => {
                    let gated_intent = accessibility::inspector_target(request.target)
                        || accessibility::pane_control_intent(&request);
                    if action_epoch.is_none() && gated_intent {
                        continue;
                    }
                    if action_epoch.is_some_and(|epoch| {
                        !focus.observe_window() || focus.ownership.epoch() != epoch
                    }) {
                        if gated_intent {
                            focus.ownership.end_navigation_action();
                        }
                        continue;
                    }
                    if focus.review_blocks_input.get() {
                        if let Some(review) = &mut terminal_review {
                            review.ax_action(&request);
                        }
                        if gated_intent && action_epoch.is_some() {
                            focus.ownership.end_navigation_action();
                        }
                        continue;
                    }
                    if terminal_review::is_target(request.target) {
                        continue;
                    }
                    if let Some(accessibility) = &mut accessibility {
                        if request.target.0 >= reader::ax::READER_ID_START {
                            if let Some(reader) = &mut reader {
                                reader.select(focus.reader_context(&panes));
                                if focus.observe_window() && focus.launch.get().is_none() {
                                    if let Some((ticket, revision, event)) =
                                        reader.ax_action(&request)
                                    {
                                        if let Some(stamp) = focus
                                            .selected
                                            .get()
                                            .and_then(|id| focus.gate_reader(id))
                                        {
                                            send.send(Action::Reader(
                                                Some(stamp),
                                                Some(ticket),
                                                Some(revision),
                                                event,
                                            ));
                                        }
                                    }
                                }
                            }
                        } else if request.target.0 >= inspector::NODE_BASE {
                            if let Some(inspector) = &mut inspector {
                                inspector.set_context(frame_context(
                                    &focus,
                                    &panes,
                                    &mut sticky_context,
                                    layout.visible().root().is_some(),
                                ));
                                inspector
                                    .sync_presentation(window.w(), inspector_resize_epoch.get());
                                if let Some((_, revision, event)) = inspector.ax_event(&request) {
                                    if let Some(stamp) = focus.gate_page() {
                                        send.send(Action::Inspector(
                                            Some(stamp),
                                            Some(revision),
                                            event,
                                        ));
                                    }
                                }
                            }
                        } else if let Some(id) = accessibility::requested_console(&request, &panes)
                        {
                            // Button AX actions enqueue their normal callbacks too.
                            send.send(Action::FocusPane(id));
                        } else {
                            if !registration
                                .as_mut()
                                .is_some_and(|form| form.ax_dispatch(&request))
                            {
                                accessibility.dispatch(request);
                            }
                        }
                    }
                    if gated_intent && action_epoch.is_some() {
                        focus.ownership.end_navigation_action();
                    }
                    continue;
                }
                Action::TerminalMenu(id, x, y) => {
                    pending_terminal_menu = Some((id, x, y));
                    continue;
                }
                Action::PaneMenu(request) => {
                    pending_pane_menu = Some(request);
                    continue;
                }
                Action::RenamePane(id) => {
                    if renamer.is_active() {
                        continue;
                    }
                    if !pane_rename::may_rename(
                        focus.observe_window(),
                        focus.launch.get().is_some(),
                        focus.confirming_dialog.get(),
                        focus.review_blocks_input.get(),
                    ) {
                        continue;
                    }
                    let Some(pane) = panes.get_mut(&id).filter(|pane| pane.frame.visible_r()) else {
                        continue;
                    };
                    let harness_width = pane
                        .session
                        .as_ref()
                        .and_then(|session| {
                            session
                                .try_borrow()
                                .ok()
                                .map(|session| pane_header::measure_harness(&session.harness))
                        })
                        .unwrap_or(0);
                    let (prefix, suffix, custom) = {
                        let label = pane.project_label.borrow();
                        let (prefix, suffix) =
                            pane_header::editable_parts(&pane.title, &label.name, label.plain);
                        (prefix, suffix, label.custom.clone())
                    };
                    let (prefix_w, suffix_w) = pane_header::measure_parts(&prefix, &suffix);
                    let pill =
                        pane_header::editor_pill(pane.frame.w(), harness_width, prefix_w, suffix_w);
                    let input = pane_header::editor_input(pill);
                    let frame = (pane.frame.x(), pane.frame.y(), pane.frame.w(), pane.frame.h());
                    pane.project_label.borrow_mut().editing = true;
                    pane.frame.redraw();
                    renamer.begin(
                        id,
                        frame,
                        (frame.0 + input.x, frame.1 + input.y, input.w, input.h),
                        &custom,
                    );
                    claim_focused_overlay(&focus, &window, &root);
                    continue;
                }
                Action::RenameEnd(commit, refocus) => {
                    if let Some((id, text)) = renamer.finish() {
                        if let Some(pane) = panes.get_mut(&id) {
                            pane.project_label.borrow_mut().editing = false;
                            if commit && pane.set_custom_title(&text) {
                                layout_changes.mark_topology_changed();
                            }
                            pane.frame.redraw();
                        }
                        if refocus {
                            send.send(Action::FocusPane(id));
                        }
                    }
                    continue;
                }
                Action::Workspace(WorkspaceAction::Rename) => {
                    if workspace_editor.is_active() || renamer.is_active() {
                        continue;
                    }
                    if !pane_rename::may_rename(
                        focus.observe_window(),
                        focus.launch.get().is_some(),
                        focus.confirming_dialog.get(),
                        focus.review_blocks_input.get(),
                    ) {
                        continue;
                    }
                    let current = workspaces.current();
                    // The chip grows for the editor first; the editor then
                    // takes the grown chip's rectangle.
                    workspace_editor.grow_chip(Some(current));
                    let Some(rect) = top_bar.workspace_rect() else {
                        workspace_editor.grow_chip(None);
                        continue;
                    };
                    // Nothing refuses the rename from here: the editor replaces
                    // an open panel, so leaving it finds a console that takes
                    // the keyboard (SPEC-0002
                    // RENAME_OVER_AN_OPEN_PANEL_CLOSES_THE_PANEL).
                    close_open_panel(&mut launcher, &mut bookmarks_panel, &mut settings_panel);
                    let name = workspaces.name(current).unwrap_or_default().to_owned();
                    workspace_editor.begin(current, (rect.x, rect.y, rect.w, rect.h), &name);
                    claim_focused_overlay(&focus, &window, &root);
                    continue;
                }
                Action::Workspace(WorkspaceAction::RenameEnd(commit, refocus)) => {
                    if let Some((index, text)) = workspace_editor.finish() {
                        if commit && workspaces.rename(index, &registration::sanitize_title(&text)) {
                            layout_changes.mark_topology_changed();
                        }
                        if refocus {
                            if let Some(id) = focus.selected.get() {
                                send.send(Action::FocusPane(id));
                            }
                        }
                    }
                    continue;
                }
                Action::Workspace(WorkspaceAction::Menu(x, y)) => {
                    pending_workspace_menu = Some(WorkspaceMenu::Folded(x, y));
                    continue;
                }
                Action::SidebarKeyboard => {
                    if focus.observe_window()
                        && focus.launch.get().is_none()
                        && !focus.confirming_dialog.get()
                    {
                        if let Some(sidebar) = &mut sidebar {
                            if sidebar.begin_keyboard() {
                                focus.claim(&sidebar.widget);
                                if let Some(inspector) = &mut inspector {
                                    inspector.end_key_session();
                                }
                            }
                        }
                    }
                    continue;
                }
                Action::DrillStep(delta) => {
                    if let (Some(drill), Some(inspector)) = (&drill, &mut inspector) {
                        // On Resume Reader the arrows go nowhere.
                        if inspector.header_stop() != inspector::page_keys::Stop::Section {
                            continue;
                        }
                        inspector.end_key_session();
                        let (destination, section) = {
                            let state = drill.state.borrow();
                            (state.destination, state.section)
                        };
                        let sections = destination.sections();
                        let stamp = focus.selected.get().and_then(|id| focus.gate_reader(id));
                        if let (Some(index), Some(stamp)) =
                            (sections.iter().position(|s| *s == section), stamp)
                        {
                            let count = sections.len() as i32;
                            let next = sections[(index as i32 + delta).rem_euclid(count) as usize];
                            if next != section {
                                send.send(Action::Inspector(
                                    Some(stamp),
                                    None,
                                    inspector::Event::Select(next),
                                ));
                            }
                        }
                    }
                    continue;
                }
                Action::TopBarMenu(x, y) => {
                    if focus.observe_window() && focus.launch.get().is_none() {
                        // Next console and Arrange work in the shown workspace.
                        let shown = layout.visible_consoles().len();
                        let availability = top_bar::MoreAvailability {
                            new_terminal: registered_mode,
                            next_console: shown > 1,
                            attention: last_attention_count,
                            arrange: arrangement_enabled.then_some(shown > 1),
                            references: reader_enabled.then_some(references_ready),
                            power_saving,
                            power_saving_forced,
                        };
                        let switcher = top_bar.switcher.borrow().clone();
                        // The menu's focus hand-off settles before the choice
                        // runs: read later, it would end a name editor Rename
                        // workspace has just opened.
                        let chosen = focus.with_popup_menu(|| {
                            top_bar::choose_more(availability, &switcher, x, y)
                        });
                        if let Some(choice) = chosen {
                            top_bar::apply_more(choice, &focus, send);
                        }
                    }
                    continue;
                }
                Action::FocusPane(id) => {
                    // A leave queued by a surface (the sidebar session's Escape,
                    // Done arranging, a name editor, the launch card, the review)
                    // or an accessibility request: the console takes the keyboard
                    // when this turn ends, after any reprojection it queued.
                    if panes.contains_key(&id) && !layout.is_minimized(id) {
                        if focus.selected.get() != Some(id) {
                            focus.select(id);
                        }
                        restore_console_focus = Some(FocusStamp {
                            console: id,
                            ownership_epoch: focus.ownership.epoch(),
                        });
                    }
                    continue;
                }
                Action::SearchProject => {
                    // The chord asks as the search field does; the request
                    // below does nothing with no project shown (§7.8 Q7).
                    if let Some(stamp) = focus.selected.get().and_then(|id| focus.gate_reader(id)) {
                        send.send(Action::Inspector(
                            Some(stamp),
                            None,
                            inspector::Event::Open(inspector::Section::Search),
                        ));
                    }
                    continue;
                }
                Action::Inspector(stamp, ax_revision, event) => {
                    let by_pointer = pointer_nav.replace(false);
                    // Search with nothing to search (no project shown) does
                    // nothing, from every sender: an open panel keeps the
                    // keyboard and no sidebar page opens (SPEC-0002
                    // SEARCH_OVER_AN_OPEN_PANEL_CLOSES_THE_PANEL).
                    if matches!(event, inspector::Event::Open(inspector::Section::Search))
                        && !focus.shows_project.get()
                    {
                        continue;
                    }
                    if let Some(inspector) = &mut inspector {
                        // The project the frame shows, so a request from the
                        // page beside a plain terminal is for the project it
                        // carries (SPEC-0002 §6.9 `page_request`).
                        let current = frame_context(
                            &focus,
                            &panes,
                            &mut sticky_context,
                            layout.visible().root().is_some(),
                        );
                        inspector.set_context(current);
                        let placement =
                            inspector.sync_presentation(window.w(), inspector_resize_epoch.get());
                        let authorized = stamp.map_or_else(
                            || {
                                focus.reader_context(&panes).is_none()
                                    && focus.observe_window()
                                    && focus.launch.get().is_none()
                            },
                            |stamp| focus.owns(stamp),
                        );
                        if authorized
                            && ax_revision.is_none_or(|revision| inspector.ax_revision_is(revision))
                        {
                            let width = window.w();
                            // Where the keyboard goes when the sidebar is left:
                            // the console, also beside an open document; the
                            // reader only where it covers the consoles (SPEC-0002
                            // LEAVING_A_SURFACE_RETURNS_THE_KEYBOARD_TO_ITS_CONSOLE).
                            let reader_covers = work_area::presentation(
                                inspector::Placement::Hidden,
                                false,
                                reader.as_ref(),
                                width,
                            )
                            .reader_full;
                            let reader_has_keyboard = reader.as_ref().is_some_and(|reader| {
                                app::focus().is_some_and(|focused| focused.inside(&reader.panel))
                            });
                            focus.yield_terminal_find();
                            clear_console_input(&focus, &mut panes);
                            // A keyboard session is on the sidebar's list or on
                            // the header of its page (Ctrl+Shift+E).
                            let session = !by_pointer
                                && sidebar.as_ref().is_some_and(sidebar::Sidebar::in_session);
                            match event {
                                inspector::Event::Step(delta) => {
                                    let stop = inspector.step_keys(session, delta);
                                    if matches!(
                                        stop,
                                        inspector::page_keys::Stop::Section
                                            | inspector::page_keys::Stop::Resume
                                    ) {
                                        if let Some(sidebar) = &mut sidebar {
                                            if sidebar.begin_keyboard() {
                                                focus.claim(&sidebar.widget);
                                            }
                                        }
                                    } else {
                                        focus.claim(&inspector.panel);
                                    }
                                }
                                inspector::Event::Press => {
                                    if inspector.header_stop() == inspector::page_keys::Stop::Resume {
                                        if let Some(serial) = inspector.resume_serial() {
                                            send.send(Action::Inspector(
                                                stamp,
                                                None,
                                                inspector::Event::ResumeReader(serial),
                                            ));
                                        }
                                    }
                                }
                                // Escape in a session goes to the destinations;
                                // a second one, there, to the console.
                                inspector::Event::Close
                                    if session || (!by_pointer && inspector.in_key_session()) =>
                                {
                                    inspector.end_key_session();
                                    inspector.set_open(width, false);
                                    focus_inspector = None;
                                    if let Some(sidebar) = &mut sidebar {
                                        if sidebar.begin_keyboard() {
                                            focus.claim(&sidebar.widget);
                                        }
                                    }
                                }
                                inspector::Event::Toggle
                                    if sidebar.is_some()
                                        && placement != inspector::Placement::WorkArea =>
                                {
                                    // The sidebar is always present: the toggle
                                    // collapses it to the rail or expands it.
                                    if let Some(sidebar) = &mut sidebar {
                                        sidebar.set(|state| state.toggle());
                                        sidebar_persist.set(true);
                                    }
                                    // The keyboard stays where it was: a
                                    // document that holds it keeps its claim.
                                    if reader_covers {
                                        restore_reader_focus = stamp;
                                    } else if !reader_has_keyboard {
                                        restore_console_focus = stamp;
                                    }
                                }
                                inspector::Event::Open(section) => {
                                    // A section opened over a panel replaces it, as
                                    // one panel replaces another, and takes the
                                    // keyboard the panel held even when the pointer
                                    // asked. With no console shown the panel stays
                                    // and nothing opens (SPEC-0002
                                    // SEARCH_OVER_AN_OPEN_PANEL_CLOSES_THE_PANEL).
                                    let replaced = layout.visible().root().is_some()
                                        && close_open_panel(
                                            &mut launcher,
                                            &mut bookmarks_panel,
                                            &mut settings_panel,
                                        );
                                    inspector.open_section(width, section);
                                    inspector.end_key_session();
                                    if session && section == inspector::Section::Search {
                                        inspector.key_session_to_query();
                                    }
                                    if !by_pointer || replaced {
                                        focus_inspector = Some(stamp);
                                    }
                                    restore_console_focus = None;
                                    restore_reader_focus = None;
                                }
                                inspector::Event::Toggle
                                    if placement == inspector::Placement::Hidden =>
                                {
                                    inspector.set_open(width, true);
                                    focus_inspector = Some(stamp);
                                    restore_console_focus = None;
                                    restore_reader_focus = None;
                                }
                                inspector::Event::Toggle | inspector::Event::Close => {
                                    inspector.set_open(width, false);
                                    focus_inspector = None;
                                    if reader_covers {
                                        restore_reader_focus = stamp;
                                    } else {
                                        restore_console_focus = stamp;
                                    }
                                }
                                inspector::Event::Select(section)
                                    if placement != inspector::Placement::Hidden =>
                                {
                                    inspector.select(section);
                                    // A session stays on the section it steps
                                    // through; a Search project page opens in
                                    // its query.
                                    let search = section == inspector::Section::Search;
                                    if session && search {
                                        inspector.key_session_to_query();
                                    }
                                    if !by_pointer && (search || !session) {
                                        focus_inspector = Some(stamp);
                                    }
                                    restore_console_focus = None;
                                    restore_reader_focus = None;
                                }
                                inspector::Event::Select(_) => {}
                                #[cfg(feature = "plant-link-check")]
                                inspector::Event::Refresh => {
                                    inspector.refresh_catalog();
                                    // Pressed by key, the button keeps the keyboard.
                                    if !inspector.in_key_session() {
                                        focus_inspector = Some(stamp);
                                    }
                                    if let Some(ProjectId::Registered(id)) =
                                        current.map(|context| context.project)
                                    {
                                        metadata.invalidate(id);
                                        if let Some(reader) = &mut reader {
                                            reader.refresh_with_records();
                                        }
                                        #[cfg(all(feature = "plant-link-check", any(target_os = "macos", target_os = "linux", windows)))]
                                        if let Some(watch) = &mut project_watch {
                                            watch.set(None);
                                        }
                                    }
                                }
                                inspector::Event::Page(amount, revision) => {
                                    inspector.turn_page(amount, revision);
                                }
                                inspector::Event::GraphView(index, revision) => {
                                    inspector.toggle_graph_view(index, revision);
                                }
                                inspector::Event::CatalogSupplement(index, revision) => {
                                    inspector.open_detail_supplement(index, revision);
                                }
                                inspector::Event::ContractMappings(index, revision) => {
                                    inspector.open_contract_mappings(index, revision);
                                }
                                inspector::Event::GraphFilter(query, revision) => {
                                    inspector.filter_graph(query, revision);
                                }
                                inspector::Event::FilterCatalog(query, revision) => {
                                    inspector.filter_catalog(query, revision);
                                }
                                inspector::Event::ResumeReader(serial) => {
                                    #[cfg(feature = "plant-link-check")]
                                    if inspector.presents_resume(serial)
                                        && (!registered_mode
                                            || current.is_some_and(|context| {
                                                inspector.has_selected_plant(context)
                                            }))
                                    {
                                        if let Some(reader) = &mut reader {
                                            reader.select(current);
                                            if reader.resume_document(serial) {
                                                inspector
                                                    .close_compact_for_record(window.w(), current);
                                                focus_inspector = None;
                                                restore_console_focus = None;
                                                restore_reader_focus = stamp;
                                            }
                                        }
                                    }
                                    #[cfg(not(feature = "plant-link-check"))]
                                    let _ = serial;
                                }
                                inspector::Event::SearchScope(scope, revision) => {
                                    inspector.set_search_scope(scope, revision);
                                }
                                inspector::Event::SearchEdited(query) => {
                                    inspector.edit_search(&query);
                                }
                                inspector::Event::SearchSubmit(query) => {
                                    inspector.submit_search(query)
                                }
                                inspector::Event::FocusRecord(index, revision) => {
                                    inspector.focus_record(index, revision);
                                    focus.claim(&inspector.panel);
                                }
                                inspector::Event::OpenRecord(index, revision) => {
                                    if let Some(path) = inspector.record(index, revision).cloned() {
                                        if inspector.is_fixture() {
                                            let fixture = match path.path.to_str() {
                                                Some("docs/graph/plans/fixture/evidence.jsonl") => {
                                                    Some(reader::EVIDENCE_FIXTURE)
                                                }
                                                Some("docs/graph/changelog.md")
                                                    if inspector.is_recorded_usage() =>
                                                {
                                                    Some(reader::USAGE_FIXTURE)
                                                }
                                                _ => None,
                                            };
                                            if let Some(token) = fixture {
                                                if let Some(reader) = reader.as_mut() {
                                                    reader.select(current);
                                                    reader.handle(reader::Event::Open(
                                                        token.to_owned(),
                                                    ));
                                                    inspector.close_compact(window.w());
                                                    focus_inspector = None;
                                                    restore_console_focus = None;
                                                    restore_reader_focus = stamp;
                                                }
                                            } else if inspector.is_search() {
                                                if let Some((reader, token)) = reader.as_mut().zip(
                                                    reader::fixture_document_reference(&path.path),
                                                ) {
                                                    reader.select(current);
                                                    reader.handle(reader::Event::Open(
                                                        token.to_owned(),
                                                    ));
                                                    inspector.close_compact(window.w());
                                                    focus_inspector = None;
                                                    restore_console_focus = None;
                                                    restore_reader_focus = stamp;
                                                } else {
                                                    inspector.fixture_record_unavailable();
                                                }
                                            } else {
                                                inspector.fixture_record_unavailable();
                                            }
                                        }
                                        #[cfg(feature = "plant-link-check")]
                                        if !inspector.is_fixture() {
                                            if let (Some(reader), Some(version)) =
                                                (&mut reader, path.version)
                                            {
                                                let event = if let Some(offset) = path.offset {
                                                    let query = inspector.search_query();
                                                    if query.is_none()
                                                        && !inspector.has_authored_source_offsets()
                                                    {
                                                        continue;
                                                    }
                                                    reader::Event::OpenSourceRecord(
                                                        crate::document_search::DocumentHit {
                                                            path: path.path,
                                                            offset,
                                                            version,
                                                        },
                                                        query.map(str::to_owned),
                                                    )
                                                } else {
                                                    let origin = path.graph_origin.map(|origin| {
                                                        (origin.path, origin.version)
                                                    });
                                                    reader::Event::OpenCatalogRecord(
                                                        path.path, version, origin,
                                                    )
                                                };
                                                reader.select(current);
                                                reader.handle(event);
                                                inspector
                                                    .close_compact_for_record(window.w(), current);
                                                focus_inspector = None;
                                                restore_console_focus = None;
                                                restore_reader_focus = stamp;
                                            }
                                        }
                                        #[cfg(not(feature = "plant-link-check"))]
                                        let _ = path;
                                    }
                                }
                            }
                        }
                    }
                    continue;
                }
                Action::Reader(stamp, ticket, ax_revision, event) => {
                    if let Some(reader) = &mut reader {
                        reader.select(focus.reader_context(&panes));
                        let intentional_open = ticket.is_none()
                            && matches!(
                                &event,
                                reader::Event::FindReferences
                                    | reader::Event::Open(_)
                                    | reader::Event::Expand
                            );
                        let inspector_covers_reader = inspector.as_ref().is_some_and(|inspector| {
                            inspector.placement(window.w()) == inspector::Placement::WorkArea
                        });
                        // The panel's own layout events need no project, and an
                        // event on the open document is bound by its ticket, so
                        // both act with a plain terminal selected; the layout
                        // events alone act with no console selected.
                        let layout_only = reader::binding::needs_no_document(&event);
                        let authorized = match stamp {
                            Some(stamp) => {
                                focus.owns(stamp)
                                    && (layout_only
                                        || ticket.is_some()
                                        || panes
                                            .get(&stamp.console)
                                            .and_then(|pane| pane.project)
                                            .is_some_and(|project| reader.supports_project(project)))
                            }
                            None => {
                                layout_only
                                    && focus.selected.get().is_none()
                                    && focus.observe_window()
                                    && focus.launch.get().is_none()
                            }
                        };
                        if authorized
                            && ticket.is_none_or(|ticket| reader.presents(ticket))
                            && ax_revision.is_none_or(|revision| reader.ax_revision_is(revision))
                            && (!inspector_covers_reader || intentional_open)
                        {
                            focus.yield_terminal_find();
                            clear_console_input(&focus, &mut panes);
                            let console = stamp.map(|stamp| stamp.console);
                            if !focus.paste.has_pending()
                                && matches!(
                                    event,
                                    reader::Event::FindReferences | reader::Event::OpenChoice
                                )
                            {
                                if let Some(pane) = console.and_then(|id| panes.get_mut(&id)) {
                                    if let Some(session) = &pane.session {
                                        if session.borrow_mut().receive() && pane.frame.visible_r()
                                        {
                                            pane.frame.redraw();
                                        }
                                    }
                                }
                            }
                            let result = match event {
                                reader::Event::RefreshProject | reader::Event::BrowseRecords => {
                                    // The header of a missing reference reaches the
                                    // inspector through its own events.
                                    if matches!(event, reader::Event::RefreshProject) {
                                        reader.request_retry();
                                    }
                                    let forwarded = if matches!(event, reader::Event::RefreshProject) {
                                        #[cfg(feature = "plant-link-check")]
                                        {
                                            Some(inspector::Event::Refresh)
                                        }
                                        #[cfg(not(feature = "plant-link-check"))]
                                        {
                                            None
                                        }
                                    } else {
                                        Some(inspector::Event::Open(inspector::Section::Documents))
                                    };
                                    if let Some(forwarded) = forwarded {
                                        send.send(Action::Inspector(stamp, None, forwarded));
                                    }
                                    reader::FocusChange::Keep
                                }
                                reader::Event::FindReferences => {
                                    picker_opened = stamp;
                                    let choices = console
                                        .and_then(|id| panes.get(&id))
                                        .map_or_else(Default::default, |pane| {
                                            pane_references(pane, document_reader)
                                        });
                                    // The list replaces an open panel.
                                    close_open_panel(
                                        &mut launcher,
                                        &mut bookmarks_panel,
                                        &mut settings_panel,
                                    );
                                    reader.pick(choices)
                                }
                                reader::Event::OpenChoice => {
                                    if let Some(token) =
                                        reader.selected_reference().map(str::to_owned)
                                    {
                                        if console.and_then(|id| panes.get(&id)).is_some_and(|pane| {
                                            pane_reference_is_visible(pane, &token)
                                        }) {
                                            reader.handle(reader::Event::Open(token))
                                        } else {
                                            reader.reject_changed_reference()
                                        }
                                    } else {
                                        reader.handle(event)
                                    }
                                }
                                reader::Event::Open(ref token)
                                    if ticket.is_none()
                                        && !console.and_then(|id| panes.get(&id)).is_some_and(|pane| {
                                            pane_reference_is_visible(pane, token)
                                        }) =>
                                {
                                    reader::FocusChange::Console
                                }
                                _ => reader.handle(event),
                            };
                            match result {
                                reader::FocusChange::Keep => {}
                                reader::FocusChange::Reader => {
                                    restore_console_focus = None;
                                    focus_inspector = None;
                                    if intentional_open && inspector_covers_reader {
                                        if let Some(inspector) = &mut inspector {
                                            inspector.close_compact(window.w());
                                        }
                                    }
                                    if ax_revision.is_some() {
                                        reader.ax_focus_body();
                                    }
                                    focus.claim(&reader.panel);
                                }
                                reader::FocusChange::Console => {
                                    restore_console_focus = stamp;
                                }
                            }
                        }
                    }
                    continue;
                }
                _ => {}
            }
            if let Some(target) = focus.launch.get() {
                let launch = match action {
                    Action::Launch(project) => {
                        let Some(projects) = &projects else { continue };
                        let launched = (|| {
                            let size = initial_console_size(
                                &layout,
                                target,
                                launch_bounds(&window, inspector.as_ref(), sidebar.as_ref().map_or(0, sidebar::Sidebar::width)),
                                text_size,
                            )
                            .ok_or("Console layout changed before startup")?;
                            panes.try_reserve(1)?;
                            launch_console(&mut layout, projects, target, project, size)
                        })();
                        if let Err(error) = &launched {
                            eprintln!("{} shell launch failed · {error}", project.label());
                            notice = Some("Unable to open the selected synthetic shell");
                        }
                        focus.launch.set(None);
                        launched
                            .ok()
                            .map(|(id, session)| (id, session, project, project.label().to_owned()))
                    }
                    Action::ProjectForm(request) => {
                        let Some(form) = registration
                            .as_mut()
                            .filter(|form| form.is_current(&request, &focus))
                        else {
                            continue;
                        };
                        let action = request.action;
                        if registration_fixture {
                            form.fixture_action(action);
                            continue;
                        }
                        match action {
                            registration::FormAction::ForgetSelected { project, confirm } => {
                                let previous = project_forget.take();
                                form.disarm_forget();
                                let result =
                                    (|| -> Result<ProjectForget, Box<dyn std::error::Error>> {
                                        if restore.is_some() {
                                            return Err(
                                                "Wait for saved project folders to finish loading."
                                                    .into(),
                                            );
                                        }
                                        let entry = registry
                                            .get(project)
                                            .ok_or("The selected registration is unavailable.")?;
                                        let identity = entry.persistent_identity()?;
                                        if panes.values().any(|pane| {
                                            pane.project == Some(ProjectId::Registered(project))
                                                || pane.saved_project == Some(identity)
                                        }) || pending_launch
                                            .as_ref()
                                            .is_some_and(|job| job.project == project)
                                            || pending_retirement
                                                .as_ref()
                                                .is_some_and(|job| job.intent.project == project)
                                        {
                                            return Err("Close this project's live and stopped consoles before forgetting it.".into());
                                        }
                                        preference_request = preference_request.wrapping_add(1);
                                        let request = preference_request;
                                        if !confirm {
                                            preferences.submit(
                                                registration::PreferenceEdit::PrepareForget(
                                                    request,
                                                    entry.path.clone(),
                                                    identity,
                                                ),
                                            )?;
                                            Ok(ProjectForget::Preparing { request, project })
                                        } else {
                                            let Some(ProjectForget::Confirming {
                                                project: confirmed,
                                                permit,
                                            }) = previous
                                            else {
                                                return Err("Review the selected project and confirm again.".into());
                                            };
                                            if confirmed != project {
                                                return Err("Project selection changed. Choose a folder again.".into());
                                            }
                                            let edit = layout_changes
                                                .revision_for_edit(focus.selected.get())
                                                .map(|expected_revision| {
                                                    registration::SavedLayout::capture_resumable(
                                                        &layout,
                                                        focus.selected.get(),
                                                        |id| saved_console(panes.get(&id), &registry),
                                                        |id| panes.get(&id).map(Pane::custom_title),
                                                        |id| panes.get(&id).and_then(|pane| pane.start_dir.clone()),
                                                        |id| harness_watch.record(id).cloned(),
                                                    )
                                                    .map(|saved| registration::LayoutEdit {
                                                        expected_revision,
                                                        saved,
                                                    })
                                                })
                                                .transpose()?;
                                            preferences.submit(
                                                registration::PreferenceEdit::ForgetProject(
                                                    request, permit, edit,
                                                ),
                                            )?;
                                            Ok(ProjectForget::Saving { request, project })
                                        }
                                    })();
                                match result {
                                    Ok(next) => {
                                        form.set_busy(true);
                                        let message = if confirm {
                                            "Forgetting project…"
                                        } else {
                                            "Checking saved registration…"
                                        };
                                        form.begin_preference_edit(preference_request, message);
                                        project_forget = Some(next);
                                        app::awake();
                                    }
                                    Err(error) => form.set_feedback(&error.to_string()),
                                }
                                None
                            }
                            registration::FormAction::Browse => {
                                project_forget = None;
                                form.disarm_forget();
                                // The chooser names a folder; registering it is the
                                // same request Register sends for a typed path.
                                let start = folder_picker::start_directory(
                                    &launcher_records,
                                    registration::harness::user_home().as_deref(),
                                );
                                match folder_picker::pick(&focus, start, || form.focus_path()) {
                                    folder_picker::Outcome::Cancelled => {}
                                    folder_picker::Outcome::Unusable(message) => {
                                        form.set_feedback(message)
                                    }
                                    folder_picker::Outcome::Chosen(text) => {
                                        form.set_path(&text);
                                        if let Some(request) = form.register_request(&focus) {
                                            send.send(Action::ProjectForm(request));
                                        }
                                    }
                                }
                                None
                            }
                            registration::FormAction::ForgetUnavailable => {
                                preference_request = preference_request.wrapping_add(1);
                                match preferences.submit(registration::PreferenceEdit::Forget(
                                    preference_request,
                                )) {
                                    Ok(()) => {
                                        form.begin_preference_edit(
                                            preference_request,
                                            "Checking unavailable saved folders…",
                                        );
                                        app::awake();
                                    }
                                    Err(error) => form.set_feedback(&format!(
                                        "Could not forget unavailable projects: {error}"
                                    )),
                                }
                                None
                            }
                            registration::FormAction::Register(path) => {
                                project_forget = None;
                                form.disarm_forget();
                                let registration =
                                    registry.register(Path::new(&path), |id, canonical| {
                                        form.show_project(
                                            id,
                                            canonical.to_str().expect("displayable directory path"),
                                        )
                                    });
                                match registration {
                                    Ok((index, outcome)) => {
                                        let project =
                                            registry.get(index).expect("registered project");
                                        if let Ok(identity) = project.persistent_identity() {
                                            identify_stopped_project(
                                                &mut panes,
                                                identity,
                                                Some(index),
                                                None,
                                            );
                                        }
                                        let activity = match outcome {
                                            registration::Registration::New => "Registered",
                                            registration::Registration::Existing => {
                                                "Already registered"
                                            }
                                            registration::Registration::Relocated => {
                                                "Updated the registered folder to"
                                            }
                                        };
                                        let message = format!(
                                            "{activity} {}",
                                            launcher::folder_name(&project.path)
                                        );
                                        // A relocation from the launcher: the old
                                        // record's settings follow the folder to
                                        // its new path, and the stale record goes
                                        // from the list.
                                        if let Some(old) = launcher_relocating.take() {
                                            let new_path = project.path.clone();
                                            let moved = launcher_records
                                                .iter()
                                                .find(|record| record.path == old)
                                                .cloned();
                                            if let (Some(moved), true) = (moved, old != new_path) {
                                                let stale = launcher::update_record(
                                                    &mut launcher_records,
                                                    &old,
                                                    |record| {
                                                        record.hidden = true;
                                                        record.pinned = false;
                                                    },
                                                );
                                                let fresh = launcher::update_record(
                                                    &mut launcher_records,
                                                    &new_path,
                                                    |record| {
                                                        record.name = moved.name.clone();
                                                        record.harness = moved.harness;
                                                        record.pinned = moved.pinned;
                                                        record.last_opened = moved.last_opened;
                                                        record.hidden = false;
                                                    },
                                                );
                                                for record in [stale, fresh] {
                                                    let _ = queue_launcher_record(
                                                        &mut preferences,
                                                        &mut preference_request,
                                                        record,
                                                    );
                                                }
                                            }
                                        }
                                        #[cfg(feature = "plant-link-check")]
                                        if outcome != registration::Registration::New {
                                            metadata.invalidate(index);
                                            let id = ProjectId::Registered(index);
                                            if let Some(inspector) = &mut inspector {
                                                inspector.set_registered_project(
                                                    id,
                                                    project.path.display().to_string(),
                                                    "Checking for CYPRESS records…".into(),
                                                    None,
                                                );
                                            }
                                            if let Some(reader) = &mut reader {
                                                reader.remove_plant(id);
                                            }
                                        }
                                        preference_request = preference_request.wrapping_add(1);
                                        let queued = project.try_clone().and_then(|project| {
                                            preferences.submit(
                                                registration::PreferenceEdit::Project(
                                                    preference_request,
                                                    project,
                                                ),
                                            )
                                        });
                                        match queued {
                                            Ok(()) => {
                                                form.begin_preference_edit(
                                                    preference_request,
                                                    &format!("{message} · Saving preferences…"),
                                                );
                                                app::awake();
                                            }
                                            Err(error) => form.set_feedback(&format!(
                                                "{message} · Could not queue preferences: {error}"
                                            )),
                                        }
                                        let key = project.path.clone();
                                        launcher_missing.remove(&key);
                                        if let Some(placement) = direct_open.take() {
                                            // The launcher's pick: open the folder now with
                                            // its stored harness (a shell for a new one).
                                            focus.launch.set(None);
                                            let harness =
                                                launcher::stored_harness(&launcher_records, &key);
                                            if let Err(message) = begin_project_console!(
                                                key,
                                                Some(index),
                                                harness,
                                                placement
                                            ) {
                                                console_notice = Some((message, Instant::now()));
                                            }
                                        }
                                    }
                                    Err(error) => {
                                        form.set_feedback(&format!("Registration failed: {error}"));
                                        if direct_open.take().is_some() {
                                            focus.launch.set(None);
                                            console_notice = Some((
                                                format!("Registration failed: {error}"),
                                                Instant::now(),
                                            ));
                                        }
                                    }
                                }
                                None
                            }
                            registration::FormAction::Launch {
                                project,
                                executable,
                                arguments,
                            } => {
                                if let Err(message) = registered_console_capacity(&layout, workspaces.hidden_total(), target) {
                                    form.set_feedback(&message);
                                    continue;
                                }
                                let Some(project) =
                                    project.filter(|id| registry.get(*id).is_some())
                                else {
                                    form.set_feedback("Select a registered project.");
                                    continue;
                                };
                                let arguments = match arguments {
                                    Ok(arguments) => arguments,
                                    Err(message) => {
                                        form.set_feedback(message);
                                        continue;
                                    }
                                };
                                let previous = if let LaunchTarget::Existing(id) = target {
                                    let Some(pane) = panes.get(&id).filter(|pane| {
                                        pane.project == Some(ProjectId::Registered(project))
                                    }) else {
                                        form.set_feedback(
                                            "Select the original project for this console.",
                                        );
                                        continue;
                                    };
                                    if pane.start_label(registered_mode).is_none() {
                                        let collecting =
                                            pane.session.as_ref().is_some_and(|session| {
                                                session.borrow().retry_waiting_for_output()
                                            });
                                        form.set_feedback(if collecting {
                                            crate::COLLECTING_EXIT_OUTPUT
                                        } else {
                                            "This console is no longer available to start."
                                        });
                                        continue;
                                    }
                                    pane.session.clone().map(|session| (id, session))
                                } else {
                                    None
                                };
                                if pending_launch.is_some() || pending_retirement.is_some() {
                                    continue;
                                }
                                let Some(size) = initial_console_size(
                                    &layout,
                                    target,
                                    launch_bounds(&window, inspector.as_ref(), sidebar.as_ref().map_or(0, sidebar::Sidebar::width)),
                                    text_size,
                                ) else {
                                    form.set_feedback(
                                        "Console layout changed before startup. Try again.",
                                    );
                                    continue;
                                };
                                let intent = RegisteredLaunchIntent {
                                    target,
                                    project,
                                    executable: PathBuf::from(executable),
                                    arguments,
                                    owner_epoch: focus.ownership.epoch(),
                                    size,
                                };
                                if let Some((id, session)) = previous {
                                    let mut session = session.borrow_mut();
                                    match session.retirement() {
                                        TerminalRetirement::Unconfirmed => {
                                            form.set_feedback("Cleanup unconfirmed. Close this pane and open a new console to continue.");
                                            continue;
                                        }
                                        TerminalRetirement::OpenOrPending => {
                                            // Keep the visible old grid, and prevent any
                                            // remaining input from reaching its replacement.
                                            let deadline =
                                                Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
                                            match session.retire_for_retry(deadline) {
                                                Ok(cleanup) => closing.extend(cleanup),
                                                Err(message) => {
                                                    form.set_feedback(message);
                                                    continue;
                                                }
                                            }
                                            focus.paste.discard_session(id);
                                            pending_retirement = Some(PendingRetirement {
                                                console: id,
                                                deadline,
                                                intent,
                                            });
                                            form.set_busy(true);
                                            form.set_feedback("Closing previous terminal…");
                                            app::awake();
                                            continue;
                                        }
                                        TerminalRetirement::Confirmed => {}
                                    }
                                }
                                match intent.start(&registry, &focus, &admission) {
                                    Ok(pending) => {
                                        form_launch =
                                            registry.get(pending.project).map(|p| p.path.clone());
                                        pending_launch = Some(pending);
                                        form.set_busy(true);
                                        form.set_feedback("Starting console…");
                                    }
                                    Err(error) => {
                                        form.set_feedback(&format!("Launch failed: {error}"))
                                    }
                                }
                                None
                            }
                        }
                    }
                    Action::CancelLaunch => {
                        if matches!(project_forget, Some(ProjectForget::Saving { .. })) {
                            continue;
                        }
                        let canceled_forget = project_forget.take().is_some();
                        launcher_relocating = None;
                        direct_open = None;
                        let canceled_retirement = pending_retirement.take().is_some();
                        if let Some(pending) = &pending_launch {
                            pending.job.cancel();
                        }
                        if let Some(form) = &mut registration {
                            if canceled_retirement || canceled_forget {
                                form.set_busy(false);
                            }
                            form.disarm_forget();
                            form.invalidate();
                        }
                        focus.launch.set(None);
                        None
                    }
                    _ => None,
                };
                if let Some((id, session, project, label)) = launch {
                    number += 1;
                    let pane = new_pane(
                        session,
                        id,
                        PaneKind::Project,
                        Some(project),
                        if matches!(project, ProjectId::Registered(_)) {
                            format!("{label} · Console {number}")
                        } else {
                            format!("{label} · Shell {number}")
                        },
                        focus.clone(),
                        send,
                        reader_enabled.then_some(send),
                        review_enabled,
                        inspector_enabled.then_some(send),
                        read_only_reader,
                        send,
                    );
                    panes.insert(id, pane);
                    focus.select(id);
                    reproject = true;
                }
                continue;
            }

            if matches!(action, Action::CloseConsole(id) if focus.selected.get() != Some(id) && !layout.is_minimized(id))
            {
                continue;
            }
            // Navigation requests may do nothing or queue a later switch.
            // Only hand off the keyboard once the operation is committed.
            if !matches!(
                action,
                Action::ToggleArrange
                    | Action::Workspace(
                        WorkspaceAction::Step(_) | WorkspaceAction::New
                        | WorkspaceAction::Show(..) | WorkspaceAction::Move(..)
                    )
            ) {
                clear_console_input(&focus, &mut panes);
            }
            notice = None;
            let selected = focus.selected.get();
            // Replace console `$id` with a plain terminal (a new shell, in
            // `$remembered` when that folder still exists, otherwise the home
            // folder). `$saved_session` is the coding-session record a restored
            // stopped terminal resumes; a failed start gives it back.
            macro_rules! restart_as_plain_terminal {
                ($id:expr, $remembered:expr, $saved_session:expr) => {{
                    let id: ConsoleId = $id;
                    let remembered: Option<PathBuf> = $remembered;
                    let saved_session: Option<harness_resume::Record> = $saved_session;
                    let attempt = (|| -> Result<Session, String> {
                        let home = launcher::plain_terminal_restart_folder(
                            remembered.as_deref(),
                            registration::harness::user_home(),
                        )?;
                        let shell = registration::harness::user_shell();
                        let size = initial_console_size(
                            &layout,
                            LaunchTarget::Existing(id),
                            launch_bounds(
                                &window,
                                inspector.as_ref(),
                                sidebar.as_ref().map_or(0, sidebar::Sidebar::width),
                            ),
                            text_size,
                        )
                        .ok_or("Console layout changed before startup. Try again.")?;
                        let lease = admission.reserve().map_err(str::to_owned)?;
                        Session::open_plain_terminal(&shell, &home, size, lease)
                            .map_err(|error| format!("Could not start {}: {error}", shell.display()))
                    })();
                    match attempt {
                        Ok(session) => {
                            focus.paste.discard_session(id);
                            let previous = remove_pane(&focus, &mut panes, id).expect("terminal pane");
                            let title = previous.title.clone();
                            let custom = previous.custom_title();
                            let start_dir = previous.start_dir.clone().or_else(|| remembered.clone());
                            // A shell that still runs is ended (a stopped or exited
                            // pane has none to end).
                            if let Some(old) = previous.remove_frame() {
                                let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
                                closing.extend(old.borrow_mut().begin_shutdown(deadline));
                            }
                            let mut pane = new_pane(
                                session,
                                id,
                                PaneKind::Terminal,
                                None,
                                title,
                                focus.clone(),
                                send,
                                reader_enabled.then_some(send),
                                review_enabled,
                                inspector_enabled.then_some(send),
                                document_reader,
                                send,
                            );
                            pane.set_custom_title(&custom);
                            pane.start_dir = start_dir;
                            panes.insert(id, pane);
                            focus.select(id);
                            restore_console_focus = focus.gate_reader(id);
                            reproject = true;
                            if let Some(record) = saved_session.filter(|_| resume_sessions) {
                                match harness_resume::plan(&record, None, harness_resume::on_path) {
                                    harness_resume::Plan::Missing(message) => {
                                        console_notice = Some((message, Instant::now()));
                                    }
                                    harness_resume::Plan::Typed => {
                                        harness_watch.queue_typed(id, &record, Instant::now());
                                        console_notice = Some((record.notice(), Instant::now()));
                                    }
                                    harness_resume::Plan::Arguments(_) | harness_resume::Plan::Unsuitable => {}
                                }
                            }
                        }
                        Err(message) => {
                            if let Some(record) = saved_session {
                                harness_watch.put_back(id, record);
                            }
                            console_notice = Some((message, Instant::now()));
                        }
                    }
                }};
            }
            match action {
                // Both were handled above and never reach this point.
                Action::OpenLauncher
                | Action::LocateFolder(_)
                | Action::Launcher(_)
                | Action::OpenBookmarks
                | Action::Bookmarks(_)
                | Action::BookmarkTerminal(_)
                | Action::NewConsole
                | Action::NewTerminal
                | Action::OpenSsh(..)
                | Action::RestartSsh(_)
                | Action::SshFolder(..)
                | Action::ConsoleNotice(_)
                | Action::RegisterPicked(_)
                | Action::OpenSettings
                | Action::Settings(_)
                | Action::SearchProject
                | Action::PowerSaving(_) => {}
                Action::CloseConsole(id) => {
                    let was_minimized = layout.is_minimized(id);
                    let question = if panes.get(&id).is_some_and(|pane| pane.session.is_some()) {
                        if was_minimized {
                            "Close this minimized console and end its terminal session?"
                        } else {
                            "Close the selected console and end its terminal session?"
                        }
                    } else {
                        "Remove the selected stopped console?"
                    };
                    let confirmed = focus.confirm(question, "Keep console", "Close console");
                    if confirmed {
                        // A plain terminal's folder, read before its shell goes.
                        if let Some(folder) = panes.get_mut(&id).and_then(read_terminal_folder) {
                            note_recent_folder(
                                &mut bookmark_records,
                                &folder,
                                &registry,
                                &mut preferences,
                                &mut preference_request,
                            );
                        }
                        if let Some(closed) = layout.close(id) {
                            let Some(pane) = remove_pane(&focus, &mut panes, id) else {
                                continue;
                            };
                            if let Some(session) = pane.remove_frame() {
                                let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
                                closing.extend(session.borrow_mut().begin_shutdown(deadline));
                            }
                            layout_changes.mark_topology_changed();
                            match closed {
                                Close::Empty => focus.clear_selection(),
                                // A minimized console leaves the selection alone.
                                Close::Remaining { .. } if was_minimized => {}
                                Close::Remaining { neighbor } => {
                                    // The neighbour that takes over is a shown one.
                                    let next = if layout.is_minimized(neighbor) {
                                        layout.visible_neighbor(neighbor)
                                    } else {
                                        Some(neighbor)
                                    };
                                    match next {
                                        Some(next) => {
                                            focus.select(next);
                                            restore_console_focus = focus.gate_reader(next);
                                        }
                                        None => focus.clear_selection(),
                                    }
                                }
                            }
                            redraw_gate.forget(id);
                            harness_watch.forget(id);
                            #[cfg(feature = "plant-link-check")]
                            if let Some(reader) = &mut reader {
                                reader.select(focus.reader_context(&panes));
                                reader.forget_console(id);
                            }
                            reproject = true;
                        }
                    } else {
                        restore_console_focus = focus.gate_reader(id);
                    }
                }
                Action::RestartTerminal(id) => {
                    let Some(pane) = panes.get_mut(&id).filter(|pane| pane.kind == PaneKind::Terminal) else {
                        continue;
                    };
                    let running = pane.is_running();
                    // Its folder now (the shell's own), else where it was started.
                    let folder = read_terminal_folder(pane).or_else(|| pane.start_dir.clone());
                    if running {
                        // The card's loop keeps the window active (`Focus::confirm`),
                        // so the new shell gets the keyboard.
                        let confirmed = focus.confirm(
                            "Restart this terminal? Its shell and anything running in it \
                             end. The pane keeps its place and size.",
                            "Keep running",
                            "Restart terminal",
                        );
                        if !confirmed {
                            continue;
                        }
                    }
                    restart_as_plain_terminal!(id, folder, None);
                }
                Action::ResumeFallback(id, folder) => {
                    if !panes.get(&id).is_some_and(|pane| pane.kind == PaneKind::Project) {
                        continue;
                    }
                    let before = focus.selected.get();
                    restart_as_plain_terminal!(id, Some(folder.clone()), None);
                    if panes.get(&id).is_some_and(|pane| pane.kind == PaneKind::Terminal) {
                        console_notice = Some((
                            format!(
                                "Could not resume the coding session: started a terminal in {} instead.",
                                launcher::folder_name(&folder)
                            ),
                            Instant::now(),
                        ));
                        // The fallback is not the user's doing: keep their focus.
                        if let Some(before) = before.filter(|before| *before != id && panes.contains_key(before)) {
                            focus.select(before);
                        }
                    }
                }
                Action::StartExisting(stamp) => {
                    if !focus.owns(stamp) {
                        continue;
                    }
                    let id = stamp.console;
                    let Some(pane) = panes.get(&id).filter(|pane| {
                        pane.start_label(registered_mode || retry_fixture).is_some()
                    }) else {
                        continue;
                    };
                    if pane.kind == PaneKind::Terminal {
                        // A plain terminal restarts in place (see
                        // `restart_as_plain_terminal`); there is no project, so
                        // no form.
                        let remembered = pane.start_dir.clone();
                        let saved_session = harness_watch.take_saved(id);
                        restart_as_plain_terminal!(id, remembered, saved_session);
                        continue;
                    }
                    let Some(ProjectId::Registered(project)) = pane.project else {
                        continue;
                    };
                    // A stopped project console starts directly, in place, in its
                    // project's folder with the project's stored harness: the
                    // launcher's own path, with the pane's slot as the target.
                    let (folder, harness) = match launcher::stopped_project_start(
                        registry.get(project).map(|entry| entry.path.clone()),
                        &launcher_records,
                    ) {
                        Ok(start) => start,
                        Err(message) => {
                            console_notice = Some((message, Instant::now()));
                            continue;
                        }
                    };
                    // A pane restored with a coding session resumes it: as the
                    // harness's own arguments when the project runs that
                    // harness, typed into the shell otherwise.
                    let saved_session = harness_watch.take_saved(id);
                    let resume = saved_session.clone().filter(|_| resume_sessions).map(|record| {
                        let plan = harness_resume::plan(&record, Some(harness), harness_resume::on_path);
                        (record, plan)
                    });
                    let extra = match &resume {
                        Some((_, harness_resume::Plan::Arguments(arguments))) => arguments.clone(),
                        _ => Vec::new(),
                    };
                    match begin_project_console!(
                        folder,
                        Some(project),
                        harness,
                        launcher::Placement::Automatic,
                        Some(id),
                        extra
                    ) {
                        Err(message) => {
                            if let Some(record) = saved_session {
                                harness_watch.put_back(id, record);
                            }
                            console_notice = Some((message, Instant::now()));
                        }
                        Ok(()) => {
                            if let Some((record, plan)) = resume {
                                let message = match plan {
                                    harness_resume::Plan::Missing(message) => Some(message),
                                    harness_resume::Plan::Typed => {
                                        harness_watch.queue_typed(id, &record, Instant::now());
                                        Some(record.notice())
                                    }
                                    harness_resume::Plan::Arguments(_) => {
                                        harness_watch.note_direct(id, folder.clone(), Instant::now());
                                        Some(record.notice())
                                    }
                                    harness_resume::Plan::Unsuitable => None,
                                };
                                if let Some(message) = message {
                                    console_notice = Some((message, Instant::now()));
                                }
                            }
                        }
                    }
                }
                Action::New => {
                    if let Some(form) = &mut registration {
                        form.invalidate();
                    }
                    focus.launch.set(Some(match selected {
                        Some(console) => LaunchTarget::Split {
                            console,
                            axis: Axis::Vertical,
                        },
                        None => LaunchTarget::First,
                    }));
                    // The sidebar's New console names the plant to start in.
                    if let Some(project) = sidebar_new_project.take() {
                        let path = inspector
                            .as_ref()
                            .and_then(|inspector| inspector.registered_path(project))
                            .map(str::to_owned);
                        if let (ProjectId::Registered(id), Some(path), Some(form)) =
                            (project, path, &mut registration)
                        {
                            if let Err(error) = form.show_project(id, &path) {
                                form.set_feedback(&format!("Could not select the plant: {error}"));
                            }
                        }
                    }
                }
                Action::Split(axis) => {
                    if let Some(console) = selected {
                        if let Some(form) = &mut registration {
                            form.invalidate();
                        }
                        focus
                            .launch
                            .set(Some(LaunchTarget::Split { console, axis }));
                    }
                }
                Action::Resize(id, ratio) => {
                    if layout
                        .branch(id)
                        .is_some_and(|branch| branch.ratio != ratio)
                        && layout.resize(id, ratio)
                    {
                        layout_changes.mark_topology_changed();
                        reproject = true;
                        // The drag ended and the tiles are rebuilt: the one
                        // that showed the resize cursor is gone before it could
                        // report the pointer leaving, which left the cursor
                        // stuck (seen on macOS). The tile under the pointer
                        // sets it again on the next move.
                        if let Some(mut window) = app::first_window() {
                            window.set_cursor(fltk::enums::Cursor::Default);
                        }
                    }
                }
                Action::Zoom => {
                    if let Some(id) = selected {
                        if layout.zoomed().is_some() {
                            layout.restore();
                        } else {
                            layout.zoom(id);
                        }
                        reproject = true;
                        if keyboard_terminal_focus {
                            restore_console_focus = focus.gate_reader(id);
                        }
                    }
                }
                Action::Minimize => {
                    if let Some(id) = selected {
                        if layout.minimize(id) {
                            if let Some(pane) = panes.get_mut(&id) {
                                pane.dock_activity = false;
                            }
                            match layout.visible_neighbor(id) {
                                Some(next) => {
                                    focus.select(next);
                                    if layout.zoomed().is_some() {
                                        layout.zoom(next);
                                    }
                                    restore_console_focus = focus.gate_reader(next);
                                }
                                None => focus.clear_selection(),
                            }
                            layout_changes.mark_topology_changed();
                            reproject = true;
                        }
                    }
                }
                Action::Dock(click) => {
                    if !focus.observe_window()
                        || focus.launch.get().is_some()
                        || focus.confirming_dialog.get()
                    {
                        continue;
                    }
                    match click {
                        status_bar::DockClick::Restore(id) => {
                            if layout.unminimize(id) {
                                if let Some(pane) = panes.get_mut(&id) {
                                    pane.dock_activity = false;
                                }
                                focus.select(id);
                                if layout.zoomed().is_some() {
                                    layout.zoom(id);
                                }
                                restore_console_focus = focus.gate_reader(id);
                                layout_changes.mark_topology_changed();
                                reproject = true;
                            }
                        }
                        status_bar::DockClick::RestoreAll => {
                            let ids = layout.minimized().to_vec();
                            if layout.unminimize_all() {
                                for id in &ids {
                                    if let Some(pane) = panes.get_mut(id) {
                                        pane.dock_activity = false;
                                    }
                                }
                                layout.restore();
                                if selected.is_none() {
                                    focus.select(ids[0]);
                                    restore_console_focus = focus.gate_reader(ids[0]);
                                }
                                layout_changes.mark_topology_changed();
                                reproject = true;
                            }
                        }
                        status_bar::DockClick::Menu(id, x, y) => {
                            pending_dock_menu = Some((id, x, y));
                        }
                        status_bar::DockClick::Overflow(x, y) => {
                            pending_dock_overflow = Some((x, y));
                        }
                    }
                }
                Action::SelectAttention => {
                    let consoles = layout.consoles();
                    let pending = |id: ConsoleId| {
                        panes
                            .get(&id)
                            .is_some_and(|pane| pane.attention.get().pending())
                    };
                    // None here: the next workspace that has one is shown, with
                    // that console selected.
                    let elsewhere = || {
                        let (count, current) = (workspaces.len(), workspaces.current());
                        (1..count).map(|step| (current + step) % count).find_map(|index| {
                            workspaces
                                .hidden_members(index)
                                .iter()
                                .find(|id| pending(**id))
                                .map(|id| (index, *id))
                        })
                    };
                    let here = terminal_attention::next_marked(&consoles, selected, pending);
                    if here.is_none() {
                        if let Some((index, id)) = elsewhere() {
                            send.send(Action::Workspace(WorkspaceAction::Show(index, Some(id))));
                        }
                    }
                    if let Some(id) = here {
                        close_open_panel(&mut launcher, &mut bookmarks_panel, &mut settings_panel);
                        // A minimized console that wants attention comes back.
                        let revealed = layout.unminimize(id);
                        if revealed {
                            if let Some(pane) = panes.get_mut(&id) {
                                pane.dock_activity = false;
                            }
                            layout_changes.mark_topology_changed();
                        }
                        focus.select(id);
                        if layout.zoomed().is_some() {
                            layout.zoom(id);
                        }
                        reproject |= revealed || compact || layout.zoomed().is_some();
                        if keyboard_terminal_focus {
                            restore_console_focus = focus.gate_reader(id);
                        }
                    }
                }
                Action::SelectOrder(order) => {
                    let consoles = layout.visible_consoles();
                    if let Some(index) =
                        selected.and_then(|id| consoles.iter().position(|&console| console == id))
                    {
                        let next =
                            order
                                .adjacent_index(index, consoles.len())
                                .unwrap_or_else(|| {
                                    if order == Order::Earlier {
                                        consoles.len() - 1
                                    } else {
                                        0
                                    }
                                });
                        let id = consoles[next];
                        if Some(id) != selected {
                            close_open_panel(&mut launcher, &mut bookmarks_panel, &mut settings_panel);
                        }
                        focus.select(id);
                        if layout.zoomed().is_some() {
                            layout.zoom(id);
                        }
                        reproject |= compact || layout.zoomed().is_some();
                        if keyboard_terminal_focus {
                            restore_console_focus = focus.gate_reader(id);
                        }
                    }
                }
                Action::SelectDirection(direction) => {
                    if let Some(id) = selected.and_then(|console| {
                        projected_neighbor(
                            &layout,
                            Bounds::of(&host),
                            console,
                            direction,
                            text_size,
                        )
                    }) {
                        focus.select(id);
                        if layout.zoomed().is_some() {
                            layout.zoom(id);
                        }
                        reproject |= compact || layout.zoomed().is_some();
                    }
                    if keyboard_terminal_focus {
                        restore_console_focus =
                            focus.selected.get().and_then(|id| focus.gate_reader(id));
                    }
                }
                Action::MoveConsole(order) => {
                    if arrangement_enabled && focus.arranging.get() {
                        if selected.is_some_and(|id| layout.move_relative(id, order)) {
                            layout_changes.mark_topology_changed();
                            reproject = true;
                        }
                    }
                    if keyboard_terminal_focus {
                        restore_console_focus =
                            focus.selected.get().and_then(|id| focus.gate_reader(id));
                    }
                }
                Action::MoveTo(id, target) => {
                    if renamer.is_active() {
                        continue;
                    }
                    match layout.move_console(id, target) {
                        Ok(true) => {
                            layout_changes.mark_topology_changed();
                            focus.select(id);
                            restore_console_focus = focus.gate_reader(id);
                            reproject = true;
                        }
                        Ok(false) => {}
                        Err(error) => send.send(Action::ConsoleNotice(format!(
                            "Could not move the console. {error}."
                        ))),
                    }
                }
                Action::PaneDragBegin(id, at) => {
                    let ready = focus.observe_window()
                        && focus.launch.get().is_none()
                        && !focus.confirming_dialog.get()
                        && !focus.review_blocks_input.get()
                        && !renamer.is_active();
                    let shown: Vec<_> = layout
                        .consoles()
                        .into_iter()
                        .filter_map(|console| {
                            let pane = panes.get(&console).filter(|pane| pane.frame.visible_r())?;
                            let frame = &pane.frame;
                            Some((
                                console,
                                pane_header::Rect { x: frame.x(), y: frame.y(), w: frame.w(), h: frame.h() },
                            ))
                        })
                        .collect();
                    let started = ready && {
                        let work = Bounds::of(&host);
                        let title = panes.get(&id).map(Pane::display_title).unwrap_or_default();
                        focus.pane_drag.begin(
                            &mut window,
                            pane_header::Rect { x: work.x, y: work.y, w: work.w, h: work.h },
                            shown,
                            id,
                            title,
                            at,
                        )
                    };
                    if !started {
                        focus.pane_drag.cancel();
                    }
                    continue;
                }
                Action::LayoutMenu(request) => {
                    pending_layout_menu = Some(request);
                    continue;
                }
                Action::ToggleArrange => {
                    if arrangement_enabled && layout.visible_consoles().len() > 1 {
                        close_open_panel(&mut launcher, &mut bookmarks_panel, &mut settings_panel);
                        clear_console_input(&focus, &mut panes);
                        let arranging = !focus.arranging.get();
                        focus.arranging.set(arranging);
                        if arranging {
                            arrange.panel.show();
                            let _ = arrange.previous.take_focus();
                            focus.claim(&arrange.panel);
                        } else {
                            // Done arranging: the keyboard goes back to the
                            // selected console.
                            arrange.panel.hide();
                            if let Some(id) = focus.selected.get() {
                                send.send(Action::FocusPane(id));
                            }
                        }
                        outer.layout();
                        reproject = true;
                    }
                }
                Action::Workspace(WorkspaceAction::Show(index, select)) => {
                    // A chord for a workspace that does not exist does nothing:
                    // an edit in progress keeps going (SPEC-0002 §6.4, an
                    // unavailable chord has no side effect).
                    if index >= workspaces.len() {
                        continue;
                    }
                    if renamer.is_active() || workspace_editor.is_active() {
                        // An edit in progress keeps its text first, then the
                        // switch runs.
                        if renamer.is_active() {
                            send.send(Action::RenameEnd(true, false));
                        }
                        if workspace_editor.is_active() {
                            send.send(Action::Workspace(WorkspaceAction::RenameEnd(true, false)));
                        }
                        send.send(Action::Workspace(WorkspaceAction::Show(index, select)));
                        continue;
                    }
                    let Some(restored) = workspaces.switch(index, &mut layout, selected) else {
                        continue;
                    };
                    clear_console_input(&focus, &mut panes);
                    close_open_panel(&mut launcher, &mut bookmarks_panel, &mut settings_panel);
                    // The Arrange bar works on the tree that was shown.
                    if focus.arranging.replace(false) {
                        arrange.panel.hide();
                        outer.layout();
                    }
                    // The jump to a console needing attention brings it on
                    // screen, as within one workspace.
                    let wanted = select.filter(|id| layout.contains(*id));
                    if let Some(id) = wanted {
                        if layout.unminimize(id) {
                            if let Some(pane) = panes.get_mut(&id) {
                                pane.dock_activity = false;
                            }
                        }
                        if layout.zoomed().is_some() {
                            layout.zoom(id);
                        }
                    }
                    match wanted
                        .or(restored)
                        .or_else(|| layout.visible_consoles().first().copied())
                    {
                        Some(id) => {
                            focus.select(id);
                            restore_console_focus = focus.gate_reader(id);
                        }
                        None => focus.clear_selection(),
                    }
                    if let Some(reader) = &mut reader {
                        // A document from a console of another workspace is
                        // not shown as live here (see the reader's rule).
                        reader.leave_foreign_document(|console| layout.contains(console));
                    }
                    #[cfg(feature = "plant-link-check")]
                    if let Some(reader) = &mut reader {
                        reader.select(focus.reader_context(&panes));
                    }
                    layout_changes.mark_topology_changed();
                    reproject = true;
                }
                Action::Workspace(WorkspaceAction::Step(forward)) => {
                    if let Some(index) = workspaces.step(forward) {
                        send.send(Action::Workspace(WorkspaceAction::Show(index, None)));
                    }
                }
                Action::Workspace(WorkspaceAction::New) => match workspaces.add() {
                    Some(index) => {
                        layout_changes.mark_topology_changed();
                        send.send(Action::Workspace(WorkspaceAction::Show(index, None)));
                    }
                    None => send.send(Action::ConsoleNotice(format!(
                        "A window holds {} workspaces at most. Close one before adding another.",
                        crate::pane_layout::MAX_WORKSPACES
                    ))),
                },
                Action::Workspace(WorkspaceAction::Close) => {
                    if workspaces.len() < 2 {
                        send.send(Action::ConsoleNotice(
                            "The last workspace cannot be closed.".to_owned(),
                        ));
                        continue;
                    }
                    let index = workspaces.current();
                    let name = workspaces.name(index).unwrap_or_default().to_owned();
                    let members = layout.consoles();
                    let running = members
                        .iter()
                        .filter(|id| panes.get(id).is_some_and(|pane| pane.session.is_some()))
                        .count();
                    let question = match (members.len(), running) {
                        (0, _) => format!("Close the empty workspace \u{201c}{name}\u{201d}?"),
                        (1, 0) => format!(
                            "Close workspace \u{201c}{name}\u{201d} and remove its stopped console?"
                        ),
                        (count, 0) => format!(
                            "Close workspace \u{201c}{name}\u{201d} and remove its {count} stopped consoles?"
                        ),
                        (1, _) => format!(
                            "Close workspace \u{201c}{name}\u{201d}? Its console closes and its terminal session ends."
                        ),
                        (count, _) => format!(
                            "Close workspace \u{201c}{name}\u{201d}? Its {count} consoles close and their terminal sessions end."
                        ),
                    };
                    let confirmed = focus.confirm(&question, "Keep workspace", "Close workspace");
                    if !confirmed {
                        restore_console_focus = selected.and_then(|id| focus.gate_reader(id));
                        continue;
                    }
                    // A title edit on a pane that goes is dropped with it.
                    if renamer.console().is_some_and(|id| layout.contains(id)) {
                        if let Some((id, _)) = renamer.finish() {
                            if let Some(pane) = panes.get_mut(&id) {
                                pane.project_label.borrow_mut().editing = false;
                            }
                        }
                    }
                    if workspace_editor.is_active() {
                        workspace_editor.finish();
                    }
                    let Some(closed) = workspaces.close(index, &mut layout, selected) else {
                        continue;
                    };
                    close_open_panel(&mut launcher, &mut bookmarks_panel, &mut settings_panel);
                    // Each console ends as Close console ends it.
                    for id in closed.consoles {
                        if let Some(folder) = panes.get_mut(&id).and_then(read_terminal_folder) {
                            note_recent_folder(
                                &mut bookmark_records,
                                &folder,
                                &registry,
                                &mut preferences,
                                &mut preference_request,
                            );
                        }
                        if let Some(session) =
                            remove_pane(&focus, &mut panes, id).and_then(Pane::remove_frame)
                        {
                            let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
                            closing.extend(session.borrow_mut().begin_shutdown(deadline));
                        }
                        redraw_gate.forget(id);
                        harness_watch.forget(id);
                        #[cfg(feature = "plant-link-check")]
                        if let Some(reader) = &mut reader {
                            reader.forget_console(id);
                        }
                    }
                    if focus.arranging.replace(false) {
                        arrange.panel.hide();
                        outer.layout();
                    }
                    match closed
                        .shown
                        .flatten()
                        .or_else(|| layout.visible_consoles().first().copied())
                    {
                        Some(id) => {
                            focus.select(id);
                            restore_console_focus = focus.gate_reader(id);
                        }
                        None => focus.clear_selection(),
                    }
                    #[cfg(feature = "plant-link-check")]
                    if let Some(reader) = &mut reader {
                        reader.select(focus.reader_context(&panes));
                    }
                    layout_changes.mark_topology_changed();
                    reproject = true;
                }
                Action::Workspace(WorkspaceAction::Move(id, target)) => {
                    if renamer.is_active() || workspace_editor.is_active() || !layout.contains(id) {
                        continue;
                    }
                    let target = match target.or_else(|| workspaces.add()) {
                        Some(target) => target,
                        None => {
                            send.send(Action::ConsoleNotice(format!(
                                "A window holds {} workspaces at most. Move the console to one of them.",
                                crate::pane_layout::MAX_WORKSPACES
                            )));
                            continue;
                        }
                    };
                    match workspaces.move_console(id, target, &mut layout) {
                        Ok(closed) => {
                            clear_console_input(&focus, &mut panes);
                            if selected.is_none_or(|selected| selected == id) {
                                let next = match closed {
                                    Close::Empty => None,
                                    Close::Remaining { neighbor } if layout.is_minimized(neighbor) => {
                                        layout.visible_neighbor(neighbor)
                                    }
                                    Close::Remaining { neighbor } => Some(neighbor),
                                };
                                match next {
                                    Some(next) => {
                                        focus.select(next);
                                        restore_console_focus = focus.gate_reader(next);
                                    }
                                    None => focus.clear_selection(),
                                }
                            }
                            if let Some(pane) = panes.get_mut(&id) {
                                pane.dock_activity = false;
                            }
                            layout_changes.mark_topology_changed();
                            reproject = true;
                        }
                        Err(error) => send.send(Action::ConsoleNotice(format!(
                            "Could not move the console. {error}."
                        ))),
                    }
                }
                Action::Workspace(
                    WorkspaceAction::Rename
                    | WorkspaceAction::RenameEnd(..)
                    | WorkspaceAction::Menu(..),
                ) => {}
                Action::Launch(_)
                | Action::PaneCommand(..)
                | Action::ProjectForm(_)
                | Action::CancelLaunch
                | Action::Accessibility(..)
                | Action::FocusPane(_)
                | Action::PaneMenu(_)
                | Action::TerminalMenu(..)
                | Action::RenamePane(_)
                | Action::RenameEnd(..)
                | Action::TopBarMenu(..)
                | Action::SidebarKeyboard
                | Action::DrillStep(_)
                | Action::ApplyConsoleControl(..)
                | Action::ResolveConsoleConfirmation(..)
                | Action::ResolveMultilinePaste(..)
                | Action::TerminalFind(..)
                | Action::Reader(..)
                | Action::Review(_)
                | Action::Inspector(..)
                | Action::Appearance(..)
                | Action::Capture => {}
            }
            app::redraw();
        }

        if let Some(pending) = &pending_retirement {
            let current = focus.observe_window()
                && focus.ownership.epoch() == pending.intent.owner_epoch
                && focus.launch.get().is_some()
                && focus.selected.get() == Some(pending.console);
            let retirement = panes
                .get(&pending.console)
                .and_then(|pane| pane.session.as_ref())
                .map(|session| session.borrow().retirement());
            let decision = match (current, retirement) {
                (false, _) => Some(Err("Console retry cancelled.")),
                (true, Some(TerminalRetirement::Confirmed)) => {
                    let geometry_matches = initial_console_size(
                        &layout,
                        pending.intent.target,
                        launch_bounds(&window, inspector.as_ref(), sidebar.as_ref().map_or(0, sidebar::Sidebar::width)),
                        text_size,
                    ) == Some(pending.intent.size);
                    Some(if geometry_matches {
                        Ok(())
                    } else {
                        Err("Console area changed during cleanup. Retry again.")
                    })
                }
                (true, Some(TerminalRetirement::OpenOrPending))
                    if Instant::now() < pending.deadline =>
                {
                    None
                }
                _ => Some(Err(
                    "Cleanup unconfirmed. Close this pane and open a new console to continue.",
                )),
            };
            if let Some(decision) = decision {
                let pending = pending_retirement.take().expect("pending retirement");
                if let Some(form) = &mut registration {
                    match decision
                        .map_err(str::to_owned)
                        .and_then(|()| pending.intent.start(&registry, &focus, &admission))
                    {
                        Ok(launch) => {
                            pending_launch = Some(launch);
                            form.set_feedback("Starting console…");
                        }
                        Err(error) => {
                            form.set_busy(false);
                            form.set_feedback(&error);
                        }
                    }
                }
            }
        }

        if let Some(pending) = &mut pending_launch {
            if !focus.observe_window() || focus.ownership.epoch() != pending.owner_epoch {
                pending.job.cancel();
            } else if !pending.approved {
                if initial_console_size(
                    &layout,
                    pending.target,
                    launch_bounds(&window, inspector.as_ref(), sidebar.as_ref().map_or(0, sidebar::Sidebar::width)),
                    text_size,
                ) != Some(pending.initial_size)
                {
                    pending.geometry_changed = true;
                    pending.job.cancel();
                } else {
                    pending.approved = pending.job.approve();
                }
            }
            if let Some(result) = pending.job.poll() {
                focus.pending_startup.take();
                let pending = pending_launch.take().expect("pending launch");
                if let Some(form) = &mut registration {
                    let focus_new_console = focus
                        .launch_focus_is_current(pending.owner_epoch, form.owns_widget_focus());
                    form.set_busy(false);
                    if pending.job.is_cancelled() || focus.launch.get().is_none() {
                        if let Ok(mut session) = result {
                            let _ = session.abort_registered_startup();
                            closing.extend(
                                session.begin_shutdown(Instant::now() + SESSION_SHUTDOWN_TIMEOUT),
                            );
                        }
                        let cancelled = if pending.geometry_changed {
                            "Console area changed during startup. Try launching again."
                        } else {
                            "Console launch cancelled."
                        };
                        form.set_feedback(cancelled);
                        launcher_result = Some(Err(cancelled.to_owned()));
                    } else {
                        let outcome = match result {
                            Ok(mut session) => {
                                let slot = match pending.target {
                                    LaunchTarget::Existing(id) => panes
                                        .get(&id)
                                        .filter(|pane| {
                                            pane.session.as_ref().is_none_or(|session| {
                                                session.borrow().retirement()
                                                    == TerminalRetirement::Confirmed
                                            }) && pane.project
                                                == Some(ProjectId::Registered(pending.project))
                                        })
                                        .map(|_| id),
                                    target
                                        if registered_console_capacity(&layout, workspaces.hidden_total(), target).is_ok()
                                            && panes.try_reserve(1).is_ok() =>
                                    {
                                        allocate_slot(&mut layout, target)
                                    }
                                    _ => None,
                                };
                                if let Some(id) = slot {
                                    Ok((id, session))
                                } else {
                                    let _ = session.abort_registered_startup();
                                    closing.extend(
                                        session.begin_shutdown(
                                            Instant::now() + SESSION_SHUTDOWN_TIMEOUT,
                                        ),
                                    );
                                    Err("Unable to allocate another console".into())
                                }
                            }
                            Err(error) => Err(error),
                        };
                        match outcome {
                            Ok((id, session)) => {
                                focus.launch.set(None);
                                let (title, custom) = if let LaunchTarget::Existing(_) = pending.target {
                                    focus.paste.discard_session(id);
                                    let previous =
                                        remove_pane(&focus, &mut panes, id)
                                            .expect("verified previous console");
                                    let title = previous.title.clone();
                                    let custom = previous.custom_title();
                                    previous.remove_frame();
                                    (title, custom)
                                } else {
                                    layout_changes.mark_topology_changed();
                                    number += 1;
                                    (format!("{} · Console {number}", pending.label), String::new())
                                };
                                let mut pane = new_pane(
                                    session,
                                    id,
                                    PaneKind::Project,
                                    Some(ProjectId::Registered(pending.project)),
                                    title,
                                    focus.clone(),
                                    send,
                                    reader_enabled.then_some(send),
                                    review_enabled,
                                    inspector_enabled.then_some(send),
                                    document_reader,
                                    send,
                                );
                                pane.set_custom_title(&custom);
                                panes.insert(id, pane);
                                focus.select(id);
                                if focus_new_console || launcher_launch.is_some() {
                                    restore_console_focus = focus.gate_reader(id);
                                }
                                launcher_result = Some(Ok(()));
                                reproject = true;
                            }
                            Err(error) => {
                                form.set_feedback(&format!("Launch failed: {error}"));
                                form_launch = None;
                                let gone = launcher_launch
                                    .as_ref()
                                    .map(|(key, _)| key.clone())
                                    .filter(|key| !key.is_dir());
                                launcher_result = Some(Err(match gone {
                                    Some(key) => {
                                        let message = launcher::unavailable_message(&key);
                                        launcher_missing.insert(key);
                                        message
                                    }
                                    None => format!("Launch failed: {error}"),
                                }));
                            }
                        }
                    }
                }
            }
        }
        // Carry the result of a launch that Projects or New console started into
        // the open panel: on success record the opening and close it, so the new
        // console takes the keyboard; on failure keep it open and release the
        // input gate, with the user's selection untouched.
        if let Some(result) = launcher_result.take() {
            if let (Some(key), Ok(())) = (form_launch.take(), &result) {
                // A console the registration form started: only the opening is
                // recorded; the form chose its own executable, not a harness.
                let record = launcher::update_record(&mut launcher_records, &key, |record| {
                    record.last_opened = Some(unix_now());
                    record.hidden = false;
                });
                if let Err(message) =
                    queue_launcher_record(&mut preferences, &mut preference_request, record)
                {
                    eprintln!("{message}");
                }
            }
            if let Some((key, harness)) = launcher_launch.take() {
                match result {
                    Ok(()) => {
                        console_notice = None;
                        let record = launcher::update_record(&mut launcher_records, &key, |record| {
                            record.harness = Some(harness);
                            record.last_opened = Some(unix_now());
                            record.hidden = false;
                        });
                        let saved =
                            queue_launcher_record(&mut preferences, &mut preference_request, record);
                        if let Err(message) = saved {
                            // The console opened; only the history write failed.
                            eprintln!("{message}");
                        }
                        close_open_panel(&mut launcher, &mut bookmarks_panel, &mut settings_panel);
                    }
                    Err(message) => {
                        focus.launch.set(None);
                        console_notice = None;
                        // Projects shows the reason itself; with it closed (New
                        // console over another panel or none) the strip does.
                        match launcher.as_mut().filter(|panel| panel.is_open()) {
                            Some(panel) => panel.set_banner(launcher::Banner::Error(message)),
                            None => console_notice = Some((message, Instant::now())),
                        }
                    }
                }
            }
        }

        *focus.plain_terminals.borrow_mut() = panes
            .iter()
            .filter(|(_, pane)| pane.kind == PaneKind::Terminal)
            .map(|(id, _)| *id)
            .collect();
        for pane in panes.values_mut() {
            let location = match pane.project {
                Some(ProjectId::Registered(id)) => {
                    registry.get(id).map(|project| project.path.as_path())
                }
                _ => None,
            };
            pane.sync_project_label(location);
        }
        let choosing = focus.launch.get().is_some() && launcher_launch.is_none() && direct_open.is_none();
        let reviewing = focus.review_blocks_input.get();
        if active_find.as_ref().is_some_and(|find| {
            choosing
                || reviewing
                || focus.confirming_dialog.get()
                || focus.find_owner.get() != Some(find.stamp.console)
                || !focus.keeps_selection(find.stamp)
        }) {
            focus.find_hit.set(None);
            if let Some(id) = active_find.as_ref().map(|find| find.stamp.console) {
                if let Some(pane) = panes.get_mut(&id) {
                    pane.frame.redraw();
                }
            }
            active_find = None;
            focus.find_owner.set(None);
            find_dispatch_stamp.set(None);
            find_bar.clear();
        }
        let finding = active_find.is_some();
        if find_bar.panel.visible() != finding {
            if finding {
                find_bar.panel.show();
            } else {
                find_bar.panel.hide();
            }
            outer.layout();
            if finding {
                let _ = find_bar.input.take_focus();
                focus.claim(&find_bar.panel);
            }
        }
        if focus.arranging.get() && (choosing || reviewing || panes.len() < 2) {
            focus.arranging.set(false);
            arrange.panel.hide();
            outer.layout();
            reproject = true;
        }
        if pending_multiline.as_ref().is_some_and(|pending| {
            !pending
                .session(&panes)
                .is_some_and(|session| pending.is_current(&focus, &session.borrow()))
        }) {
            if let Some(pending) = pending_multiline.take() {
                if let Some(session) = pending.session(&panes) {
                    // Withdrawn by the app: nothing is sent and Enter stays
                    // free. A pane that ended shows its own state; a user who
                    // moved away is told the paste was not sent.
                    let mut session = session.borrow_mut();
                    if session.exit_status.is_none() && !session.connection_closed {
                        session.input_notice = Some(multiline_paste::WITHDRAWN_NOTICE.into());
                    }
                    drop(session);
                    if let Some(pane) = panes.get_mut(&pending.console) {
                        pane.frame.redraw();
                    }
                }
            }
            paste_confirmation_target.set(None);
            focus.confirming_dialog.set(false);
        }
        let confirming_paste = pending_multiline.is_some();
        let asking = pending_multiline.as_ref().map(|pending| pending.console);
        let was_asking = focus.paste_asking.replace(asking);
        if was_asking != asking {
            for id in [was_asking, asking].into_iter().flatten() {
                if let Some(pane) = panes.get_mut(&id) {
                    pane.frame.redraw();
                }
            }
        }
        let mut focus_paste_confirmation = false;
        if paste_confirmation.panel.visible() != confirming_paste {
            if let Some(pending) = &pending_multiline {
                paste_confirmation
                    .question
                    .set_label(&multiline_paste::question(pending.breaks));
                status_bar.widget.hide();
                paste_confirmation.panel.show();
                focus_paste_confirmation = true;
            } else {
                paste_confirmation.panel.hide();
                status_bar.widget.show();
            }
            root.layout();
        }
        let confirmation_current = pending_clear_history.is_some()
            || confirmation_target
                .borrow()
                .as_ref()
                .is_some_and(|request| request.session(&focus, &panes).is_some());
        if !confirmation_current && confirmation_target.replace(None).is_some() {
            focus.confirming_dialog.set(false);
        }
        let mut focus_stop_confirmation = false;
        if stop_confirmation.panel.visible() != confirmation_current {
            if confirmation_current {
                stop_confirmation.panel.show();
                focus_stop_confirmation = true;
            } else {
                stop_confirmation.panel.hide();
            }
            outer.layout();
        }
        let show_lifecycle = !choosing
            && !reviewing
            && !finding
            && !confirming_paste
            && !confirmation_current
            && (registered_mode || scrollback_fixture || focus.selected.get().is_some());
        shell_showing = show_lifecycle;
        // The notice strip shows only while there is a notice to read.
        let show_notice_strip = show_lifecycle && notice_height != 0;
        if lifecycle.visible() != show_notice_strip {
            if show_notice_strip {
                lifecycle.show();
            } else {
                lifecycle.hide();
            }
            outer.layout();
        }
        if focus_stop_confirmation {
            let _ = stop_confirmation.keep.take_focus();
            focus.claim(&stop_confirmation.panel);
        }
        if focus_paste_confirmation {
            let _ = paste_confirmation.keep.take_focus();
            focus.claim(&paste_confirmation.panel);
        }
        if choosing != was_choosing {
            if choosing {
                host.deactivate();
                if let Some(reader) = &mut reader {
                    reader.panel.deactivate();
                }
                if let Some(inspector) = &mut inspector {
                    inspector.panel.deactivate();
                }
                if let Some(form) = &mut registration {
                    // The sidebar stays visible; the card is centred in the
                    // work area to its right.
                    form.set_stored_harnesses(
                        launcher_records
                            .iter()
                            .filter_map(|record| {
                                Some((record.path.to_string_lossy().into_owned(), record.harness?))
                            })
                            .collect(),
                    );
                    form.open(
                        (window.w(), window.h()),
                        top_bar::TOP_BAR_HEIGHT,
                        sidebar.as_ref().map_or(0, sidebar::Sidebar::width),
                    );
                    if pending_launch.is_some() {
                        form.set_feedback("Waiting for the previous launch to stop…");
                    }
                    form.take_focus();
                } else {
                    chooser.show();
                    let _ = cancel.take_focus();
                }
            } else {
                chooser.hide();
                if let Some(form) = &mut registration {
                    form.close();
                    form.clear_pin();
                }
                host.activate();
                if let Some(reader) = &mut reader {
                    reader.panel.activate();
                }
                if let Some(inspector) = &mut inspector {
                    inspector.panel.activate();
                }
                // The launch form closed: the keyboard goes back to the console
                // that was selected (the toolbar button it used to return to is
                // gone).
                if let Some(id) = focus.selected.get() {
                    send.send(Action::FocusPane(id));
                }
            }
            outer.layout();
        }
        let workspace_shows_console = layout.visible().root().is_some();
        let context = frame_context(&focus, &panes, &mut sticky_context, workspace_shows_console);
        focus.shows_project.set(context.is_some());
        #[cfg(feature = "plant-link-check")]
        if registered_mode {
            use registration::plant_loader::Update;
            let selected = context.and_then(|context| match context.project {
                ProjectId::Registered(id) => registry.get(id).map(|project| (id, project)),
                _ => None,
            });
            if let Some(update) = metadata.update(selected) {
                let (id, status, plant) = match update {
                    Update::Loading(id) => (id, "Checking for CYPRESS records…".to_owned(), None),
                    Update::Busy(id) => (
                        id,
                        "Project inspection is waiting for another folder check to finish."
                            .to_owned(),
                        None,
                    ),
                    Update::Ready(id, Ok(plant)) => {
                        #[cfg(target_os = "macos")]
                        {
                            plant_revision = plant_revision.wrapping_add(1);
                        }
                        (id, String::new(), Some(plant))
                    }

                    Update::Ready(id, Err(error)) => {
                        let error = error.to_string();
                        // The missing seed marker reads as declared, with no
                        // retry (SPEC-0002 §4 Declared values).
                        let retry = if error == crate::plant::MISSING_SEED_MARKER {
                            ""
                        } else {
                            " Choose Refresh to retry."
                        };
                        (
                            id,
                            format!(
                                "CYPRESS records unavailable for this folder: {}.{retry}",
                                plain_records_error(&error)
                            ),
                            None,
                        )
                    }
                };
                let project = ProjectId::Registered(id);
                if let Some(inspector) = &mut inspector {
                    let path = registry
                        .get(id)
                        .map_or_else(String::new, |entry| entry.path.display().to_string());
                    inspector.set_registered_project(project, path, status, plant.clone());
                }
                if let (Some(reader), Some(plant)) = (&mut reader, plant) {
                    reader.register_plant(project, plant);
                }
            }
        }
        if let Some(reader) = &mut reader {
            #[cfg(feature = "plant-link-check")]
            let project_ready = !registered_mode
                || context
                    .zip(inspector.as_ref())
                    .is_some_and(|(context, inspector)| inspector.has_selected_plant(context));
            #[cfg(not(feature = "plant-link-check"))]
            let project_ready = true;
            #[cfg(feature = "plant-link-check")]
            reader.set_refresh_allowed(project_ready);
            reader.sync_console_shown(workspace_shows_console);
            reader.sync_list_console(focus.selected.get());
            reader.select(context);
            reader.complete_due();
            reader.retry_missing_reference(project_ready);
            let available = context.filter(|context| {
                project_ready
                    && reader.supports_project(context.project)
                    && panes
                        .get(&context.console)
                        .is_some_and(|pane| pane.session.is_some())
            });
            focus
                .reference_console
                .set(available.map(|context| context.console));
            // Per pane: every console whose plant the reader can read and whose
            // session is running may mark and open references, whether or not it
            // is the selected or the keyboard-focused one.
            *focus.link_consoles.borrow_mut() = panes
                .iter()
                .filter(|(_, pane)| {
                    pane.session.is_some()
                        && pane.project.is_some_and(|project| reader.supports_project(project))
                })
                .map(|(id, _)| *id)
                .collect();
            #[cfg(feature = "plant-link-check")]
            {
                // One look-up per console with a registered project folder; the
                // same folder keeps its probe, and its memory of answers.
                let mut probes = focus.path_probes.borrow_mut();
                probes.retain(|id, _| focus.link_consoles.borrow().contains(id));
                for id in focus.link_consoles.borrow().iter() {
                    let root = panes.get(id).and_then(|pane| match pane.project {
                        Some(ProjectId::Registered(project)) => {
                            registry.get(project).map(|project| project.path.as_path())
                        }
                        _ => None,
                    });
                    match root {
                        Some(root) => {
                            if probes.get(id).is_none_or(|probe| probe.root() != root) {
                                match crate::project_paths::Probe::new(root) {
                                    Some(probe) => {
                                        probes.insert(*id, Rc::new(probe));
                                    }
                                    None => {
                                        probes.remove(id);
                                    }
                                }
                            }
                        }
                        None => {
                            probes.remove(id);
                        }
                    }
                }
            }
            references_ready = available.is_some();
        }
        let inspector_placement = if reviewing {
            inspector::Placement::Hidden
        } else {
            inspector
                .as_mut()
                .map_or(inspector::Placement::Hidden, |inspector| {
                    inspector.set_context(context);
                    #[cfg(feature = "plant-link-check")]
                    {
                        let plant_ready = !registered_mode
                            || context.is_some_and(|context| inspector.has_selected_plant(context));
                        inspector.present_resume(
                            reader
                                .as_ref()
                                .filter(|_| plant_ready)
                                .and_then(reader::Reader::resume_label),
                        );
                    }
                    inspector.sync_presentation(window.w(), inspector_resize_epoch.get())
                })
        };
        #[cfg(all(feature = "plant-link-check", any(target_os = "macos", target_os = "linux", windows)))]
        if registered_mode {
            let inspector_visible =
                !choosing && inspector_placement != inspector::Placement::Hidden;
            if context.is_none() {
                // With no context (no console shown, or none with a project)
                // the watch is left as it is and its changes wait for the
                // return, as the inspector keeps the query: re-arming it would
                // refresh the catalog and drop the carried query's filter
                // (SPEC-0002 §6.9 carried_context.query).
            } else if let Some(watch) = &mut project_watch {
                let desired = context
                    .zip(
                        inspector
                            .as_ref()
                            .and_then(|inspector| inspector.watch_target(inspector_visible)),
                    )
                    .map(|(context, (plant, collection))| {
                        (
                            // Keyed by the selected console, not by its
                            // selection epoch: selecting the same console again
                            // keeps the watch. Any retarget that keeps the plant
                            // and collection leaves the catalog as it is
                            // (project_sync, SPEC-0002 §6.9 project_watch).
                            project_sync::Target {
                                selection: context.console.serial(),
                                plant_revision,
                                collection,
                                document: reader
                                    .as_ref()
                                    .and_then(reader::Reader::watched_document),
                                image: reader.as_ref().and_then(reader::Reader::watched_image),
                            },
                            plant,
                        )
                    });
                watch.set(desired);
                if watch.failed() {
                    if let Some(inspector) = &mut inspector {
                        inspector.set_watch_unavailable(true);
                    }
                }
                if let Some(changes) = watch.poll() {
                    if let Some(inspector) = &mut inspector {
                        inspector.refresh_watched_catalog(&changes);
                        if changes.unavailable || changes.armed {
                            inspector.set_watch_unavailable(changes.unavailable);
                        }
                        if changes.git_unavailable || changes.armed {
                            inspector.set_git_watch_unavailable(changes.git_unavailable);
                        }
                    }
                    if changes.metadata {
                        if let Some(ProjectId::Registered(id)) =
                            context.map(|context| context.project)
                        {
                            metadata.invalidate(id);
                            watch.set(None);
                        }
                    }
                    if let Some(reader) = &mut reader {
                        if changes.metadata {
                            reader.set_refresh_allowed(false);
                            reader.mark_stale("Project metadata may have changed. The previous document snapshot is still displayed.");
                        } else if changes.document || changes.unavailable {
                            reader.mark_stale("Refresh to read the current file. Live notifications are not a content snapshot.");
                        } else if changes.image {
                            reader.mark_image_stale();
                        }
                    }
                    if changes.metadata {
                        // Start the bounded metadata reload on the next loop wake.
                        app::awake();
                    }
                }
            } else if let Some(inspector) = &mut inspector {
                inspector.set_watch_unavailable(true);
            }
        }
        if let Some(inspector) = &mut inspector {
            inspector.update_catalog(
                !choosing && inspector_placement != inspector::Placement::Hidden,
                (!choosing && !reviewing).then_some(context).flatten(),
            );
        }
        let selected_is_terminal = focus
            .selected
            .get()
            .and_then(|id| panes.get(&id))
            .is_some_and(|pane| pane.kind == PaneKind::Terminal);
        if let Some(sidebar) = &mut sidebar {
            let window_width = window.w();
            let view = inspector
                .as_ref()
                .map(|inspector| inspector.sidebar_view(window_width));
            let has_settings = settings_panel.is_some();
            let settings_open = settings_panel
                .as_ref()
                .is_some_and(settings::Settings::is_open);
            sidebar.set(|state| {
                state.settings_enabled = has_settings;
                state.settings_open = settings_open;
                state.sync_window(window_width);
                if let Some(view) = &view {
                    state.project = view.project;
                    state.plant.clone_from(&view.plant);
                    state.active = view.active;
                    state.browser_open = view.browser_open;
                }
                state.enabled = view.as_ref().is_some_and(|view| view.project.is_some()) && !reviewing;
                state.no_project = selected_is_terminal && context.is_none();
            });
            let desired = sidebar.width();
            if sidebar.widget.w() != desired {
                work.fixed(&sidebar.widget, desired);
                work.layout();
            }
            if sidebar_persist.replace(false) && registered_mode {
                let (collapsed, width) = {
                    let state = sidebar.state.borrow();
                    (state.user_collapsed, state.width)
                };
                appearance_request = appearance_request.wrapping_add(1);
                appearance_requests[3] = Some(appearance_request);
                if let Err(error) = preferences.submit(registration::PreferenceEdit::Appearance(
                    appearance_request,
                    registration::AppearanceEdit::Sidebar(registration::SidebarPrefs {
                        collapsed: Some(collapsed),
                        width: Some(width),
                    }),
                )) {
                    eprintln!("Could not queue the sidebar layout: {error}");
                    appearance_pending[3] = false;
                    appearance_errors[3] = true;
                } else {
                    appearance_pending[3] = true;
                }
            }
        }
        // A click in a terminal hides a docked inspector (when the preference
        // is on). Only terminal pane clicks reach `note_terminal_click`, so a
        // click on the inspector, the sidebar or the top bar never does this,
        // and a drag of the resize handle (a pending requested width) is left
        // alone. This runs before the layout below, so it takes effect at once.
        if focus.take_terminal_click() {
            if let Some(reader) = &mut reader {
                let covers = reader.occupies_work_area(window.w());
                if reader.hide_for_terminal_click(covers, reader_drag.get().is_some()) {
                    // The terminal the user clicked keeps the keyboard, as with
                    // the other ways the inspector goes away.
                    if let Some(id) = focus.selected.get() {
                        restore_console_focus = focus.gate_reader(id);
                    }
                }
            }
        }
        // The drill-in page and the inspector panel sit over the sidebar's column
        // (or over the terminals' left edge when the sidebar is the rail) while a
        // destination is open. Nothing here resizes a terminal.
        if let (Some(drill), Some(sidebar), Some(inspector)) =
            (&mut drill, &sidebar, &mut inspector)
        {
            let view = inspector.sidebar_view(window.w());
            let open = inspector_placement != inspector::Placement::Hidden
                && !choosing
                && !reviewing
                && view.project.is_some();
            if open {
                // With the sidebar collapsed the rail stays visible and the page
                // opens beside it, over the terminals' left edge.
                let rail = if sidebar.state.borrow().collapsed {
                    sidebar::RAIL_WIDTH
                } else {
                    0
                };
                let (x, y, height) = (
                    sidebar.widget.x() + rail,
                    sidebar.widget.y(),
                    sidebar.widget.h(),
                );
                let width = sidebar::clamp_width(sidebar.state.borrow().width, window.w());
                let resume_serial = inspector.resume_serial();
                let keyboard = sidebar.in_session().then(|| match inspector.header_stop() {
                    inspector::page_keys::Stop::Resume => drill::Hit::Resume,
                    _ => drill::Hit::Section(view.section),
                });
                drill.set(|state| {
                    state.keyboard = keyboard;
                    state.destination = view.active;
                    state.section = view.section;
                    state.plant.clone_from(&view.plant);
                    state.resume = resume_serial;
                });
                if (
                    drill.widget.x(),
                    drill.widget.y(),
                    drill.widget.w(),
                    drill.widget.h(),
                ) != (x, y, width, height)
                {
                    drill.widget.resize(x, y, width, height);
                }
                if !drill.widget.visible() {
                    drill.clear_pointer();
                    // A tooltip the sidebar had queued (the plant root's) goes
                    // with the view it described.
                    fltk::misc::Tooltip::enter_area(&sidebar.widget, 0, 0, 1, 1, c"");
                    drill.widget.show();
                }
                let top = drill.content_top();
                let panel = (x, y + top, width, (height - top).max(0));
                if (
                    inspector.panel.x(),
                    inspector.panel.y(),
                    inspector.panel.w(),
                    inspector.panel.h(),
                ) != panel
                {
                    inspector.panel.resize(panel.0, panel.1, panel.2, panel.3);
                }
                if !inspector.panel.visible() {
                    inspector.panel.show();
                }
                if let Some(edge) = &mut sidebar_edge {
                    let rect = (x + width - sidebar::GRIP, y, sidebar::GRIP, height);
                    if (edge.x(), edge.y(), edge.w(), edge.h()) != rect {
                        edge.resize(rect.0, rect.1, rect.2, rect.3);
                    }
                    if !edge.visible() {
                        edge.show();
                    }
                }
                // FLTK repaints only the damaged widget, so a sidebar redraw
                // (a toggle, a restored layout, a plant change) would paint over
                // the page and the panel stacked above it. Damage them with it.
                let seen = sidebar.state.borrow().clone();
                if drill_seen_sidebar.as_ref() != Some(&seen) {
                    drill_seen_sidebar = Some(seen);
                    drill.widget.redraw();
                    inspector.panel.redraw();
                    if let Some(edge) = &mut sidebar_edge {
                        edge.redraw();
                    }
                }
            } else {
                drill_seen_sidebar = None;
                if let Some(edge) = &mut sidebar_edge {
                    if edge.visible() {
                        edge.hide();
                    }
                }
                if drill.widget.visible() {
                    fltk::misc::Tooltip::enter_area(&sidebar.widget, 0, 0, 1, 1, c"");
                    drill.widget.hide();
                }
                if inspector.panel.visible() {
                    inspector.panel.hide();
                }
            }
        }
        let work_area::Presentation {
            inspector_full,
            reader_visible,
            reader_full,
        } = work_area::presentation(inspector_placement, reviewing, reader.as_ref(), window.w());
        let next_layout = (inspector_placement, reader_visible, reader_full, reviewing);
        let reader_visibility_changed = reader
            .as_ref()
            .is_some_and(|reader| reader.panel.visible() != reader_visible);
        // The user dragged the document inspector's edge: take the requested
        // width (clamped to its range) and re-lay out when it changed.
        if let (Some(requested), Some(reader)) = (reader_drag.take(), &mut reader) {
            reader.set_width(requested, window.w());
        }
        if let Some(reader) = &mut reader {
            if reader_drag_done.replace(false) {
                reader.mark_layout_dirty();
            }
            if let Some((collapsed, width, hide_on_terminal_click)) = reader.take_layout_to_save() {
                if registered_mode {
                    appearance_request = appearance_request.wrapping_add(1);
                    appearance_requests[4] = Some(appearance_request);
                    if let Err(error) = preferences.submit(registration::PreferenceEdit::Appearance(
                        appearance_request,
                        registration::AppearanceEdit::Reader(registration::ReaderPrefs {
                            collapsed: Some(collapsed),
                            width: Some(width),
                            hide_on_terminal_click: Some(hide_on_terminal_click),
                        }),
                    )) {
                        eprintln!("Could not queue the document inspector layout: {error}");
                        appearance_pending[4] = false;
                        appearance_errors[4] = true;
                    } else {
                        appearance_pending[4] = true;
                    }
                }
            }
        }
        let reader_width_now = work_area::reader_width(reader_full, reader.as_ref(), window.w());
        let reader_width_changed = reader_visible && reader_width_now != reader_width_applied;
        let presentation_changed = work_layout != Some(next_layout)
            || reader_visibility_changed
            || reader_width_changed;
        if presentation_changed {
            if let Some(inspector) = &mut inspector {
                if inspector_full
                    && work_layout.is_none_or(|(placement, _, _, _)| {
                        placement != inspector::Placement::WorkArea
                    })
                    && !choosing
                    && !inspector.has_focus()
                    && focus_inspector.is_none()
                {
                    if let Some(id) = focus.selected.get() {
                        if let Some(stamp) = focus.gate_reader(id) {
                            clear_console_input(&focus, &mut panes);
                            focus_inspector = Some(Some(stamp));
                            restore_reader_focus = None;
                            restore_console_focus = None;
                        }
                    } else {
                        focus_inspector = Some(None);
                    }
                }
                if inspector_placement == inspector::Placement::Hidden {
                    if inspector.has_focus()
                        && restore_reader_focus.is_none()
                        && restore_console_focus.is_none()
                    {
                        if let Some(stamp) =
                            focus.selected.get().and_then(|id| focus.gate_reader(id))
                        {
                            if reader_visible {
                                restore_reader_focus = Some(stamp);
                            } else {
                                restore_console_focus = Some(stamp);
                            }
                        }
                    }
                    inspector.panel.hide();
                }
                // Otherwise the panel is placed and shown with the drill-in page.
            }
            if let Some(reader) = &mut reader {
                if reader_visible {
                    if let Some(grip) = &mut reader_grip {
                        // The drag handle sits between the consoles and the
                        // inspector, except when the inspector fills the row.
                        if reader_full {
                            grip.widget.hide();
                        } else {
                            work.fixed(&grip.widget, reader::binding::GRIP_WIDTH);
                            grip.widget.show();
                        }
                    }
                    work.fixed(&reader.panel, reader_width_now);
                    reader_width_applied = reader_width_now;
                    reader.panel.show();
                } else {
                    if let Some(grip) = &mut reader_grip {
                        grip.widget.hide();
                    }
                    reader.panel.hide();
                }
            }
            if reviewing || inspector_full || reader_full {
                host.hide();
            } else {
                host.show();
            }
            if reviewing {
                if let Some(review) = &mut terminal_review {
                    review.show();
                }
            }
            work.layout();
            work_layout = Some(next_layout);
        }
        if let Some(reader) = &mut reader {
            reader.refresh_heading();
        }
        if let Some(inspector) = &mut inspector {
            inspector.resize_navigation();
        }
        let bounds = Bounds::of(&host);
        let viewport_resized = bounds != previous_bounds;
        let text_changed = text_size != last_projected_text;
        let bar = pane_header::BarHeight::current();
        reproject |= viewport_resized || text_changed || bar != last_projected_bar;
        previous_bounds = bounds;
        last_projected_text = text_size;
        last_projected_bar = bar;
        // Reprojecting reparents the FLTK frames and can emit temporary
        // unfocus. The end of this turn gives the keyboard back to the console
        // that had it; a focus change is reported only if it does not get it.
        let reprojected_input = reproject.then(|| focus.resize_input_stamp()).flatten();
        if reproject {
            focus
                .projected_focus_before
                .set(reprojected_input.map(|stamp| stamp.console));
            clear_console_input(&focus, &mut panes);
            compact = project(
                &mut host,
                &layout,
                focus.selected.get(),
                &mut panes,
                send,
                text_size,
            );
        }
        if rename_after_restore.is_some_and(|id| !layout.is_minimized(id) && panes.contains_key(&id)) {
            if let Some(id) = rename_after_restore.take() {
                send.send(Action::RenamePane(id));
            }
        } else if rename_after_restore.is_some_and(|id| !panes.contains_key(&id)) {
            rename_after_restore = None;
        }
        if arrangement_enabled {
            let order = layout.visible_consoles();
            let position = focus
                .selected
                .get()
                .and_then(|id| order.iter().position(|&pane| pane == id));
            arrange.update(position, order.len());
        }
        if focus_inspector.is_some_and(|stamp| {
            stamp.map_or_else(
                || focus.selected.get().is_none() && focus.observe_window(),
                |stamp| focus.owns(stamp),
            )
        }) && !choosing
        {
            // The inspector asked for the keyboard; when it has no control to
            // take it (the sidebar's rows are mouse and chord driven), start a
            // sidebar keyboard session instead.
            if inspector
                .as_mut()
                .is_some_and(inspector::Inspector::focus_current_section)
            {
                if let Some(inspector) = &inspector {
                    focus.claim(&inspector.panel);
                }
            } else if let Some(sidebar) = &mut sidebar {
                if sidebar.begin_keyboard() {
                    focus.claim(&sidebar.widget);
                }
            }
        }
        // The sidebar page's keyboard session: it ends with a hand-back or a
        // console selected or pressed, whose click leaves the page. Only with
        // neither does a control that went away give the keyboard to the section.
        if let (Some(inspector), Some(sidebar)) = (&mut inspector, &mut sidebar) {
            if restore_console_focus.is_some()
                || restore_reader_focus.is_some()
                || focus.selected_at.get() != selection_seen
            {
                inspector.end_key_session();
            } else if focus.judges_turn() {
                match inspector.settle_keys(sidebar.in_session(), focus.claimed_by(&inspector.panel)) {
                    inspector::page_keys::Settled::Keep => {}
                    inspector::page_keys::Settled::Panel => focus.claim(&inspector.panel),
                    inspector::page_keys::Settled::Section => {
                        if sidebar.begin_keyboard() {
                            focus.claim(&sidebar.widget);
                            app::awake();
                        }
                    }
                }
            }
        }
        if let Some(stamp) = restore_reader_focus.filter(|stamp| focus.owns(*stamp)) {
            if let Some(reader) = reader.as_mut().filter(|reader| reader.panel.visible_r()) {
                reader.ax_focus_body();
                focus.claim(&reader.panel);
            } else {
                restore_console_focus = Some(stamp);
            }
        }
        // The one keyboard owner of this turn (SPEC-0002 §6.1). A hand-back
        // asked for this turn is a leave: it ends the surface's claim. The
        // newest field a press or a navigation key reached then claims, and
        // whatever claim still holds keeps the keyboard; otherwise the selected
        // console, or the empty-workspace card, takes it. While Projects,
        // Bookmarks or Settings is still open a console refuses input, so a
        // hand-back is no leave of the panel. `terminal_drop::panel_open` is
        // refreshed only below, so the panels themselves are read here.
        let panel_open = launcher.as_ref().is_some_and(launcher::Launcher::is_open)
            || bookmarks_panel.as_ref().is_some_and(bookmarks::Bookmarks::is_open)
            || settings_panel.as_ref().is_some_and(settings::Settings::is_open);
        let handed_back = restore_console_focus.is_some() && !panel_open;
        if handed_back {
            focus.hand_back();
        }
        if let Some(field) = text_edit_menu::take_noted_field() {
            // The claim covers the surface the field belongs to, so the keyboard
            // may move inside it (a query to its results) and still hold.
            let surface = [
                inspector.as_ref().map(|inspector| inspector.panel.as_base_widget()),
                reader.as_ref().map(|reader| reader.panel.as_base_widget()),
                Some(find_bar.panel.as_base_widget()),
            ]
            .into_iter()
            .flatten()
            .find(|panel| field.inside(panel))
            .or_else(|| overlay_of(&field, &window, &root));
            match surface {
                Some(surface) => focus.claim(&surface),
                None => focus.claim(&field),
            }
        }
        // A panel still open keeps the keyboard, whatever branch gave it away
        // this turn (SPEC-0002 A_PANEL_LEFT_OPEN_KEEPS_THE_KEYBOARD): with no
        // claim held outside the main layout, which the panel covers, it takes
        // the keyboard back. A launch form, a question and the terminal review
        // hold it by their own state.
        if panel_open
            && focus.judges_turn()
            && !choosing
            && !focus.confirming_dialog.get()
            && !focus.review_blocks_input.get()
            && !(focus.claim_holds()
                && app::focus().is_some_and(|focused| !focused.inside(&root)))
        {
            refocus_open_panel(&mut launcher, &mut bookmarks_panel, &mut settings_panel);
            claim_focused_overlay(&focus, &window, &root);
        }
        // The selected console itself placed by `project`, or with none
        // selected any console shown (see `Focus::end_turn`).
        let console_shown = match focus.selected.get() {
            Some(id) => panes.get(&id).is_some_and(|pane| pane.frame.visible()),
            None => layout.visible().root().is_some(),
        };
        match focus.end_turn(focus.claim_holds(), console_shown) {
            KeyboardOwner::Console(id) => {
                let retake = reprojected_input.filter(|stamp| {
                    !handed_back && stamp.console == id && focus.can_restore_resize_input(*stamp)
                });
                if let Some(pane) = panes
                    .get_mut(&id)
                    .filter(|pane| !pane.holds_keyboard(id, &focus))
                {
                    if retake.is_some() {
                        // The console had the keyboard before this turn's
                        // reprojection and nothing else has owned since: give it
                        // back without a new selection, so stamps in flight hold.
                        if pane.frame.visible_r()
                            && pane.frame.active_r()
                            && pane.frame.take_focus().is_ok()
                        {
                            focus.set_input(Some(id));
                            pane.frame.redraw();
                        }
                    } else {
                        focus_pane(&mut pane.frame, id, &focus, pane.session.is_some());
                    }
                }
            }
            KeyboardOwner::EmptyCard => {
                // The card's current first button takes it on every turn the
                // keyboard is on none of the card's buttons, so a rebuild of the
                // card (a sidebar toggle, a resize) keeps it, and a button Tab
                // or an arrow moved it to keeps it.
                let mut buttons = empty_card_buttons(&host);
                if !buttons.iter().any(|button| button.has_focus()) {
                    if let Some(start) = buttons.first_mut() {
                        let _ = start.take_focus();
                    }
                }
            }
            KeyboardOwner::Surface | KeyboardOwner::Unchanged => {}
        }
        selection_seen = focus.selected_at.get();
        focus.finish_focus_projection();
        let project = focus
            .selected
            .get()
            .and_then(|id| panes.get(&id))
            .map(|pane| {
                if let Some(remote) = &pane.remote {
                    return (format!("SSH {}", remote.snapshot.target.destination), Some(remote.snapshot.target.folder.clone()));
                }
                if pane.kind == PaneKind::Terminal {
                    return ("Terminal".to_owned(), None);
                }
                let Some(project) = pane.project else {
                    return ("Original project folder unavailable".into(), None);
                };
                if let ProjectId::Registered(index) = project {
                    return registry.get(index).map_or_else(
                        || (project.label().to_owned(), None),
                        |entry| {
                            let name = entry.path.file_name().unwrap_or(entry.path.as_os_str());
                            (
                                name.to_string_lossy().replace(char::is_control, " "),
                                Some(entry.path.display().to_string()),
                            )
                        },
                    );
                }
                if read_only_reader {
                    (
                        format!(
                            "{} · read-only {}",
                            project.label(),
                            reader.as_ref().unwrap().project_label(project)
                        ),
                        None,
                    )
                } else {
                    (project.label().to_owned(), None)
                }
            });
        let appearance_notice = if appearance_errors[2] {
            Some("Could not save terminal scrollback")
        } else {
            appearance_errors[..2]
                .iter()
                .chain(&appearance_errors[4..])
                .any(|&failed| failed)
                .then_some("Could not save workspace appearance")
        };
        let current_notice = workspace_notice(
            admission
                .has_quarantined_slot()
                .then_some(crate::terminal_admission::QUARANTINE_NOTICE)
                .or(appearance_notice)
                .or(console_notice.as_ref().map(|(text, _)| text.as_str()))
                .or(notice)
                .or(layout_notice)
                .or(cleanup_notice),
            compact,
            project.is_some(),
        );
        // The notice strip above the status bar carries every notice the toolbar
        // and footer used to: the full text, wrapped, with the project's path as
        // its tooltip. It has height only while there is something to say.
        let notice_text = current_notice.unwrap_or_default();
        let details = match (project.as_ref(), current_notice) {
            (Some((name, path)), Some(notice)) => {
                format!("{} · {notice}", path.as_deref().unwrap_or(name))
            }
            (None, Some(notice)) => notice.to_owned(),
            _ => String::new(),
        };
        if footer_status.label() != notice_text {
            footer_status.set_label(notice_text);
        }
        if footer_status.tooltip().as_deref() != Some(&details) {
            footer_status.set_tooltip(&details);
        }
        let wanted_notice_height = if notice_text.is_empty() {
            0
        } else {
            LIFECYCLE_HEIGHT
        };
        if notice_height != wanted_notice_height {
            notice_height = wanted_notice_height;
            if notice_height == 0 {
                lifecycle.hide();
            } else if show_lifecycle {
                lifecycle.show();
            }
            outer.layout();
        }
        {
            // Top bar and status bar follow the state computed above. They are
            // updated here, once per event-loop turn, and redraw only on change.
            let (plants, consoles) = console_counts(panes.values());
            let left_open = sidebar.as_ref().map_or(
                inspector_placement != inspector::Placement::Hidden,
                |sidebar| !sidebar.state.borrow().collapsed,
            );
            let right_open = reader.as_ref().is_some_and(reader::Reader::panel_visible);
            let panel_open = launcher.as_ref().is_some_and(launcher::Launcher::is_open);
            launcher_open.set(panel_open);
            crate::terminal_drop::set_panel_open(
                panel_open
                    || settings_panel.as_ref().is_some_and(|panel| panel.is_open())
                    || registration.as_ref().is_some_and(|form| form.is_open())
                    || bookmarks_panel.as_ref().is_some_and(bookmarks::Bookmarks::is_open),
            );
            let bookmarks_shown = bookmarks_panel.as_ref().is_some_and(bookmarks::Bookmarks::is_open);
            bookmarks_open.set(bookmarks_shown);
            let projects_open =
                (focus.launch.get().is_some() && launcher_launch.is_none() && direct_open.is_none()) || panel_open;
            if let Some(reader) = &mut reader {
                // Tell the inspector which consoles are alive, so an open
                // document can say that its source console has closed.
                let mut live: Vec<(ConsoleId, u32)> = panes
                    .iter()
                    .map(|(id, pane)| {
                        let number = status_bar::console_number(&pane.title)
                            .unwrap_or_else(|| u32::try_from(id.serial()).unwrap_or(0));
                        (*id, number)
                    })
                    .collect();
                live.sort_unstable_by_key(|(id, _)| id.serial());
                reader.sync_sources(&live);
            }
            // Plain terminals: leaving one reads its folder once (the last known
            // one, kept for when its shell ends), and an ended shell leaves its
            // last known folder as a recent bookmark. Both follow events (a
            // selection, an exit), never a timer.
            let selected_now = focus.selected.get();
            if selected_now != last_selected {
                if let Some(pane) = last_selected.and_then(|id| panes.get_mut(&id)) {
                    let _ = read_terminal_folder(pane);
                }
                last_selected = selected_now;
            }
            let mut ended: Vec<PathBuf> = Vec::new();
            for (id, pane) in &panes {
                if pane.kind != PaneKind::Terminal || pane.session.is_none() {
                    continue;
                }
                if pane.is_running() {
                    recent_noted.remove(id);
                } else if recent_noted.insert(*id) {
                    ended.extend(pane.last_cwd.clone());
                }
            }
            for folder in ended {
                note_recent_folder(
                    &mut bookmark_records,
                    &folder,
                    &registry,
                    &mut preferences,
                    &mut preference_request,
                );
            }
            // Coding harnesses: a probe at most every few seconds, on its own
            // thread and only on a turn that runs anyway; a resume command is
            // typed once its pane's shell has drawn its prompt.
            harness_watch.tick(Instant::now(), || harness_resume::running_roots(&panes));
            if harness_watch.has_typed() {
                harness_resume::type_due(&mut harness_watch, &panes, Instant::now());
            }
            if harness_watch.has_direct() {
                for (console, folder) in harness_watch.failed_direct(&panes, Instant::now()) {
                    send.send(Action::ResumeFallback(console, folder));
                }
            }
            let dark = theme::Theme::current() == theme::Theme::Dark;
            let settings_open = settings_panel
                .as_ref()
                .is_some_and(settings::Settings::is_open);
            let has_settings = settings_panel.is_some();
            top_bar.set(|state| {
                state.settings_open = settings_open;
                state.settings_enabled = has_settings;
                state.plants = plants;
                state.consoles = consoles;
                state.projects_open = projects_open;
                state.bookmarks_open = bookmarks_shown;
                state.left_open = left_open;
                state.right_open = right_open;
                state.dark = dark;
                state.left_enabled = inspector_enabled;
                state.right_enabled = reader.is_some();
                state.theme_enabled = registered_mode;
                state.attention = last_attention_count;
                state.terminal_enabled = registered_mode;
                state.more_enabled = top_bar::MoreAvailability {
                    new_terminal: registered_mode,
                    next_console: consoles > 1,
                    attention: last_attention_count,
                    arrange: arrangement_enabled.then_some(consoles > 1),
                    references: reader_enabled.then_some(references_ready),
                    power_saving,
                    power_saving_forced,
                }
                .any();
                state.power_saving = power_saving;
                state.power_saving_forced = power_saving_forced;
            });
            // The switcher marks a hidden workspace whose console rang the bell
            // or exited; the mark goes when that console is looked at.
            top_bar.set_workspaces(&workspaces, |index| {
                workspaces.hidden_members(index).iter().any(|id| {
                    panes
                        .get(id)
                        .is_some_and(|pane| pane.attention.get().pending())
                })
            });
            if let Some(panel) = &mut settings_panel {
                panel.sync_theme();
                if panel.is_open() {
                    panel.set_values(settings_values(
                        text_size,
                        scrollback_limit,
                        pending_scrollback.is_some(),
                        reader.as_ref().is_none_or(|r| r.hides_on_terminal_click()),
                        resume_sessions,
                        power_saving,
                        paste_warning,
                        pane_bar_half,
                ));
                    panel.relayout((window.w(), window.h()), top_bar::TOP_BAR_HEIGHT);
                }
            }
            if let Some(form) = &mut registration {
                if form.is_open() {
                    form.relayout(
                        (window.w(), window.h()),
                        top_bar::TOP_BAR_HEIGHT,
                        sidebar.as_ref().map_or(0, sidebar::Sidebar::width),
                    );
                }
            }
            if let Some(panel) = &mut bookmarks_panel {
                panel.sync_theme();
                if panel.is_open() {
                    let anchor = top_bar.bookmarks_rect().map_or(12, |rect| rect.x);
                    panel.relayout((window.w(), window.h()), top_bar::TOP_BAR_HEIGHT, anchor);
                }
            }
            if let Some(panel) = &mut launcher {
                panel.sync_theme();
                if panel.is_open() {
                    // Consoles opening and closing change the active counts;
                    // `set_rows` redraws only when the rows differ.
                    panel.set_rows(project_rows(&registry, &launcher_records, &panes, &launcher_missing, &ssh_folders));
                    let anchor = top_bar.projects_rect().map_or(12, |rect| rect.x);
                    panel.relayout(
                        (window.w(), window.h()),
                        top_bar::TOP_BAR_HEIGHT,
                        anchor,
                    );
                }
            }
            let selected_pane = focus.selected.get().and_then(|id| panes.get(&id));
            let console = selected_pane.map(|pane| {
                let plant = project
                    .as_ref()
                    .map(|(name, _)| name.as_str())
                    .unwrap_or("Console");
                let state = match pane.session.as_ref() {
                    None => "Stopped",
                    Some(session) => {
                        let session = session.borrow();
                        if session.user_stop_requested {
                            "Stopped"
                        } else if session.exit_status.is_some() || session.connection_closed {
                            "Exited"
                        } else if pane.kind == PaneKind::Ssh {
                            "Running"
                        } else {
                            "Connected"
                        }
                    }
                };
                let custom = pane.custom_title();
                if pane.kind == PaneKind::Terminal {
                    status_bar::terminal_text(&custom, state)
                } else {
                    status_bar::console_text(
                        plant,
                        status_bar::console_number(&pane.title),
                        &custom,
                        state,
                    )
                }
            });
            let dock = layout
                .minimized()
                .iter()
                .filter_map(|id| {
                    let pane = panes.get(id)?;
                    Some(status_bar::Chip {
                        id: *id,
                        title: pane.display_title(),
                        state: pane.dock_state(),
                        activity: pane.dock_activity || pane.attention.get().pending(),
                    })
                })
                .collect();
            let project_name = context.map(|context| match context.project {
                ProjectId::Registered(index) => registry.get(index).map_or_else(
                    || context.project.label().to_owned(),
                    |entry| {
                        entry
                            .path
                            .file_name()
                            .unwrap_or(entry.path.as_os_str())
                            .to_string_lossy()
                            .replace(char::is_control, " ")
                    },
                ),
                other => other.label().to_owned(),
            });
            status_bar.set(status_bar::State {
                project: project_name.filter(|name| !name.is_empty()),
                branch: inspector.as_ref().and_then(inspector::Inspector::status_head),
                choose_console: console.is_none(),
                console,
                shift_click_hint: crate::terminal_links::shift_hint_active(),
                dock,
            });
        }
        text_edit_menu::show_pending(&focus);
        if let Some((id, x, y)) = pending_terminal_menu.take() {
            if let Some(pane) = panes.get_mut(&id) {
                terminal_menu::show(pane, id, &focus, x, y);
            }
        }
        let mut dropped_text: Option<String> = None;
        let mut primary = false;
        let output_ready = focus
            .paste
            .drain_stamped(|input, keyboard_epoch| match match input {
                // A drop is a paste whose text is already in hand; a middle
                // click is a paste of PRIMARY.
                ClipboardInput::Dropped(id, epoch, text) => {
                    (dropped_text, primary) = (Some(text), false);
                    ClipboardInput::Paste(id, epoch)
                }
                ClipboardInput::PastePrimary(id, epoch) => {
                    (dropped_text, primary) = (None, true);
                    ClipboardInput::Paste(id, epoch)
                }
                other => {
                    (dropped_text, primary) = (None, false);
                    other
                }
            } {
                ClipboardInput::Dropped(..) | ClipboardInput::PastePrimary(..) => {}
                ClipboardInput::Paste(id, rejection_epoch) => {
                    let mut accepted = false;
                    if let Some((pane, session)) = panes
                        .get_mut(&id)
                        .and_then(|pane| pane.session.clone().map(|session| (pane, session)))
                    {
                        // Review gates new input. A paste already in the FIFO can
                        // finish before review if its terminal still owns focus.
                        let is_drop = dropped_text.is_some();
                        let owns_paste = || {
                            if is_drop {
                                // A drop is the user's own gesture onto this pane. It
                                // arrives while another application (the file manager)
                                // is active, so the window is not the key window and
                                // the pane does not hold the keyboard: neither is
                                // asked for here, or the text is dropped silently.
                                focus.launch.get().is_none()
                                    && !focus.confirming_dialog.get()
                                    && !focus.reader_blocks_input.get()
                                    && !focus.review_blocks_input.get()
                                    && !focus.ownership.blocks_input()
                                    && focus.selected.get() == Some(id)
                                    && !session.borrow().keyboard_input_paused(keyboard_epoch)
                                    && pane.frame.visible_r()
                                    && pane.frame.active_r()
                            } else {
                                focus.observe_window()
                                    && !session.borrow().keyboard_input_paused(keyboard_epoch)
                                    && focus.accepts_pointer_replay(id)
                                    && pane.frame.visible_r()
                                    && pane.frame.active_r()
                                    && pane.frame.has_focus()
                            }
                        };
                        let dropped = dropped_text.take();
                        if let Some(snapshot) = focus.paste.read_owned_clipboard(id, owns_paste, || {
                            match dropped {
                                Some(text) => Ok(Some(text)),
                                None if primary => focus.paste.primary_text(),
                                None => crate::terminal_paste::clipboard_text(),
                            }
                        }) {
                            let mut terminal = session.borrow_mut();
                            // The mode a paste is sent in is the one in effect
                            // after up to `OUTPUT_CHUNKS_PER_RECEIVE` pending
                            // output chunks (SPEC-0002 §6.5).
                            terminal.receive();
                            let send = multiline_paste::SendContext {
                                bracketed: terminal.bracketed_paste(),
                                warning: paste_warning,
                            };
                            let breaks = multiline_paste::confirmation_breaks(
                                registered_mode,
                                send,
                                &snapshot,
                            );
                            match (snapshot, breaks) {
                                (Ok(Some(text)), 1..) => {
                                    paste_confirmation_serial =
                                        paste_confirmation_serial.wrapping_add(1);
                                    let serial = paste_confirmation_serial;
                                    pending_multiline = Some(multiline_paste::Pending {
                                        serial,
                                        console: id,
                                        selection: focus.selection_epoch.get(),
                                        session: Rc::downgrade(&session),
                                        rejection_epoch,
                                        breaks,
                                        text,
                                    });
                                    paste_confirmation_target.set(Some(serial));
                                    focus.confirming_dialog.set(true);
                                    focus.paste.hold_multiline_paste(id);
                                    app::awake();
                                }
                                (snapshot, _) => {
                                    let empty = if primary {
                                        crate::SELECTION_EMPTY_NOTICE
                                    } else {
                                        crate::CLIPBOARD_EMPTY_NOTICE
                                    };
                                    accepted = terminal.paste_read(snapshot, rejection_epoch, empty);
                                }
                            }
                        } else {
                            // The pane lost the keyboard between the key press and the
                            // read: tell the user the paste did not happen.
                            session.borrow_mut().input_notice =
                                Some("Paste ignored: this pane does not have the keyboard".into());
                        }
                        pane.frame.redraw();
                    }
                    if !accepted {
                        focus.paste.discard_paste_submissions(id);
                    }
                }
                ClipboardInput::Copy(id, selection) => {
                    if let Some((pane, session)) = panes
                        .get_mut(&id)
                        .and_then(|pane| pane.session.clone().map(|session| (pane, session)))
                    {
                        let text = session.borrow_mut().finish_copy(selection);
                        if let Some(text) = text {
                            crate::terminal_paste::copy(&text);
                        }
                        pane.frame.redraw();
                    }
                }
                ClipboardInput::CopySelection(id) => {
                    if let Some((pane, session)) = panes
                        .get_mut(&id)
                        .and_then(|pane| pane.session.clone().map(|session| (pane, session)))
                    {
                        let mut session = session.borrow_mut();
                        let selection = crate::terminal_selection::copy_text(&session.term);
                        if let Some(text) = session.finish_copy(selection) {
                            crate::terminal_paste::copy(&text);
                        }
                        pane.frame.redraw();
                    }
                }
                ClipboardInput::Viewport { run, .. } | ClipboardInput::FocusReport(_, run) => run(),
                ClipboardInput::Scroll(id, delta) => {
                    if let Some((pane, session)) = panes
                        .get_mut(&id)
                        .and_then(|pane| pane.session.clone().map(|session| (pane, session)))
                    {
                        let scrolled = session.borrow_mut().scrollback(delta);
                        if scrolled {
                            pane.pointer.borrow_mut().leave();
                            request_grid_repaint(
                                &mut pane.frame,
                                &mut session.borrow_mut(),
                                pane.attention.get(),
                            );
                        }
                    }
                }
                ClipboardInput::Key(id, bytes) => {
                    if let Some((pane, session)) = panes
                        .get_mut(&id)
                        .and_then(|pane| pane.session.clone().map(|session| (pane, session)))
                    {
                        if session
                            .borrow_mut()
                            .write_terminal_key_in_epoch(keyboard_epoch, &bytes)
                        {
                            pane.pointer.borrow_mut().leave();
                            pane.frame.redraw();
                        }
                    }
                }
                ClipboardInput::PasteRecovery(id, epoch) => {
                    if let Some((pane, session)) = panes
                        .get_mut(&id)
                        .and_then(|pane| pane.session.clone().map(|session| (pane, session)))
                    {
                        session
                            .borrow_mut()
                            .recover_paste_in_epoch(epoch, keyboard_epoch);
                        pane.frame.redraw();
                    }
                }
                ClipboardInput::GuardedSubmission(id, epoch, bytes) => {
                    if let Some((pane, session)) = panes
                        .get_mut(&id)
                        .and_then(|pane| pane.session.clone().map(|session| (pane, session)))
                    {
                        if session.borrow_mut().write_guarded_submission_in_epoch(
                            epoch,
                            keyboard_epoch,
                            &bytes,
                        ) {
                            pane.pointer.borrow_mut().leave();
                            pane.frame.redraw();
                        }
                    }
                }
                ClipboardInput::Release(id, bytes) => {
                    if let Some((pane, session)) = panes
                        .get_mut(&id)
                        .and_then(|pane| pane.session.clone().map(|session| (pane, session)))
                    {
                        if session.borrow_mut().write_mouse_release(&bytes) {
                            pane.frame.redraw();
                        }
                    }
                }
            });
        // A pending review gates new input, but earlier accepted key and
        // scroll operations finish in FIFO order before the snapshot opens.
        if output_ready {
            if let Some(pending) = pending_clear_history.take() {
                let request = pending.request;
                // Return before hiding the presently focused confirmation.
                // Native focus otherwise falls back while the panel is hidden.
                if !choosing && !reviewing && !finding && !confirming_paste {
                    let current = panes
                        .get(&request.stamp.console)
                        .and_then(|pane| pane.session.as_ref());
                    // The confirmation came from the console's menu (or Settings):
                    // the keyboard goes back to that console.
                    if request.can_return_focus(&focus, current, stop_confirmation.owns_focus()) {
                        send.send(Action::FocusPane(request.stamp.console));
                    }
                }
                stop_confirmation.panel.hide();
                outer.layout();
                focus.confirming_dialog.set(false);
                // The question's row took its height from the pane, which pushed
                // the screen's top rows into the history. The pane has it back
                // before the history goes, so the screen the user had before
                // asking is the one that stays.
                let cleared = pending
                    .confirmed
                    .then(|| request.session(&focus, &panes))
                    .flatten();
                if let Some(session) = cleared {
                    let pane = panes
                        .get_mut(&request.stamp.console)
                        .expect("validated clear history pane");
                    let mut session = session.borrow_mut();
                    if pane.frame.visible_r() {
                        session.resize(TerminalSize::for_text(
                            pane.frame.w(),
                            pane.frame.h(),
                            text_size,
                        ));
                    }
                    if session.clear_scrollback() {
                        pane.pointer_queue.reset();
                        pane.pointer.borrow_mut().leave();
                    }
                    pane.frame.redraw();
                }
                app::awake();
            }
        }
        if let Some(stamp) = focus.take_ready_review(output_ready) {
            if let Some(review) = &mut terminal_review {
                if panes.get(&stamp.console).is_some_and(|pane| {
                    pane.frame.active_r() && review.capture(stamp.console, pane, true)
                }) {
                    clear_console_input(&focus, &mut panes);
                    focus.review_blocks_input.set(true);
                    // The next pass lays out and publishes the exclusive
                    // review surface before exposing its contents through AX.
                    app::awake();
                    continue;
                }
            }
        }
        if output_ready && active_find.is_none() {
            if let Some(stamp) = focus.find_pending.take().filter(|stamp| {
                focus.owns(*stamp)
                    && !focus.confirming_dialog.get()
                    && !focus.review_blocks_input.get()
                    && !focus.reader_blocks_input.get()
                    && panes
                        .get(&stamp.console)
                        .is_some_and(|pane| pane.session.is_some())
            }) {
                // Older input retained its normal ownership while the FIFO drained.
                clear_console_input(&focus, &mut panes);
                active_find = Some(ActiveTerminalFind {
                    stamp,
                    revision: 0,
                    query: String::new(),
                    search: None,
                    first_move: terminal_find::Command::Next,
                });
                focus.find_owner.set(Some(stamp.console));
                find_dispatch_stamp.set(Some(stamp));
                find_bar.clear();
                app::awake();
                continue;
            }
        }
        if output_ready {
            let foreground = focus.observe_window();
            let selected = focus.selected.get();
            let now = Instant::now();
            let ready: Vec<ConsoleId> = panes
                .iter()
                .filter_map(|(&id, pane)| {
                    pane.session
                        .as_ref()
                        .filter(|session| session.borrow().output_turn_ready(now))
                        .map(|_| id)
                })
                .collect();
            let (output_console, more_output) =
                output_turns.next(ready.iter().copied(), selected);
            // After a wait for the window's frame, every pane with output
            // takes its turn in this pass: readers left their output for it,
            // and what is parsed now is painted in the flush that follows
            // instead of a frame later.
            let every_turn = frame_pass && more_output;
            if more_output && !every_turn {
                app::awake();
            }
            for (&id, pane) in &mut panes {
                let Some(session) = &pane.session else {
                    continue;
                };
                let mut session = session.borrow_mut();
                if scrollback::trims_active_history(&session.term, scrollback_limit) {
                    pane.pointer_queue.reset();
                    focus
                        .paste
                        .finish_pointer(id, &mut session, &mut pane.pointer.borrow_mut());
                }
                let scrollback_changed = session.set_scrollback(scrollback_limit);
                let visible = pane.frame.visible_r();
                let resized = visible
                    && session.resize(TerminalSize::for_text(
                        pane.frame.w(),
                        pane.frame.h(),
                        text_size,
                    ));
                // Every turn can service chrome and input. Only one ready
                // terminal gets the existing bounded PTY receive allowance.
                // A pane back on screen receives what its reader queued while
                // it was hidden before it is painted, one bounded receive a
                // turn (see `HIDDEN_OUTPUT_WAKE`).
                let revealed = session.show_output(visible);
                let turn = output_console == Some(id) || (every_turn && ready.contains(&id));
                let output_changed = (turn || revealed) && session.receive();
                // Keep SSH's grid and diagnostics until an explicit retry.
                // Reap the child once the bounded output drain has finished.
                if pane.remote.is_some() && !session.user_stop_requested && session.child.is_some()
                    && (session.exit_status.is_some() || session.connection_closed)
                    && session.can_retry()
                {
                    let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
                    if let Ok(cleanup) = session.retire_for_retry(deadline) {
                        closing.extend(cleanup);
                    }
                }
                // A minimized console's dock chip shows new output; so does
                // one in a hidden workspace once it is shown and minimized.
                if output_changed && !visible && (layout.is_minimized(id) || !layout.contains(id)) {
                    pane.dock_activity = true;
                }
                let content_changed = output_changed || resized || scrollback_changed;
                let previous_attention = pane.attention.get();
                let mut attention = previous_attention;
                attention.observe(
                    foreground && selected == Some(id) && visible,
                    session.take_terminal_bell(),
                    matches!(session.exit_status, Some(Ok(_))) && !session.user_stop_requested,
                );
                pane.attention.set(attention);
                if let Some(find) = active_find.as_mut().filter(|find| find.stamp.console == id) {
                    if find.revision != session.terminal_revision && find.search.take().is_some() {
                        focus.find_hit.set(None);
                        if visible {
                            pane.frame.redraw();
                        }
                        find_bar
                            .status
                            .set_label("Terminal changed · Enter to rescan");
                    }
                    if let Some(search) = find.search.as_mut().filter(|search| !search.completed())
                    {
                        if search.advance(&session.term) {
                            if let Some(hit) = search.step(find.first_move) {
                                hit.show(&mut session.term);
                                focus.find_hit.set(Some((id, find.revision, hit)));
                                pane.frame.redraw();
                            }
                            find_bar.status.set_label(&search.status());
                        } else {
                            app::awake();
                        }
                    }
                }
                if (content_changed || attention != previous_attention) && visible {
                    // Output alone is coalesced to one paint per interval; any
                    // other reason to repaint goes through at once.
                    let output_only = output_changed
                        && !resized
                        && !scrollback_changed
                        && attention == previous_attention;
                    let verdict = if output_only {
                        match session.key_sent.take() {
                            Some(sent) => redraw_gate.after_key(id, now, sent),
                            None => redraw_gate.request(id, now),
                        }
                    } else {
                        redraw_gate.painted(id, now);
                        crate::redraw_gate::Verdict::Now
                    };
                    match verdict {
                        crate::redraw_gate::Verdict::Now if output_only => {
                            crate::bench::redraw_requested();
                            request_grid_repaint(&mut pane.frame, &mut session, attention);
                        }
                        crate::redraw_gate::Verdict::Now => {
                            crate::bench::redraw_requested();
                            pane.frame.redraw();
                        }
                        crate::redraw_gate::Verdict::Later(wait) => {
                            redraw_due = redraw_deadline(redraw_due, now, wait);
                        }
                        // The frame callback wakes the loop.
                        crate::redraw_gate::Verdict::Frame => {}
                    }
                }
            }
            if reproject {
                if let Some(stamp) = picker_opened.filter(|stamp| focus.owns(*stamp)) {
                    if let (Some(reader), Some(pane)) = (&mut reader, panes.get(&stamp.console)) {
                        reader.refresh_references(pane_references(pane, document_reader));
                    }
                }
            }
        }
        // The program-copy drain (SPEC-0002 §6.6 `drain`), once per turn after
        // the receive pass, so after the turn's layout: a copy reaches
        // CLIPBOARD only from the console in use, as text the paste would
        // take, at most once per 250 ms, and through `terminal_paste::copy`.
        {
            let foreground = focus.observe_window();
            let selected = focus.selected.get();
            // §6.6 `in_use`, with no term for which panel hid the host.
            let in_use = |id: ConsoleId, pane: &Pane| {
                foreground && selected == Some(id) && pane.frame.visible_r()
            };
            let now = Instant::now();
            let mut noted: Vec<(ConsoleId, Result<(), crate::program_copy::Refusal>)> = Vec::new();
            let write = |id: ConsoleId, text: String, noted: &mut Vec<_>| {
                // The notice only after a successful write (F2).
                if crate::terminal_paste::copy(&text) {
                    noted.push((id, Ok(())));
                }
            };
            if let Some((id, text)) =
                program_copies.due(now, crate::terminal_paste::copy_epoch())
            {
                let in_use = panes.get(&id).is_some_and(|pane| in_use(id, pane));
                match crate::program_copy::decide(&text, in_use) {
                    Ok(()) => write(id, text, &mut noted),
                    Err(refusal) => noted.push((id, Err(refusal))),
                }
            }
            for (&id, pane) in &panes {
                let Some(session) = &pane.session else {
                    continue;
                };
                let mut session = session.borrow_mut();
                if session.take_discarded_osc52() {
                    noted.push((id, Err(crate::program_copy::Refusal::TooLarge)));
                }
                let Some(store) = session.take_clipboard_store() else {
                    continue;
                };
                drop(session);
                match crate::program_copy::decide(&store.text, store.seen && in_use(id, pane)) {
                    Ok(()) => {
                        let epoch = crate::terminal_paste::copy_epoch();
                        if let Some((id, text)) = program_copies.offer(now, id, store.text, epoch) {
                            write(id, text, &mut noted);
                        }
                    }
                    Err(refusal) => noted.push((id, Err(refusal))),
                }
            }
            for (id, outcome) in noted {
                if let Some(pane) = panes.get_mut(&id) {
                    if let Some(session) = &pane.session {
                        session.borrow_mut().note_program_copy(outcome);
                    }
                    pane.frame.redraw();
                }
            }
            if let Some(wait) = program_copies.wake_wait(now, &program_copy_armed) {
                // A12: no input may follow, so the window wakes the loop itself.
                let armed = program_copy_armed.clone();
                app::add_timeout3(wait.as_secs_f64(), move |_| {
                    armed.set(false);
                    app::awake();
                });
            }
        }
        if let Some(review) = &mut terminal_review {
            if let Some(pane) = review.console().and_then(|id| panes.get(&id)) {
                review.observe_exit(pane);
            }
        }
        let selected = focus.selected.get();
        let attention_count = panes
            .iter()
            .filter(|(id, pane)| selected != Some(**id) && pane.attention.get().pending())
            .count();
        if last_attention_count != attention_count {
            last_attention_count = attention_count;
            focus.attention_available.set(attention_count != 0);
        }
        let starting_pane = focus.selected.get().and_then(|id| panes.get(&id));
        let next_confirmation = |kind, target: &RefCell<Option<Rc<ConsoleControlRequest>>>| {
            if !registered_mode || !show_lifecycle {
                return None;
            }
            focus
                .selected
                .get()
                .zip(starting_pane.and_then(|pane| pane.session.as_ref()))
                .filter(|(_, session)| match kind {
                    ConsoleControl::Stop => session.borrow().can_stop(),
                    ConsoleControl::ClearHistory => scrollback::can_clear(&session.borrow().term),
                    ConsoleControl::RetryResize => {
                        starting_pane.is_some_and(|pane| pane.frame.visible_r())
                            && session.borrow().can_retry_resize()
                    }
                    ConsoleControl::ReturnLive => {
                        starting_pane.is_some_and(|pane| pane.frame.visible_r())
                            && session.borrow().can_return_live()
                    }
                })
                .map(|(console, session)| {
                    let stamp = FocusStamp {
                        console,
                        ownership_epoch: focus.ownership.epoch(),
                    };
                    let session = Rc::downgrade(session);
                    if let Some(current) = target.borrow().as_ref().filter(|current| {
                        current.stamp.console == stamp.console
                            && current.stamp.ownership_epoch == stamp.ownership_epoch
                            && current.session.ptr_eq(&session)
                    }) {
                        return current.clone();
                    }
                    let serial = confirmation_serial.get().wrapping_add(1);
                    confirmation_serial.set(serial);
                    Rc::new(ConsoleControlRequest {
                        kind,
                        serial,
                        stamp,
                        session,
                    })
                })
        };
        let next_stop = next_confirmation(ConsoleControl::Stop, &stop_target);
        let next_clear = next_confirmation(ConsoleControl::ClearHistory, &clear_target);
        let next_resize = next_confirmation(ConsoleControl::RetryResize, &resize_retry_target);
        let next_live = next_confirmation(ConsoleControl::ReturnLive, &return_live_target);
        clear_target.replace(next_clear);
        resize_retry_target.replace(next_resize);
        return_live_target.replace(next_live);
        // The per-console controls (Stop, Start, Review, Close) live in each
        // pane header's "more" menu (pane_menu.rs). This loop computes the state
        // the menu reads: what each control can do for the selected console.
        stop_target.replace(next_stop);
        let start_label =
            starting_pane.and_then(|pane| pane.start_label(registered_mode || retry_fixture));
        let show_start = show_lifecycle && start_label.is_some();
        let allow_start = show_start
            && starting_pane
                .is_some_and(|pane| pane.project.is_some() || pane.kind != PaneKind::Project);
        let show_review = review_enabled
            && show_lifecycle
            && focus
                .selected
                .get()
                .and_then(|id| panes.get(&id))
                .is_some_and(|pane| pane.session.is_some() && pane.frame.visible_r());
        // A title edit ends (keeping the text) when another surface takes the
        // input or its pane moves or closes under it.
        if let (Some(console), Some(frame)) = (renamer.console(), renamer.frame()) {
            let in_place = panes.get(&console).is_some_and(|pane| {
                pane.frame.visible_r()
                    && (pane.frame.x(), pane.frame.y(), pane.frame.w(), pane.frame.h()) == frame
            });
            if !in_place
                || !pane_rename::may_rename(
                    focus.observe_window(),
                    focus.launch.get().is_some(),
                    focus.confirming_dialog.get(),
                    focus.review_blocks_input.get(),
                )
            {
                send.send(Action::RenameEnd(true, false));
            }
        }
        if let Some(request) = pending_layout_menu.take() {
            if focus.selected.get() == Some(request.console)
                && focus.observe_window()
                && focus.launch.get().is_none()
            {
                let others: Vec<(ConsoleId, String)> = layout
                    .visible_consoles()
                    .into_iter()
                    .filter(|&console| console != request.console)
                    .filter_map(|console| Some((console, panes.get(&console)?.display_title())))
                    .collect();
                let targets = {
                    let switcher = top_bar.switcher.borrow();
                    pane_move_menu::workspace_targets(
                        &switcher.spaces,
                        switcher.current,
                        switcher.can_add,
                    )
                };
                // The menus take the system's keyboard focus while they are up:
                // read as the window going inactive and back, that would advance
                // the ownership epoch after the command is stamped and drop it.
                let chosen = focus.with_popup_menu(|| {
                    pane_move_menu::choose(request.console, &others, &targets, request.x, request.y)
                });
                if let Some(command) = chosen {
                    command.queue(&focus, send, false);
                }
            }
        }
        // Not while a question holds the keyboard: the asking pane's own
        // header stays pressable, and the menu's commands are refused then
        // (the `PaneCommand` gate) or would nest a confirmation inside it.
        if let Some(request) = pending_pane_menu.take() {
            if focus.selected.get() == Some(request.console)
                && focus.observe_window()
                && focus.launch.get().is_none()
                && !focus.confirming_dialog.get()
            {
                let snapshot = pane_menu::Snapshot {
                    console: request.console,
                    stop: stop_target.borrow().clone(),
                    start: start_label
                        .filter(|_| show_start)
                        .map(|label| (label, allow_start)),
                    review: show_review,
                    clear: clear_target.borrow().clone(),
                    resize: resize_retry_target.borrow().clone(),
                    live: return_live_target.borrow().clone(),
                    zoom_in_menu: request.zoom_in_menu,
                    // A plain terminal can bookmark its folder (the shell is
                    // asked only when the entry is chosen).
                    bookmark: panes
                        .get(&request.console)
                        .filter(|pane| pane.kind == PaneKind::Terminal)
                        .map(|pane| pane.session.is_some() || pane.last_cwd.is_some()),
                    workspaces: true,
                };
                // The menu's focus hand-off settles before the choice runs:
                // read later, it would end the title editor Rename has just
                // opened (every popup `run()` opens settles this way).
                let chosen =
                    focus.with_popup_menu(|| pane_menu::choose(&snapshot, &request));
                match chosen {
                    Some(pane_menu::Choice::MoveToWorkspace) => {
                        pending_workspace_menu =
                            Some(WorkspaceMenu::Move(request.console, request.x, request.y));
                    }
                    Some(choice) => pane_menu::apply(choice, &snapshot, &focus, send),
                    None => {}
                }
            }
        }
        let dock_menus_allowed = focus.observe_window()
            && focus.launch.get().is_none()
            && !focus.confirming_dialog.get()
            && !focus.review_blocks_input.get();
        if let Some((id, x, y)) = pending_dock_menu.take() {
            if dock_menus_allowed && layout.is_minimized(id) {
                let entries = [
                    menu_popup::Entry::new("Restore", true),
                    menu_popup::Entry::new("Rename", true),
                    menu_popup::Entry::new("Close console", true),
                ];
                let top = dock_menu_top(y, entries.len());
                let right = app::first_window().map(|window| window.w());
                match focus.with_popup_menu(|| menu_popup::popup(&entries, x, top, 170, right)) {
                    Some(0) => send.send(Action::Dock(status_bar::DockClick::Restore(id))),
                    Some(1) => {
                        rename_after_restore = Some(id);
                        send.send(Action::Dock(status_bar::DockClick::Restore(id)));
                    }
                    Some(2) => {
                        // Closing ends the session: the same confirmation as
                        // the header's Close.
                        send.send(Action::CloseConsole(id));
                    }
                    _ => {}
                }
            }
        }
        if let Some((x, y)) = pending_dock_overflow.take() {
            if dock_menus_allowed && !layout.minimized().is_empty() {
                let mut ids = Vec::new();
                let mut entries = Vec::new();
                for id in layout.minimized() {
                    if let Some(pane) = panes.get(id) {
                        ids.push(*id);
                        entries.push(menu_popup::Entry::owned(
                            format!(
                                "{} · {}",
                                status_bar::menu_label(&pane.display_title()),
                                pane.dock_state().word()
                            ),
                            true,
                        ));
                    }
                }
                if let Some(last) = entries.last_mut() {
                    last.divider_after = true;
                }
                entries.push(menu_popup::Entry::new("Restore all", true));
                let top = dock_menu_top(y, entries.len());
                let right = app::first_window().map(|window| window.w());
                match focus.with_popup_menu(|| menu_popup::popup(&entries, x, top, 220, right)) {
                    Some(index) if index < ids.len() => {
                        send.send(Action::Dock(status_bar::DockClick::Restore(ids[index])));
                    }
                    Some(index) if index == ids.len() => {
                        send.send(Action::Dock(status_bar::DockClick::RestoreAll));
                    }
                    _ => {}
                }
            }
        }
        // The workspace name editor ends (keeping the text) when another
        // surface takes the input or the chip moves under it.
        if let Some((index, rect)) = workspace_editor.target() {
            // The chip's width follows the bar (the editor grows it, a narrow
            // bar trims it): only a chip that moved ends the edit.
            let now = top_bar.workspace_rect();
            let in_place = index == workspaces.current()
                && now.is_some_and(|now| (now.x, now.y, now.h) == (rect.0, rect.1, rect.3));
            if let Some(now) = now.filter(|now| in_place && now.w != rect.2) {
                workspace_editor.fit((now.x, now.y, now.w, now.h));
            }
            if !in_place
                || !pane_rename::may_rename(
                    focus.observe_window(),
                    focus.launch.get().is_some(),
                    focus.confirming_dialog.get(),
                    focus.review_blocks_input.get(),
                )
            {
                send.send(Action::Workspace(WorkspaceAction::RenameEnd(true, false)));
            }
        }
        if let Some(menu) = pending_workspace_menu.take() {
            if dock_menus_allowed {
                let switcher = top_bar.switcher.borrow().clone();
                match menu {
                    WorkspaceMenu::Folded(x, y) => match focus
                        .with_popup_menu(|| workspace_switch::choose_folded(&switcher, x, y))
                    {
                        Some(Some(index)) => PaneCommand::Workspace(WorkspaceCommand::Show(index as u8))
                            .queue(&focus, send, false),
                        Some(None) => {
                            PaneCommand::Workspace(WorkspaceCommand::New).queue(&focus, send, false);
                        }
                        None => {}
                    },
                    WorkspaceMenu::Move(console, x, y) => {
                        if focus.selected.get() == Some(console) {
                            let targets = pane_move_menu::workspace_targets(
                                &switcher.spaces,
                                switcher.current,
                                switcher.can_add,
                            );
                            let chosen = focus.with_popup_menu(|| {
                                pane_move_menu::choose_workspace(console, &targets, x, y, false)
                            });
                            if let Some(command) = chosen {
                                command.queue(&focus, send, false);
                            }
                        }
                    }
                }
            }
        }
        if return_from_review && !reviewing {
            // The review ended: the keyboard goes back to the console it reviewed.
            return_from_review = false;
            if let Some(id) = focus.selected.get() {
                send.send(Action::FocusPane(id));
            }
        }
        if let Some(accessibility) = &mut accessibility {
            // Publish actions with the ownership epoch corresponding to the
            // key-window state of this accessibility snapshot.
            focus.observe_window();
            pooled(|| {
                accessibility.refresh(
                    &panes,
                    &focus,
                    reader.as_ref(),
                    inspector.as_ref(),
                    registration.as_ref(),
                    terminal_review.as_ref(),
                )
            });
        }
        // The test-only geometry dump answers after the turn's layout pass.
        #[cfg(feature = "geometry-dump")]
        if let Some(dumper) = &geometry_dump {
            dumper.answer(|| geometry_dump::Sources {
                window: &window,
                modules: [
                    Some(("top_bar", top_bar.dump_controls())),
                    sidebar.as_ref().map(|sidebar| ("sidebar", sidebar.dump_controls())),
                    settings_panel.as_ref().map(|panel| ("settings", panel.dump_controls())),
                    launcher.as_ref().map(|panel| ("launcher", panel.dump_controls())),
                ]
                .into_iter()
                .flatten()
                .map(|(name, (host, controls))| (name, host, controls))
                .collect(),
                named: inspector
                    .as_ref()
                    .map(|inspector| ("inspector".to_string(), inspector.panel.as_base_widget(), None))
                    .into_iter()
                    .chain(panes.iter().map(|(id, pane)| {
                        let (x, y, w, h) = grid_rect(&pane.frame);
                        (format!("console:{}", id.serial()), pane.frame.as_base_widget(), Some([x, y, w, h]))
                    }))
                    .collect(),
            });
        }
        {
            // A terminal repainted under an open panel must not stay painted
            // over it (see `Overlay::repaint_over`).
            let damaged: Vec<(i32, i32, i32, i32)> = panes
                .values()
                .filter(|pane| pane.session.is_some() && pane.frame.visible_r() && pane.frame.damage())
                .map(|pane| (pane.frame.x(), pane.frame.y(), pane.frame.w(), pane.frame.h()))
                .collect();
            if !damaged.is_empty() {
                if let Some(panel) = &mut launcher { panel.repaint_over(&damaged); }
                if let Some(panel) = &mut settings_panel { panel.repaint_over(&damaged); }
                if let Some(panel) = &mut bookmarks_panel { panel.repaint_over(&damaged); }
                if let Some(form) = &mut registration { form.repaint_over(&damaged); }
            }
        }
        let now = Instant::now();
        let key_window = crate::native_window_is_key(&window);
        sync_wakeup.schedule(
            panes
                .iter_mut()
                .filter_map(|(&id, pane)| {
                    let mut session = pane.session.as_ref()?.borrow_mut();
                    if session.update_cursor_blink(
                        now,
                        &pane.frame,
                        key_window && focus.accepts_input(id),
                    ) {
                        // Only the cursor's row changes with the blink.
                        let cursor = session.term.grid().cursor.point.line.0
                            + session.term.grid().display_offset() as i32;
                        let text = session.geometry.actual.text;
                        let rect = grid_rect(&pane.frame);
                        let repaint = session
                            .grid_memo
                            .borrow_mut()
                            .request_rows(&session.term, rect, text, &[cursor]);
                        repaint.apply(&mut pane.frame);
                    }
                    session.wake_deadline(pane.frame.visible_r())
                })
                .chain(pending_retirement.as_ref().map(|pending| pending.deadline))
                .min(),
        );
    }
    let closing_size = (window.w(), window.h());
    // A smaller display should not overwrite a saved size unless the user
    // actually chooses a different size while using that display.
    let saved_window = (fitted_saved_geometry != Some(closing_size)).then_some(closing_size);
    #[cfg(all(feature = "plant-link-check", any(target_os = "macos", target_os = "linux", windows)))]
    drop(project_watch.take());
    // Every plain terminal's folder is read before the shells are asked to end,
    // and kept as a recent bookmark (the writer drains these before the window).
    let folders: Vec<PathBuf> = panes.values_mut().filter_map(read_terminal_folder).collect();
    for folder in folders {
        note_recent_folder(
            &mut bookmark_records,
            &folder,
            &registry,
            &mut preferences,
            &mut preference_request,
        );
    }
    // The harness in each pane is asked once more before the shells end: what
    // runs now is what the layout saves.
    harness_watch.final_probe(harness_resume::running_roots(&panes));
    if harness_watch.take_changed() {
        layout_changes.mark_topology_changed();
    }
    let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
    if let Some(pending) = pending_launch.take() {
        if let Some(Ok(mut session)) = pending.job.finish_on_exit(deadline) {
            let _ = session.abort_registered_startup();
            closing.extend(session.begin_shutdown(deadline));
        }
    }
    closing.extend(
        panes
            .values()
            .filter_map(|pane| pane.session.as_ref()?.borrow_mut().begin_shutdown(deadline)),
    );
    for cleanup in closing {
        cleanup.wait(deadline);
    }
    let revision = registered_mode
        .then(|| layout_changes.revision_for_edit(focus.selected.get()))
        .flatten();
    let layout_edit = if let Some(expected_revision) = revision {
        // Every workspace is saved, the shown one with the current selection.
        let spaces: Vec<(&str, &Layout, Option<ConsoleId>)> = (0..workspaces.len())
            .filter_map(|index| {
                let name = workspaces.name(index)?;
                if index == workspaces.current() {
                    Some((name, &layout, focus.selected.get()))
                } else {
                    workspaces
                        .hidden(index)
                        .map(|(layout, selected)| (name, layout, selected))
                }
            })
            .collect();
        match registration::SavedLayout::capture_workspaces(
            &spaces,
            workspaces.current(),
            |id| saved_console(panes.get(&id), &registry),
            |id| panes.get(&id).map(Pane::custom_title),
            |id| panes.get(&id).and_then(|pane| pane.start_dir.clone()),
            |id| harness_watch.record(id).cloned(),
        ) {
            Ok(saved) => Some(registration::LayoutEdit {
                expected_revision,
                saved,
            }),
            Err(error) => {
                eprintln!("Could not save workspace layout: {error}");
                None
            }
        }
    } else {
        None
    };
    preferences.finish(
        saved_window,
        layout_edit,
        match project_forget {
            Some(ProjectForget::Saving { request, .. }) => Some(request),
            _ => None,
        },
        Instant::now() + Duration::from_millis(250),
    );
    Ok(())
}

pub(crate) fn self_check() -> Result<(), Box<dyn std::error::Error>> {
    use std::time::{Duration, Instant};

    fn verify_shell(
        session: &mut Session,
        path: &Path,
        expected_token: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        session.resize(TerminalSize::new(180, 32));
        session.write(b"printf '\\nCYPRESS_CWD=%s\\nCYPRESS_HOME=%s\\nCYPRESS_TOKEN=%s\\n' \"$(pwd -P)\" \"$HOME\" \"$PANE_TOKEN\"\n")?;
        let expected = [
            format!("CYPRESS_CWD={}", path.display()),
            format!("CYPRESS_HOME={}", path.display()),
            format!("CYPRESS_TOKEN={expected_token}"),
        ];
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            session.receive();
            let output = session.rows().join("\n");
            if expected.iter().all(|line| output.contains(line)) {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(
                    "Synthetic project shell did not report its expected cwd, HOME and state"
                        .into(),
                );
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    let parent_home = std::env::var_os("HOME");
    let parent_cwd = std::env::current_dir()?;
    let projects = SyntheticProjects::create()?;
    let mut registry = registration::Registry::default();
    let (project, _) = registry.register(projects.working_directory(false)?, |_, _| Ok(()))?;
    let job = registration::Job::start(
        registry
            .get(project)
            .expect("fixture project was registered"),
        PathBuf::from("/usr/bin/printf"),
        ["<%s>\n", "two words", "caffè", "", "$(echo untouched)"]
            .map(std::ffi::OsString::from)
            .into(),
        TerminalSize::new(80, 24),
        crate::terminal_admission::Budget::new(1).reserve()?,
    )?;
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut verified = loop {
        job.approve();
        if let Some(result) = job.poll() {
            break result?;
        }
        if Instant::now() >= deadline {
            return Err("The synthetic registered argv check could not start".into());
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    loop {
        verified.receive();
        let expected = ["<two words>", "<caffè>", "<>", "<$(echo untouched)>"];
        if verified
            .rows()
            .windows(expected.len())
            .any(|rows| rows.iter().map(|row| row.trim_end()).eq(expected))
        {
            break;
        }
        if Instant::now() >= deadline {
            return Err("The synthetic registered PTY did not preserve argv".into());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    drop(verified);
    let root = projects.root.path.clone();
    let mut layout = Layout::default();
    let (a, mut alpha) = launch_console(
        &mut layout,
        &projects,
        LaunchTarget::First,
        ProjectId::Alpha,
        TerminalSize::DEFAULT,
    )?;
    let (b, mut beta) = launch_console(
        &mut layout,
        &projects,
        LaunchTarget::Split {
            console: a,
            axis: Axis::Vertical,
        },
        ProjectId::Beta,
        TerminalSize::DEFAULT,
    )?;

    alpha.write(b"PANE_TOKEN=alpha\n")?;
    beta.write(b"PANE_TOKEN=beta\n")?;
    verify_shell(&mut alpha, projects.path(ProjectId::Alpha)?, "alpha")?;
    verify_shell(&mut beta, projects.path(ProjectId::Beta)?, "beta")?;
    if !layout.zoom(b) {
        return Err("Unable to zoom the synthetic Beta console".into());
    }
    layout.restore();

    if Session::open_project_shell(&root.join("missing")).is_ok() {
        return Err("An absent project directory unexpectedly started a shell".into());
    }
    alpha.write(b"PANE_TOKEN=alpha_after_split\n")?;
    beta.write(b"PANE_TOKEN=beta_after_split\n")?;
    verify_shell(
        &mut alpha,
        projects.path(ProjectId::Alpha)?,
        "alpha_after_split",
    )?;
    verify_shell(
        &mut beta,
        projects.path(ProjectId::Beta)?,
        "beta_after_split",
    )?;

    if std::env::var_os("HOME") != parent_home || std::env::current_dir()? != parent_cwd {
        return Err("The synthetic shell modified the application environment".into());
    }
    drop(beta);
    drop(alpha);
    drop(projects);
    if root.exists() {
        return Err("The empty temporary project root was not cleaned up".into());
    }
    println!(
        "PASS: two synthetic project PTYs, independent physical cwd and HOME, preserved shell state, missing-cwd launch rejection, unchanged parent environment, and empty-directory cleanup"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn fast_pane_can_advance_the_next_wait_without_postponing_it() {
        use std::time::{Duration, Instant};
        let now = Instant::now();
        let ms = Duration::from_millis;
        let slow = super::redraw_deadline(None, now, ms(70));
        let fast = super::redraw_deadline(slow, now + ms(3), ms(12));
        assert_eq!(fast, Some(now + ms(15)));
        assert_eq!(super::redraw_deadline(fast, now + ms(5), ms(65)), fast);
    }

    #[test]
    fn a_records_error_reads_as_a_sentence_without_an_os_error_number() {
        assert_eq!(
            super::plain_records_error("No such file or directory (os error 2)"),
            "its records folder was not found"
        );
        assert_eq!(
            super::plain_records_error("Permission denied (os error 13)"),
            "CYPRESS may not read it"
        );
        assert_eq!(
            super::plain_records_error("Broken pipe (os error 32)"),
            "broken pipe"
        );
    }

    #[test]
    fn a_stopped_pane_reads_on_any_terminal_background() {
        use crate::terminal_palette::{contrast, TerminalPalette, DARK, LIGHT};
        let mut grid = vec![DARK, LIGHT, crate::terminal_palette::REFERENCE];
        for background in [
            (0x0b, 0x12, 0x20),
            (0, 0, 0),
            (255, 255, 255),
            (0x80, 0x80, 0x80),
            (0x77, 0x77, 0x77),
            (0xff, 0x00, 0x00),
            (0x00, 0xff, 0x00),
            (0x10, 0x17, 0x1b),
        ] {
            // The preset's own foregrounds and a hostile one (the body itself).
            for foreground in [DARK.foreground, LIGHT.foreground, background] {
                grid.push(TerminalPalette { background, foreground, ..DARK });
            }
        }
        for palette in grid {
            let colours = super::stopped_colours(&palette);
            let bg = palette.background;
            let why = format!("{palette:?}");
            assert!(contrast(colours.text, bg) >= 4.5, "text {why}");
            assert!(contrast(colours.muted, bg) >= 4.5, "muted {why}");
            assert!(contrast(colours.button_line, bg) >= 3.0, "outline {why}");
            for fill in [colours.button, colours.button_hover] {
                assert!(contrast(colours.text, fill) >= 4.5, "label on fill {why}");
            }
        }
    }

    #[test]
    fn a_stopped_label_always_fits_its_width() {
        let measure = |text: &str| text.chars().count() as i32 * 7;
        let hint = "Stopped · Start console to open a terminal";
        for pane_w in [60, 100, 140, 170, 200, 240, 330, 700] {
            let width = pane_w - 2 * super::STOPPED_TEXT_PAD;
            let lines = super::stopped_label_lines(hint, width.max(0), measure);
            assert!(!lines.is_empty() && lines.len() <= 4);
            for line in &lines {
                assert!(
                    width < 14 || measure(line) <= width,
                    "{line:?} is wider than {width} in a {pane_w} px pane"
                );
            }
        }
        // A narrow pane says only "Stopped"; a wide one keeps the whole hint on
        // one line; a middling one wraps at spaces.
        assert_eq!(super::stopped_label_lines(hint, 138, measure), ["Stopped"]);
        assert_eq!(super::stopped_label_lines(hint, 330, measure), [hint]);
        assert_eq!(
            super::stopped_label_lines(hint, 200, measure),
            ["Stopped · Start console to", "open a terminal"]
        );
        // Other statuses are not shortened, only wrapped; an over-long word is cut.
        assert_eq!(
            super::stopped_label_lines("Stopped · Original project folder unavailable", 140, measure)
                .len(),
            3
        );
        assert_eq!(super::stopped_label_lines("Supercalifragilistic", 70, measure), ["Supercali…"]);
    }

    #[test]
    fn a_screenless_compositor_never_panics_the_window_fit() {
        // A headless Wayland session reports a bogus work area (position
        // i32::MAX); it must be ignored instead of inverting a clamp range.
        assert!(!super::work_area_is_plausible(i32::MAX, i32::MAX, 0, 0));
        assert!(!super::work_area_is_plausible(i32::MAX, 0, 1280, 720));
        assert!(!super::work_area_is_plausible(0, 0, 0, 720));
        assert!(!super::work_area_is_plausible(0, 0, -1442, 720));
        assert!(super::work_area_is_plausible(0, 0, 1280, 720));
        assert!(super::work_area_is_plausible(-1920, 0, 1920, 1080));
        // Even with a bogus rectangle the fit must not panic and must keep the
        // requested size.
        let fitted = super::fit_window_content(
            (0, 0),
            (1440, 900),
            super::Bounds { x: i32::MAX, y: i32::MAX, w: 1280, h: 720 },
            0,
            0,
        );
        assert_eq!((fitted.w, fitted.h), (1440, 900).min((1280, 720)).max((730, 400)));
    }

    use super::*;
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;

    // --- Plain terminals: the "no project" association -----------------------

    fn two_console_ids() -> (ConsoleId, ConsoleId) {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, Axis::Vertical).unwrap();
        (first, second)
    }

    fn stopped(id: ConsoleId, project: Option<ProjectId>, kind: PaneKind) -> Pane {
        let (send, _receive) = app::channel::<Action>();
        let routes = ChordRoutes { reader: None, inspector: None, workspace: send, review: false };
        let mut pane =
            stopped_pane(id, project, "Console 3".into(), Rc::new(Focus::default()), send, routes);
        pane.kind = kind;
        pane
    }

    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "builds FLTK widgets off the main thread"
    )]
    fn a_pane_title_is_generated_around_the_users_text() {
        let (first, second) = two_console_ids();
        let mut project = stopped(first, Some(ProjectId::Registered(0)), PaneKind::Project);
        project.sync_project_label(Some(Path::new("/tmp/alpha-app")));
        assert_eq!(project.display_title(), "03  alpha-app");
        assert!(project.set_custom_title("  fix\n login  "));
        assert_eq!(project.custom_title(), "fix login");
        assert_eq!(project.display_title(), "03  fix login alpha-app");
        assert!(!project.set_custom_title("fix login"), "no change");
        // A move or rename of the project still shows: the name is generated.
        project.sync_project_label(Some(Path::new("/tmp/beta-app")));
        assert_eq!(project.display_title(), "03  fix login beta-app");
        // An empty text restores the default.
        assert!(project.set_custom_title(" \t "));
        assert_eq!(project.display_title(), "03  beta-app");
        assert!(project.set_custom_title(&"é".repeat(90)));
        assert_eq!(project.custom_title().chars().count(), 40);

        let mut terminal = stopped(second, None, PaneKind::Terminal);
        terminal.sync_project_label(None);
        assert_eq!(terminal.display_title(), "Terminal", "no number, no project");
        terminal.set_custom_title("build box");
        assert_eq!(terminal.display_title(), "build box");
        terminal.sync_project_label(None);
        assert_eq!(terminal.display_title(), "build box");
    }

    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "the pane builds FLTK widgets, which Cocoa only allows on the main thread; libtest runs tests on worker threads"
    )]
    fn a_plain_terminal_has_no_project_and_says_so() {
        let (id, _) = two_console_ids();
        let mut terminal = stopped(id, None, PaneKind::Terminal);
        assert_eq!(terminal.project, None);
        // A placeholder restored from the layout reads as a terminal to start,
        // not as a project whose folder went missing.
        assert_eq!(terminal.status(), "Stopped · Start console to open a terminal");
        assert_eq!(terminal.start_label(true), Some("Start console"));
        terminal.sync_project_label(None);
        assert_eq!(terminal.project_label.borrow().name, "Terminal");
        // A console of a project whose folder could not be verified is another thing.
        let mut lost = stopped(id, None, PaneKind::Project);
        assert_eq!(lost.status(), "Stopped · Original project folder unavailable");
        lost.sync_project_label(None);
        assert_eq!(lost.project_label.borrow().name, "Project unavailable");
    }

    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "the pane builds FLTK widgets, which Cocoa only allows on the main thread; libtest runs tests on worker threads"
    )]
    fn the_counter_counts_a_plain_terminal_as_a_console_but_not_a_plant() {
        let (first, second) = two_console_ids();
        // A stopped pane is not a running console.
        let terminal = stopped(first, None, PaneKind::Terminal);
        let project = stopped(second, Some(ProjectId::Registered(0)), PaneKind::Project);
        assert_eq!(console_counts([&terminal, &project].into_iter()), (0, 0));
        let running_terminal = (PaneKind::Terminal, None);
        let running_project = (PaneKind::Project, Some(ProjectId::Registered(0)));
        assert_eq!(count_consoles([running_terminal].into_iter()), (0, 1));
        assert_eq!(
            count_consoles([running_terminal, running_project].into_iter()),
            (1, 2)
        );
        assert_eq!(
            count_consoles([running_terminal, running_project, running_project].into_iter()),
            (1, 3)
        );
        assert_eq!(count_consoles(std::iter::empty()), (0, 0));
        assert_eq!(top_bar::counter_text(0, 1), "0 plants · 1 console");
    }

    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "the pane builds FLTK widgets, which Cocoa only allows on the main thread; libtest runs tests on worker threads"
    )]
    fn a_plain_terminal_resolves_no_references_and_searches_no_plant() {
        let (id, other) = two_console_ids();
        let focus = Focus::default();
        let mut panes = HashMap::new();
        panes.insert(id, stopped(id, None, PaneKind::Terminal));
        panes.insert(other, stopped(other, Some(ProjectId::Registered(0)), PaneKind::Project));
        focus.select(id);
        // The reader and the inspector are bound to a plant through this context;
        // a plain terminal has none, so nothing is looked up for it.
        assert!(focus.reader_context(&panes).is_none());
        focus.select(other);
        assert!(focus.reader_context(&panes).is_some());
        // A plain terminal runs no reference detection at all: links are only
        // enabled for the consoles of a project.
        *focus.plain_terminals.borrow_mut() = vec![id];
        assert!(focus.is_plain_terminal(id) && !focus.is_plain_terminal(other));
        *focus.link_consoles.borrow_mut() = vec![other];
        assert!(!focus.links_enabled_for(id) && focus.links_enabled_for(other));
        assert_eq!(
            NO_PROJECT_REFERENCES,
            "This terminal is not in a project, so ADR/SPEC references cannot be resolved"
        );
        assert_eq!(sidebar::NO_PROJECT_CAPTION, "This terminal is not in a project");
    }

    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "the pane builds FLTK widgets, which Cocoa only allows on the main thread; libtest runs tests on worker threads"
    )]
    fn only_a_project_console_continues_a_project() {
        let scratch = SyntheticProjects::create().unwrap();
        let mut registry = registration::Registry::default();
        let (index, _) = registry
            .register(scratch.working_directory(false).unwrap(), |_, _| Ok(()))
            .unwrap();
        let (first, second) = two_console_ids();
        let project = stopped(first, Some(ProjectId::Registered(index)), PaneKind::Project);
        let terminal = stopped(second, None, PaneKind::Terminal);
        let folder = selected_project_folder(&project, &registry).expect("a registered project");
        assert_eq!(folder.0, index);
        assert_eq!(selected_project_folder(&terminal, &registry), None);
        // A console of a project that is no longer registered has none either.
        let gone = stopped(first, Some(ProjectId::Registered(index + 5)), PaneKind::Project);
        assert_eq!(selected_project_folder(&gone, &registry), None);
    }

    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "the pane builds FLTK widgets, which Cocoa only allows on the main thread; libtest runs tests on worker threads"
    )]
    fn the_launcher_counts_do_not_include_a_plain_terminal() {
        let scratch = SyntheticProjects::create().unwrap();
        let mut registry = registration::Registry::default();
        let (index, _) = registry
            .register(scratch.working_directory(false).unwrap(), |_, _| Ok(()))
            .unwrap();
        let (first, second) = two_console_ids();
        let mut panes = HashMap::new();
        panes.insert(first, stopped(first, Some(ProjectId::Registered(index)), PaneKind::Project));
        panes.insert(second, stopped(second, None, PaneKind::Terminal));
        let rows = launcher_rows(&registry, &[], &panes, &HashSet::new());
        assert_eq!(rows.len(), 1, "a plain terminal adds no row");
        // Stopped placeholders have no running program, so neither counts.
        assert_eq!(rows[0].active, 0);
    }

    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "the pane builds FLTK widgets, which Cocoa only allows on the main thread; libtest runs tests on worker threads"
    )]
    fn a_plain_terminal_is_saved_as_a_terminal_and_a_project_console_as_before() {
        let scratch = SyntheticProjects::create().unwrap();
        let mut registry = registration::Registry::default();
        let (index, _) = registry
            .register(scratch.working_directory(false).unwrap(), |_, _| Ok(()))
            .unwrap();
        let identity = registry.get(index).unwrap().persistent_identity().unwrap();
        let (first, second) = two_console_ids();
        let project = stopped(first, Some(ProjectId::Registered(index)), PaneKind::Project);
        let mut unverified = stopped(second, None, PaneKind::Project);
        unverified.saved_project = Some((1, 2, 3, 4));
        let terminal = stopped(second, None, PaneKind::Terminal);
        assert_eq!(
            saved_console(Some(&project), &registry),
            registration::SavedConsole::Project(Some(identity))
        );
        assert_eq!(
            saved_console(Some(&unverified), &registry),
            registration::SavedConsole::Project(Some((1, 2, 3, 4)))
        );
        assert_eq!(
            saved_console(Some(&terminal), &registry),
            registration::SavedConsole::Terminal
        );
        assert_eq!(
            saved_console(None, &registry),
            registration::SavedConsole::Project(None)
        );
        // Through the layout: a terminal restores as a terminal, with no identity.
        let mut layout = Layout::default();
        let root = layout.open_first().unwrap();
        let (leaf, _) = layout.split(root, Axis::Vertical).unwrap();
        let saved = registration::SavedLayout::capture_with(&layout, Some(leaf), |id| {
            if id == leaf {
                registration::SavedConsole::Terminal
            } else {
                registration::SavedConsole::Project(Some(identity))
            }
        })
        .unwrap();
        let restored = saved.restore().unwrap();
        assert_eq!(restored.terminals.len(), 1);
        assert_eq!(restored.selected, restored.terminals.first().copied());
    }

    // --- The folder chooser ---------------------------------------------------

    #[test]
    fn a_picked_folder_registers_like_a_typed_one_and_cancel_does_nothing() {
        let scratch = SyntheticProjects::create_in(&std::env::temp_dir()).unwrap();
        let folder = scratch.working_directory(false).unwrap().to_path_buf();
        let focus = Focus::default();
        let mut registry = registration::Registry::default();

        // Picked: the chooser's folder is handed on as the text the form takes.
        fn picked(_: &Path) -> Option<PathBuf> {
            PICKED.with(|picked| picked.borrow().clone())
        }
        thread_local! {
            static PICKED: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
        }
        folder_picker::set_chooser(Some(picked));
        PICKED.with(|slot| *slot.borrow_mut() = Some(folder.clone()));
        let mut restored = false;
        let outcome = folder_picker::pick(&focus, Some(PathBuf::from("/")), || restored = true);
        assert!(restored, "the keyboard is given back after the chooser closes");
        let text = match outcome {
            folder_picker::Outcome::Chosen(text) => text,
            other => panic!("expected a chosen folder, got {other:?}"),
        };
        assert_eq!(text, folder.to_str().unwrap());
        // The existing registration flow takes it from there.
        let (index, outcome) = registry.register(Path::new(&text), |_, _| Ok(())).unwrap();
        assert_eq!(outcome, registration::Registration::New);
        assert!(registry.get(index).is_some());

        // Cancelled: nothing is chosen, nothing is registered.
        PICKED.with(|slot| *slot.borrow_mut() = None);
        let mut restored = false;
        let outcome = folder_picker::pick(&focus, None, || restored = true);
        assert_eq!(outcome, folder_picker::Outcome::Cancelled);
        assert!(restored);
        assert_eq!(registry.iter().count(), 1);

        // A folder that cannot be registered shows the existing error, unchanged.
        PICKED.with(|slot| *slot.borrow_mut() = Some(folder.join("does-not-exist")));
        let outcome = folder_picker::pick(&focus, None, || {});
        let text = match outcome {
            folder_picker::Outcome::Chosen(text) => text,
            other => panic!("expected a chosen folder, got {other:?}"),
        };
        let typed = registry.register(Path::new(&text), |_, _| Ok(()));
        let typed_error = typed.expect_err("a missing folder is refused").to_string();
        let direct = registry
            .register(&folder.join("does-not-exist"), |_, _| Ok(()))
            .expect_err("the same path typed is refused")
            .to_string();
        assert_eq!(typed_error, direct);
        assert_eq!(registry.iter().count(), 1);
        folder_picker::set_chooser(None);
    }

    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "the form builds FLTK widgets, which Cocoa only allows on the main thread; libtest runs tests on worker threads"
    )]
    fn a_picked_folder_becomes_the_same_form_request_as_a_typed_one() {
        let (send, _receive) = app::channel::<Action>();
        let focus = Rc::new(Focus::default());
        let mut form = registration::Form::new(send, focus.clone());
        form.set_path("/home/someone/project");
        let request = form.register_request(&focus).expect("window is active");
        assert!(matches!(
            request.action,
            registration::FormAction::Register(ref path) if path == "/home/someone/project"
        ));
        assert!(form.is_current(&request, &focus));
        // A later edit makes an older request stale, as for typing.
        form.set_path("/elsewhere");
        assert!(!form.is_current(&request, &focus));
    }

    /// The "hide the document inspector when a terminal is clicked" path only
    /// records that a click happened. Recording it must never move the
    /// selection, the ownership epoch (which is what cancels a launch in
    /// progress) or the window's activity.
    #[test]
    fn noting_a_terminal_click_never_moves_selection_ownership_or_a_launch() {
        let mut layout = Layout::default();
        let id = layout.open_first().unwrap();
        let focus = Focus::default();
        focus.select(id);
        let before = (
            focus.selection_epoch.get(),
            focus.ownership.epoch(),
            focus.selected.get(),
            focus.launch.get().is_some(),
        );
        assert!(!focus.take_terminal_click(), "nothing clicked yet");
        focus.note_terminal_click();
        focus.note_terminal_click();
        let during = (
            focus.selection_epoch.get(),
            focus.ownership.epoch(),
            focus.selected.get(),
            focus.launch.get().is_some(),
        );
        assert_eq!(during, before);
        // Consumed exactly once, however many clicks were noted.
        assert!(focus.take_terminal_click());
        assert!(!focus.take_terminal_click());
        let after = (
            focus.selection_epoch.get(),
            focus.ownership.epoch(),
            focus.selected.get(),
            focus.launch.get().is_some(),
        );
        assert_eq!(after, before);
    }

    /// Hover and a first click must work in any pane, so link recognition is a
    /// per-pane fact and the hover gate does not depend on keyboard focus or on
    /// which console is selected, only on nothing else owning the input.
    #[test]
    fn hover_and_links_are_per_pane_and_blocked_only_by_real_input_owners() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let second = layout
            .split(first, crate::pane_layout::Axis::Vertical)
            .unwrap()
            .0;
        let focus = Focus::default();
        // Second console is the selected, input-focused one.
        focus.select(second);
        assert!(!focus.links_enabled_for(first));
        *focus.link_consoles.borrow_mut() = vec![first, second];
        // The unfocused, unselected pane still has its references enabled...
        assert!(focus.links_enabled_for(first) && focus.links_enabled_for(second));
        // ...and hover is allowed over it: no keyboard focus or selection needed.
        assert!(focus.hover_allowed());
        assert_ne!(focus.selected.get(), Some(first));

        // Each real owner of the input blocks hover on every pane.
        focus.confirming_dialog.set(true);
        assert!(!focus.hover_allowed(), "a confirmation owns the input");
        focus.confirming_dialog.set(false);
        focus.review_blocks_input.set(true);
        assert!(!focus.hover_allowed(), "the terminal review owns the input");
        focus.review_blocks_input.set(false);
        focus.window_inactive.set(true);
        assert!(!focus.hover_allowed(), "an inactive window shows no hover");
        focus.window_inactive.set(false);
        assert!(focus.hover_allowed());

        // The reader being open (its input gate set) does not stop hover: that
        // was why the pointer stopped reacting once a document was open.
        focus.reader_blocks_input.set(true);
        assert!(focus.hover_allowed());
        // Clicks still need the pane to be the selected, input-focused one; the
        // press itself selects it, so the first click works.
        assert!(!focus.accepts_pointer_replay(first));
    }

    #[test]
    fn notices_have_one_strip_and_full_diagnostics_remain_in_pane_tooltips() {
        let compact = workspace_notice(None, true, true).unwrap();
        assert_eq!(
            compact,
            "Use Next console (the \u{2026} menu or Ctrl+Shift+Page Down) to switch panes"
        );
        assert_eq!(
            workspace_notice(Some("Save failed"), true, true),
            Some("Save failed")
        );
        assert!(workspace_notice(None, true, false).is_none());

        let path = Path::new("/work/example-project");
        let diagnosis = "Failed · Terminal input unavailable";
        assert_eq!(
            pane_tooltip(Some(path), "example-project", diagnosis),
            format!("/work/example-project\n{diagnosis}")
        );
    }

    /// The launch-cancel regression on Linux and Windows: the registration
    /// form's busy state deactivated the focused Launch button, and a form
    /// widget observed the window during FLTK's focus hand-off, while the
    /// focus widget is empty. That observation must not move ownership; the
    /// operating system taking focus away still must.
    #[cfg(not(target_os = "macos"))]
    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn focus_hand_off_inside_the_window_keeps_launch_ownership() {
        let _app = app::App::default();
        let mut window = Window::new(0, 0, 240, 100, "Focus hand-off");
        let mut field = fltk::input::Input::new(10, 10, 200, 24, None);
        let mut button = fltk::button::Button::new(10, 50, 100, 24, "Launch");
        window.end();
        window.show();
        for _ in 0..10 {
            let _ = app::wait_for(0.02);
        }
        let focus = Rc::new(Focus::default());
        button.take_focus().expect("button takes focus");
        focus.attach_window(&window);
        let owner_epoch = focus.ownership.epoch();
        assert!(focus.observe_window());

        let observed = Rc::new(RefCell::new(Vec::new()));
        let (seen, observer) = (observed.clone(), focus.clone());
        field.handle(move |_, event| {
            if event == Event::Focus {
                seen.borrow_mut()
                    .push((app::focus().is_some(), observer.observe_window()));
            }
            false
        });
        button.deactivate();

        // Mid hand-off the focus widget is empty and the window still active.
        assert_eq!(*observed.borrow(), [(false, true)]);
        let refocused = app::focus().map(|widget| widget.as_widget_ptr());
        assert_eq!(refocused, Some(field.as_widget_ptr()));
        assert!(focus.observe_window());
        assert_eq!(focus.ownership.epoch(), owner_epoch);

        // The operating system taking keyboard focus away is still observed.
        app::handle(Event::Unfocus, &window).expect("deliver window unfocus");
        assert!(!focus.observe_window());
        assert_ne!(focus.ownership.epoch(), owner_epoch);
        window.hide();
    }

    /// The folder chooser is modal and takes the system's keyboard focus. Opening
    /// it must not read as the window going inactive (which advances the
    /// ownership epoch and cancels a launch in flight), and afterwards the
    /// keyboard returns to the field it came from.
    #[cfg(not(target_os = "macos"))]
    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn the_folder_chooser_keeps_ownership_cancels_nothing_and_returns_the_keyboard() {
        // FLTK is not safe to initialise from several display tests in one
        // process, so the real work runs in a child copy of this executable.
        const CHILD: &str = "CYPRESS_PICKER_FOCUS_CHILD";
        const NAME: &str = "dynamic_panes::tests::the_folder_chooser_keeps_ownership_cancels_nothing_and_returns_the_keyboard";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args(["--ignored", "--exact", NAME, "--nocapture", "--test-threads=1"])
                .env(CHILD, "1")
                .output()
                .expect("run the picker focus child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "picker focus child failed:\n{log}");
            assert!(log.contains("picker-focus-ok"), "child did not finish:\n{log}");
            return;
        }
        thread_local! {
            static CONTEXT: RefCell<Option<(Rc<Focus>, fltk::button::Button, u64)>> =
                const { RefCell::new(None) };
        }
        // The chooser as the system runs it: keyboard focus leaves the window for
        // the dialog, the application's loop keeps running, and the window gets
        // the focus back a moment after the dialog closes.
        fn system_chooser(_: &Path) -> Option<PathBuf> {
            let returned = toolkit_focus::raw();
            toolkit_focus::set_raw(0);
            CONTEXT.with(|context| {
                let (focus, dialog_button, epoch) = context.borrow().clone().expect("context");
                let mut dialog_button = dialog_button;
                // The dialog took the keyboard from the field.
                let _ = dialog_button.take_focus();
                for _ in 0..5 {
                    let _ = app::wait_for(0.01);
                    assert!(focus.observe_window(), "the dialog is not the user leaving");
                    assert_eq!(focus.ownership.epoch(), epoch);
                }
            });
            // FLTK learns of the return late, as X11 and Wayland deliver it.
            app::add_timeout3(0.03, move |_| toolkit_focus::set_raw(returned));
            Some(PathBuf::from("/chosen/folder"))
        }
        let _app = app::App::default();
        let mut window = Window::new(0, 0, 320, 120, "Picker focus");
        let mut field = fltk::input::Input::new(10, 10, 200, 24, None);
        let dialog_button = fltk::button::Button::new(10, 60, 100, 24, "Dialog");
        window.end();
        window.show();
        for _ in 0..10 {
            let _ = app::wait_for(0.02);
        }
        field.take_focus().expect("the field takes focus");
        let focus = Rc::new(Focus::default());
        focus.attach_window(&window);
        assert!(focus.observe_window());
        let epoch = focus.ownership.epoch();
        // A launch in flight, which a window-inactive reading would cancel.
        let startup = Arc::new(registration::Cancellation::default());
        focus.pending_startup.replace(Some(Arc::downgrade(&startup)));

        // Control: without the wrapper the same focus movement does cancel it, so
        // the test would notice a regression.
        {
            let control = Focus::default();
            control.attach_window(&window);
            control
                .pending_startup
                .replace(Some(Arc::downgrade(&startup)));
            let real = toolkit_focus::raw();
            toolkit_focus::set_raw(0);
            assert!(!control.observe_window());
            toolkit_focus::set_raw(real);
            assert!(startup.check().is_err(), "the control must cancel");
            let revived = Arc::new(registration::Cancellation::default());
            focus.pending_startup.replace(Some(Arc::downgrade(&revived)));
            CONTEXT.with(|context| {
                *context.borrow_mut() = Some((focus.clone(), dialog_button.clone(), epoch));
            });
            folder_picker::set_chooser(Some(system_chooser));
            let mut keyboard_returned = false;
            let outcome = folder_picker::pick(&focus, Some(PathBuf::from("/")), || {
                let _ = field.take_focus();
                keyboard_returned = true;
            });
            folder_picker::set_chooser(None);
            assert_eq!(
                outcome,
                folder_picker::Outcome::Chosen("/chosen/folder".into())
            );
            assert!(keyboard_returned);
            assert!(focus.observe_window(), "the window is not left inactive");
            assert!(!focus.window_inactive.get());
            assert!(!focus.modal_dialog.get());
            assert_eq!(focus.ownership.epoch(), epoch, "ownership did not move");
            assert!(revived.check().is_ok(), "the launch in flight was not cancelled");
            assert_eq!(
                app::focus().map(|widget| widget.as_widget_ptr()),
                Some(field.as_widget_ptr()),
                "the keyboard is back in the field the picker came from"
            );
        }
        window.hide();
        eprintln!("picker-focus-ok");
    }

    #[test]
    fn a_plain_terminal_refuses_a_start_folder_that_is_gone_and_never_falls_back_to_home() {
        let scratch = SyntheticProjects::create_in(&std::env::temp_dir()).unwrap();
        let folder = scratch.working_directory(false).unwrap().canonicalize().unwrap();
        let budget = crate::terminal_admission::Budget::new(4);
        let lease = budget.reserve().unwrap();
        let missing = folder.join("no-such-folder");
        let error = Session::open_plain_terminal(
            Path::new("/bin/sh"),
            &missing,
            TerminalSize::new(80, 24),
            lease,
        )
        .err()
        .expect("a missing folder is refused");
        assert!(error.to_string().contains("no-such-folder"), "{error}");
        // A file is no folder either.
        let file = folder.join("a-file");
        std::fs::write(&file, b"x").unwrap();
        let lease = budget.reserve().unwrap();
        assert!(Session::open_plain_terminal(
            Path::new("/bin/sh"),
            &file,
            TerminalSize::new(80, 24),
            lease
        )
        .is_err());
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn a_plain_terminal_starts_in_the_given_folder_and_its_folder_can_be_asked_for() {
        let scratch = SyntheticProjects::create_in(&std::env::temp_dir()).unwrap();
        let folder = scratch.working_directory(false).unwrap().canonicalize().unwrap();
        let inner = folder.join("inner");
        std::fs::create_dir(&inner).unwrap();
        let budget = crate::terminal_admission::Budget::new(4);
        let mut session = Session::open_plain_terminal(
            Path::new("/bin/sh"),
            &folder,
            TerminalSize::new(512, 30),
            budget.reserve().unwrap(),
        )
        .unwrap();
        session
            .write(b"printf '\\nCYPRESS_START=%s\\n' \"$(pwd -P)\"\n")
            .unwrap();
        let expected = format!("CYPRESS_START={}", folder.display());
        let deadline = Instant::now() + Duration::from_secs(5);
        while !session.rows().iter().any(|row| row.trim_end() == expected) {
            assert!(Instant::now() < deadline, "the shell never reported its folder");
            session.receive();
            std::thread::sleep(Duration::from_millis(5));
        }
        // Asked of the shell's process: the start folder, then the folder after a cd.
        #[cfg(target_os = "linux")]
        {
            assert_eq!(session.shell_working_directory(), Ok(folder.clone()));
            session.write(b"cd inner && printf '\\nCYPRESS_MOVED\\n'\n").unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            while !session.rows().iter().any(|row| row.trim_end() == "CYPRESS_MOVED") {
                assert!(Instant::now() < deadline, "the shell never changed folder");
                session.receive();
                std::thread::sleep(Duration::from_millis(5));
            }
            assert_eq!(session.shell_working_directory(), Ok(inner.clone()));
        }
        drop(session);
        std::fs::remove_dir(&inner).unwrap();
    }

    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "builds FLTK widgets off the main thread"
    )]
    fn a_restored_placeholder_offers_start_for_both_kinds_and_retry_only_after_a_failure() {
        let (first, second) = two_console_ids();
        let project = stopped(first, Some(ProjectId::Registered(0)), PaneKind::Project);
        let terminal = stopped(second, None, PaneKind::Terminal);
        for retry in [false, true] {
            assert_eq!(project.start_label(retry), Some("Start console"));
            assert_eq!(terminal.start_label(retry), Some("Start console"));
        }
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn a_plain_terminal_runs_a_shell_in_the_home_folder_and_is_not_a_project_console() {
        let scratch = SyntheticProjects::create().unwrap();
        let home = scratch.working_directory(false).unwrap().canonicalize().unwrap();
        let budget = crate::terminal_admission::Budget::new(4);
        let mut session = Session::open_plain_terminal(
            Path::new("/bin/sh"),
            &home,
            TerminalSize::new(512, 30),
            budget.reserve().unwrap(),
        )
        .unwrap();
        assert_eq!(session.harness, "Shell");
        session
            .write(b"printf '\\nCYPRESS_PLAIN_CWD=%s\\n' \"$(pwd -P)\"\n")
            .unwrap();
        let expected = format!("CYPRESS_PLAIN_CWD={}", home.display());
        let deadline = Instant::now() + Duration::from_secs(5);
        while !session.rows().iter().any(|row| row.trim_end() == expected) {
            assert!(Instant::now() < deadline, "the shell never reported its folder");
            session.receive();
            std::thread::sleep(Duration::from_millis(5));
        }

        // Alongside a live project console, it is not counted in the launcher.
        let mut registry = registration::Registry::default();
        let (index, _) = registry
            .register(scratch.working_directory(true).unwrap(), |_, _| Ok(()))
            .unwrap();
        let (first, second) = two_console_ids();
        let (send, _receive) = app::channel::<Action>();
        let focus = Rc::new(Focus::default());
        let project_session =
            Session::open_project_shell(scratch.working_directory(true).unwrap()).unwrap();
        let mut panes = HashMap::new();
        for (id, session, kind, project) in [
            (
                first,
                project_session,
                PaneKind::Project,
                Some(ProjectId::Registered(index)),
            ),
            (second, session, PaneKind::Terminal, None),
        ] {
            panes.insert(
                id,
                new_pane(
                    session,
                    id,
                    kind,
                    project,
                    "Console 1".into(),
                    focus.clone(),
                    send,
                    None,
                    false,
                    None,
                    false,
                    send,
                ),
            );
        }
        let rows = launcher_rows(&registry, &[], &panes, &HashSet::new());
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].active, 1, "the project console counts, the terminal does not");
        let (plants, consoles) = console_counts(panes.values());
        assert_eq!((plants, consoles), (1, 2));
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn negotiated_focus_reports_keep_prior_input_and_exact_session_order() {
        let scratch = SyntheticProjects::create().unwrap();
        let mut command = portable_pty::CommandBuilder::new("/bin/sh");
        command.args([
            "-c",
            r#"/bin/stty raw -echo && printf '\033[?1004hREADY' &&
                received=$(/bin/dd bs=1 count=7 2>/dev/null | /usr/bin/od -An -v -tx1 | /usr/bin/tr -d ' \n') &&
                printf '\r\nFOCUS=%s\r\n' "$received""#,
        ]);
        let shared = Rc::new(RefCell::new(
            Session::open_command_in(
                command,
                scratch.working_directory(false).unwrap(),
                true,
                TerminalSize::new(80, 24),
            )
            .unwrap(),
        ));
        let mut layout = Layout::default();
        let id = layout.open_first().unwrap();
        let focus = Focus::default();
        focus.register_focus_target(id, &shared);
        focus.select(id);
        assert!(
            focus.paste.pending.borrow().is_empty(),
            "selection is not focus"
        );
        let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
        while shared.borrow().focus_negotiation.current().is_none() {
            shared.borrow_mut().receive();
            assert!(
                Instant::now() < deadline,
                "PTY did not negotiate focus mode"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        focus.set_input(Some(id));
        focus.set_input(Some(id));
        focus.projected_focus_before.set(Some(id));
        focus.set_input(None);
        focus.set_input(Some(id));
        focus.finish_focus_projection();
        focus
            .paste
            .write_key(id, &mut shared.borrow_mut(), b"x".to_vec());
        focus.set_window_active(false);
        assert!(focus.paste.drain(|input| match input {
            ClipboardInput::FocusReport(target, run) => {
                assert_eq!(target, id);
                run();
            }
            ClipboardInput::Key(target, bytes) => {
                assert_eq!(target, id);
                shared.borrow_mut().write_terminal_key(&bytes);
            }
            _ => panic!("unexpected focus fixture event"),
        }));
        let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
        loop {
            let mut session = shared.borrow_mut();
            session.receive();
            if session
                .rows()
                .iter()
                .any(|row| row.contains("FOCUS=1b5b49781b5b4f"))
            {
                break;
            }
            assert!(Instant::now() < deadline, "out-of-order PTY focus bytes");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn native_focus_claim_requires_current_visible_input_context() {
        let mut layout = Layout::default();
        let id = layout.open_first().unwrap();
        let other = layout.split(id, Axis::Vertical).unwrap().0;
        let focus = Focus::default();
        focus.select(id);
        assert!(focus.can_claim_native_input(id));
        assert!(!focus.can_claim_native_input(other));
        assert!(focus.input.get().is_none(), "selection is not native focus");

        focus.set_input(Some(id));
        focus.set_window_active(false);
        assert!(!focus.can_claim_native_input(id));
        assert!(focus.input.get().is_none());
        focus.set_window_active(true);
        assert!(
            focus.input.get().is_none(),
            "window activation alone is not pane focus"
        );
        assert!(
            focus.can_claim_native_input(id),
            "actual pane Focus can reclaim input"
        );
        focus.ownership.begin_navigation_action();
        assert!(
            !focus.can_claim_native_input(id),
            "queued navigation gates native claims"
        );
        focus.ownership.end_navigation_action();
        assert!(focus.can_claim_native_input(id));
        focus.confirming_dialog.set(true);
        assert!(!focus.can_claim_native_input(id));
        focus.confirming_dialog.set(false);
        focus.reader_blocks_input.set(true);
        assert!(!focus.can_claim_native_input(id));
    }

    #[test]
    fn appearance_action_reaches_gate_cleanup_when_review_is_active() {
        let ownership = Ownership::default();
        let epoch = ownership.begin_navigation_action();
        assert!(ownership.blocks_input());
        let action = Action::Appearance(AppearanceAction::StepText(1), epoch);
        assert!(action.allowed_while_reviewing());
        ownership.end_navigation_action();
        assert!(!ownership.blocks_input());
    }

    #[test]
    fn replacement_discards_old_terminal_bytes_without_touching_other_panes() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, Axis::Vertical).unwrap();
        let focus = Focus::default();
        assert!(focus
            .paste
            .push(ClipboardInput::Key(first, b"stale".to_vec())));
        assert!(focus
            .paste
            .push(ClipboardInput::Release(first, b"release".to_vec())));
        assert!(focus
            .paste
            .push(ClipboardInput::Key(second, b"other".to_vec())));
        assert!(focus.paste.request(first));

        focus.paste.discard_session(first);
        let mut keys = 0;
        focus.paste.drain(|input| match input {
            ClipboardInput::Key(id, bytes) if id == second && bytes == b"other" => keys += 1,
            _ => panic!("old session input survived"),
        });
        assert_eq!(keys, 1);
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn failed_console_retirement_confirms_cleanup_without_erasing_output() {
        use portable_pty::CommandBuilder;

        let mut command = CommandBuilder::new("/bin/sh");
        command.args([
            "-c",
            r#"printf 'OLD_TERMINAL_OUTPUT\r\n'; exec /bin/sleep 15"#,
        ]);
        let mut session = Session::open_command(command).unwrap();
        let limit = Instant::now() + Duration::from_secs(5);
        while !session.rows().join("").contains("OLD_TERMINAL_OUTPUT") {
            assert!(
                Instant::now() < limit,
                "disposable PTY did not produce output"
            );
            session.receive();
            std::thread::sleep(Duration::from_millis(5));
        }
        session.failure = Some("Synthetic input failure".into());
        assert!(session.retirement() == TerminalRetirement::OpenOrPending);
        let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
        session
            .begin_shutdown(deadline)
            .expect("retirement job")
            .wait(deadline);
        assert!(session.retirement() == TerminalRetirement::Confirmed);
        assert!(session.write(b"stale").is_err());
        assert!(session.rows().join("").contains("OLD_TERMINAL_OUTPUT"));
        assert!(session.status_label().contains("Synthetic input failure"));
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn stop_request_is_bound_to_the_exact_session_and_focus_epoch() {
        let run = || {
            let mut command = portable_pty::CommandBuilder::new("/bin/sleep");
            command.arg("15");
            Rc::new(RefCell::new(Session::open_command(command).unwrap()))
        };
        let original = run();
        let replacement = run();
        let mut layout = Layout::default();
        let id = layout.open_first().unwrap();
        let other = layout.split(id, Axis::Vertical).unwrap().0;
        let focus = Focus::default();
        focus.select(id);
        let request = ConsoleControlRequest {
            kind: ConsoleControl::Stop,
            serial: 1,
            stamp: FocusStamp {
                console: id,
                ownership_epoch: focus.ownership.epoch(),
            },
            session: Rc::downgrade(&original),
        };
        assert!(request.matches_session(&original));
        assert!(!request.matches_session(&replacement));
        // The shown question is kept by `keeps_selection` (SPEC-0002 §6.3), not
        // `owns`: a reselection of the same console sets `selected_at` past the
        // stamp's epoch, so a request from before it no longer applies.
        assert!(focus.keeps_selection(request.stamp));
        focus.select(other);
        focus.select(id);
        assert!(!focus.keeps_selection(request.stamp));
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn retry_retirement_accepts_worker_completion_later_than_initial_grace() {
        let mut command = portable_pty::CommandBuilder::new("/bin/sleep");
        command.arg("15");
        let mut session = Session::open_command(command).unwrap();
        let (finished, reader) = std::sync::mpsc::sync_channel(1);
        session.reader_finished = Some(reader);
        let late_reader = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(650));
            finished.send(()).unwrap();
        });

        let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
        session
            .retire_for_retry(deadline)
            .expect("ready to retry")
            .expect("retirement job")
            .wait(deadline);
        late_reader.join().unwrap();
        assert!(session.retirement() == TerminalRetirement::Confirmed);
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn retry_retirement_marks_unread_tail_after_one_bounded_receive_pass() {
        let mut command = portable_pty::CommandBuilder::new("/bin/sleep");
        command.arg("15");
        let mut session = Session::open_command(command).unwrap();
        let (output, pending) = std::sync::mpsc::sync_channel(17);
        session.output = Some(pending);
        for index in 0..17 {
            output
                .send(format!("ROW_{index:02}\r\n").into_bytes())
                .unwrap();
        }
        drop(output);

        let deadline = Instant::now() + SESSION_SHUTDOWN_TIMEOUT;
        session
            .retire_for_retry(deadline)
            .expect("ready to retry")
            .expect("retirement job")
            .wait(deadline);
        let text = session.rows().join("");
        assert!(text.contains("ROW_15"));
        assert!(!text.contains("ROW_16"));
        assert!(session
            .status_label()
            .contains("Previous terminal output may be incomplete"));
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn review_waits_until_paste_and_enter_reach_the_owned_pty_in_order() {
        use portable_pty::CommandBuilder;

        let mut command = CommandBuilder::new("/bin/sh");
        command.args([
            "-c",
            r#"IFS= read -r line; printf 'OBSERVED=[%s]\r\n' "$line""#,
        ]);
        let mut session = Session::open_command(command).unwrap();
        session.write(b"existing-").unwrap();
        let mut layout = Layout::default();
        let console = layout.open_first().unwrap();
        let focus = Focus::default();
        focus.select(console);
        focus.input.set(Some(console));
        assert!(focus.paste.request(console));
        assert!(!focus.paste.write_key(console, &mut session, b"\r".to_vec()));

        focus.request_review(console);
        assert!(!focus.accepts_input(console));
        assert!(focus.take_ready_review(false).is_none());
        let drained = focus.paste.drain(|input| match input {
            ClipboardInput::Paste(id, epoch) if id == console => {
                assert!(focus.accepts_pointer_replay(id));
                let injected = focus
                    .paste
                    .read_clipboard(id, || Ok(Some("pasted".into())))
                    .unwrap();
                assert!(session.paste_clipboard(injected, epoch));
            }
            ClipboardInput::Key(id, bytes) if id == console => {
                session.write_terminal_key(&bytes);
            }
            _ => panic!("unexpected input"),
        });
        assert_eq!(focus.take_ready_review(drained).unwrap().console, console);

        let deadline = Instant::now() + Duration::from_secs(5);
        while !session
            .rows()
            .join("")
            .contains("OBSERVED=[existing-pasted]")
        {
            assert!(
                Instant::now() < deadline,
                "PTY did not receive paste before Enter"
            );
            session.receive();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn focus_loss_before_review_cannot_submit_a_discarded_paste() {
        let mut layout = Layout::default();
        let console = layout.open_first().unwrap();
        let focus = Focus::default();
        focus.select(console);
        focus.input.set(Some(console));
        assert!(focus.paste.request(console));
        assert!(focus
            .paste
            .push(ClipboardInput::Key(console, b"\r".to_vec())));

        focus.paste.cancel(console);
        focus.input.set(None);
        focus.request_review(console);
        assert!(focus
            .paste
            .drain(|_| panic!("canceled paste or dependent Enter survived")));
        assert_eq!(focus.take_ready_review(true).unwrap().console, console);
    }

    #[test]
    fn pending_review_replays_accepted_drag_before_deferred_copy() {
        use alacritty_terminal::{
            event::VoidListener,
            index::{Column, Line, Point, Side},
            selection::{Selection, SelectionType},
            term::{test::TermSize, Config, Term},
            vte::ansi::Processor,
        };

        let mut layout = Layout::default();
        let console = layout.open_first().unwrap();
        let focus = Rc::new(Focus::default());
        focus.select(console);
        focus.input.set(Some(console));
        let mut term = Term::new(Config::default(), &TermSize::new(12, 3), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"visible text");
        let start = Point::new(Line(0), Column(0));
        term.selection = Some(Selection::new(SelectionType::Simple, start, Side::Left));
        let term = Rc::new(RefCell::new(term));

        assert!(focus.paste.request(console));
        let replay_focus = focus.clone();
        let replay_term = term.clone();
        assert!(focus.paste.viewport_action(
            move || {
                if replay_focus.accepts_pointer_replay(console) {
                    replay_term
                        .borrow_mut()
                        .selection
                        .as_mut()
                        .unwrap()
                        .update(Point::new(Line(0), Column(6)), Side::Right);
                }
            },
            false
        ));
        assert!(focus.paste.push(ClipboardInput::CopySelection(console)));
        focus.request_review(console);
        assert!(!focus.accepts_input(console));
        let drained = focus.paste.drain(|input| match input {
            ClipboardInput::Paste(id, _) if id == console => {}
            ClipboardInput::Viewport { run, .. } => run(),
            ClipboardInput::CopySelection(id) if id == console => {
                let copied = crate::terminal_selection::copy_text(&term.borrow()).unwrap();
                assert_eq!(copied.as_deref(), Some("visible"));
            }
            _ => panic!("unexpected pending action"),
        });
        assert!(focus.take_ready_review(drained).is_some());
    }

    #[test]
    fn review_intent_gates_new_input_and_waits_for_preceding_key_and_scroll() {
        let mut layout = Layout::default();
        let console = layout.open_first().unwrap();
        let focus = Focus::default();
        focus.select(console);
        focus.input.set(Some(console));
        assert!(focus.accepts_input(console));
        assert!(focus
            .paste
            .push(ClipboardInput::Key(console, b"k".to_vec())));
        assert!(focus.paste.push(ClipboardInput::Scroll(
            console,
            alacritty_terminal::grid::Scroll::Delta(1),
        )));

        focus.request_review(console);
        assert!(!focus.accepts_input(console));
        assert!(focus.take_ready_review(false).is_none());
        let mut order = Vec::new();
        let drained = focus.paste.drain(|input| {
            assert!(!focus.accepts_input(console));
            order.push(match input {
                ClipboardInput::Key(id, _) if id == console => "key",
                ClipboardInput::Scroll(id, _) if id == console => "scroll",
                _ => panic!("unexpected input"),
            });
        });
        let stamp = focus
            .take_ready_review(drained)
            .expect("review on drained input");
        assert_eq!(stamp.console, console);
        assert_eq!(order, ["key", "scroll"]);
    }

    #[test]
    fn native_resize_can_reacquire_only_the_unchanged_input_owner() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, Axis::Vertical).unwrap();
        let focus = Focus::default();
        focus.select(first);
        assert!(focus.resize_input_stamp().is_none());
        focus.input.set(Some(first));
        let stamp = focus.resize_input_stamp().unwrap();
        assert_eq!(focus.clear_input(), Some(first));
        assert!(focus.can_restore_resize_input(stamp));

        focus.confirming_dialog.set(true);
        assert!(!focus.can_restore_resize_input(stamp));
        focus.confirming_dialog.set(false);
        focus.request_review(first);
        assert!(!focus.can_restore_resize_input(stamp));
        focus.review_pending.set(None);

        focus.select(second);
        focus.select(first);
        assert!(!focus.can_restore_resize_input(stamp));
        focus.input.set(Some(first));
        let current = focus.resize_input_stamp().unwrap();
        focus.set_window_active(false);
        focus.set_window_active(true);
        assert!(!focus.can_restore_resize_input(current));
    }

    #[test]
    fn restored_window_fits_logical_work_areas_and_preserves_a_valid_origin() {
        let hd = Bounds {
            x: 0,
            y: 30,
            w: 1920,
            h: 1050,
        };
        let maximum = fit_window_content((90, 90), (3440, 1440), hd, 2, 28);
        assert_eq!(
            (maximum.x, maximum.y, maximum.w, maximum.h),
            (2, 58, 1916, 1022)
        );

        let laptop = Bounds {
            x: 0,
            y: 24,
            w: 1280,
            h: 752,
        };
        let fitted = fit_window_content((30, 55), (1920, 1080), laptop, 0, 28);
        assert_eq!((fitted.x, fitted.y, fitted.w, fitted.h), (0, 52, 1280, 724));

        let tiny = Bounds {
            x: -640,
            y: 120,
            w: 640,
            h: 500,
        };
        let fitted = fit_window_content((-400, 350), (1000, 680), tiny, 2, 28);
        // Keep the content minimum and anchor the reachable title bar.
        assert_eq!(
            (fitted.x, fitted.y, fitted.w, fitted.h),
            (-638, 148, 730, 472)
        );

        let ultrawide = Bounds {
            x: -3440,
            y: 0,
            w: 3440,
            h: 1440,
        };
        let fitted = fit_window_content((-3200, 60), (1920, 1080), ultrawide, 2, 28);
        assert_eq!(
            (fitted.x, fitted.y, fitted.w, fitted.h),
            (-3200, 60, 1920, 1080)
        );
    }

    #[test]
    fn larger_font_keeps_a_readable_minimum_grid_and_compacts_the_initial_split() {
        let larger = TextSize::from_points(20).unwrap();
        let (w, h) = pane_minimum(larger);
        let grid = TerminalSize::for_text(w, h, larger);
        assert!(grid.cols >= 16 && grid.rows >= 4);
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, Axis::Vertical).unwrap();
        let bounds = Bounds {
            x: 0,
            y: 0,
            w: 2 * w - 1,
            h: 500,
        };
        let target = LaunchTarget::Existing(second);
        assert_eq!(
            initial_console_size(&layout, target, bounds, larger),
            Some(TerminalSize::for_text(bounds.w, bounds.h, larger)),
        );
        assert_ne!(
            initial_console_size(&layout, target, bounds, TextSize::DEFAULT),
            Some(TerminalSize::for_text(
                bounds.w,
                bounds.h,
                TextSize::DEFAULT
            )),
        );
    }

    #[test]
    fn directional_navigation_uses_the_minimum_clamped_projection() {
        use crate::pane_layout::Direction;
        let mut layout = Layout::default();
        let top_left = layout.open_first().unwrap();
        let (top_right, _) = layout.split(top_left, Axis::Vertical).unwrap();
        let (_, left_divider) = layout.split(top_left, Axis::Horizontal).unwrap();
        let (bottom_right, right_divider) = layout.split(top_right, Axis::Horizontal).unwrap();
        layout.split(top_right, Axis::Horizontal).unwrap();
        assert!(layout.resize(left_divider, 0.6));
        assert!(layout.resize(right_divider, 0.25));
        let bounds = Bounds {
            x: 0,
            y: 0,
            w: 2 * MIN_WIDTH,
            h: 3 * MIN_HEIGHT,
        };
        assert_eq!(
            layout.adjacent(top_left, Direction::Right),
            Some(bottom_right)
        );
        assert_eq!(
            projected_neighbor(
                &layout,
                bounds,
                top_left,
                Direction::Right,
                TextSize::DEFAULT
            ),
            Some(top_right)
        );
        let compact = Bounds {
            h: bounds.h - 1,
            ..bounds
        };
        assert_eq!(
            projected_neighbor(
                &layout,
                compact,
                top_left,
                Direction::Right,
                TextSize::DEFAULT
            ),
            Some(bottom_right)
        );
        assert!(layout.zoom(top_left));
        assert_eq!(
            projected_neighbor(
                &layout,
                bounds,
                top_left,
                Direction::Right,
                TextSize::DEFAULT
            ),
            Some(bottom_right)
        );
    }

    #[test]
    fn initial_size_matches_nested_split_projection_and_compact_mode() {
        let bounds = Bounds {
            x: 0,
            y: 0,
            w: 920,
            h: 500,
        };
        let mut layout = Layout::default();
        assert_eq!(
            initial_console_size(&layout, LaunchTarget::First, bounds, TextSize::DEFAULT),
            Some(TerminalSize::for_pane(920, 500))
        );
        let left = layout.open_first().unwrap();
        let (right, divider) = layout.split(left, Axis::Vertical).unwrap();
        assert!(layout.resize(divider, 0.6));
        assert!(layout.zoom(left));
        let target = LaunchTarget::Split {
            console: right,
            axis: Axis::Horizontal,
        };
        assert_eq!(
            initial_console_size(&layout, target, bounds, TextSize::DEFAULT),
            Some(TerminalSize::for_pane(368, 250))
        );
        let compact = Bounds { w: 300, ..bounds };
        assert_eq!(
            initial_console_size(&layout, target, compact, TextSize::DEFAULT),
            Some(TerminalSize::for_pane(300, 500))
        );
        assert_eq!(layout.zoomed(), Some(left));
        assert!(layout.close(right).is_some());
        assert_eq!(
            initial_console_size(&layout, target, bounds, TextSize::DEFAULT),
            None
        );
    }

    #[test]
    fn only_the_explicit_application_chord_opens_terminal_references() {
        assert!(references_shortcut(
            Key::F8,
            Shortcut::Ctrl | Shortcut::Shift
        ));
        assert!(!references_shortcut(Key::F8, Shortcut::None));
        assert!(!references_shortcut(Key::F8, Shortcut::Ctrl));
        assert!(!references_shortcut(
            Key::F8,
            Shortcut::Ctrl | Shortcut::Shift | Shortcut::Alt
        ));
        assert!(!references_shortcut(
            Key::F9,
            Shortcut::Ctrl | Shortcut::Shift
        ));
    }

    #[test]
    fn inspector_accessibility_handoff_blocks_input_at_callback_and_detects_a_new_owner() {
        let mut layout = Layout::default();
        let id = layout.open_first().unwrap();
        let focus = Focus::default();
        focus.select(id);
        focus.input.set(Some(id));
        let epoch = focus.ownership.begin_navigation_action();
        assert!(!focus.accepts_input(id));
        focus.select(id);
        assert_ne!(focus.ownership.epoch(), epoch);
        focus.ownership.end_navigation_action();
        assert!(focus.accepts_input(id));
    }

    #[test]
    fn launch_focus_handoff_requires_current_form_and_targets_the_launched_console() {
        let mut layout = Layout::default();
        let original = layout.open_first().unwrap();
        let (launched, _) = layout.split(original, Axis::Vertical).unwrap();
        let focus = Focus::default();
        focus.select(original);
        focus.launch.set(Some(LaunchTarget::Existing(launched)));
        let epoch = focus.ownership.epoch();
        assert!(focus.launch_focus_is_current(epoch, true));
        assert!(!focus.launch_focus_is_current(epoch, false));
        focus.set_window_active(false);
        assert!(!focus.launch_focus_is_current(epoch, true));
        focus.set_window_active(true);
        assert!(!focus.launch_focus_is_current(epoch, true));

        assert!(focus.launch_focus_is_current(focus.ownership.epoch(), true));
        focus.launch.set(None);
        focus.select(launched);
        let stamp = focus.gate_reader(launched).unwrap();
        assert!(focus.owns(stamp));
        focus.select(original);
        assert!(!focus.owns(stamp));
    }

    #[test]
    fn chooser_blocks_input_and_switching_only_targets_the_focused_console() {
        let mut layout = Layout::default();
        let a = layout.open_first().unwrap();
        let (b, _) = layout.split(a, Axis::Vertical).unwrap();
        let focus = Focus::default();
        focus.selected.set(Some(a));
        focus.input.set(Some(a));
        assert!(focus.accepts_input(a));
        assert!(!focus.accepts_input(b));

        focus.launch.set(Some(LaunchTarget::Split {
            console: a,
            axis: Axis::Vertical,
        }));
        assert!(!focus.accepts_input(a));
        assert!(!focus.accepts_input(b));
        focus.input.set(None);
        focus.launch.set(None);
        focus.selected.set(Some(b));
        assert!(!focus.accepts_input(a));
        assert!(!focus.accepts_input(b));
        focus.input.set(Some(b));
        assert!(focus.accepts_input(b));
    }

    #[test]
    fn reader_gates_input_before_dispatch_and_cannot_clear_a_new_terminal_owner() {
        let mut layout = Layout::default();
        let id = layout.open_first().unwrap();
        let focus = Focus::default();
        focus.select(id);
        focus.input.set(Some(id));

        let reader = focus.gate_reader(id).unwrap();
        assert!(
            !focus.accepts_input(id),
            "keys in the same event batch are blocked"
        );
        assert!(focus.owns(reader));
        focus.select(id);
        focus.input.set(Some(id));
        assert!(
            !focus.owns(reader),
            "queued reader focus is obsolete even on the same console"
        );
        assert!(focus.accepts_input(id));
    }

    #[test]
    fn synchronous_reader_gate_preserves_owner_for_queued_cleanup() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, Axis::Vertical).unwrap();
        let focus = Focus::default();
        focus.select(first);
        focus.input.set(Some(first));
        assert!(focus
            .paste
            .push(ClipboardInput::Key(first, b"press".to_vec())));
        assert!(focus.paste.request(first));
        assert!(focus
            .paste
            .push(ClipboardInput::Key(second, b"other console".to_vec())));

        assert!(focus.gate_reader(first).is_some());
        assert!(!focus.accepts_input(first));
        let owner = focus.clear_input().expect("held gesture's console");
        assert_eq!(owner, first);
        assert!(focus
            .paste
            .push(ClipboardInput::Release(owner, b"release".to_vec())));
        assert_eq!(focus.clear_input(), None);

        let mut entries = Vec::new();
        focus.paste.drain(|entry| match entry {
            ClipboardInput::Key(id, bytes) | ClipboardInput::Release(id, bytes) => {
                entries.push((id, bytes))
            }
            _ => panic!("stale paste was not cancelled"),
        });
        assert_eq!(
            entries,
            [
                (first, b"press".to_vec()),
                (second, b"other console".to_vec()),
                (first, b"release".to_vec()),
            ]
        );
    }

    #[test]
    fn a_console_round_trip_invalidates_queued_reader_open_and_its_selection() {
        let mut layout = Layout::default();
        let a = layout.open_first().unwrap();
        let (b, _) = layout.split(a, Axis::Vertical).unwrap();
        let focus = Focus::default();
        focus.select(a);
        let selection = focus.selection_epoch.get();
        let open = focus.gate_reader(a).unwrap();
        focus.select(b);
        assert!(focus.gate_reader(a).is_none());
        focus.select(a);
        assert_ne!(focus.selection_epoch.get(), selection);
        assert!(!focus.owns(open));
    }

    #[test]
    fn window_deactivation_invalidates_stamps_without_changing_the_console() {
        let mut layout = Layout::default();
        let id = layout.open_first().unwrap();
        let focus = Focus::default();
        focus.select(id);
        let stamp = focus.gate_reader(id).unwrap();
        focus.set_window_active(true);
        assert!(
            focus.owns(stamp),
            "widget focus transfer stays within the key window"
        );
        focus.set_window_active(false);
        assert!(focus.gate_reader(id).is_none());
        assert!(!focus.owns(stamp));
        focus.set_window_active(true);
        assert_eq!(focus.selected.get(), Some(id));
        assert!(!focus.owns(stamp));
        assert!(focus.gate_reader(id).is_some());
    }

    #[cfg(unix)]
    #[test]
    fn synthetic_roots_are_unique_and_cleanup_keeps_nonempty_data() -> io::Result<()> {
        // The build helper confines test writes to its own temporary directory.
        let base = std::env::temp_dir();
        let first = SyntheticProjects::create_in(&base)?;
        let second = SyntheticProjects::create_in(&base)?;
        assert_ne!(first.root.path, second.root.path);
        assert_eq!(fs::metadata(&first.root.path)?.mode() & 0o777, 0o700);
        let existing = first.path(ProjectId::Alpha)?.to_path_buf();
        let sentinel = existing.join("retained.txt");
        fs::write(&sentinel, "retain")?;
        assert!(
            matches!(OwnedDir::create(existing.clone()), Err(error) if error.kind() == io::ErrorKind::AlreadyExists)
        );
        let root = first.root.path.clone();
        let empty_root = second.root.path.clone();
        drop(second);
        assert!(!empty_root.exists());
        drop(first);
        assert_eq!(fs::read_to_string(&sentinel)?, "retain");
        fs::remove_file(sentinel)?;
        fs::remove_dir(existing)?;
        fs::remove_dir(root)?;
        Ok(())
    }
}
