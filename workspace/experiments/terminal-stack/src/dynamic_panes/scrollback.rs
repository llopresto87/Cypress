use crate::theme::{self, Role};
use alacritty_terminal::{
    event::EventListener,
    grid::Dimensions,
    index::{Line, Side},
    selection::{Selection, SelectionType},
    term::{Config, Term, TermMode},
    vte::ansi::{ClearMode, Handler},
};
use fltk::{enums::FrameType, menu::MenuButton, prelude::*};

pub(super) const CLEAR_QUESTION: &str =
    "Clear saved history for this console? The current screen stays.";
pub(super) const CLEAR_LABEL: &str = "Clear history";
pub(super) const KEEP_LABEL: &str = "Keep history";
const CLEAR_ITEM: &str = "Clear selected console history…";
const RETRY_RESIZE_ITEM: &str = "Retry selected terminal resize";
const RETURN_LIVE_ITEM: &str = "Return selected terminal to live output";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Limit(u16);

impl Limit {
    pub(crate) const DEFAULT: Self = Self(1000);
    const PRESETS: [Self; 5] = [Self(0), Self(250), Self(500), Self::DEFAULT, Self(2000)];

    pub(crate) fn from_lines(lines: u64) -> Option<Self> {
        Self::PRESETS
            .into_iter()
            .find(|limit| u64::from(limit.0) == lines)
    }

    pub(crate) fn lines(self) -> usize {
        usize::from(self.0)
    }

    /// Every supported limit, in the order the Settings dropdown lists them.
    pub(crate) fn presets() -> [Self; 5] {
        Self::PRESETS
    }

    pub(crate) fn label(self) -> &'static str {
        match self.0 {
            0 => "Off",
            250 => "250",
            500 => "500",
            1000 => "1,000",
            2000 => "2,000",
            _ => unreachable!("only supported scrollback limits are constructed"),
        }
    }
}

pub(crate) fn trims_active_history<T>(term: &Term<T>, limit: Limit) -> bool {
    !term.mode().contains(TermMode::ALT_SCREEN) && term.grid().history_size() > limit.lines()
}

pub(crate) fn apply<T: EventListener>(
    term: &mut Term<T>,
    config: &mut Config,
    limit: Limit,
) -> bool {
    if config.scrolling_history == limit.lines() {
        return false;
    }
    if trims_active_history(term, limit) {
        trim_selection(term, Line(-(limit.lines() as i32)));
    }
    config.scrolling_history = limit.lines();
    term.set_options(config.clone());
    true
}

fn trim_selection<T>(term: &mut Term<T>, oldest_surviving: Line) {
    if let Some(selection) = &term.selection {
        let reaches_removed_row = selection.intersects_range(..oldest_surviving);
        let range = selection.to_range(term);
        term.selection = match range {
            Some(range) if range.start.line < oldest_surviving => None,
            Some(range) if reaches_removed_row && selection.ty == SelectionType::Simple => {
                // A right-edge anchor can precede the first selected row.
                let mut rebased = Selection::new(SelectionType::Simple, range.start, Side::Left);
                rebased.update(range.end, Side::Right);
                Some(rebased)
            }
            _ if reaches_removed_row => None,
            _ => term.selection.take(),
        };
    }
}

pub(crate) fn can_clear<T>(term: &Term<T>) -> bool {
    trims_active_history(term, Limit(0))
}

pub(crate) fn clear<T: EventListener>(term: &mut Term<T>) -> bool {
    if !can_clear(term) {
        return false;
    }
    trim_selection(term, Line(0));
    term.clear_screen(ClearMode::Saved);
    true
}

pub(super) fn configure(menu: &mut MenuButton, current: Limit) {
    menu.clear();
    for limit in Limit::PRESETS {
        let amount = if limit.lines() == 0 {
            "Off".to_owned()
        } else {
            format!("{} lines per console", limit.label())
        };
        let label = if limit == current {
            format!("{amount} · current")
        } else if limit.lines() < current.lines() {
            format!("{amount} · discards older history")
        } else {
            amount
        };
        menu.add_choice(&label);
    }
    menu.add_choice(CLEAR_ITEM);
    menu.add_choice(RETRY_RESIZE_ITEM);
    menu.add_choice(RETURN_LIVE_ITEM);
    menu.set_label(&format!("Scrollback: {}", current.label()));
    menu.set_tooltip(
        "Scrollback preferences and terminal recovery. Lowering the history limit discards older history.",
    );
    menu.redraw();
}

pub(super) fn clear_item_selected(menu: &MenuButton) -> bool {
    menu.value() == Limit::PRESETS.len() as i32
}

pub(super) fn retry_resize_selected(menu: &MenuButton) -> bool {
    menu.value() == Limit::PRESETS.len() as i32 + 1
}

pub(super) fn return_live_selected(menu: &MenuButton) -> bool {
    menu.value() == Limit::PRESETS.len() as i32 + 2
}

pub(super) fn enable_return_live(menu: &MenuButton, enabled: bool) {
    set_item_active(menu, Limit::PRESETS.len() as i32 + 2, enabled);
}

pub(super) fn enable_retry_resize(menu: &MenuButton, enabled: bool) {
    set_item_active(menu, Limit::PRESETS.len() as i32 + 1, enabled);
}

pub(super) fn enable_clear_item(menu: &MenuButton, enabled: bool) {
    set_item_active(menu, Limit::PRESETS.len() as i32, enabled);
}

fn set_item_active(menu: &MenuButton, index: i32, enabled: bool) {
    if let Some(mut item) = menu.at(index) {
        if enabled {
            item.activate();
        } else {
            item.deactivate();
        }
    }
}

pub(super) fn return_live_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use std::{
        sync::mpsc,
        time::{Duration, Instant},
    };

    let window = fltk::window::Window::new(0, 0, 730, 150, "Terminal scrollback");
    let mut menu = MenuButton::new(12, 12, 142, 30, "");
    let mut status = fltk::frame::Frame::new(12, 72, 706, 28, "");
    configure(&mut menu, Limit::DEFAULT);
    window.end();
    menu.set_value(Limit::PRESETS.len() as i32 + 2);
    assert!(return_live_selected(&menu));
    enable_return_live(&menu, true);
    assert!(menu.at(menu.value()).unwrap().active());
    assert!(!window.shown());

    let mut command = portable_pty::CommandBuilder::new("/bin/sh");
    command.args([
        "-c",
        "i=0; while [ \"$i\" -lt 60 ]; do printf 'HISTORY\\r\\n'; i=$((i + 1)); done; printf 'LIVE_SCREEN\\r\\n'; IFS= read -r line; printf 'STILL_RUNNING:%s\\r\\n' \"$line\"",
    ]);
    let mut session = crate::Session::open_command(command)?;
    let wait_for = |session: &mut crate::Session, marker: &str| {
        let deadline = Instant::now() + Duration::from_secs(3);
        while !session.rows().join("").contains(marker) {
            if Instant::now() >= deadline {
                return Err("Scrollback fixture did not receive expected PTY output");
            }
            session.receive();
            std::thread::sleep(Duration::from_millis(1));
        }
        Ok(())
    };
    wait_for(&mut session, "LIVE_SCREEN")?;
    assert!(session.scrollback(crate::Scroll::Top));
    status.set_label(&session.status_label());
    assert!(status.label().contains("rows above live"));
    let history = session.term.grid().history_size();
    assert!(session.can_return_live());

    let (writer, pending_writes) = mpsc::sync_channel(1);
    let original_writer = session.writer.replace(writer);
    let input = crate::ClipboardPaste::<u64>::default();
    assert!(input.push(crate::ClipboardInput::Scroll(1, crate::Scroll::Delta(-1))));
    assert!(!input.scroll_viewport(1, &mut session, crate::Scroll::Bottom));
    assert!(input.drain(|action| {
        let crate::ClipboardInput::Scroll(1, scroll) = action else {
            panic!("unexpected viewport operation");
        };
        assert!(session.scrollback(scroll));
        if matches!(scroll, crate::Scroll::Delta(_)) {
            assert!(session.can_return_live());
        }
    }));
    assert!(!session.can_return_live());
    assert!(!session.status_label().contains("above live"));
    assert_eq!(session.term.grid().history_size(), history);
    assert!(matches!(
        pending_writes.try_recv(),
        Err(mpsc::TryRecvError::Empty)
    ));
    assert!(session
        .scrollback_key(fltk::enums::Key::Home, fltk::enums::Shortcut::Shift)
        .is_none());
    assert!(session
        .scrollback_key(fltk::enums::Key::End, fltk::enums::Shortcut::Shift)
        .is_none());
    session.writer = original_writer;
    session.write(b"fixture\n")?;
    wait_for(&mut session, "STILL_RUNNING:fixture")?;
    Ok(())
}

pub(super) fn resize_recovery_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use std::time::{Duration, Instant};

    let window = fltk::window::Window::new(0, 0, 730, 150, "Terminal resize recovery");
    let mut menu = MenuButton::new(12, 12, 142, 30, "");
    let mut status = fltk::frame::Frame::new(12, 72, 706, 28, "");
    configure(&mut menu, Limit::DEFAULT);
    window.end();
    menu.set_value(Limit::PRESETS.len() as i32 + 1);
    assert!(retry_resize_selected(&menu));
    enable_retry_resize(&menu, false);
    assert!(!menu.at(menu.value()).unwrap().active());
    enable_retry_resize(&menu, true);
    assert!(menu.at(menu.value()).unwrap().active());
    assert!(!window.shown());

    let mut command = portable_pty::CommandBuilder::new("/bin/sh");
    command.args([
        "-c",
        "printf 'BEFORE_RESIZE\\r\\n'; IFS= read -r line; printf 'CURRENT_SIZE '; /bin/stty size",
    ]);
    let mut session = crate::Session::open_command(command)?;
    let wait_for = |session: &mut crate::Session, marker: &str| {
        let deadline = Instant::now() + Duration::from_secs(3);
        while !session.rows().join("").contains(marker) {
            if Instant::now() >= deadline {
                return Err("Resize recovery fixture did not receive expected PTY output");
            }
            session.receive();
            std::thread::sleep(Duration::from_millis(1));
        }
        Ok(())
    };
    wait_for(&mut session, "BEFORE_RESIZE")?;
    let actual = session.geometry.actual;
    let requested = crate::terminal_geometry::TerminalSize::new(100, 30);
    let mut attempt_at = Instant::now();
    loop {
        assert!(session.geometry.update(requested, attempt_at, |_| Err(
            "fixture ioctl failure".into()
        )));
        assert_eq!(session.geometry.actual, actual);
        if let Some(next) = session.geometry.retry_at {
            attempt_at = next;
        } else {
            break;
        }
    }
    status.set_label(&session.status_label());
    assert!(status.label().contains("100×30"));
    assert!(status.label().contains("Using 80×24"));
    assert!(session.can_retry_resize());
    assert!(session.retry_resize());
    assert!(!session.retry_resize());
    assert_eq!(session.geometry.actual, actual);
    assert!(session.resize(requested));
    assert_eq!(session.geometry.actual, requested);
    assert!(session.geometry.error.is_none());
    assert!(session.rows().join("").contains("BEFORE_RESIZE"));
    session.write(b"fixture\n")?;
    wait_for(&mut session, "CURRENT_SIZE 30 100")?;
    Ok(())
}

pub(super) fn clear_history_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use std::time::{Duration, Instant};

    let window = fltk::window::Window::new(0, 0, 730, 150, "Clear scrollback");
    let mut menu = MenuButton::new(12, 12, 142, 30, "");
    configure(&mut menu, Limit::DEFAULT);
    let mut confirmation = super::stop_terminal::Confirmation::new();
    confirmation.configure(true);
    window.end();
    menu.set_value(Limit::PRESETS.len() as i32);
    assert!(clear_item_selected(&menu));
    assert_eq!(confirmation.question.label(), CLEAR_QUESTION);
    assert_eq!(confirmation.keep.label(), KEEP_LABEL);
    assert_eq!(confirmation.stop.label(), CLEAR_LABEL);
    assert!(!window.shown());

    let mut command = portable_pty::CommandBuilder::new("/bin/sh");
    command.args([
        "-c",
        r#"
        i=0
        while [ "$i" -lt 60 ]; do printf 'OLD_HISTORY\r\n'; i=$((i + 1)); done
        printf 'CURRENT_SCREEN\r\n'
        IFS= read -r answer
        printf 'STILL_RUNNING:%s\r\n' "$answer"
        "#,
    ]);
    let mut session = crate::Session::open_command(command)?;
    let wait_for = |session: &mut crate::Session, marker: &str| {
        let deadline = Instant::now() + Duration::from_secs(3);
        while !session.rows().join("").contains(marker) {
            if Instant::now() >= deadline {
                return Err("Clear history fixture did not receive expected PTY output");
            }
            session.receive();
            std::thread::sleep(Duration::from_millis(1));
        }
        Ok(())
    };
    wait_for(&mut session, "CURRENT_SCREEN")?;
    assert!(session.term.grid().history_size() > 0);
    let screen = session.rows();
    let config = Config::default();
    let size = crate::TermSize::new(12, 4);
    let mut peer = Term::new(config, &size, crate::EventSink::default());
    let mut parser = crate::session_processor();
    parser.advance(&mut peer, &b"peer line\r\n".repeat(12));
    let peer_history = peer.grid().history_size();
    assert!(peer_history > 0);

    session
        .parser
        .advance(&mut session.term, b"\x1b[?1049hALTERNATE");
    assert!(!session.clear_scrollback());
    session.parser.advance(&mut session.term, b"\x1b[?1049l");
    let current_anchor =
        alacritty_terminal::index::Point::new(Line(0), alacritty_terminal::index::Column(0));
    session.term.selection = Some(Selection::new(
        SelectionType::Simple,
        current_anchor,
        Side::Left,
    ));
    session
        .term
        .scroll_display(alacritty_terminal::grid::Scroll::Top);
    assert!(session.term.grid().display_offset() > 0);
    assert!(session.clear_scrollback());
    assert_eq!(session.term.grid().history_size(), 0);
    assert_eq!(session.term.grid().display_offset(), 0);
    assert_eq!(session.rows(), screen);
    assert!(session.term.selection.is_some());
    assert_eq!(peer.grid().history_size(), peer_history);
    let history_anchor =
        alacritty_terminal::index::Point::new(Line(-1), alacritty_terminal::index::Column(0));
    peer.selection = Some(Selection::new(
        SelectionType::Simple,
        history_anchor,
        Side::Left,
    ));
    assert!(clear(&mut peer));
    assert!(peer.selection.is_none());
    session.write(b"fixture\n")?;
    wait_for(&mut session, "STILL_RUNNING:fixture")?;

    use super::{ConsoleControlRequest, Focus, FocusStamp};
    use std::{cell::RefCell, rc::Rc};
    let session = Rc::new(RefCell::new(session));
    let mut layout = crate::pane_layout::Layout::default();
    let id = layout.open_first().unwrap();
    let other = layout
        .split(id, crate::pane_layout::Axis::Vertical)
        .unwrap()
        .0;
    let focus = Focus::default();
    focus.select(id);
    let request = ConsoleControlRequest {
        kind: super::ConsoleControl::ClearHistory,
        serial: 1,
        stamp: FocusStamp {
            console: id,
            ownership_epoch: focus.ownership.epoch(),
        },
        session: Rc::downgrade(&session),
    };
    assert!(request.can_return_focus(&focus, Some(&session), true));
    assert!(!request.can_return_focus(&focus, Some(&session), false));
    assert!(!request.can_return_focus(&focus, None, true));
    focus.ownership.begin_navigation_action();
    assert!(!request.can_return_focus(&focus, Some(&session), true));
    focus.ownership.end_navigation_action();
    focus.select(other);
    focus.select(id);
    assert!(!request.can_return_focus(&focus, Some(&session), true));
    Ok(())
}

pub(super) fn selected(menu: &MenuButton) -> Option<Limit> {
    Limit::PRESETS
        .get(usize::try_from(menu.value()).ok()?)
        .copied()
}

pub(super) fn style(menu: &mut MenuButton) {
    menu.set_frame(FrameType::FlatBox);
    menu.set_color(Role::Button.color());
    menu.set_selection_color(Role::ButtonPressed.color());
    menu.set_label_color(Role::Text.color());
    menu.set_text_color(Role::Text.color());
    menu.set_label_font(theme::UI_FONT);
    menu.set_text_font(theme::UI_FONT);
    menu.set_label_size(12);
    menu.set_text_size(13);
}

#[cfg(test)]
mod tests {
    use super::*;
    use alacritty_terminal::{
        grid::Scroll,
        index::{Column, Line, Point, Side},
        selection::{Selection, SelectionType},
        term::Osc52,
    };

    #[test]
    fn lowering_clamps_primary_view_and_clears_trimmed_selection() {
        let config = Config {
            scrolling_history: Limit::DEFAULT.lines(),
            osc52: Osc52::Disabled,
            kitty_keyboard: true,
            semantic_escape_chars: "#".into(),
            ..Config::default()
        };
        let mut current = config.clone();
        let size = crate::TermSize::new(12, 4);
        let mut term = Term::new(config.clone(), &size, crate::EventSink::default());
        let mut other = Term::new(config, &size, crate::EventSink::default());
        let mut parser = crate::session_processor();
        let text = b"old line\r\n".repeat(300);
        parser.advance(&mut term, &text);
        parser.advance(&mut other, &text);
        let old_history = term.grid().history_size();
        term.scroll_display(Scroll::Top);
        term.selection = Some(Selection::new(
            SelectionType::Simple,
            Point::new(Line(-(old_history as i32)), Column(0)),
            Side::Left,
        ));
        let limit = Limit::from_lines(250).unwrap();

        assert!(apply(&mut term, &mut current, limit));
        assert_eq!(term.grid().history_size(), 250);
        assert_eq!(term.grid().display_offset(), 250);
        assert!(term.selection.is_none());
        assert_eq!(other.grid().history_size(), old_history);
        assert_eq!(current.scrolling_history, 250);
        assert!(current.kitty_keyboard);
        assert_eq!(current.semantic_escape_chars, "#");
        assert!(matches!(current.osc52, Osc52::Disabled));
        assert!(!apply(&mut term, &mut current, limit));
    }

    #[test]
    fn lowering_keeps_a_selection_on_surviving_rows() {
        let mut config = Config {
            scrolling_history: Limit::DEFAULT.lines(),
            ..Config::default()
        };
        let mut term = Term::new(
            config.clone(),
            &crate::TermSize::new(12, 4),
            crate::EventSink::default(),
        );
        let mut parser = crate::session_processor();
        parser.advance(&mut term, &b"old line\r\n".repeat(300));
        parser.advance(&mut term, b"current");
        let start = Point::new(Line(3), Column(0));
        let end = Point::new(Line(3), Column(6));
        let mut selection = Selection::new(SelectionType::Simple, start, Side::Left);
        selection.update(end, Side::Right);
        term.selection = Some(selection);

        assert_eq!(term.selection_to_string().as_deref(), Some("current"));
        assert!(apply(&mut term, &mut config, Limit::from_lines(0).unwrap()));
        assert_eq!(term.grid().history_size(), 0);
        assert_eq!(term.selection_to_string().as_deref(), Some("current"));
    }

    #[test]
    fn lowering_rebases_a_selection_whose_exclusive_anchor_is_discarded() {
        let mut config = Config {
            scrolling_history: Limit::DEFAULT.lines(),
            ..Config::default()
        };
        let mut term = Term::new(
            config.clone(),
            &crate::TermSize::new(12, 4),
            crate::EventSink::default(),
        );
        let mut parser = crate::session_processor();
        parser.advance(&mut term, b"first\r\nsecond\r\nthird\r\nfourth\r\n");
        assert_eq!(term.grid().history_size(), 1);
        let mut selection = Selection::new(
            SelectionType::Simple,
            Point::new(Line(-1), Column(11)),
            Side::Right,
        );
        selection.update(Point::new(Line(0), Column(5)), Side::Right);
        term.selection = Some(selection);

        assert_eq!(term.selection_to_string().as_deref(), Some("second"));
        assert!(apply(&mut term, &mut config, Limit::from_lines(0).unwrap()));
        assert_eq!(term.grid().history_size(), 0);
        assert_eq!(term.selection_to_string().as_deref(), Some("second"));
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn live_disposable_pty_honors_lowered_cap_for_later_output() {
        use std::{
            thread,
            time::{Duration, Instant},
        };

        let base = std::env::temp_dir().canonicalize().unwrap();
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&base).unwrap();
        let cwd = scratch.working_directory(false).unwrap();
        let mut command = portable_pty::CommandBuilder::new("/bin/sh");
        command.args([
            "-c",
            r#"emit() { i=0; while [ "$i" -lt 300 ]; do echo fixture-line; i=$((i + 1)); done; }
                emit; echo first-ready; read action; emit; echo second-ready"#,
        ]);
        let mut session =
            crate::Session::open_command_in(command, &cwd, true, crate::TerminalSize::new(50, 24))
                .unwrap();
        let wait_for = |session: &mut crate::Session, marker: &str| {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                session.receive();
                if session.rows().iter().any(|row| row.contains(marker)) {
                    break;
                }
                assert!(Instant::now() < deadline, "missing synthetic PTY marker");
                thread::sleep(Duration::from_millis(5));
            }
        };
        wait_for(&mut session, "first-ready");
        assert!(session.term.grid().history_size() > 250);
        assert!(session.set_scrollback(Limit::from_lines(250).unwrap()));
        assert_eq!(session.term.grid().history_size(), 250);
        session.write(b"go\n").unwrap();
        wait_for(&mut session, "second-ready");
        assert_eq!(session.term.grid().history_size(), 250);
    }

    #[test]
    fn lowering_on_alt_screen_trims_only_the_inactive_primary_grid() {
        let mut config = Config {
            scrolling_history: Limit::DEFAULT.lines(),
            ..Config::default()
        };
        let mut term = Term::new(
            config.clone(),
            &crate::TermSize::new(12, 4),
            crate::EventSink::default(),
        );
        let mut parser = crate::session_processor();
        parser.advance(&mut term, &b"old line\r\n".repeat(300));
        parser.advance(&mut term, b"primary\x1b[?1049h\x1b[HALT");
        assert!(term.mode().contains(TermMode::ALT_SCREEN));
        term.selection = Some(Selection::new(
            SelectionType::Simple,
            Point::new(Line(0), Column(0)),
            Side::Left,
        ));

        apply(&mut term, &mut config, Limit::from_lines(0).unwrap());
        assert!(term.mode().contains(TermMode::ALT_SCREEN));
        assert_eq!(term.grid()[Line(0)][Column(0)].c, 'A');
        assert!(term.selection.is_some());
        parser.advance(&mut term, b"\x1b[?1049l");
        assert!(!term.mode().contains(TermMode::ALT_SCREEN));
        assert_eq!(term.grid().history_size(), 0);
        assert_eq!(term.grid()[Line(3)][Column(0)].c, 'p');
    }
}
