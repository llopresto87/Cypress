use super::registry::Project;
use crate::Session;
use std::{
    ffi::OsString,
    io,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, TryRecvError},
        Arc, Condvar, Mutex,
    },
    thread,
    time::Instant,
};

type SendGo = Box<dyn FnOnce() -> io::Result<()> + Send>;

struct Approval {
    deadline: Instant,
    send_go: SendGo,
}

#[derive(Default)]
struct LaunchState {
    approval: Option<Approval>,
    outcome: Option<io::Result<()>>,
    committed: bool,
}

#[derive(Default)]
pub(in crate::dynamic_panes) struct Cancellation {
    cancelled: AtomicBool,
    state: Mutex<LaunchState>,
    changed: Condvar,
}

impl Cancellation {
    pub(in crate::dynamic_panes) fn check(&self) -> io::Result<()> {
        if self.cancelled.load(Ordering::Acquire) {
            Err(cancelled())
        } else {
            Ok(())
        }
    }

    pub(super) fn wait_for_authorization(
        &self,
        deadline: Instant,
        send_go: impl FnOnce() -> io::Result<()> + Send + 'static,
        notify: impl FnOnce(),
    ) -> io::Result<()> {
        {
            let mut state = self.state.lock().unwrap();
            self.check()?;
            state.approval = Some(Approval {
                deadline,
                send_go: Box::new(send_go),
            });
        }
        notify();
        let mut state = self.state.lock().unwrap();
        loop {
            self.check()?;
            if let Some(result) = state.outcome.take() {
                return result;
            }
            let now = Instant::now();
            if now >= deadline {
                state.approval.take();
                return Err(expired());
            }
            // Native invalidation never waits for this lock. The short check
            // also covers a cancellation notification between check and wait.
            let delay = deadline
                .saturating_duration_since(now)
                .min(std::time::Duration::from_millis(5));
            (state, _) = self.changed.wait_timeout(state, delay).unwrap();
        }
    }

    fn approve(&self) -> bool {
        let Ok(mut state) = self.state.try_lock() else {
            fltk::app::awake();
            return false;
        };
        let Some(approval) = state.approval.take() else {
            return state.committed;
        };
        let result = self.check().and_then(|()| {
            if Instant::now() >= approval.deadline {
                return Err(expired());
            }
            // Only the UI thread writes GO, after checking native ownership
            // and draining pending actions. The socket write is nonblocking.
            (approval.send_go)()
        });
        state.committed = result.is_ok();
        state.outcome = Some(result);
        self.changed.notify_one();
        state.committed
    }

    fn was_committed(&self) -> bool {
        self.state.lock().unwrap().committed
    }

    pub(in crate::dynamic_panes) fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
        self.changed.notify_one();
    }
}

fn expired() -> io::Error {
    io::Error::new(
        io::ErrorKind::TimedOut,
        "The console startup authorization expired",
    )
}

fn cancelled() -> io::Error {
    io::Error::new(io::ErrorKind::Interrupted, "Console launch cancelled")
}

pub(in crate::dynamic_panes) struct Job {
    cancel: Arc<Cancellation>,
    result: Receiver<Result<Session, String>>,
}

impl Job {
    pub(in crate::dynamic_panes) fn start(
        project: &Project,
        executable: PathBuf,
        arguments: Vec<OsString>,
        size: crate::terminal_geometry::TerminalSize,
        admission: crate::terminal_admission::Lease,
    ) -> io::Result<Self> {
        let project = project.try_clone()?;
        let cancel = Arc::new(Cancellation::default());
        let worker_cancel = cancel.clone();
        let (sender, result) = mpsc::sync_channel(1);
        thread::Builder::new()
            .name("registered-console-launch".into())
            .spawn(move || {
                let result = project
                    .launch(&executable, &arguments, size, admission, &worker_cancel)
                    .map_err(|error| error.to_string());
                if let Err(mpsc::SendError(Ok(session))) = sender.send(result) {
                    let _ = session.abort_registered_startup();
                }
                fltk::app::awake();
            })?;
        Ok(Self { cancel, result })
    }

    pub(in crate::dynamic_panes) fn cancellation(&self) -> std::sync::Weak<Cancellation> {
        Arc::downgrade(&self.cancel)
    }

    pub(in crate::dynamic_panes) fn cancel(&self) {
        self.cancel.cancel();
    }

    pub(in crate::dynamic_panes) fn is_cancelled(&self) -> bool {
        self.cancel.check().is_err()
    }

    pub(in crate::dynamic_panes) fn approve(&self) -> bool {
        self.cancel.approve()
    }

    pub(in crate::dynamic_panes) fn finish_on_exit(
        &self,
        deadline: Instant,
    ) -> Option<Result<Session, String>> {
        self.cancel();
        if self.cancel.was_committed() {
            self.result
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .ok()
        } else {
            self.poll()
        }
    }

    pub(in crate::dynamic_panes) fn poll(&self) -> Option<Result<Session, String>> {
        match self.result.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Disconnected) => Some(Err("Console launch worker stopped".into())),
            Err(TryRecvError::Empty) => None,
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_invalidation_between_ready_and_ui_approval_withholds_go() {
        let cancellation = Cancellation::default();
        let focus = crate::dynamic_panes::Focus::default();
        let cancellation = Arc::new(cancellation);
        focus
            .pending_startup
            .replace(Some(Arc::downgrade(&cancellation)));
        let result = cancellation.wait_for_authorization(
            Instant::now() + std::time::Duration::from_secs(1),
            || panic!("invalidated launch sent GO"),
            || {
                focus.set_window_active(false);
                focus.set_window_active(true);
                cancellation.approve();
            },
        );
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Interrupted);
        assert!(!cancellation.was_committed());
    }

    #[test]
    fn expired_approval_does_not_send_go() {
        let cancellation = Cancellation::default();
        let result = cancellation.wait_for_authorization(
            Instant::now(),
            || panic!("expired GO"),
            || {
                cancellation.approve();
            },
        );
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
        assert!(!cancellation.was_committed());
    }

    #[test]
    fn completed_go_preserves_shutdown_obligation_after_cancellation() {
        let cancellation = Cancellation::default();
        cancellation
            .wait_for_authorization(
                Instant::now() + std::time::Duration::from_secs(1),
                || Ok(()),
                || {
                    cancellation.approve();
                },
            )
            .unwrap();
        cancellation.cancel();
        assert!(cancellation.check().is_err());
        assert!(cancellation.was_committed());
    }
}
