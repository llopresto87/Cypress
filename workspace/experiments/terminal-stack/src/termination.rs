//! A termination signal closes the window, so that a logout or a `kill` saves
//! what the window's close button saves: the layout, the size, the folders.
use fltk::{app, prelude::*, window::Window};
use std::{
    io::{self, Read},
    os::fd::IntoRawFd,
    os::unix::net::UnixStream,
    sync::atomic::{AtomicI32, Ordering},
};

/// The write end the handler wakes the closing thread through; it stays open
/// for the life of the process.
static WAKE: AtomicI32 = AtomicI32::new(-1);

/// Only `write` is called: it is async-signal-safe, FLTK's wake is not.
extern "C" fn on_signal(_: libc::c_int) {
    // SAFETY: a one-byte write from a live buffer; a bad descriptor only fails.
    unsafe { libc::write(WAKE.load(Ordering::Relaxed), [0u8].as_ptr().cast(), 1) };
}

/// Closes `window` on the first SIGTERM or SIGHUP, with an open confirmation
/// card, which answers Keep. An open menu ends first, by the user. Each signal
/// is taken once: a second one ends the process at once, as it always did. A
/// signal ignored at the start (`nohup`) stays ignored.
pub(crate) fn close_on_signal(window: &Window) -> io::Result<()> {
    let (mut wait, wake) = UnixStream::pair()?;
    WAKE.store(wake.into_raw_fd(), Ordering::Relaxed);
    let window = window.clone();
    std::thread::Builder::new()
        .name("workspace-termination".into())
        .spawn(move || {
            while wait.read_exact(&mut [0]).is_ok() {
                let mut window = window.clone();
                app::awake_callback(move || {
                    window.hide();
                    if let Some(mut card) = app::modal() {
                        card.hide();
                    }
                });
            }
        })?;
    for signal in [libc::SIGTERM, libc::SIGHUP] {
        // SAFETY: both structures are plain data the calls read or fill, and
        // the handler is a function of the type `sa_sigaction` takes.
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            if libc::sigaction(signal, std::ptr::null(), &mut action) != 0 {
                return Err(io::Error::last_os_error());
            }
            if action.sa_sigaction == libc::SIG_IGN {
                continue;
            }
            action.sa_sigaction = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
            action.sa_flags = libc::SA_RESTART | libc::SA_RESETHAND;
            if libc::sigaction(signal, &action, std::ptr::null_mut()) != 0 {
                return Err(io::Error::last_os_error());
            }
        }
    }
    Ok(())
}
