//! The clipboard read of SPEC-0002 §6.5 (`read_outcome`, `read_rule`).
//!
//! Display tests, against a real X selection owner: run under xvfb-run with
//! WAYLAND_DISPLAY unset, as `-- --ignored terminal_paste_tests`. An owner is
//! `xsel` kept in the foreground (`--nodetach`), or, for a legacy owner that
//! offers only STRING, a python-xlib script; either is this test's child,
//! stopped, continued and killed by its PID only.
//!
//! In-process tests, with no display: the reads a backend without X11 makes
//! (Wayland, macOS, Windows; none of them runs in this cycle, SPEC-0002 §5
//! Compatibility). They run in the ordinary `cargo test`, where FLTK has opened
//! no display, so no X11 reader can answer.

use super::*;
use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
    sync::{mpsc, Mutex, OnceLock},
    time::{Duration, Instant},
};

/// One CLIPBOARD on the display: the tests take turns owning it.
static CLIPBOARD: Mutex<()> = Mutex::new(());

struct Owner(Child);

impl Owner {
    /// `xsel` owning CLIPBOARD with `text`, answering once it reads back.
    fn new(text: &str) -> Self {
        assert!(std::env::var_os("WAYLAND_DISPLAY").is_none(), "WAYLAND_DISPLAY must be unset");
        let mut child = Command::new("xsel")
            .args(["--nodetach", "--clipboard", "--input"])
            .stdin(Stdio::piped())
            .spawn()
            .expect("xsel on the test display");
        {
            use std::io::Write;
            let mut stdin = child.stdin.take().unwrap();
            stdin.write_all(text.as_bytes()).unwrap();
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        while read_back() != text {
            assert!(Instant::now() < deadline, "xsel never owned the clipboard");
            std::thread::sleep(Duration::from_millis(20));
        }
        Self(child)
    }

    /// A legacy owner of CLIPBOARD: it lists TARGETS as STRING only, refuses
    /// UTF8_STRING (property None) and answers STRING with `bytes`.
    fn string_only(bytes: &[u8]) -> Self {
        Self::legacy(bytes, "once")
    }

    fn legacy(bytes: &[u8], refusals: &str) -> Self {
        assert!(std::env::var_os("WAYLAND_DISPLAY").is_none(), "WAYLAND_DISPLAY must be unset");
        let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        let mut child = Command::new("python3")
            .args(["-c", STRING_ONLY_OWNER, &hex, refusals])
            .stdout(Stdio::piped())
            .spawn()
            .expect("python3 with python-xlib on the test display");
        let mut ready = String::new();
        BufReader::new(child.stdout.take().unwrap()).read_line(&mut ready).unwrap();
        assert_eq!(ready.trim(), "owner", "the STRING-only owner never owned the clipboard");
        Self(child)
    }

    /// The same legacy owner, answering every refused target with a second,
    /// identical refusal.
    fn string_only_refusing_twice(bytes: &[u8]) -> Self {
        Self::legacy(bytes, "twice")
    }

    fn signal(&self, name: &str) {
        let status = Command::new("kill").args([name, &self.0.id().to_string()]).status().unwrap();
        assert!(status.success(), "kill {name} {}", self.0.id());
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        let _ = Command::new("kill").args(["-CONT", &self.0.id().to_string()]).status();
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

const STRING_ONLY_OWNER: &str = r#"
import sys
from Xlib import X, Xatom, display
from Xlib.protocol import event
data = bytes.fromhex(sys.argv[1])
d = display.Display()
w = d.screen().root.create_window(0, 0, 1, 1, 0, X.CopyFromParent)
clipboard, targets = d.intern_atom("CLIPBOARD"), d.intern_atom("TARGETS")
w.set_selection_owner(clipboard, X.CurrentTime)
assert d.get_selection_owner(clipboard) == w
print("owner", flush=True)
while True:
    e = d.next_event()
    if e.type == X.SelectionClear:
        break
    if e.type != X.SelectionRequest:
        continue
    prop = e.property or e.target
    if e.target == targets:
        e.requestor.change_property(prop, Xatom.ATOM, 32, [targets, Xatom.STRING])
    elif e.target == Xatom.STRING:
        e.requestor.change_property(prop, Xatom.STRING, 8, data)
    else:
        prop = X.NONE
    for _ in range(2 if prop == X.NONE and sys.argv[2] == "twice" else 1):
        e.requestor.send_event(event.SelectionNotify(time=e.time, requestor=e.requestor,
            selection=e.selection, target=e.target, property=prop))
    d.flush()
"#;

/// An owner that sends its text by INCR and, as xsel 1.2.1 does, one more
/// SelectionNotify after the zero-length chunk: here 200 ms later, a delay the
/// server's scheduling can give any owner. Prints whether that write failed.
const TRAILING_NOTIFY_OWNER: &str = r#"
import time
from Xlib import X, display, error
from Xlib.protocol import event
d = display.Display()
w = d.screen().root.create_window(0, 0, 1, 1, 0, X.CopyFromParent)
utf8 = d.intern_atom("UTF8_STRING")
w.set_selection_owner(d.intern_atom("CLIPBOARD"), X.CurrentTime)
d.sync()
print("owner", flush=True)
while (e := d.next_event()).type != X.SelectionRequest:
    pass
r, prop = e.requestor, e.property
def notify(**on_error):
    r.send_event(event.SelectionNotify(time=e.time, requestor=r, selection=e.selection,
        target=e.target, property=prop), **on_error)
r.change_attributes(event_mask=X.PropertyChangeMask)
r.change_property(prop, d.intern_atom("INCR"), 32, [4])
notify()
for chunk in (b"text", b""):
    while (n := d.next_event()).type != X.PropertyNotify or n.state != X.PropertyDelete:
        pass
    r.change_property(prop, utf8, 8, chunk)
d.sync()
time.sleep(0.2)
failed = error.CatchError(error.BadWindow)
notify(onerror=failed)
d.sync()
print("BadWindow" if failed.get_error() else "delivered", flush=True)
"#;

/// An owner that starts an INCR transfer and then writes one-byte chunks for
/// 3 s without waiting for further deletes, so the reader always has an event pending.
const FLOODING_OWNER: &str = r#"
import struct, time
from Xlib import X, display
from Xlib.protocol import event
d = display.Display()
w = d.screen().root.create_window(0, 0, 1, 1, 0, X.CopyFromParent)
utf8 = d.intern_atom("UTF8_STRING")
w.set_selection_owner(d.intern_atom("CLIPBOARD"), X.CurrentTime)
d.sync()
print("owner", flush=True)
while (e := d.next_event()).type != X.SelectionRequest:
    pass
e.requestor.change_attributes(event_mask=X.PropertyChangeMask)
e.requestor.change_property(e.property, d.intern_atom("INCR"), 32, [4])
e.requestor.send_event(event.SelectionNotify(time=e.time, requestor=e.requestor,
    selection=e.selection, target=e.target, property=e.property))
while (n := d.next_event()).type != X.PropertyNotify or n.state != X.PropertyDelete:
    pass
e.requestor.change_attributes(event_mask=0)
d.sync()
# Packed ChangeProperty requests: python-xlib builds them too slowly to flood.
chunk = struct.pack("=BBHIIIB3xI4s", 18, 0, 7, e.requestor.id, e.property, utf8, 8, 1, b"x")
d.display.socket.setblocking(True)
end = time.monotonic() + 3
while time.monotonic() < end:
    d.display.socket.sendall(chunk * 200)
"#;

/// `xsel -b`, bounded: while the app owns CLIPBOARD its toolkit thread answers
/// only during a job, so an unbounded read would wait for good.
fn read_back() -> String {
    Command::new("timeout")
        .args(["2", "xsel", "--clipboard", "--output"])
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
        .unwrap_or_default()
}

type Job = Box<dyn FnOnce() + Send>;

/// Run `job` on the one thread that owns FLTK, with a shown window as the
/// Workspace has, so FLTK can request and own the selection. FLTK is
/// single-threaded, and libtest gives every test its own thread. FLTK's
/// pending events are handled first, as the Workspace's loop would have
/// between a copy and a later paste (a SelectionClear among them).
fn on_toolkit<R: Send + 'static>(job: impl FnOnce() -> R + Send + 'static) -> R {
    static JOBS: OnceLock<Mutex<mpsc::Sender<Job>>> = OnceLock::new();
    let jobs = JOBS.get_or_init(|| {
        let (send, receive) = mpsc::channel::<Job>();
        std::thread::spawn(move || {
            use fltk::prelude::*;
            let _app = fltk::app::App::default();
            let mut window = fltk::window::Window::new(0, 0, 200, 80, "Clipboard read");
            window.end();
            window.show();
            for _ in 0..10 {
                let _ = fltk::app::wait_for(0.02);
            }
            for job in receive {
                job();
            }
        });
        Mutex::new(send)
    });
    let (done, result) = mpsc::channel();
    jobs.lock()
        .unwrap()
        .send(Box::new(move || {
            for _ in 0..3 {
                let _ = fltk::app::wait_for(0.0);
            }
            let _ = done.send(job());
        }))
        .unwrap();
    result.recv().expect("the toolkit thread ran the job")
}

#[cfg(not(target_os = "macos"))]
#[test]
#[ignore = "requires a display: run under xvfb-run"]
fn a_clipboard_owner_that_never_answers_reads_as_timed_out() {
    let _turn = CLIPBOARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let owner = Owner::new("text the owner never sends");
    owner.signal("-STOP");
    assert_eq!(on_toolkit(clipboard_text), Err(PasteError::TimedOut));
}

#[cfg(not(target_os = "macos"))]
#[test]
#[ignore = "requires a display: run under xvfb-run"]
fn a_late_reply_is_never_taken_by_the_next_read() {
    let _turn = CLIPBOARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut late = Owner::new("late text");
    late.signal("-STOP");
    let _ = on_toolkit(clipboard_text);     // times out; the request stays queued at the owner
    late.signal("-CONT");                   // it answers that old request now
    std::thread::sleep(Duration::from_millis(200));
    // The abandoned request must not end the owner with BadWindow either.
    assert_eq!(late.0.try_wait().unwrap(), None, "the late reply ended the clipboard's owner");
    let _current = Owner::new("current text");
    assert_eq!(on_toolkit(clipboard_text), Ok(Some("current text".to_owned())));
}

#[cfg(not(target_os = "macos"))]
#[test]
#[ignore = "requires a display: run under xvfb-run"]
fn a_finished_transfer_leaves_the_owner_a_window_to_write_to() {
    // CLIPBOARD_WITHIN_THE_LIMIT_PASTES_EVERY_TIME: an owner ended by BadWindow
    // takes the clipboard with it, and every later paste finds no text.
    let _turn = CLIPBOARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut child = Command::new("python3")
        .args(["-c", TRAILING_NOTIFY_OWNER])
        .stdout(Stdio::piped())
        .spawn()
        .expect("python3 with python-xlib on the test display");
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let _owner = Owner(child);
    assert_eq!(lines.next().unwrap().unwrap(), "owner");
    assert_eq!(on_toolkit(clipboard_text), Ok(Some("text".to_owned())));
    assert_eq!(lines.next().unwrap().unwrap(), "delivered");
}

#[cfg(not(target_os = "macos"))]
#[test]
#[ignore = "requires a display: run under xvfb-run"]
fn a_clipboard_over_the_limit_is_too_large_on_every_read() {
    // OVER_LIMIT_PASTE_SAYS_IT_EXCEEDS_THE_LIMIT: each read stops part-way
    // through INCR, and the next one must not take a chunk for the whole text.
    let _turn = CLIPBOARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let _owner = Owner::new(&"x".repeat(3_000_000));
    for read in 1..=3 {
        let result = on_toolkit(clipboard_text).map(|text| text.map(|text| text.len()));
        assert_eq!(result, Err(PasteError::TooLarge), "read {read}");
    }
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires a display: run under xvfb-run"]
fn a_read_after_one_that_timed_out_part_way_is_whole() {
    // CLIPBOARD_WITHIN_THE_LIMIT_PASTES_EVERY_TIME, the same owner both times.
    let _turn = CLIPBOARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    // Deadlines that end the first read before, during and after its transfer.
    let _owner = Owner::new(&"y".repeat(60_000));
    let mut abandoned = 0;
    let mut cut = Vec::new();
    for deadline in (100..=3_000).step_by(100).map(Duration::from_micros) {
        let first = on_toolkit(move || x11::selection_text(x11::Selection::Clipboard, deadline));
        abandoned += usize::from(first == Some(Err(PasteError::TimedOut)));
        let next = on_toolkit(clipboard_text).map(|text| text.map(|text| text.len()));
        if next != Ok(Some(60_000)) {
            cut.push((deadline, next));
        }
    }
    assert!(abandoned > 0, "no first read was abandoned");
    assert!(cut.is_empty(), "reads after an abandoned one: {cut:?}");
}

#[cfg(not(target_os = "macos"))]
#[test]
#[ignore = "requires a display: run under xvfb-run"]
fn an_owner_that_floods_events_cannot_hold_the_read_past_its_deadline() {
    let _turn = CLIPBOARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut child = Command::new("python3")
        .args(["-c", FLOODING_OWNER])
        .stdout(Stdio::piped())
        .spawn()
        .expect("python3 with python-xlib on the test display");
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let _owner = Owner(child);
    assert_eq!(lines.next().unwrap().unwrap(), "owner");
    let (result, took) = on_toolkit(|| {
        let start = Instant::now();
        (clipboard_text(), start.elapsed())
    });
    assert_eq!(result, Err(PasteError::TimedOut));
    assert!(took < READ_DEADLINE * 2, "the flooding owner held the read for {took:?}");
}

#[cfg(not(target_os = "macos"))]
#[test]
#[ignore = "requires a display: run under xvfb-run"]
fn two_processes_reading_one_owner_at_once_each_get_the_whole_text() {
    // CLIPBOARD_WITHIN_THE_LIMIT_PASTES_EVERY_TIME, two Workspaces: xsel tells
    // its transfers apart by property name only. The peer is this same test,
    // started again with PEER set, and makes the same reads.
    const PEER: &str = "CYPRESS_TEST_PASTE_PEER";
    let _turn = CLIPBOARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let first = std::env::var_os(PEER).is_none().then(|| {
        let owner = Owner::new(&"y".repeat(60_000));
        let name = std::thread::current().name().unwrap().to_owned();
        let peer = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", &name])
            .env(PEER, "1")
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        (owner, peer)
    });
    let cut: Vec<_> = (0..1_000)
        .map(|_| on_toolkit(clipboard_text).map(|text| text.map(|text| text.len())))
        .filter(|read| *read != Ok(Some(60_000)))
        .collect();
    let peer_passed = first.is_none_or(|(_owner, mut peer)| peer.wait().unwrap().success());
    assert!(cut.is_empty() && peer_passed, "cut reads: {cut:?}, peer passed: {peer_passed}");
}

#[cfg(not(target_os = "macos"))]
#[test]
#[ignore = "requires a display: run under xvfb-run"]
fn a_copy_made_by_the_app_itself_reads_back_as_that_copy() {
    let _turn = CLIPBOARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    on_toolkit(|| copy("own copy"));
    let (own, took) = on_toolkit(|| {
        let start = Instant::now();
        (clipboard_text(), start.elapsed())
    });
    assert_eq!(own, Ok(Some("own copy".to_owned())), "the read waited on the app itself");
    assert!(took < READ_DEADLINE / 3, "the app's own copy took {took:?} to read");
    // Guard: once another program copies, the app's old copy is not served.
    let _other = Owner::new("another program's copy");
    assert_eq!(on_toolkit(clipboard_text), Ok(Some("another program's copy".to_owned())));
    // The app copies over that program and reads in the same batch, no event
    // handled between: FLTK's copy is not flushed yet, and the ownership
    // question must still see it, or the other program's text is served.
    let (same_batch, took) = on_toolkit(|| {
        copy("copied and read at once");
        let start = Instant::now();
        (clipboard_text(), start.elapsed())
    });
    assert_eq!(same_batch, Ok(Some("copied and read at once".to_owned())),
               "a read in the same batch as the app's own copy missed it");
    assert!(took < READ_DEADLINE / 3, "a read in the same batch as the app's own copy took {took:?}");
}

#[cfg(not(target_os = "macos"))]
#[test]
#[ignore = "requires a display: run under xvfb-run"]
fn copy_refuses_text_with_nul_before_the_toolkit() {
    // COPY_REFUSES_NUL_AT_THE_TOOLKIT_BOUNDARY (A6). While the guard is
    // missing, `A\0B` makes FLTK read one byte past its C string inside this
    // process (AC-6 itself); the bytes stay on the private display.
    let _turn = CLIPBOARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    for text in ["A\0B", "\0", "AB\0"] {
        let _owner = Owner::new("BEFORE");
        let copied = on_toolkit(move || copy(text));
        on_toolkit(|| ());      // FLTK's requests reach the server, as in the app's next turn
        let now = read_back();
        assert!(!copied && now == "BEFORE",
                "copy({text:?}) returned {copied} and the clipboard reads {now:?}, not BEFORE");
    }
}

#[cfg(not(target_os = "macos"))]
#[test]
#[ignore = "requires a display: run under xvfb-run"]
fn an_owner_that_offers_only_string_is_read_as_its_ascii_text() {
    let _turn = CLIPBOARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let _legacy = Owner::string_only(b"text from a legacy owner");
    assert_eq!(on_toolkit(clipboard_text), Ok(Some("text from a legacy owner".to_owned())));
    // Guard: STRING is Latin-1; a byte above ASCII is refused, never repaired.
    let _latin1 = Owner::string_only(b"caf\xe9");
    assert_eq!(on_toolkit(clipboard_text), Err(PasteError::InvalidText));
    // Guard: only ASCII STRING is read, so bytes that are also valid UTF-8
    // ("café" in UTF-8, "cafÃ©" in Latin-1) are refused too, never guessed at.
    let _utf8_shaped = Owner::string_only(b"caf\xc3\xa9");
    assert_eq!(on_toolkit(clipboard_text), Err(PasteError::InvalidText));
}

#[cfg(not(target_os = "macos"))]
#[test]
#[ignore = "requires a display: run under xvfb-run"]
fn a_repeated_refusal_of_utf8_is_not_taken_as_the_string_answer() {
    // The reply to the STRING request is the one naming STRING: an owner that
    // refuses UTF8_STRING twice leaves a second refusal queued, which must not
    // be read as "no text".
    let _turn = CLIPBOARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let _legacy = Owner::string_only_refusing_twice(b"text after two refusals");
    assert_eq!(on_toolkit(clipboard_text), Ok(Some("text after two refusals".to_owned())));
}

#[test]
fn without_an_x11_answer_primary_text_is_the_workspace_selection_at_once() {
    // CONSOLE_SELECTION_IS_WHAT_MIDDLE_CLICK_PASTES, the branch with no X11
    // (Wayland, macOS, Windows): FLTK has opened no display in this process,
    // so no reader answers and the Workspace selection comes back as it is.
    // Never under --include-ignored: the display tests open one.
    let at_once = Duration::from_millis(250); // a third of the 750 ms read deadline
    let start = Instant::now();
    let selected = primary_text(Some("selected in a console"));
    let took = start.elapsed();
    assert_eq!(selected, Ok(Some("selected in a console".to_owned())),
               "a middle click without X11 did not paste the Workspace selection");
    assert!(took < at_once, "the Workspace selection took {took:?} to read");
    let start = Instant::now();
    let nothing = primary_text(None);
    let took = start.elapsed();
    assert_eq!(nothing, Ok(None), "an empty Workspace selection read as something");
    assert!(took < at_once, "an empty Workspace selection took {took:?} to read");
}

#[cfg(not(target_os = "macos"))]
#[test]
fn a_toolkit_read_that_cannot_answer_later_is_empty_at_once() {
    // WAYLAND_EMPTY_CLIPBOARD_IS_REPORTED_AT_ONCE: where FLTK's paste delivers
    // inside the call or never (Wayland, Windows), nothing delivered is "no
    // text" now, not a wait that ends in a timeout.
    assert_eq!(toolkit_outcome(None, false), Some(Ok(None)),
               "a read that cannot answer later still waits");
    // Guards: X11 can answer later, so it waits; a delivery ends the read as it is.
    assert_eq!(toolkit_outcome(None, true), None, "an X11 read stopped waiting");
    for waits in [false, true] {
        let delivered = || Some(Ok(Some("delivered".to_owned())));
        assert_eq!(toolkit_outcome(delivered(), waits), delivered(), "waits {waits}");
        assert_eq!(toolkit_outcome(Some(Err(PasteError::TooLarge)), waits),
                   Some(Err(PasteError::TooLarge)), "waits {waits}");
    }
}

#[test]
fn a_newer_selection_in_a_document_or_field_is_what_a_middle_click_pastes() {
    let paste = |held: &str, shared, workspace| owned_primary_text(held.as_bytes(), shared, workspace);
    // A field or the reader took PRIMARY after the console selection did.
    assert_eq!(paste("name.txt", Some("rm -rf build"), Some("rm -rf build")), Ok(Some("name.txt".into())));
    assert_eq!(paste("name.txt", None, None), Ok(Some("name.txt".into())));
    // The console selection still holds it, or its pane has closed.
    assert_eq!(paste("ls", Some("ls"), Some("ls")), Ok(Some("ls".into())));
    assert_eq!(paste("ls", Some("ls"), None), Ok(None));
}
