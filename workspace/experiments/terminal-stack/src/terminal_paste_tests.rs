//! The clipboard read of SPEC-0002 §6.5 (`read_outcome`, `read_rule`) against
//! a real X selection owner. Display tests: run under xvfb-run with
//! WAYLAND_DISPLAY unset, as `-- --ignored terminal_paste_tests`. An owner is
//! `xsel` kept in the foreground (`--nodetach`), or, for a legacy owner that
//! offers only STRING, a python-xlib script; either is this test's child,
//! stopped, continued and killed by its PID only.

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
        assert!(std::env::var_os("WAYLAND_DISPLAY").is_none(), "WAYLAND_DISPLAY must be unset");
        let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        let mut child = Command::new("python3")
            .args(["-c", STRING_ONLY_OWNER, &hex])
            .stdout(Stdio::piped())
            .spawn()
            .expect("python3 with python-xlib on the test display");
        let mut ready = String::new();
        BufReader::new(child.stdout.take().unwrap()).read_line(&mut ready).unwrap();
        assert_eq!(ready.trim(), "owner", "the STRING-only owner never owned the clipboard");
        Self(child)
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
    e.requestor.send_event(event.SelectionNotify(time=e.time, requestor=e.requestor,
        selection=e.selection, target=e.target, property=prop))
    d.flush()
"#;

fn read_back() -> String {
    Command::new("xsel")
        .args(["--clipboard", "--output"])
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
    let late = Owner::new("late text");
    late.signal("-STOP");
    let _ = on_toolkit(clipboard_text);     // times out; the request stays queued at the owner
    late.signal("-CONT");                   // it answers that old request now
    std::thread::sleep(Duration::from_millis(200));
    let _current = Owner::new("current text");
    assert_eq!(on_toolkit(clipboard_text), Ok(Some("current text".to_owned())));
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
}
