//! The multiline paste decision of SPEC-0002 §6.5 (W, P1, P2), read with
//! the terminal's state at send time.

use super::*;
use crate::terminal_paste::PasteError;

fn snapshot(text: &str) -> Result<Option<String>, PasteError> {
    Ok(Some(text.into()))
}

#[test]
fn the_paste_question_is_asked_only_with_the_warning_on_for_an_ordinary_multiline_paste() {
    let mut wrong = Vec::new();
    for warning in [false, true] {
        for registered in [true, false] {
            for bracketed in [true, false] {
                for (lines, text) in [("one line", "one"), ("two lines", "one\ntwo")] {
                    let send = SendContext { bracketed, warning };
                    // W: off never asks. P1: on and bracketed sends at once.
                    // P2: on, ordinary, a registered workspace, a line break asks.
                    let asks = warning && registered && !bracketed && lines == "two lines";
                    let expected = if asks { 1 } else { 0 };
                    let got = confirmation_breaks(registered, send, &snapshot(text));
                    if got != expected {
                        wrong.push(format!(
                            "warning {warning}, registered {registered}, bracketed {bracketed}, \
                             {lines}: {got} line breaks asked, expected {expected}"
                        ));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "the paste question decided wrongly:\n{}", wrong.join("\n"));
}

#[test]
fn a_paste_anyway_no_longer_current_says_it_was_not_sent() {
    // (current, input_held, session_running)
    assert_eq!(paste_anyway_notice(false, false, true), Some(WITHDRAWN_NOTICE), "no longer current");
    assert_eq!(paste_anyway_notice(false, true, false), None, "session ended");
    assert_eq!(paste_anyway_notice(true, true, true), Some(crate::PASTE_RETRY_NOTICE), "input held");
    assert_eq!(paste_anyway_notice(true, false, true), None, "sent");
}

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn multiline_requires_confirmation_even_with_a_queued_bracketed_disable() {
    let scratch = super::super::SyntheticProjects::create().unwrap();
    let mut command = portable_pty::CommandBuilder::new("/bin/sleep");
    command.arg("15");
    let mut session = Session::open_command_in(
        command,
        scratch.working_directory(false).unwrap(),
        true,
        crate::TerminalSize::new(80, 24),
    )
    .unwrap();
    let (sender, output) = std::sync::mpsc::sync_channel(2);
    session.output = Some(output);
    sender.send(b"\x1b[?2004h".to_vec()).unwrap();
    assert!(session.receive());
    assert!(session.bracketed_paste());
    // The program turns bracketed paste off; the output is still queued.
    sender.send(b"\x1b[?2004l".to_vec()).unwrap();

    // The send path drains pending output before it reads the mode.
    assert!(session.receive());
    // With the warning on, only the drained bracketed bit decides.
    let send = SendContext { bracketed: session.bracketed_paste(), warning: true };
    assert!(!send.bracketed);
    assert_eq!(confirmation_breaks(true, send, &snapshot("one\ntwo")), 1);
}
