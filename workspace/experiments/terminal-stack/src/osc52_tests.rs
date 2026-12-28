//! A program's OSC 52 copy, from the engine to the session (SPEC-0002 §6.6,
//! trust path; increments 63, 66, 79 and 81).
//!
//! The fed-`Session` rows open a real PTY session whose program prints
//! nothing (`sleep`) and replace its output channel with one the test feeds,
//! so every byte the engine parses is the test's: they need PTY access and
//! run as `-- --ignored osc52_tests`. The `seen` rows (§6.6 `seen`) drive the
//! session's turns as `run()` makes them: `show_output`, then a receive. The query row drives the real engine
//! and the session's `EventSink` with no PTY and runs in the ordinary
//! `cargo test`. All text is synthetic.

use super::*;
use alacritty_terminal::term::{ClipboardType, Osc52};
use std::sync::mpsc::{sync_channel, SyncSender};

/// Standard padded base64 (RFC 4648), the only form the engine decodes.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, &b)| n | u32::from(b) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() {
                ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    out
}

/// `ESC ] 52 ; <selector> ; <payload>` and its terminator.
fn osc52(selector: &str, payload: &str, end: &str) -> Vec<u8> {
    format!("\x1b]52;{selector};{payload}{end}").into_bytes()
}

const BEL: &str = "\x07";
const ST: &str = "\x1b\\";
const CAN: &str = "\x18";
const SUB: &str = "\x1a";
const SYNC_BEGIN: &[u8] = b"\x1b[?2026h";
const SYNC_END: &[u8] = b"\x1b[?2026l";

fn synchronized(bytes: &[u8]) -> Vec<u8> {
    [SYNC_BEGIN, bytes, SYNC_END].concat()
}

/// A real session, on screen, whose output the test writes. Its queue holds
/// more chunks than one receive takes, so a row can fill it past the bound.
struct Fed {
    session: Session,
    output: SyncSender<Vec<u8>>,
}

impl Fed {
    fn new() -> Self {
        let mut command = CommandBuilder::new("/bin/sh");
        command.args(["-c", "exec sleep 60"]);
        let mut session = Session::open_command(command).unwrap();
        let (output, receiver) = sync_channel(OUTPUT_CHUNKS_PER_RECEIVE * 4);
        session.output = Some(receiver);
        session.show_output(true);
        Self { session, output }
    }

    /// One read of the program's output; the session's failure after it. A
    /// session that stopped has dropped its output channel and reads no more.
    fn read(&mut self, bytes: &[u8]) -> Option<String> {
        if self.output.send(bytes.to_vec()).is_ok() {
            self.session.receive();
        } else {
            assert!(self.session.failure.is_some(), "the session dropped its output with no failure");
        }
        self.session.failure.clone()
    }

    fn feed(&mut self, bytes: &[u8]) {
        let failure = self.read(bytes);
        assert!(failure.is_none(), "the session failed: {failure:?}");
    }

    /// Every cell on screen, with its character, colours and flags.
    fn screen(&self) -> Vec<alacritty_terminal::term::cell::Cell> {
        self.session.term.grid().display_iter().map(|indexed| indexed.cell.clone()).collect()
    }

    fn taken(&mut self) -> Option<String> {
        self.session.take_clipboard_store().map(|store| store.text)
    }

    /// Bytes the program wrote, queued for a later receive.
    fn queue(&self, bytes: &[u8]) {
        self.output.send(bytes.to_vec()).unwrap();
    }

    /// One UI turn for this pane as `run()` makes it: `show_output`, then the
    /// receive the turn allows (a reveal always receives), at `now`.
    fn turn_at(&mut self, shown: bool, receive: bool, now: Instant) {
        let revealed = self.session.show_output(shown);
        if receive || revealed {
            self.session.receive_at(now);
        }
    }

    fn turn(&mut self, shown: bool, receive: bool) {
        self.turn_at(shown, receive, Instant::now());
    }

    /// The store the engine dispatched, as (text, seen).
    fn store(&mut self) -> Option<(String, bool)> {
        self.session.take_clipboard_store().map(|store| (store.text, store.seen))
    }
}

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn a_programs_osc52_copy_is_taken_from_its_session() {
    let text = "OSC52_X";
    let payload = base64(text.as_bytes());
    let split = |at: usize, sep: &str| format!("{}{sep}{}", &payload[..at], &payload[at..]);
    let limit = "a".repeat(49_149);
    let cases: Vec<(&str, Vec<u8>, &str)> = vec![
        ("ended by BEL", osc52("c", &payload, BEL), text),
        ("ended by ST", osc52("c", &payload, ST), text),
        ("ended by CAN", osc52("c", &payload, CAN), text),
        ("ended by SUB", osc52("c", &payload, SUB), text),
        ("inside synchronized output", synchronized(&osc52("c", &payload, BEL)), text),
        ("LF inside the base64", osc52("c", &split(4, "\n"), BEL), text),
        ("CR inside the base64", osc52("c", &split(4, "\r"), BEL), text),
        ("CRLF inside the base64", osc52("c", &split(4, "\r\n"), BEL), text),
        ("selector ''", osc52("", &payload, BEL), text),
        ("selector cp", osc52("cp", &payload, BEL), text),
        ("selector cc", osc52("cc", &payload, BEL), text),
        ("49 149 decoded bytes, the OSC limit's edge", osc52("c", &base64(limit.as_bytes()), BEL), &limit),
    ];
    let mut fed = Fed::new();
    for (name, bytes, expected) in &cases {
        fed.feed(bytes);
        assert!(fed.taken().as_deref() == Some(*expected), "a copy {name} was not taken");
        assert_eq!(fed.taken(), None, "a copy {name} was taken twice");
    }

    let both = [osc52("c", &base64(b"OLDER"), BEL), osc52("c", &base64(b"NEWER"), BEL)].concat();
    fed.feed(&both);
    assert_eq!(fed.taken().as_deref(), Some("NEWER"), "two copies in one chunk did not give the newer");

    // The store goes with its session: a pane recreated before the drain
    // has a new session, which holds nothing.
    fed.feed(&osc52("c", &payload, BEL));
    let mut recreated = Fed::new();
    assert_eq!(recreated.taken(), None, "a new session took another session's copy");
}

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn a_selection_empty_or_malformed_osc52_is_never_taken() {
    // Passes at RED for the vacuous reason that nothing is taken at all; its
    // positive control is a_programs_osc52_copy_is_taken_from_its_session,
    // the same fed session and engine, which is red until the engine and the
    // sink keep a copy.
    let payload = base64(b"OSC52_X");
    let inside = |sep: &str| format!("{}{sep}{}", &payload[..4], &payload[4..]);
    let mut cases: Vec<(String, Vec<u8>)> = Vec::new();
    for selector in ["p", "s", "pc", "C", "0", "q", "x"] {
        cases.push((format!("selector {selector}"), osc52(selector, &payload, BEL)));
    }
    cases.extend([
        ("selector c with an extra parameter".into(), osc52("c", &format!("extra;{payload}"), BEL)),
        ("an empty payload (a clear)".into(), osc52("c", "", BEL)),
        ("invalid base64".into(), osc52("c", "!!!!", BEL)),
        ("unpadded base64".into(), osc52("c", payload.trim_end_matches('='), BEL)),
        ("base64 holding a space".into(), osc52("c", &inside(" "), BEL)),
        ("base64 holding U+2028".into(), osc52("c", &inside("\u{2028}"), BEL)),
        ("base64 holding U+2029".into(), osc52("c", &inside("\u{2029}"), BEL)),
        ("base64 holding NEL".into(), osc52("c", &inside("\u{85}"), BEL)),
        ("invalid UTF-8".into(), osc52("c", &base64(b"\xff\xfeA"), BEL)),
        ("the 8-bit 0x9d introducer".into(), [&b"\x9d52;c;"[..], payload.as_bytes(), b"\x07"].concat()),
        ("the shape printed without its ESC".into(), format!("]52;c;{payload}\x07").into_bytes()),
    ]);
    for (name, bytes) in query_forms() {
        cases.push((format!("the query {name}"), bytes));
    }
    let mut fed = Fed::new();
    for (name, bytes) in &cases {
        fed.feed(bytes);
        assert_eq!(fed.taken(), None, "{name} left a copy to take");
    }
}

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn an_over_limit_osc52_is_skipped_and_the_session_goes_on() {
    use alacritty_terminal::vte::ansi::{Color, NamedColor};

    // `52`, `c` and the base64 of 49 150 bytes are 65 539 raw OSC bytes, past
    // the session's 65 536; 49 149 bytes (65 535 raw) are within it.
    let over = base64("a".repeat(49_150).as_bytes());
    let within = base64("a".repeat(49_149).as_bytes());
    // Output after the OSC; its ESC is the bare ESC that ends the last form.
    const AFTER: &str = "\x1b[31mZ\x1b[mAFTER\r\n";

    // Class 6, run first so a RED failure below shows they hold: the skip is
    // only for a first parameter equal to `52`, and these keep the stop.
    for (name, bytes) in [
        ("052", format!("\x1b]052;c;{over}{BEL}{AFTER}")),
        ("521", format!("\x1b]521;c;{over}{BEL}{AFTER}")),
        ("52 never closed by ;", format!("\x1b]52{over}{BEL}{AFTER}")),
    ] {
        let failure = Fed::new().read(bytes.as_bytes());
        assert!(
            failure.as_deref().is_some_and(|failure| failure.contains("OSC payload exceeded")),
            "an over-limit OSC {name} did not keep the permanent stop: {failure:?}"
        );
    }

    // Class 5: every byte that ends an OSC, plain, inside synchronized output,
    // and with the limit crossed in one read and the end in the next. The
    // oracle is a second session given an in-limit copy and the same bytes.
    let mut lost = Vec::new();
    for (end_name, end) in [("BEL", BEL), ("ST", ST), ("CAN", CAN), ("SUB", SUB), ("a bare ESC", "")] {
        for framing in ["", " inside synchronized output", " split across two reads"] {
            let program = |payload: &str| {
                let bytes = [osc52("c", payload, end), AFTER.as_bytes().to_vec()].concat();
                if framing == " inside synchronized output" { synchronized(&bytes) } else { bytes }
            };
            let mut expected = Fed::new();
            expected.feed(&program(&within));
            let expected = expected.screen();
            assert!(
                expected.iter().any(|cell| cell.c == 'Z' && cell.fg == Color::Named(NamedColor::Red)),
                "the in-limit copy ended by {end_name}{framing} drew no red Z"
            );

            let mut fed = Fed::new();
            let bytes = program(&over);
            let failure = if framing == " split across two reads" {
                let end_at = bytes.len() - AFTER.len() - end.len();
                fed.read(&bytes[..end_at]);
                fed.read(&bytes[end_at..])
            } else {
                fed.read(&bytes)
            };
            match failure {
                Some(failure) => lost.push(format!("ended by {end_name}{framing}: {failure}")),
                None if fed.screen() != expected => {
                    lost.push(format!("ended by {end_name}{framing}: the screen differs from an in-limit copy"))
                }
                None => {}
            }
        }
    }
    assert!(lost.is_empty(), "an over-limit OSC 52 lost the session or its output:\n{}", lost.join("\n"));
}

/// A listener that records the text of every clipboard store the engine raises.
#[derive(Clone, Default)]
struct Stores(Arc<Mutex<Vec<String>>>);
impl EventListener for Stores {
    fn send_event(&self, event: TerminalEvent) {
        if let TerminalEvent::ClipboardStore(_, text) = event {
            self.0.lock().unwrap().push(text);
        }
    }
}

#[test]
fn an_over_limit_osc52_stores_nothing_and_its_skip_ends_at_its_terminator() {
    // The session's parser under an engine that stores (OnlyCopy), so a skip
    // that dispatched its truncated prefix would copy it. Selector `cc` makes
    // that prefix (`52cc` and 65 532 base64 bytes, the 65 536 kept) decode.
    let over = base64("a".repeat(49_150).as_bytes());
    let next = base64(b"NEXT");
    const AFTER: &str = "\x1b[31mZ\x1b[mAFTER\r\n";
    // The split framings cross the limit in one parser call and end the copy
    // in the next; the expiring one replays its first read through the
    // synchronized-output deadline, as `expire_synchronized_output` does.
    const SPLIT: &str = " split across two reads";
    const EXPIRED: &str = " in synchronized output that expires before its end";
    let mut wrong = Vec::new();
    for (end_name, end) in [("BEL", BEL), ("ST", ST), ("CAN", CAN), ("SUB", SUB), ("a bare ESC", "")] {
        for framing in ["", " inside synchronized output", SPLIT, EXPIRED] {
            let case = format!("ended by {end_name}{framing}");
            let mut bytes = [osc52("cc", &over, end), AFTER.as_bytes().to_vec()].concat();
            match framing {
                " inside synchronized output" => bytes = synchronized(&bytes),
                EXPIRED => bytes = [SYNC_BEGIN, &bytes].concat(),
                _ => {}
            }
            let end_at = bytes.len() - AFTER.len() - end.len();
            let reads = if framing == SPLIT || framing == EXPIRED {
                vec![&bytes[..end_at], &bytes[end_at..]]
            } else {
                vec![&bytes[..]]
            };

            let stores = Stores::default();
            let config = Config { osc52: Osc52::OnlyCopy, ..Config::default() };
            let mut term = Term::new(config, &TermSize::new(40, 4), stores.clone());
            let mut parser = session_processor();
            for (index, read) in reads.iter().enumerate() {
                let mut result = parser.advance_guarded(&mut term, read, |_, _| true);
                if framing == EXPIRED && index == 0 {
                    result = result.and(parser.stop_sync_guarded(&mut term, |_, _| true));
                }
                if let Err(error) = result {
                    wrong.push(format!("{case}: the parser stopped: {error:?}"));
                }
            }
            if !std::mem::take(&mut *stores.0.lock().unwrap()).is_empty() {
                wrong.push(format!("{case}: the skipped copy raised a store"));
            }
            if !parser.take_discarded_osc52() || parser.take_discarded_osc52() {
                wrong.push(format!("{case}: the discard was not reported exactly once"));
            }
            // The skip ended at the terminator: the next in-limit copy stores.
            let _ = parser.advance_guarded(&mut term, &osc52("c", &next, BEL), |_, _| true);
            if *stores.0.lock().unwrap() != ["NEXT"] {
                wrong.push(format!("{case}: the next in-limit copy was not stored"));
            }
        }
    }
    assert!(wrong.is_empty(), "an over-limit OSC 52 was not skipped cleanly:\n{}", wrong.join("\n"));
}

/// Every OSC 52 query form of SPEC-0002 §10's query row (classes 2, 4, 5, 6).
fn query_forms() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("c;? ended by BEL", osc52("c", "?", BEL)),
        ("p;? ended by BEL", osc52("p", "?", BEL)),
        ("'';? ended by ST", osc52("", "?", ST)),
        ("c;?;extra", osc52("c", "?;extra", BEL)),
        ("c; ?", osc52("c", " ?", BEL)),
        ("c;??", osc52("c", "??", BEL)),
        ("c;? ended by CAN", osc52("c", "?", CAN)),
        ("c;? inside synchronized output", synchronized(&osc52("c", "?", BEL))),
        ("a literal ? in ordinary text", b"is it? ]52;c;?\r\n".to_vec()),
    ]
}

/// A listener that records whether the engine raised a clipboard load.
#[derive(Clone, Default)]
struct Loads(Arc<Mutex<usize>>);
impl EventListener for Loads {
    fn send_event(&self, event: TerminalEvent) {
        if matches!(event, TerminalEvent::ClipboardLoad(..)) {
            *self.0.lock().unwrap() += 1;
        }
    }
}

#[test]
fn a_clipboard_query_is_never_answered() {
    // Passes today: the sink queues only replies. Its positive control below
    // shows the query reaches the sink as a load under CopyPaste, so a sink
    // that kept a load would fail here.
    for setting in [Osc52::OnlyCopy, Osc52::CopyPaste] {
        for (name, bytes) in query_forms() {
            let config = Config { osc52: setting, ..Config::default() };
            let sink = EventSink::default();
            let mut term = Term::new(config, &TermSize::new(40, 4), sink.clone());
            let mut parser = session_processor();
            parser.advance_guarded(&mut term, &bytes, allow_terminal_character).unwrap();
            let replies = sink.0.lock().unwrap();
            assert!(
                replies.events.is_empty() && !replies.overflow,
                "the query {name} under {setting:?} queued a reply"
            );
        }
    }

    // Positive control (security's probe control): under CopyPaste the
    // engine hands the listener a load for the plain query.
    let config = Config { osc52: Osc52::CopyPaste, ..Config::default() };
    let loads = Loads::default();
    let mut term = Term::new(config, &TermSize::new(40, 4), loads.clone());
    let mut parser: Processor = Processor::new();
    parser.advance(&mut term, &osc52("c", "?", BEL));
    assert_eq!(*loads.0.lock().unwrap(), 1, "the engine under CopyPaste raised no load");

    // Class 1: a load sent by the engine's own name or by the crate's alias
    // is one type, and the sink answers neither.
    let sink = EventSink::default();
    let answer: Arc<dyn Fn(&str) -> String + Sync + Send> = Arc::new(|text| format!("\x1b]52;c;{text}\x07"));
    sink.send_event(alacritty_terminal::event::Event::ClipboardLoad(ClipboardType::Clipboard, answer.clone()));
    sink.send_event(TerminalEvent::ClipboardLoad(ClipboardType::Selection, answer));
    let replies = sink.0.lock().unwrap();
    assert!(replies.events.is_empty() && !replies.overflow, "the sink queued a clipboard load");
}

/// How a buffer held by synchronized output is replayed in a turn on screen
/// after the reveal (§6.6 `seen`, `synchronized_output`): its 150 ms timeout,
/// its end, or its overflow.
fn replays() -> Vec<(&'static str, Box<dyn Fn(&mut Fed)>)> {
    vec![
        ("its timeout", Box::new(|fed: &mut Fed| {
            fed.turn_at(true, true, Instant::now() + Duration::from_millis(200))
        })),
        ("its end", Box::new(|fed: &mut Fed| {
            fed.queue(SYNC_END);
            fed.turn(true, true);
        })),
        ("its overflow", Box::new(|fed: &mut Fed| {
            fed.queue(&vec![b'\r'; 0x20_0000]);
            fed.turn(true, true);
        })),
    ]
}

/// A copy held by synchronized output is replayed after the reveal, and each
/// way it was fed and replayed, its store must carry `seen == false`.
fn held_copy_cases(fed_while: &str, feed: impl Fn(&mut Fed)) -> Vec<String> {
    let mut wrong = Vec::new();
    for (replay, run) in replays() {
        let mut fed = Fed::new();
        feed(&mut fed);
        if fed.store().is_some() {
            wrong.push(format!("{fed_while}, replayed by {replay}: synchronized output did not hold the copy"));
            continue;
        }
        fed.turn(true, true); // the reveal has found the queue empty: this turn is seen
        run(&mut fed);
        match fed.store() {
            Some((text, false)) if text == "HIDDEN" => {}
            store => wrong.push(format!("{fed_while}, replayed by {replay}: the store is {store:?}")),
        }
    }
    wrong
}

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn a_copy_held_by_synchronized_output_while_hidden_is_unseen_when_replayed() {
    // security.spec0002-g64 probe (a), F-64.1, §8 "seen, synchronized output":
    // the copy after `ESC [ ? 2026 h`, received while the pane is hidden, is
    // replayed in a receive after the reveal. Red at 1834316: the sink stamps
    // `seen` at dispatch, so each replay marks it seen.
    let wrong = held_copy_cases("received while hidden", |fed| {
        fed.turn(false, false);
        fed.queue(&[SYNC_BEGIN, &osc52("c", &base64(b"HIDDEN"), BEL)].concat());
        fed.turn(false, true);
        fed.turn(true, false); // the reveal receive finds the queue empty
    });
    assert!(wrong.is_empty(), "a copy written while hidden was marked seen on its replay:\n{}", wrong.join("\n"));
}

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn a_copy_held_by_synchronized_output_in_the_reveal_receive_is_unseen_when_replayed() {
    // security.spec0002-g64 probe (a'), F-64.1: queued while hidden (the
    // HIDDEN_OUTPUT_WAKE hold), first received in the reveal receive, which
    // the held buffer keeps, and replayed in a later receive on screen. Red at
    // 1834316 for the same reason as the row above.
    let wrong = held_copy_cases("first received in the reveal receive", |fed| {
        fed.turn(false, false);
        fed.queue(&[SYNC_BEGIN, &osc52("c", &base64(b"HIDDEN"), BEL)].concat());
        fed.turn(true, false); // the reveal receive takes it into the buffer
    });
    assert!(wrong.is_empty(), "a copy written while hidden was marked seen on its replay:\n{}", wrong.join("\n"));
}

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn a_copy_queued_while_hidden_past_the_reveal_receives_bound_is_unseen() {
    // security.spec0002-g64 probe (b), F-64.1: more chunks were queued while
    // hidden than one receive takes (OUTPUT_CHUNKS_PER_RECEIVE), so the copy
    // is parsed in the turn after the reveal. The reveal lasts until a receive
    // finds the queue empty, and that receive is still the reveal's. Red at
    // 1834316: the reveal ended with its first receive.
    let mut fed = Fed::new();
    fed.turn(false, false);
    for _ in 0..OUTPUT_CHUNKS_PER_RECEIVE {
        fed.queue(b"filler\r\n");
    }
    fed.queue(&osc52("c", &base64(b"HIDDEN"), BEL));
    fed.turn(true, false); // the reveal receive: the bound's 16 chunks
    assert_eq!(fed.store(), None, "the bound did not hold the copy back");
    fed.turn(true, true);
    assert_eq!(
        fed.store(),
        Some(("HIDDEN".into(), false)),
        "a copy queued while hidden past the reveal receive's bound was marked seen"
    );
}

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn a_copy_received_while_hidden_or_in_the_reveal_receive_is_unseen() {
    // Guard, security.spec0002-g64's positive control: the two paths GREEN 64
    // marks unseen stay unseen, and the rows above can observe `seen == false`.
    let mut fed = Fed::new();
    fed.turn(false, false);
    fed.queue(&osc52("c", &base64(b"HIDDEN"), BEL));
    fed.turn(false, true);
    assert_eq!(fed.store(), Some(("HIDDEN".into(), false)), "a copy received while hidden was marked seen");
    fed.turn(false, false);
    fed.queue(&osc52("c", &base64(b"REVEAL"), BEL));
    fed.turn(true, false);
    assert_eq!(fed.store(), Some(("REVEAL".into(), false)), "a copy in the reveal receive was marked seen");
}

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn a_copy_received_after_the_reveal_found_the_queue_empty_is_seen() {
    // Guard, §8 "the reveal ends at an empty queue" (PROGRAM_COPY_REACHES_THE_CLIPBOARD):
    // once a receive of the reveal has found the queue empty, and a held
    // buffer has been replayed, the next copy is seen. A reveal or a buffer
    // mark that never ended would refuse every later copy of a shown pane and
    // still pass the rows above.
    let copy = osc52("c", &base64(b"SHOWN"), BEL);
    let mut wrong = Vec::new();
    let mut check = |name: &str, fed: &mut Fed| {
        fed.queue(&copy);
        fed.turn(true, true);
        if fed.store() != Some(("SHOWN".into(), true)) {
            wrong.push(name.to_owned());
        }
    };

    let mut fed = Fed::new();
    fed.turn(false, false);
    fed.turn(true, false); // the reveal receive finds the queue empty
    check("after a reveal whose receive found the queue empty", &mut fed);

    let mut fed = Fed::new();
    fed.turn(false, false);
    for _ in 0..=OUTPUT_CHUNKS_PER_RECEIVE {
        fed.queue(b"filler\r\n");
    }
    fed.turn(true, false); // 16 chunks
    fed.turn(true, true); // the 17th, then the queue is empty: the reveal's last receive
    check("after a reveal past the receive bound", &mut fed);

    let mut fed = Fed::new();
    fed.turn(false, false);
    fed.queue(&[SYNC_BEGIN, &osc52("c", &base64(b"HIDDEN"), BEL)].concat());
    fed.turn(false, true);
    fed.turn(true, false);
    fed.turn_at(true, true, Instant::now() + Duration::from_millis(200)); // the buffer replayed
    fed.store();
    check("after a held buffer was replayed", &mut fed);

    assert!(wrong.is_empty(), "a copy from a pane shown and past its reveal was not seen: {wrong:?}");
}

/// The pane hidden, `while_hidden` received, then the reveal receive finds the
/// queue empty: the next turn on screen is seen (§6.6 `seen`).
fn received_while_hidden_then_revealed(fed: &mut Fed, while_hidden: &[u8]) {
    fed.turn(false, false);
    fed.queue(while_hidden);
    fed.turn(false, true);
    fed.turn(true, false);
}

/// The carrying program's own next output after a pass-through: a newline,
/// an SGR reset and a prompt. Its ESC ends an open OSC string.
const PROMPT: &[u8] = b"\r\n\x1b[0m$ ";

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn a_copy_begun_while_hidden_is_unseen_when_a_later_receive_ends_it() {
    // security.spec0002-g79 finding (1), probes T10, T1, T5; R80.1 (§6.6
    // `osc_unseen`, §8 "an OSC string left open while hidden"). An unterminated
    // `ESC ] 52 ; c ; <base64>` waits in the parser across receives; ended after
    // the reveal, whatever ends it, it is still a copy begun unseen. Red at
    // 7bae2f1: the terminator decides, so each store after the reveal is seen.
    let parked = osc52("c", &base64(b"PARKED"), "");
    let mut wrong = Vec::new();
    let unseen = |case: &str, store: Option<(String, bool)>| {
        (store != Some(("PARKED".into(), false))).then(|| format!("{case}: the store is {store:?}"))
    };

    // T10, and T1 with BEL; class 5: every byte that ends an OSC string.
    for (end_name, end) in [
        ("the carrying program's next escape (T10)", PROMPT),
        ("BEL (T1)", BEL.as_bytes()),
        ("ST", ST.as_bytes()),
        ("CAN", CAN.as_bytes()),
        ("SUB", SUB.as_bytes()),
    ] {
        let mut fed = Fed::new();
        received_while_hidden_then_revealed(&mut fed, &parked);
        if let Some(store) = fed.store() {
            wrong.push(format!("ended by {end_name}: a store before its end: {store:?}"));
        }
        fed.queue(end);
        fed.turn(true, true);
        wrong.extend(unseen(&format!("opened while hidden, ended by {end_name} after the reveal"), fed.store()));
    }

    // Opened while hidden, continued by a seen receive, ended by the next.
    let mut fed = Fed::new();
    let payload = base64(b"PARKED");
    received_while_hidden_then_revealed(&mut fed, &osc52("c", &payload[..4], ""));
    fed.queue(&payload.as_bytes()[4..]);
    fed.turn(true, true);
    fed.queue(BEL.as_bytes());
    fed.turn(true, true);
    wrong.extend(unseen("opened while hidden, continued and ended by BEL after the reveal", fed.store()));

    // T5: held by synchronized output while hidden, replayed by its timeout in a
    // seen receive (the buffer's mark clears with the buffer, the OSC string
    // stays open), then ended by BEL.
    let mut fed = Fed::new();
    received_while_hidden_then_revealed(&mut fed, &[SYNC_BEGIN, &parked].concat());
    fed.turn_at(true, true, Instant::now() + Duration::from_millis(200));
    if let Some(store) = fed.store() {
        wrong.push(format!("T5: a store at the replay: {store:?}"));
    }
    fed.queue(BEL.as_bytes());
    fed.turn(true, true);
    wrong.extend(unseen("held by synchronized output while hidden, replayed by its timeout, ended by BEL (T5)", fed.store()));

    // Control, green at 7bae2f1: the T10 bytes ended while still hidden.
    let mut fed = Fed::new();
    fed.turn(false, false);
    fed.queue(&parked);
    fed.turn(false, true);
    fed.queue(PROMPT);
    fed.turn(false, true);
    wrong.extend(unseen("control: ended by the carrying program's next escape while still hidden", fed.store()));

    assert!(wrong.is_empty(), "a copy begun while the pane was hidden was marked seen:\n{}", wrong.join("\n"));
}

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn a_sync_buffer_that_overflows_into_an_open_string_keeps_it_unseen_across_chunks() {
    // Guard, security.spec0002-g81 finding 1, probe T18 (§6.6 `osc_unseen`,
    // §8 "an OSC string left open while hidden"): synchronized output held
    // while hidden, ending in an OSC 52 prefix, overflows on the first seen
    // chunk; its replay leaves the string open, and the buffer's mark clears
    // with the buffer. BEL arrives as the next chunk of the same receive, so
    // only the mark set after each chunk's parse refuses it. One clock for
    // every turn keeps the buffer's 150 ms timeout from replaying it first.
    let now = Instant::now();
    let mut fed = Fed::new();
    fed.turn_at(true, true, now);
    fed.turn_at(false, false, now);
    let prefix = osc52("c", &base64(b"HIDDEN"), "");
    let (head, tail) = prefix.split_at(prefix.len() - 4);
    // Two bytes short of the vendored vte's 2 MiB buffer: the tail's first
    // byte overflows it.
    let held = 0x20_0000 - 2;
    fed.queue(SYNC_BEGIN);
    fed.queue(&[vec![b'\r'; held - head.len()], head.to_vec()].concat());
    fed.turn_at(false, true, now);
    fed.turn_at(true, false, now); // the reveal receive finds the queue empty
    assert_eq!(fed.session.parser.sync_bytes_count(), held, "synchronized output did not hold the prefix");
    fed.queue(tail);
    fed.queue(BEL.as_bytes());
    fed.turn_at(true, true, now);
    assert_eq!(fed.session.parser.sync_bytes_count(), 0, "the buffer did not overflow");
    assert_eq!(
        fed.store(),
        Some(("HIDDEN".into(), false)),
        "a string opened while hidden, replayed by an overflow and ended in the next chunk was marked seen"
    );
}

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn an_osc_string_opened_in_a_seen_parse_is_seen_and_the_mark_ends_with_its_string() {
    // Guard, the other side of R80.1 (PROGRAM_COPY_REACHES_THE_CLIPBOARD, §8
    // "a copy split across seen receives"): a mark set whenever the parser is
    // inside a string refuses a shown program's split copy, and a mark that
    // never clears refuses every later copy of the pane.
    let mut wrong = Vec::new();

    let mut fed = Fed::new();
    received_while_hidden_then_revealed(&mut fed, b"filler\r\n");
    fed.queue(&osc52("c", &base64(b"SHOWN"), ""));
    fed.turn(true, true);
    fed.queue(BEL.as_bytes());
    fed.turn(true, true);
    let store = fed.store();
    if store != Some(("SHOWN".into(), true)) {
        wrong.push(format!("a copy split across two seen receives: the store is {store:?}"));
    }

    let mut fed = Fed::new();
    received_while_hidden_then_revealed(&mut fed, &osc52("c", &base64(b"PARKED"), ""));
    fed.queue(PROMPT);
    fed.turn(true, true);
    fed.store();
    fed.queue(&osc52("c", &base64(b"LATER"), BEL));
    fed.turn(true, true);
    let store = fed.store();
    if store != Some(("LATER".into(), true)) {
        wrong.push(format!("a whole copy in the receive after a parked string ended: the store is {store:?}"));
    }

    assert!(wrong.is_empty(), "a copy opened and ended in seen parses was not seen:\n{}", wrong.join("\n"));
}

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn a_reveal_ends_under_output_that_never_lets_the_queue_read_empty() {
    // A program that redraws without pause keeps its queue from reading empty.
    // The reveal is for what was queued while hidden, which is bounded by the
    // queue, not for everything the program writes from then on.
    let mut fed = Fed::new();
    fed.turn(false, false);
    for _ in 0..OUTPUT_CHUNKS_PER_RECEIVE * 2 + 8 {
        fed.queue(b"filler\r\n");
    }
    fed.queue(&osc52("c", &base64(b"SHOWN"), BEL));
    fed.turn(true, false); // the reveal receive
    fed.turn(true, true); // past everything that could have been queued while hidden
    assert_eq!(fed.store(), None);
    fed.turn(true, true);
    assert_eq!(fed.store(), Some(("SHOWN".into(), true)), "the reveal never ended");
}

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn a_program_copy_notice_never_hides_a_blocked_paste() {
    let mut fed = Fed::new();
    for outcome in [Ok(()), Err(program_copy::Refusal::TooLarge)] {
        fed.session.block_paste_submission();
        fed.session.input_notice = Some(PASTE_RETRY_NOTICE.into());
        fed.session.note_program_copy(outcome);
        let label = fed.session.status_label();
        assert!(label.contains(PASTE_RETRY_NOTICE), "{outcome:?} hid the blocked paste: {label}");
        assert_eq!(label.matches(PASTE_RETRY_NOTICE).count(), 1);
    }
}
