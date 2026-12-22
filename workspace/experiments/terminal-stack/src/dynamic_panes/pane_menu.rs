//! The pane header's pointer handling and its menus.
//!
//! Header clicks are handled in the pane's own event path before terminal
//! pointer routing: they are never forwarded to the terminal, never move the
//! keyboard focus off the pane, and never advance the ownership epoch (see
//! commit 2a71b22 and `top_bar.rs`). The "more" menu reaches the controls that
//! used to sit in the footer, and applies each through the same actions and the
//! same confirmations the footer buttons used.
use super::pane_header::{self, HeaderButton};
use super::*;
use super::menu_popup;

/// What the pointer is doing to the header, shared with the pane's draw closure.
#[derive(Clone)]
pub(super) struct HeaderPointer {
    pub(super) hover: Rc<Cell<Option<HeaderButton>>>,
    pub(super) pressed: Rc<Cell<Option<HeaderButton>>>,
    /// The drawn width of the title text (0 before the first draw), which
    /// separates the title from the empty bar a pane is picked up by.
    pub(super) ink: Rc<Cell<i32>>,
    /// A press on the empty bar is held: its moves and release belong to the
    /// pane drag until the button comes up.
    pub(super) grab: Rc<Cell<bool>>,
    /// The held press began on the title text: without a drag it renames.
    pub(super) rename: Rc<Cell<bool>>,
}

/// A request to show the "more" menu for one console.
#[derive(Clone, Copy)]
pub(super) struct MenuRequest {
    pub(super) console: ConsoleId,
    /// Window coordinates of the menu's top-left corner.
    pub(super) x: i32,
    pub(super) y: i32,
    /// Zoom has no header button at this width, so the menu carries it.
    pub(super) zoom_in_menu: bool,
    /// Asked for by its chord: the menu opens with an entry highlighted.
    pub(super) by_key: bool,
}

/// The availability of each per-console control for the selected console,
/// computed by the main loop from the same targets the footer buttons used.
pub(super) struct Snapshot {
    pub(super) console: ConsoleId,
    pub(super) stop: Option<Rc<ConsoleControlRequest>>,
    pub(super) start: Option<(&'static str, bool)>,
    pub(super) review: bool,
    pub(super) clear: Option<Rc<ConsoleControlRequest>>,
    pub(super) resize: Option<Rc<ConsoleControlRequest>>,
    pub(super) live: Option<Rc<ConsoleControlRequest>>,
    pub(super) zoom_in_menu: bool,
    /// "Bookmark this folder": `Some` only for a plain terminal (the entry is
    /// left out for a project console); whether it can act now.
    pub(super) bookmark: Option<bool>,
    /// The window has workspaces, so "Move to workspace…" is offered.
    pub(super) workspaces: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Choice {
    Stop,
    Start,
    Review,
    ClearHistory,
    RetryResize,
    ReturnLive,
    Rename,
    /// Bookmark the plain terminal's current folder.
    Bookmark,
    /// End the plain terminal's shell and start a new one in the same pane.
    Restart,
    Zoom,
    Minimize,
    /// Move the console to another workspace or a new one: the main loop shows
    /// the list of workspaces where the menu was.
    MoveToWorkspace,
    Close,
}

const REVIEW_LABEL: &str = "Review terminal screen";
const STOP_LABEL: &str = "Stop terminal";
const CLEAR_LABEL: &str = "Clear history…";
const RESIZE_LABEL: &str = "Retry terminal resize";
const LIVE_LABEL: &str = "Return to live output";
const RENAME_LABEL: &str = "Rename";
const BOOKMARK_LABEL: &str = "Bookmark this folder";
const RESTART_LABEL: &str = "Restart terminal";
const ZOOM_LABEL: &str = "Zoom console";
const MINIMIZE_LABEL: &str = "Minimize";
const CLOSE_LABEL: &str = "Close console";
const MOVE_WORKSPACE_LABEL: &str = "Move to workspace\u{2026}";

/// Pure: the entries and their enabled state, in menu order.
pub(super) fn entries(snapshot: &Snapshot) -> Vec<(Choice, &'static str, bool)> {
    let mut entries = Vec::new();
    if let Some((label, allowed)) = snapshot.start {
        entries.push((Choice::Start, label, allowed));
    }
    entries.push((Choice::Stop, STOP_LABEL, snapshot.stop.is_some()));
    entries.push((Choice::Review, REVIEW_LABEL, snapshot.review));
    entries.push((Choice::ClearHistory, CLEAR_LABEL, snapshot.clear.is_some()));
    entries.push((Choice::RetryResize, RESIZE_LABEL, snapshot.resize.is_some()));
    entries.push((Choice::ReturnLive, LIVE_LABEL, snapshot.live.is_some()));
    entries.push((Choice::Rename, RENAME_LABEL, true));
    if let Some(enabled) = snapshot.bookmark {
        entries.push((Choice::Bookmark, BOOKMARK_LABEL, enabled));
        // Only a plain terminal has a bookmark entry, and only it restarts in
        // place (a project console stops and starts through Stop and Start).
        entries.push((Choice::Restart, RESTART_LABEL, true));
    }
    if snapshot.zoom_in_menu {
        entries.push((Choice::Zoom, ZOOM_LABEL, true));
    }
    entries.push((Choice::Minimize, MINIMIZE_LABEL, true));
    if snapshot.workspaces {
        entries.push((Choice::MoveToWorkspace, MOVE_WORKSPACE_LABEL, true));
    }
    entries.push((Choice::Close, CLOSE_LABEL, true));
    entries
}

/// The request for opening a console's menu from the keyboard (Control+Shift+M):
/// at the "..." button's position in the pane header, where a click on it opens
/// the same menu. `frame` is the pane's window position and width.
pub(super) fn keyboard_request(
    console: ConsoleId,
    (frame_x, frame_y, frame_w): (i32, i32, i32),
    harness_width: i32,
) -> MenuRequest {
    let layout = pane_header::layout(frame_w, harness_width);
    let (x, y) = layout
        .rect_of(HeaderButton::More)
        .map_or((frame_x, frame_y), |rect| {
            (frame_x + rect.x, frame_y + rect.y + rect.h + 2)
        });
    MenuRequest {
        console,
        x,
        y,
        zoom_in_menu: layout.zoom_in_menu,
        by_key: true,
    }
}

/// Shows the menu and returns the chosen entry. Blocks in FLTK's popup loop.
pub(super) fn choose(snapshot: &Snapshot, request: &MenuRequest) -> Option<Choice> {
    let entries = entries(snapshot);
    let last = entries.len().saturating_sub(1);
    let items: Vec<menu_popup::Entry> = entries
        .iter()
        .enumerate()
        .map(|(index, (_, label, enabled))| {
            let mut entry = menu_popup::Entry::new(*label, *enabled);
            if *label == MINIMIZE_LABEL {
                // The live chord; none when the user cleared it.
                entry.hint = super::shortcuts::display(super::pane_controls::Command::Minimize)
                    .map(super::shortcuts::intern);
            }
            // A separator sets Close console apart from the controls above it.
            entry.divider_after = index + 1 == last;
            entry
        })
        .collect();
    let (x, y) = (request.x, request.y);
    let window = app::first_window().map(|window| (window.w(), window.h()));
    let picked = if request.by_key {
        menu_popup::popup_by_key(&items, x, y, MENU_MIN_WIDTH, window)
    } else {
        menu_popup::popup(&items, x, y, MENU_MIN_WIDTH, window.map(|(w, _)| w))
    }?;
    entries
        .get(picked)
        .filter(|(_, _, enabled)| *enabled)
        .map(|(choice, _, _)| *choice)
}

/// The narrowest a pane menu is drawn (wider than its "..." trigger).
const MENU_MIN_WIDTH: i32 = 190;

/// Applies a chosen entry exactly as the footer button did.
pub(super) fn apply(
    choice: Choice,
    snapshot: &Snapshot,
    focus: &Rc<Focus>,
    send: app::Sender<Action>,
) {
    let control = |request: &Option<Rc<ConsoleControlRequest>>| {
        if let Some(request) = request {
            if focus.owns(request.stamp) {
                focus.ownership.begin_navigation_action();
                send.send(Action::ApplyConsoleControl(request.kind, request.serial));
            }
        }
    };
    match choice {
        Choice::Stop => control(&snapshot.stop),
        Choice::ClearHistory => control(&snapshot.clear),
        Choice::RetryResize => control(&snapshot.resize),
        Choice::ReturnLive => control(&snapshot.live),
        Choice::Start => {
            if focus.observe_window() {
                send.send(Action::StartExisting(FocusStamp {
                    console: snapshot.console,
                    ownership_epoch: focus.ownership.epoch(),
                }));
            }
        }
        Choice::Review => focus.request_review(snapshot.console),
        Choice::Rename => PaneCommand::Rename.queue(focus, send, false),
        Choice::Bookmark => {
            if focus.observe_window() {
                send.send(Action::BookmarkTerminal(snapshot.console));
            }
        }
        Choice::Restart => {
            if focus.observe_window() {
                send.send(Action::RestartTerminal(snapshot.console));
            }
        }
        Choice::Zoom => PaneCommand::Zoom.queue(focus, send, false),
        Choice::Minimize => PaneCommand::Minimize.queue(focus, send, false),
        Choice::Close => PaneCommand::Close.queue(focus, send, false),
        // Its list needs the workspaces; the main loop shows it.
        Choice::MoveToWorkspace => {}
    }
}

/// Handles pointer events over the header's icon buttons. `None` means the
/// event is not the header's and continues down the normal pane path.
pub(super) fn header_event(
    frame: &mut Frame,
    event: Event,
    id: ConsoleId,
    focus: &Rc<Focus>,
    pointer: &HeaderPointer,
    harness_width: impl FnOnce() -> i32,
    pane_actions: app::Sender<Action>,
    workspace_actions: app::Sender<Action>,
) -> Option<bool> {
    // The usual hot paths are movement inside the grid and FLTK's
    // per-flush NoEvent. Neither needs text measurement or button layout.
    // Preserve a captured press and the transition out of a hovered button.
    let captured = pointer.grab.get() || pointer.pressed.get().is_some();
    let relevant = match event {
        Event::Push | Event::Enter | Event::Move => {
            pointer.hover.get().is_some() || app::event_y() < frame.y() + pane_header::viewport_top()
        }
        Event::Released | Event::Drag => captured,
        Event::Leave | Event::Hide | Event::Unfocus => captured || pointer.hover.get().is_some(),
        _ => false,
    };
    if !relevant {
        return None;
    }
    header_event_at(
        frame,
        event,
        (app::event_x() - frame.x(), app::event_y() - frame.y()),
        // `event_mouse_button()` transmutes FLTK's value into an enum and panics
        // when it is not 1 to 5, which it is not during a key event; the plain
        // integer is safe for every event and only `Push` reads it.
        app::event_button() == 1,
        id,
        focus,
        pointer,
        harness_width(),
        pane_actions,
        workspace_actions,
    )
}

/// `header_event` with the pointer position (relative to the frame) and the
/// left-button state given, so tests can drive it without a real pointer.
pub(super) fn header_event_at(
    frame: &mut Frame,
    event: Event,
    (ex, ey): (i32, i32),
    left_button: bool,
    id: ConsoleId,
    focus: &Rc<Focus>,
    pointer: &HeaderPointer,
    harness_width: i32,
    pane_actions: app::Sender<Action>,
    workspace_actions: app::Sender<Action>,
) -> Option<bool> {
    let layout = pane_header::layout(frame.w(), harness_width);
    let over = layout.button_at(ex, ey);
    let spot = pane_header::spot(&layout, frame.w(), pointer.ink.get(), ex, ey);
    let window_at = (frame.x() + ex, frame.y() + ey);
    let set_hover = |frame: &mut Frame, next: Option<HeaderButton>| {
        if pointer.hover.get() != next {
            pointer.hover.set(next);
            frame.redraw();
            // One tooltip area per button, so moving between neighbours shows
            // the new button's text at once and never the previous one's.
            match next.and_then(|button| layout.rect_of(button).map(|rect| (button, rect))) {
                Some((button, rect)) => fltk::misc::Tooltip::enter_area(
                    frame,
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    button.tooltip(),
                ),
                None => fltk::misc::Tooltip::enter_area(frame, 0, 0, 1, 1, c""),
            }
        }
    };
    match event {
        // A press on the title or the empty bar selects the pane and may become
        // a drag that carries it. It never reaches the terminal. A press on the
        // title that ends without a drag is a click: it starts renaming, through
        // the same gates as the other pane commands.
        Event::Push
            if left_button
                && matches!(spot, pane_header::Spot::Title | pane_header::Spot::Handle) =>
        {
            if !(focus.observe_window()
                && focus.launch.get().is_none()
                && !focus.confirming_dialog.get()
                && !focus.review_blocks_input.get())
                || !focus_pane(frame, id, focus, true)
            {
                return Some(false);
            }
            focus.pane_drag.press(id, window_at);
            pointer.grab.set(true);
            pointer.rename.set(spot == pane_header::Spot::Title);
            Some(true)
        }
        Event::Drag if pointer.grab.get() => {
            if let pane_drag::Motion::Begin(console) = focus.pane_drag.motion(window_at) {
                workspace_actions.send(Action::PaneDragBegin(console, window_at));
            }
            Some(true)
        }
        Event::Released if pointer.grab.get() => {
            pointer.grab.set(false);
            let rename = pointer.rename.replace(false);
            match focus.pane_drag.release() {
                pane_drag::Release::Move(console, target) => {
                    PaneCommand::MoveTo(console, target).queue(focus, pane_actions, false);
                }
                pane_drag::Release::Click if rename => {
                    PaneCommand::Rename.queue(focus, pane_actions, false);
                }
                _ => {}
            }
            Some(true)
        }
        Event::Push if left_button => {
            let button = over?;
            if !focus_pane(frame, id, focus, true) {
                return Some(false);
            }
            pointer.pressed.set(Some(button));
            set_hover(frame, Some(button));
            frame.redraw();
            Some(true)
        }
        Event::Drag if pointer.pressed.get().is_some() => {
            set_hover(frame, over);
            Some(true)
        }
        Event::Released if pointer.pressed.get().is_some() => {
            let pressed = pointer.pressed.replace(None);
            frame.redraw();
            let button = pressed.filter(|button| over == Some(*button))?;
            activate(
                frame,
                button,
                &layout,
                id,
                focus,
                pane_actions,
                workspace_actions,
            );
            Some(true)
        }
        Event::Move | Event::Enter => {
            set_hover(frame, over);
            None
        }
        Event::Leave | Event::Hide | Event::Unfocus => {
            if event == Event::Hide && pointer.grab.replace(false) {
                focus.pane_drag.cancel();
            }
            pointer.pressed.set(None);
            set_hover(frame, None);
            None
        }
        _ => None,
    }
}

fn activate(
    frame: &mut Frame,
    button: HeaderButton,
    layout: &pane_header::HeaderLayout,
    id: ConsoleId,
    focus: &Rc<Focus>,
    pane_actions: app::Sender<Action>,
    workspace_actions: app::Sender<Action>,
) {
    let anchor = layout
        .rect_of(button)
        .map_or((frame.x(), frame.y()), |rect| {
            (frame.x() + rect.x, frame.y() + rect.y + rect.h + 2)
        });
    match button {
        HeaderButton::Zoom => PaneCommand::Zoom.queue(focus, pane_actions, false),
        HeaderButton::Minimize => PaneCommand::Minimize.queue(focus, pane_actions, false),
        HeaderButton::Close => PaneCommand::Close.queue(focus, pane_actions, false),
        // The layout menu (split, move, swap) is built by the main loop, which
        // knows the other panes' titles.
        HeaderButton::Split => {
            if focus.observe_window() && focus.launch.get().is_none() {
                workspace_actions.send(Action::LayoutMenu(MenuRequest {
                    console: id,
                    x: anchor.0,
                    y: anchor.1,
                    zoom_in_menu: false,
                    by_key: false,
                }));
            }
        }
        HeaderButton::More => {
            if focus.observe_window() && focus.launch.get().is_none() {
                workspace_actions.send(Action::PaneMenu(MenuRequest {
                    console: id,
                    x: anchor.0,
                    y: anchor.1,
                    zoom_in_menu: layout.zoom_in_menu,
                    by_key: false,
                }));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn console() -> ConsoleId {
        crate::pane_layout::Layout::default()
            .open_first()
            .expect("a first console")
    }

    fn snapshot(stop: bool, start: Option<(&'static str, bool)>) -> Snapshot {
        let request = |kind| {
            Rc::new(ConsoleControlRequest {
                kind,
                serial: 1,
                stamp: FocusStamp {
                    console: console(),
                    ownership_epoch: 0,
                },
                session: std::rc::Weak::new(),
            })
        };
        Snapshot {
            console: console(),
            stop: stop.then(|| request(ConsoleControl::Stop)),
            start,
            review: true,
            clear: None,
            resize: None,
            live: None,
            zoom_in_menu: false,
            bookmark: None,
            workspaces: true,
        }
    }

    #[test]
    fn move_to_workspace_sits_before_close_only_in_a_window_with_workspaces() {
        let all = entries(&snapshot(true, None));
        let at = |choice| all.iter().position(|e| e.0 == choice);
        assert_eq!(at(Choice::MoveToWorkspace).map(|i| i + 1), at(Choice::Close));
        let mut fixture = snapshot(true, None);
        fixture.workspaces = false;
        assert!(!entries(&fixture).iter().any(|e| e.0 == Choice::MoveToWorkspace));
    }

    #[test]
    fn every_footer_control_has_a_menu_entry() {
        let all = entries(&snapshot(true, Some(("Start console", true))));
        let choices: Vec<Choice> = all.iter().map(|(choice, _, _)| *choice).collect();
        for needed in [
            Choice::Start,
            Choice::Stop,
            Choice::Review,
            Choice::ClearHistory,
            Choice::RetryResize,
            Choice::ReturnLive,
            Choice::Close,
        ] {
            assert!(choices.contains(&needed), "{needed:?} is missing from the menu");
        }
    }

    #[test]
    fn enabled_state_follows_the_footer_rules() {
        let running = entries(&snapshot(true, None));
        let enabled = |entries: &[(Choice, &str, bool)], choice| {
            entries.iter().find(|e| e.0 == choice).map(|e| e.2)
        };
        assert_eq!(enabled(&running, Choice::Stop), Some(true));
        assert_eq!(enabled(&running, Choice::Start), None, "start only when startable");
        assert_eq!(enabled(&running, Choice::ClearHistory), Some(false));
        let stopped = entries(&snapshot(false, Some(("Start console", false))));
        assert_eq!(enabled(&stopped, Choice::Stop), Some(false));
        assert_eq!(enabled(&stopped, Choice::Start), Some(false));
        assert_eq!(enabled(&stopped, Choice::Close), Some(true));
    }

    /// The keyboard opens the menu where the "..." button is, inside the pane and
    /// below its header, and a narrow pane (no room for Zoom) asks for Zoom in the
    /// menu exactly as the click does.
    #[test]
    fn the_keyboard_menu_opens_at_the_more_button() {
        let id = console();
        let wide = keyboard_request(id, (300, 120, 800), 70);
        let more = pane_header::layout(800, 70).rect_of(HeaderButton::More).unwrap();
        assert_eq!((wide.x, wide.y), (300 + more.x, 120 + more.y + more.h + 2));
        assert!(wide.x > 300 && wide.x < 300 + 800, "inside the pane");
        assert!(wide.y > 120, "below the pane's top edge");
        assert_eq!(wide.console, id);
        assert!(!wide.zoom_in_menu, "a wide pane has the Zoom button");
        let narrow = keyboard_request(id, (0, 0, 190), 0);
        assert!(narrow.zoom_in_menu, "a narrow pane carries Zoom in the menu");
    }

    /// A restored or stopped pane has no session, so its menu is the only place a
    /// console can be started or retried. Choosing Start requests the start for
    /// exactly that console.
    #[test]
    fn a_stopped_panes_menu_offers_start_and_requests_it() {
        for label in ["Start console", "Retry console"] {
            let snapshot = snapshot(false, Some((label, true)));
            let all = entries(&snapshot);
            let start = all.iter().find(|entry| entry.0 == Choice::Start);
            assert_eq!(
                start.map(|entry| (entry.1, entry.2)),
                Some((label, true)),
                "{label} is offered and enabled"
            );
            let focus = Rc::new(Focus::default());
            let (send, receive) = app::channel::<Action>();
            apply(Choice::Start, &snapshot, &focus, send);
            match receive.recv() {
                Some(Action::StartExisting(stamp)) => assert_eq!(stamp.console, snapshot.console),
                other => panic!("Start sent {}", other.is_some()),
            }
        }
    }

    /// Every state-dependent entry follows the stopped, exited and failed rules:
    /// a stopped pane can start and close but not stop; a pane that cannot start
    /// (its project folder is gone) shows Start disabled, not missing.
    #[test]
    fn stopped_and_failed_panes_get_the_right_entries() {
        let enabled = |entries: &[(Choice, &str, bool)], choice| {
            entries.iter().find(|e| e.0 == choice).map(|e| e.2)
        };
        let stopped = entries(&snapshot(false, Some(("Start console", true))));
        assert_eq!(enabled(&stopped, Choice::Start), Some(true));
        assert_eq!(enabled(&stopped, Choice::Stop), Some(false));
        assert_eq!(enabled(&stopped, Choice::Close), Some(true));
        let failed = entries(&snapshot(false, Some(("Retry console", true))));
        assert_eq!(enabled(&failed, Choice::Start), Some(true));
        let unavailable = entries(&snapshot(false, Some(("Start console", false))));
        assert_eq!(enabled(&unavailable, Choice::Start), Some(false));
        assert_eq!(enabled(&unavailable, Choice::Close), Some(true));
    }

    /// Clicking the header's icon buttons must never move the keyboard focus off
    /// the pane, change who owns the window, or cancel a launch in progress (the
    /// failure fixed in the launch-focus change), and each must send the action
    /// its footer counterpart sent. Needs a display, so the work runs in a child
    /// copy of this test executable (FLTK cannot be shared between display tests).
    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn header_buttons_keep_focus_and_ownership_and_send_the_right_actions() {
        const CHILD: &str = "CYPRESS_PANE_HEADER_CHILD";
        const NAME: &str = "dynamic_panes::pane_menu::tests::header_buttons_keep_focus_and_ownership_and_send_the_right_actions";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args(["--ignored", "--exact", NAME, "--nocapture", "--test-threads=1"])
                .env(CHILD, "1")
                .output()
                .expect("run the header child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "header child failed:\n{log}");
            assert!(log.contains("pane-header-ok"), "header child did not finish:\n{log}");
            return;
        }
        let _app = app::App::default();
        let mut window = fltk::window::Window::new(0, 0, 640, 360, "Pane header");
        let mut field = fltk::input::Input::new(10, 310, 200, 24, None);
        let mut frame = Frame::new(0, 0, 600, 280, None);
        // The real pane frame accepts keyboard focus like this.
        frame.handle(|_, event| matches!(event, Event::Focus | Event::Unfocus));
        window.end();
        window.show();
        for _ in 0..10 {
            let _ = app::wait_for(0.02);
        }
        let focus = Rc::new(Focus::default());
        focus.attach_window(&window);
        let id = console();
        let pointer = HeaderPointer {
            hover: Rc::new(Cell::new(None)),
            pressed: Rc::new(Cell::new(None)),
            ink: Rc::new(Cell::new(0)),
            grab: Rc::default(),
            rename: Rc::default(),
        };
        let (send, receive) = app::channel::<Action>();
        field.take_focus().expect("the field takes focus");
        assert!(focus.observe_window());
        let mut epoch_now = focus.ownership.epoch();
        let at = |frame: &Frame, button| {
            let rect = pane_header::layout(frame.w(), 0)
                .rect_of(button)
                .expect("the button exists at this width");
            (rect.x + rect.w / 2, rect.y + rect.h / 2)
        };
        let send_event = |frame: &mut Frame, event, position| {
            header_event_at(frame, event, position, true, id, &focus, &pointer, 0, send, send)
        };
        // A full click on each button.
        for (button, check) in [
            (HeaderButton::Zoom, 0),
            (HeaderButton::Close, 1),
            (HeaderButton::More, 2),
        ] {
            let position = at(&frame, button);
            assert_eq!(send_event(&mut frame, Event::Push, position), Some(true));
            assert_eq!(pointer.pressed.get(), Some(button));
            assert_eq!(
                app::focus().map(|w| w.as_widget_ptr()),
                Some(frame.as_widget_ptr()),
                "a header click leaves the keyboard focus on the pane itself"
            );
            assert_eq!(send_event(&mut frame, Event::Released, position), Some(true));
            assert_eq!(pointer.pressed.get(), None);
            match (check, receive.recv()) {
                (0, Some(Action::PaneCommand(PaneCommand::Zoom, _, false))) => {}
                (1, Some(Action::PaneCommand(PaneCommand::Close, _, false))) => {}
                (2, Some(Action::PaneMenu(request))) => {
                    assert_eq!(request.console, id);
                    assert!(!request.zoom_in_menu, "zoom has a button at this width");
                }
                (_, other) => panic!("button {button:?} sent {}", other.is_some()),
            }
            assert!(receive.recv().is_none(), "one click sends exactly one action");
            // The click selects its pane exactly as a click on the terminal does
            // (`Focus::select` advances the epoch once), and nothing else moves it.
            epoch_now += 1;
            assert_eq!(
                focus.ownership.epoch(),
                epoch_now,
                "one header click advances the epoch once, by selecting its pane"
            );
            assert!(focus.observe_window(), "the window stays active");
            assert_eq!(focus.selected.get(), Some(id), "the clicked pane is selected");
        }
        // Press one button, release over another: nothing is sent.
        let close = at(&frame, HeaderButton::Close);
        let zoom = at(&frame, HeaderButton::Zoom);
        assert_eq!(send_event(&mut frame, Event::Push, close), Some(true));
        epoch_now += 1;
        let _ = send_event(&mut frame, Event::Released, zoom);
        assert!(receive.recv().is_none(), "a drag off the button cancels the click");
        // A press on the header outside any button is not the header's event.
        assert_eq!(send_event(&mut frame, Event::Push, (60, 100)), None);
        // Narrow: Zoom has no button and the menu carries it.
        frame.resize(0, 0, 200, 280);
        assert!(pane_header::layout(200, 0).rect_of(HeaderButton::Zoom).is_none());
        let more = at(&frame, HeaderButton::More);
        let _ = send_event(&mut frame, Event::Push, more);
        let _ = send_event(&mut frame, Event::Released, more);
        match receive.recv() {
            Some(Action::PaneMenu(request)) => {
                assert!(request.zoom_in_menu, "a narrow header moves Zoom into the menu")
            }
            _ => panic!("the narrow More click sent no menu request"),
        }
        epoch_now += 1;
        assert_eq!(focus.ownership.epoch(), epoch_now);
        // A launch in progress is never disturbed: header clicks do nothing.
        focus.launch.set(Some(LaunchTarget::Existing(id)));
        let before = focus.ownership.epoch();
        let position = at(&frame, HeaderButton::More);
        assert_eq!(send_event(&mut frame, Event::Push, position), Some(false));
        assert_eq!(focus.ownership.epoch(), before, "a click during a launch moves nothing");
        assert!(focus.launch.get().is_some(), "and does not cancel the launch");
        assert!(receive.recv().is_none());
        window.hide();
        eprintln!("pane-header-ok");
    }

    #[test]
    fn zoom_appears_in_the_menu_only_when_it_has_no_button() {
        let mut narrow = snapshot(true, None);
        narrow.zoom_in_menu = true;
        assert!(entries(&narrow).iter().any(|e| e.0 == Choice::Zoom));
        assert!(!entries(&snapshot(true, None)).iter().any(|e| e.0 == Choice::Zoom));
    }

    #[test]
    fn bookmark_this_folder_is_offered_for_a_plain_terminal_only() {
        assert!(!entries(&snapshot(true, None)).iter().any(|e| e.0 == Choice::Bookmark));
        let mut plain = snapshot(true, None);
        plain.bookmark = Some(true);
        let all = entries(&plain);
        let at = |choice| all.iter().position(|e| e.0 == choice).unwrap();
        assert!(at(Choice::Rename) < at(Choice::Bookmark) && at(Choice::Bookmark) < at(Choice::Close));
        assert!(all.iter().any(|e| e.0 == Choice::Bookmark && e.1 == "Bookmark this folder" && e.2));
        plain.bookmark = Some(false);
        assert!(entries(&plain).iter().any(|e| e.0 == Choice::Bookmark && !e.2));
    }

    #[test]
    fn minimize_is_always_in_the_menu_before_close_with_its_chord() {
        let all = entries(&snapshot(true, None));
        let at = |choice| all.iter().position(|e| e.0 == choice).unwrap();
        assert!(at(Choice::Minimize) < at(Choice::Close));
        assert!(all.iter().any(|e| e.0 == Choice::Minimize && e.2));
        assert_eq!(
            super::super::shortcuts::display(super::super::pane_controls::Command::Minimize)
                .as_deref(),
            Some("Ctrl+Shift+D"),
            "the menu's hint is the live chord, Ctrl+Shift+D by default"
        );
    }

    #[test]
    fn labels_are_unique_so_a_popup_label_identifies_one_entry() {
        let all = entries(&{
            let mut s = snapshot(true, Some(("Start console", true)));
            s.zoom_in_menu = true;
            s
        });
        let mut seen = std::collections::HashSet::new();
        for (_, label, _) in all {
            assert!(seen.insert(label), "duplicate label {label}");
        }
    }
}
