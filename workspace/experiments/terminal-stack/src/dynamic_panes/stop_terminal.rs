use crate::theme::{self, tokens::tokens, Role};
use fltk::{
    app,
    button::Button,
    draw,
    enums::{Align, Key, Shortcut},
    frame::Frame,
    group::Flex,
    prelude::*,
};

const STOP_QUESTION: &str = "Stop this terminal and keep the console pane?";
const STOP_LABEL: &str = "Stop terminal";
const KEEP_RUNNING: &str = "Keep running";

pub(super) fn input_backpressure_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use std::{
        sync::mpsc,
        time::{Duration, Instant},
    };

    let window = fltk::window::Window::new(0, 0, 730, 150, "Terminal input backpressure");
    let mut notice = Frame::new(12, 72, 706, 28, "");
    theme::selected().style_frame(&mut notice, Role::Header, 11);
    notice.set_align(Align::Inside | Align::Left | Align::Wrap | Align::Clip);
    window.end();
    notice.set_label(crate::KEYBOARD_BACKPRESSURE_NOTICE);
    assert!(notice.label().contains("Press Ctrl+C"));
    assert!(!window.shown());

    let mut command = portable_pty::CommandBuilder::new("/bin/sh");
    command.args([
        "-c",
        "IFS= read -r answer; printf 'STILL_RUNNING:%s\\r\\n' \"$answer\"",
    ]);
    let mut session = crate::Session::open_command(command)?;
    let (writer, pending_writes) = mpsc::sync_channel(crate::MAX_INPUT_CHUNKS + 8);
    let original_writer = session.writer.replace(writer);
    session
        .pending_input
        .resize(crate::MAX_INPUT_CHUNKS, b"previously accepted".to_vec());
    let input = crate::ClipboardPaste::<u64>::default();
    assert!(input.push(crate::ClipboardInput::Key(1, b"unsent".to_vec())));
    assert!(input.push(crate::ClipboardInput::Key(1, b"\r".to_vec())));
    assert!(input.drain(|action| {
        if let crate::ClipboardInput::Key(1, bytes) = action {
            session.write_terminal_key(&bytes);
        }
    }));
    notice.set_label(&session.status_label());
    assert!(notice.label().contains(crate::KEYBOARD_BACKPRESSURE_NOTICE));
    assert!(session.failure.is_none());
    assert!(session.write_terminal_key(b"\x03"));
    assert!(
        session.keyboard_backpressured,
        "full queue rejected recovery"
    );
    assert!(matches!(
        pending_writes.try_recv(),
        Err(mpsc::TryRecvError::Empty)
    ));

    // Capacity returning does not implicitly release a paused Enter or paste.
    session.receive();
    for _ in 0..crate::MAX_INPUT_CHUNKS {
        assert_eq!(pending_writes.try_recv()?, b"previously accepted");
    }
    assert!(session.write_terminal_key(b"\r"));
    assert!(session.paste("clipboard text").is_err());
    assert!(matches!(
        pending_writes.try_recv(),
        Err(mpsc::TryRecvError::Empty)
    ));
    assert!(session.write_terminal_key(b"\x03"));
    session.write_terminal_key(b"fresh");
    session.write_terminal_key(b"\r");
    assert_eq!(pending_writes.try_recv()?, b"\x03");
    assert_eq!(pending_writes.try_recv()?, b"fresh");
    assert_eq!(pending_writes.try_recv()?, b"\r");
    assert!(!session.keyboard_backpressured);
    assert!(session.failure.is_none());

    // The full outer FIFO distinguishes accepted earlier events from input
    // after the loss, even if an earlier Ctrl+C is still waiting in the FIFO.
    assert!(input.push(crate::ClipboardInput::Scroll(1, crate::Scroll::Delta(0))));
    assert!(!input.write_key(1, &mut session, b"before".to_vec()));
    assert!(!input.write_key(1, &mut session, b"\x03".to_vec()));
    for _ in 3..crate::MAX_INPUT_CHUNKS {
        assert!(input.push(crate::ClipboardInput::Scroll(1, crate::Scroll::Delta(0))));
    }
    assert!(input.write_key(1, &mut session, b"lost".to_vec()));
    assert!(input.drain_stamped(|action, keyboard_epoch| {
        if let crate::ClipboardInput::Key(1, bytes) = action {
            session.write_terminal_key_in_epoch(keyboard_epoch, &bytes);
        }
    }));
    assert_eq!(pending_writes.try_recv()?, b"before");
    assert_eq!(pending_writes.try_recv()?, b"\x03");
    assert!(session.keyboard_input_paused(session.keyboard_rejection_epoch));
    assert!(input.write_key(1, &mut session, b"\r".to_vec()));
    assert!(matches!(
        pending_writes.try_recv(),
        Err(mpsc::TryRecvError::Empty)
    ));
    assert!(input.write_key(1, &mut session, b"\x03".to_vec()));
    assert_eq!(pending_writes.try_recv()?, b"\x03");
    assert!(!session.keyboard_input_paused(session.keyboard_rejection_epoch));
    session.writer = original_writer;
    session.write_terminal_key(b"fixture\n");
    let deadline = Instant::now() + Duration::from_secs(3);
    while !session.rows().join("").contains("STILL_RUNNING:fixture") {
        if Instant::now() >= deadline {
            return Err("Backpressure fixture did not recover its original PTY".into());
        }
        session.receive();
        std::thread::sleep(Duration::from_millis(1));
    }

    let mut command = portable_pty::CommandBuilder::new("/bin/sleep");
    command.arg("15");
    let mut protocol = crate::Session::open_command(command)?;
    let (writer, pending_writes) = mpsc::sync_channel(3);
    protocol.writer = Some(writer);
    protocol.pending_input.push_back(b"older input".to_vec());
    assert!(!protocol.queue_protocol_replies(
        [
            crate::TerminalEvent::PtyWrite("first reply".into()),
            crate::TerminalEvent::PtyWrite("second reply".into()),
        ]
        .into(),
        false,
    ));
    assert_eq!(pending_writes.try_recv()?, b"older input");
    assert_eq!(pending_writes.try_recv()?, b"first reply");
    assert_eq!(pending_writes.try_recv()?, b"second reply");

    let (writer, pending_writes) = mpsc::sync_channel(1);
    writer.send(b"already queued".to_vec())?;
    protocol.writer = Some(writer);
    protocol
        .pending_input
        .resize(crate::MAX_INPUT_CHUNKS, b"previously accepted".to_vec());
    assert!(protocol.write_mouse_report(b"mouse report").is_err());
    assert!(protocol.failure.is_none(), "mouse congestion is transient");
    protocol.pending_input.pop_back();
    assert!(protocol.queue_protocol_replies(
        [
            crate::TerminalEvent::PtyWrite("first reply".into()),
            crate::TerminalEvent::PtyWrite("second reply".into()),
        ]
        .into(),
        false,
    ));
    assert_eq!(
        protocol.failure.as_deref(),
        Some(crate::PROTOCOL_REPLY_FAILURE)
    );
    assert_eq!(pending_writes.try_recv()?, b"already queued");
    assert!(matches!(
        pending_writes.try_recv(),
        Err(mpsc::TryRecvError::Disconnected)
    ));
    Ok(())
}

pub(super) fn exit_output_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use std::time::{Duration, Instant};

    let window = fltk::window::Window::new(0, 0, 730, 150, "Terminal exit");
    let mut status = Frame::new(12, 72, 526, 28, "");
    let mut retry = Button::new(552, 72, 140, 28, "Retry console");
    window.end();
    let shell = |script| {
        let mut command = portable_pty::CommandBuilder::new("/bin/sh");
        command.args(["-c", script]);
        crate::Session::open_command(command)
    };
    let mut exited = shell("printf '\\033[?2026hEXIT_FINAL_TAIL'")?;
    let deadline = Instant::now() + Duration::from_secs(3);
    while exited.exit_status.is_none() {
        if Instant::now() >= deadline {
            return Err("Exit fixture did not observe the owned child exit".into());
        }
        exited.receive();
        std::thread::sleep(Duration::from_millis(1));
    }
    status.set_label(&exited.status_label());
    retry.hide();
    assert!(status.label().contains(crate::COLLECTING_EXIT_OUTPUT));
    assert!(!exited.can_retry());
    assert!(!retry.visible());
    while !exited.can_retry() {
        let now = Instant::now();
        if now >= deadline {
            return Err("Exit fixture did not finish its synchronized frame".into());
        }
        if exited.output_turn_ready(now) {
            exited.receive();
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(exited.rows().join("").contains("EXIT_FINAL_TAIL"));
    assert!(!exited.status_label().contains("incomplete"));

    // Keep an injected receiver open after a real child's exit to model a
    // delayed reader/EOF without launching descendants in the fixture.
    let mut delayed = shell("exit 0")?;
    let (send, output) = std::sync::mpsc::sync_channel(1);
    delayed.output = Some(output);
    // Hold the real observed exit result until Retry refreshes the session.
    let child = delayed.child.as_mut().ok_or("Missing disposable child")?;
    let observed = child.exit.recv_timeout(Duration::from_secs(2))?;
    let (observed_send, observed_exit) = std::sync::mpsc::sync_channel(1);
    observed_send.send(observed)?;
    child.exit = observed_exit;
    delayed.failure = Some("Fixture transport failure".into());
    assert!(delayed.can_retry());
    assert!(matches!(
        delayed.retire_for_retry(deadline),
        Err(crate::COLLECTING_EXIT_OUTPUT)
    ));
    assert!(delayed.child.is_some());
    assert!(delayed.output.is_some());
    assert!(!delayed.can_retry());
    delayed.exit_output_deadline = Some(Instant::now());
    assert!(delayed.receive());
    assert!(delayed.can_retry());
    assert!(delayed.wake_deadline(false).is_none());
    status.set_label(&delayed.status_label());
    assert!(status.label().contains("Final output may be incomplete"));
    retry.show();
    assert!(retry.visible());
    assert_eq!(retry.label(), "Retry console");
    assert!(!window.shown());

    send.send(b"LATE_AFTER_EXIT".to_vec())?;
    drop(send);
    delayed.receive();
    assert!(delayed.rows().join("").contains("LATE_AFTER_EXIT"));
    assert!(!delayed.status_label().contains("incomplete"));

    let mut command = portable_pty::CommandBuilder::new("/bin/sleep");
    command.arg("15");
    let mut failed = crate::Session::open_command(command)?;
    let (writer, pending_writes) = std::sync::mpsc::sync_channel(1);
    failed.writer = Some(writer);
    failed
        .pending_input
        .push_back(b"MUST_NOT_REACH_OLD_CHILD\n".to_vec());
    failed.failure = Some("Fixture input failure".into());
    assert!(failed.can_retry());
    let deadline = Instant::now() + crate::SESSION_SHUTDOWN_TIMEOUT;
    let cleanup = failed
        .retire_for_retry(deadline)?
        .ok_or("Failed terminal fixture did not find the owned child")?;
    assert!(matches!(
        pending_writes.try_recv(),
        Err(std::sync::mpsc::TryRecvError::Disconnected)
    ));
    cleanup.wait(deadline);
    Ok(())
}

pub(super) fn output_fixture() -> Result<(), Box<dyn std::error::Error>> {
    let window = fltk::window::Window::new(0, 0, 730, 150, "Stopping terminal");
    let confirmation = Confirmation::new();
    let mut status = Frame::new(12, 72, 706, 28, "");
    window.end();
    status.set_label(crate::COLLECTING_STOP_OUTPUT);
    assert!(status.label().contains("collecting final output"));
    assert!(!confirmation.panel.visible());
    assert!(!window.shown());

    use std::time::{Duration, Instant};
    let mut command = portable_pty::CommandBuilder::new("/bin/sh");
    command.args([
        "-c",
        r#"
        finish() {
            i=0
            while [ "$i" -lt 28 ]; do printf '%8192s' ''; i=$((i + 1)); done
            printf '\033[?2026h\r\nSTOP_FINAL_TAIL\r\n'
            exit 0
        }
        trap finish HUP
        printf 'STOP_READY\r\n'
        IFS= read -r ignored
        "#,
    ]);
    let mut session = crate::Session::open_command(command)?;
    let ready_deadline = Instant::now() + Duration::from_secs(3);
    while !session.rows().join("").contains("STOP_READY") {
        if Instant::now() >= ready_deadline {
            return Err("Stop fixture did not receive initial PTY output".into());
        }
        session.receive();
        std::thread::sleep(Duration::from_millis(1));
    }

    let deadline = Instant::now() + crate::SESSION_SHUTDOWN_TIMEOUT;
    let cleanup = session
        .stop_preserving_output(deadline)
        .ok_or("Stop fixture did not find the owned child")?;
    assert!(session
        .status_label()
        .contains(crate::COLLECTING_STOP_OUTPUT));
    assert!(session.write(b"unexpected input\n").is_err());
    let mut pending_synchronized_tail = false;
    while session.retirement() == crate::TerminalRetirement::OpenOrPending {
        let now = Instant::now();
        if now >= deadline {
            return Err("Stop fixture did not complete before cleanup deadline".into());
        }
        if session.output_turn_ready(now) {
            session.receive();
        }
        if session.output.is_none() && session.has_synchronized_output() {
            assert!(session.retirement() == crate::TerminalRetirement::OpenOrPending);
            assert!(!session.rows().join("").contains("STOP_FINAL_TAIL"));
            pending_synchronized_tail = true;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    cleanup.wait(deadline);
    assert!(
        pending_synchronized_tail,
        "fixture did not observe synchronized output at EOF"
    );
    assert!(session.rows().join("").contains("STOP_FINAL_TAIL"));
    assert!(session.retirement() == crate::TerminalRetirement::Confirmed);
    assert!(!session.retirement_output_incomplete);

    let mut command = portable_pty::CommandBuilder::new("/bin/sleep");
    command.arg("15");
    let mut early_eof = crate::Session::open_command(command)?;
    let deadline = Instant::now() + crate::SESSION_SHUTDOWN_TIMEOUT;
    // Inject the reader's final chunk and EOF independently of the living
    // owned child. Closing shell stdio does not produce reliable early PTY
    // EOF on macOS while that process still owns its controlling terminal.
    let (send, output) = std::sync::mpsc::sync_channel(1);
    send.send(b"\x1b[?2026hEARLY_EOF_TAIL".to_vec())?;
    drop(send);
    early_eof.output = Some(output);
    early_eof
        .reader_eof
        .store(true, std::sync::atomic::Ordering::Release);
    early_eof.receive();
    assert!(early_eof.output.is_none());
    assert!(early_eof.has_synchronized_output());
    assert!(!early_eof.can_retry());
    assert!(matches!(
        early_eof.retire_for_retry(deadline),
        Err(crate::COLLECTING_EXIT_OUTPUT)
    ));
    let cleanup = early_eof
        .stop_preserving_output(deadline)
        .ok_or("Early EOF fixture did not find the owned living child")?;
    assert!(early_eof
        .status_label()
        .contains(crate::COLLECTING_STOP_OUTPUT));
    while early_eof.retirement() == crate::TerminalRetirement::OpenOrPending {
        let now = Instant::now();
        if now >= deadline {
            return Err("Early EOF fixture did not render its final frame".into());
        }
        if early_eof.output_turn_ready(now) {
            early_eof.receive();
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    cleanup.wait(deadline);
    assert!(early_eof.rows().join("").contains("EARLY_EOF_TAIL"));
    assert!(!early_eof.retirement_output_incomplete);

    let mut command = portable_pty::CommandBuilder::new("/bin/sleep");
    command.arg("15");
    let mut stalled = crate::Session::open_command(command)?;
    let deadline = Instant::now() + crate::SESSION_SHUTDOWN_TIMEOUT;
    let cleanup = stalled
        .stop_preserving_output(deadline)
        .ok_or("Stop deadline fixture did not find the owned child")?;
    // Expire only the UI tail budget, leaving the child cleanup deadline.
    // No receive has observed/drained the channel, so report uncertainty.
    stalled.stop_output_deadline = Some(Instant::now());
    assert!(stalled.update_stop_output());
    assert!(stalled.output.is_none());
    assert!(stalled.status_label().contains("output may be incomplete"));
    cleanup.wait(deadline);
    assert!(stalled.retirement() == crate::TerminalRetirement::Confirmed);
    Ok(())
}

/// The strip's widgets. Cloning shares them (FLTK widget handles), so a
/// button's key handler can hold the strip it belongs to.
#[derive(Clone)]
pub(super) struct Confirmation {
    pub(super) panel: Flex,
    pub(super) question: Frame,
    pub(super) keep: Button,
    pub(super) stop: Button,
}

impl Confirmation {
    pub(super) fn new() -> Self {
        Self::with_labels(STOP_QUESTION, KEEP_RUNNING, STOP_LABEL, false)
    }

    pub(super) fn configure(&mut self, clear_history: bool) {
        let (question, keep, confirm) = if clear_history {
            (
                super::scrollback::CLEAR_QUESTION,
                super::scrollback::KEEP_LABEL,
                super::scrollback::CLEAR_LABEL,
            )
        } else {
            (STOP_QUESTION, KEEP_RUNNING, STOP_LABEL)
        };
        self.question.set_label(question);
        self.keep.set_label(keep);
        self.stop.set_label(confirm);
    }

    pub(super) fn owns_focus(&self) -> bool {
        self.keep.has_focus() || self.stop.has_focus()
    }

    /// The strip's keyboard order (SPEC-0002 STRIP_KEYS_MOVE_ACROSS_ITS_BUTTONS_AND_KEEP_A_RING),
    /// for a key that reached `from`, one of its two buttons. Tab, Shift+Tab,
    /// Left and Right with no Ctrl, Alt or Meta move the keyboard to the other
    /// button: with two buttons one move in either direction is a wrap, so an
    /// even number of moves lands back on the safe button the question opened
    /// on, and the button holding the keyboard draws its ring. Up and Down move
    /// nowhere, the strip being one row. Returns whether the key was one of
    /// these: the button's handler consumes it, so FLTK's group navigation
    /// never takes the keyboard off the strip.
    pub(super) fn navigate(&self, from: &Button) -> bool {
        if app::event_state().intersects(Shortcut::Ctrl | Shortcut::Alt | Shortcut::Meta) {
            return false;
        }
        match app::event_key() {
            Key::Tab | Key::Left | Key::Right => {
                let mut other = if from.is_same(&self.keep) {
                    self.stop.clone()
                } else {
                    self.keep.clone()
                };
                let _ = other.take_focus();
                true
            }
            Key::Up | Key::Down => true,
            _ => false,
        }
    }

    /// A key that reached one of the strip's two buttons: the move keys of
    /// `navigate`; Escape answers the safe way through `cancel`; Enter or
    /// keypad Enter with no Ctrl, Alt or Meta acts on the focused button as
    /// Space and a click do (FLTK's stock button takes Space only). Returns
    /// whether the key was consumed; chords stay chords. One rule for the
    /// Stop and Clear strip and the paste question.
    pub(super) fn answer_key(&self, button: &mut Button, cancel: impl FnOnce()) -> bool {
        if self.navigate(button) {
            return true;
        }
        match app::event_key() {
            Key::Escape => {
                cancel();
                true
            }
            Key::Enter | Key::KPEnter
                if !app::event_state()
                    .intersects(Shortcut::Ctrl | Shortcut::Alt | Shortcut::Meta) =>
            {
                button.do_callback();
                true
            }
            _ => false,
        }
    }

    /// The paste question's strip (design leaf workspace-paste-and-empty-states,
    /// Parts 1 and 2): the caution state, a `warning` icon and edge, a bold
    /// question, and buttons that always ring the focused one, because the app
    /// moved the keyboard onto Cancel by itself.
    pub(super) fn caution(question_text: &str, cancel: &str, confirm: &str) -> Self {
        Self::with_labels(question_text, cancel, confirm, true)
    }

    fn with_labels(question_text: &str, cancel: &str, confirm: &str, caution: bool) -> Self {
        let mut panel = Flex::default().row();
        panel.set_frame(fltk::enums::FrameType::NoBox);
        if caution {
            // 28 px buttons in the 34 px status bar slot.
            panel.set_margins(8, 3, 8, 3);
        } else {
            panel.set_margin(5);
        }
        panel.set_pad(8);
        // The strip is a rounded popover-coloured surface with a 1 px border,
        // like the confirmation card, edged in `warning` when it is a caution;
        // the stock group drawing is replaced and the children are drawn on
        // top of it.
        panel.super_draw(false);
        panel.draw(move |panel| {
            let t = tokens();
            let (x, y, w, h) = (panel.x(), panel.y(), panel.w(), panel.h());
            draw::push_clip(x, y, w, h);
            draw::set_draw_color(theme::color(t.window));
            draw::draw_rectf(x, y, w, h);
            draw::set_draw_color(theme::color(t.popover));
            draw::draw_rounded_rectf(x + 1, y + 1, w - 2, h - 2, theme::outlined::RADIUS);
            draw::set_draw_color(theme::color(if caution { t.warning } else { t.popover_border }));
            draw::draw_rounded_rect(x + 1, y + 1, w - 2, h - 2, theme::outlined::RADIUS);
            panel.draw_children();
            draw::pop_clip();
        });
        if caution {
            let mut icon = Frame::default();
            icon.set_frame(fltk::enums::FrameType::NoBox);
            icon.draw(|icon| {
                let (x, y, w, h) = (icon.x(), icon.y(), icon.w(), icon.h());
                crate::icons::draw_in(crate::icons::Icon::Warning, x, y, w, h, 16, tokens().warning);
            });
            panel.fixed(&icon, 24);
        }
        let mut question = Frame::default().with_label(question_text);
        question.set_frame(fltk::enums::FrameType::NoBox);
        question.set_label_color(Role::Text.color());
        question.set_label_font(if caution { theme::chrome_bold_font() } else { theme::UI_FONT });
        question.set_label_size(13);
        question.set_align(Align::Left | Align::Inside | Align::Wrap);
        let mut keep = Button::default().with_label(cancel);
        let mut stop = Button::default().with_label(confirm);
        for (button, face) in [
            (&mut keep, theme::outlined::Face::Label),
            (&mut stop, theme::outlined::Face::Danger),
        ] {
            if caution {
                theme::outlined::style_strip(button, face, theme::outlined::Backdrop::Popover);
                panel.fixed(&*button, 116);
            } else {
                theme::outlined::style_default(button, face, theme::outlined::Backdrop::Sidebar);
                panel.fixed(&*button, 112);
            }
            button.handle(|button, event| {
                theme::outlined::hover(button, event);
                false
            });
        }
        panel.end();
        panel.hide();
        Self {
            panel,
            question,
            keep,
            stop,
        }
    }
}
