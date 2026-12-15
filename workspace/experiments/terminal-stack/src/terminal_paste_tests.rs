//! The clipboard read of SPEC-0002 §6.5 (`read_outcome`, `read_rule`) against
//! a real X selection owner. Display tests: run under xvfb-run with
//! WAYLAND_DISPLAY unset, as `-- --ignored terminal_paste_tests`. The owner is
//! `xsel` kept in the foreground (`--nodetach`), so its PID is this test's
//! child; it is stopped, continued and killed by that PID only.

use super::*;
use std::{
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

fn read_back() -> String {
    Command::new("xsel")
        .args(["--clipboard", "--output"])
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
        .unwrap_or_default()
}

type Job = Box<dyn FnOnce() + Send>;

/// Run `job` on the one thread that owns FLTK, with a shown window as the
/// Workspace has, so FLTK can request the selection. FLTK is single-threaded,
/// and libtest gives every test its own thread.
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
