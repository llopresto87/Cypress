//! The multiline paste decision of SPEC-0002 §6.5 (P1, P2, security A1),
//! read with the terminal's state at send time.

use super::*;
use crate::terminal_paste::PasteError;

fn snapshot(text: &str) -> Result<Option<String>, PasteError> {
    Ok(Some(text.into()))
}

#[test]
fn multiline_paste_skips_the_question_only_for_a_raw_bracketed_reader() {
    let mut wrong = Vec::new();
    for registered in [true, false] {
        for bracketed in [true, false] {
            for canonical in [Some(false), Some(true), None] {
                for (lines, text) in [("one line", "one"), ("two lines", "one\ntwo")] {
                    let send = SendContext { bracketed, canonical, program_copy: false };
                    let asks = registered
                        && lines == "two lines"
                        && !(bracketed && canonical == Some(false));
                    let expected = if asks { 1 } else { 0 };
                    let got = confirmation_breaks(registered, send, &snapshot(text));
                    if got != expected {
                        wrong.push(format!(
                            "registered {registered}, bracketed {bracketed}, ICANON {canonical:?}, \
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
    let send = SendContext {
        bracketed: session.bracketed_paste(),
        // The `sleep` child's real ICANON is on and would ask for that reason
        // alone; given off, only the drained bracketed bit decides.
        canonical: Some(false),
        program_copy: false,
    };
    assert!(!send.bracketed);
    assert_eq!(confirmation_breaks(true, send, &snapshot("one\ntwo")), 1);
}
