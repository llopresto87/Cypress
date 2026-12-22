//! The notice strip above the status bar, and the commands the top bar and the
//! window-level shortcuts share.
//!
//! The reference has no toolbar row and no footer row: the top bar, the pane
//! headers and their menus, the sidebar and the Settings panel carry what those
//! rows did (see the table in `workspace/DEVELOPMENT.md`). What remains here is
//! the one thing no new element shows: a notice. The strip appears only while
//! there is a notice to read, and has no height otherwise.
use super::*;

/// Collapse or expand the sidebar (and the inspector it hosts). The command the
/// retired toolbar button and Control+Shift+F9 queued, with the same gates.
pub(super) fn toggle_inspector(focus: &Rc<Focus>, send: app::Sender<Action>) {
    if let Some(stamp) = focus.gate_side_bar() {
        send.send(Action::Inspector(stamp, None, inspector::Event::Toggle));
    }
}

/// Collapse or expand the Document inspector, whatever is selected: the top
/// bar's right-bar button and its chord. The open document, if any, stays bound
/// to its source console. `None` while the window refuses the request.
pub(super) fn right_bar_request(focus: &Focus, open: bool) -> Option<Action> {
    let event = if open {
        reader::Event::Collapse
    } else {
        reader::Event::Expand
    };
    focus
        .gate_side_bar()
        .map(|stamp| Action::Reader(stamp, None, None, event))
}

/// Switch between the dark and light interface, as the retired footer button
/// did. The top bar's theme button calls this.
pub(super) fn toggle_theme(focus: &Rc<Focus>, send: app::Sender<Action>) {
    if focus.observe_window() && focus.launch.get().is_none() {
        send.send(Action::Appearance(
            AppearanceAction::ToggleTheme,
            focus.ownership.begin_navigation_action(),
        ));
    }
}

/// The notice strip and the state the console menus read.
pub(super) struct Footer {
    /// The strip itself. It has no height while `footer_status` is empty.
    pub(super) lifecycle: Flex,
    /// The notice text, wrapped.
    pub(super) footer_status: Frame,
    pub(super) confirmation_serial: Rc<Cell<u64>>,
    pub(super) clear_target: Rc<RefCell<Option<Rc<ConsoleControlRequest>>>>,
    pub(super) resize_retry_target: Rc<RefCell<Option<Rc<ConsoleControlRequest>>>>,
    pub(super) return_live_target: Rc<RefCell<Option<Rc<ConsoleControlRequest>>>>,
    pub(super) stop_target: Rc<RefCell<Option<Rc<ConsoleControlRequest>>>>,
    pub(super) confirmation_target: Rc<RefCell<Option<Rc<ConsoleControlRequest>>>>,
    pub(super) pending_clear_history: Option<PendingClearHistory>,
    pub(super) text_size: TextSize,
}

/// Build the notice strip inside the current group.
pub(super) fn build_footer(palette: &theme::Palette) -> Footer {
    let mut lifecycle = Flex::default().row();
    lifecycle.set_frame(FrameType::FlatBox);
    lifecycle.set_color(theme::Role::Header.color());
    lifecycle.set_margins(CHROME_INSET, 3, CHROME_INSET, 3);
    lifecycle.set_pad(CHROME_GAP);
    let mut footer_status = Frame::default();
    palette.style_frame(&mut footer_status, theme::Role::Header, 12);
    footer_status.set_align(Align::Inside | Align::Left | Align::Wrap | Align::Clip);
    lifecycle.end();
    lifecycle.hide();
    Footer {
        lifecycle,
        footer_status,
        confirmation_serial: Rc::new(Cell::new(0_u64)),
        clear_target: Rc::new(RefCell::new(None)),
        resize_retry_target: Rc::new(RefCell::new(None)),
        return_live_target: Rc::new(RefCell::new(None)),
        stop_target: Rc::new(RefCell::new(None)),
        confirmation_target: Rc::new(RefCell::new(None)),
        pending_clear_history: None,
        text_size: TextSize::DEFAULT,
    }
}
