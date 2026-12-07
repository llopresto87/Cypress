use super::launch::Cancellation;
use std::{
    fs::{self, DirBuilder, File},
    io::{self, Read, Write},
    os::{
        fd::AsRawFd,
        unix::{
            fs::DirBuilderExt,
            net::{UnixListener, UnixStream},
        },
    },
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

const LIMIT: Duration = Duration::from_millis(750);
const MAX_ERROR: usize = 2048;
const READY: u8 = 1;
const FAILED: u8 = 2;
const GO: u8 = 3;

pub(super) struct Startup {
    listener: UnixListener,
    directory: PathBuf,
    socket: PathBuf,
}

impl Startup {
    pub(super) fn listen() -> io::Result<Self> {
        Self::listen_in(Path::new(crate::SHELL_SCRATCH_BASE), "cypress-pty-")
    }

    fn listen_in(base: &Path, prefix: &str) -> io::Result<Self> {
        let mut random = File::open("/dev/urandom")?;
        let directory = loop {
            let mut bytes = [0; 16];
            random.read_exact(&mut bytes)?;
            let suffix: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
            let path = base.join(format!("{prefix}{suffix}"));
            match DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => break path,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        };
        let socket = directory.join("startup");
        // Construct the guard before setting flags so all failure paths clean up.
        let listener = match UnixListener::bind(&socket) {
            Ok(listener) => listener,
            Err(error) => {
                let _ = fs::remove_dir(&directory);
                return Err(error);
            }
        };
        let startup = Self {
            listener,
            directory,
            socket,
        };
        startup.listener.set_nonblocking(true)?;
        Ok(startup)
    }

    pub(super) fn path(&self) -> &Path {
        &self.socket
    }

    pub(super) fn check(&self, helper_pid: i32, cancel: &Cancellation) -> io::Result<()> {
        let deadline = Instant::now() + LIMIT;
        let mut stream = loop {
            cancel.check()?;
            if Instant::now() >= deadline {
                return Err(timed_out());
            }
            match self.listener.accept() {
                Ok((stream, _)) if peer_matches(&stream, helper_pid)? => break stream,
                Ok(_) => continue,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        };
        stream.set_nonblocking(false)?;
        set_read_deadline(&stream, deadline)?;
        let mut status = [0];
        stream.read_exact(&mut status).map_err(|error| {
            io::Error::other(format!(
                "No verified startup from the console helper: {error}"
            ))
        })?;
        match status[0] {
            READY => {
                let mut authorization = stream.try_clone()?;
                authorization.set_nonblocking(true)?;
                cancel.wait_for_authorization(
                    deadline,
                    move || match authorization.write(&[GO])? {
                        1 => Ok(()),
                        _ => Err(io::Error::new(
                            io::ErrorKind::WriteZero,
                            "The helper did not receive authorization",
                        )),
                    },
                    fltk::app::awake,
                )?;
                stream.set_nonblocking(false)?;
            }
            FAILED => return Err(read_failure(&mut stream)?),
            _ => return Err(io::Error::other("Invalid console launcher status")),
        }
        set_read_deadline(&stream, deadline)?;
        match stream.read(&mut status)? {
            0 => Ok(()), // Authorized exec closes the close-on-exec socket.
            1 if status[0] == FAILED => Err(read_failure(&mut stream)?),
            _ => Err(io::Error::other("Invalid console launcher completion")),
        }
    }

    pub(super) fn report(
        path: &Path,
        expected_parent: i32,
        launch: impl FnOnce(&mut dyn FnMut() -> io::Result<()>) -> io::Result<()>,
    ) -> io::Result<()> {
        let mut stream = UnixStream::connect(path)?;
        if !peer_matches(&stream, expected_parent)? {
            return Err(io::Error::other(
                "The startup socket does not belong to the launcher parent",
            ));
        }
        let flags = rustix::io::fcntl_getfd(&stream)?;
        rustix::io::fcntl_setfd(&stream, flags | rustix::io::FdFlags::CLOEXEC)?;
        let mut ready = || {
            stream.set_write_timeout(Some(LIMIT))?;
            stream.write_all(&[READY])?;
            stream.set_read_timeout(Some(LIMIT))?;
            let mut action = [0];
            stream.read_exact(&mut action)?;
            if action != [GO] {
                return Err(io::Error::other(
                    "Console launch authorization was withdrawn",
                ));
            }
            Ok(())
        };
        let result = launch(&mut ready);
        if let Err(error) = &result {
            let message = error.to_string();
            let bytes = message.as_bytes();
            stream.set_write_timeout(Some(LIMIT))?;
            let size = bytes.len().min(MAX_ERROR);
            stream.write_all(&[FAILED])?;
            stream.write_all(&(size as u16).to_le_bytes())?;
            stream.write_all(&bytes[..size])?;
            // Keep the connection alive long enough for the parent to
            // authenticate this peer even when validation fails immediately.
            stream.set_read_timeout(Some(LIMIT))?;
            let _ = stream.read(&mut [0_u8; 1]);
        }
        result
    }
}

fn timed_out() -> io::Error {
    io::Error::new(
        io::ErrorKind::TimedOut,
        "The console launcher did not confirm startup",
    )
}

fn set_read_deadline(stream: &UnixStream, deadline: Instant) -> io::Result<()> {
    let remaining = deadline
        .checked_duration_since(Instant::now())
        .ok_or_else(timed_out)?;
    stream.set_read_timeout(Some(remaining))
}

fn read_failure(stream: &mut UnixStream) -> io::Result<io::Error> {
    let mut length = [0; 2];
    stream.read_exact(&mut length)?;
    let length = usize::from(u16::from_le_bytes(length));
    if length > MAX_ERROR {
        return Err(io::Error::other("Invalid console launcher error length"));
    }
    let mut bytes = vec![0; length];
    stream.read_exact(&mut bytes)?;
    Ok(io::Error::other(
        String::from_utf8_lossy(&bytes).into_owned(),
    ))
}

#[cfg(target_os = "macos")]
fn peer_matches(stream: &UnixStream, expected: i32) -> io::Result<bool> {
    let mut pid: libc::pid_t = 0;
    let mut length = std::mem::size_of_val(&pid) as libc::socklen_t;
    // LOCAL_PEERPID returns the peer process id into initialized storage.
    let result = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_LOCAL,
            libc::LOCAL_PEERPID,
            (&mut pid as *mut libc::pid_t).cast(),
            &mut length,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(length as usize == std::mem::size_of_val(&pid) && pid == expected)
}

#[cfg(target_os = "linux")]
fn peer_matches(stream: &UnixStream, expected: i32) -> io::Result<bool> {
    let mut credentials = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut length = std::mem::size_of_val(&credentials) as libc::socklen_t;
    // SO_PEERCRED returns the Unix peer's credentials into initialized storage.
    let result = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&mut credentials as *mut libc::ucred).cast(),
            &mut length,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(length as usize == std::mem::size_of_val(&credentials) && credentials.pid == expected)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn peer_matches(_: &UnixStream, _: i32) -> io::Result<bool> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Authenticated console startup is unavailable on this platform",
    ))
}

impl Drop for Startup {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.socket);
        let _ = fs::remove_dir(&self.directory);
    }
}

#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
mod tests {
    use super::*;

    fn test_startup() -> io::Result<Startup> {
        // The build sandbox allows the test temp directory, whose longer
        // path needs a short prefix to fit a Unix-domain socket address.
        Startup::listen_in(&std::env::temp_dir(), "p-")
    }

    #[test]
    fn pre_authorization_failure_does_not_count_as_exec() -> io::Result<()> {
        let startup = test_startup()?;
        let path = startup.path().to_path_buf();
        let helper = thread::spawn(move || {
            Startup::report(&path, std::process::id() as i32, |_| {
                Err(io::Error::other("registered folder replaced"))
            })
        });
        let result = startup.check(std::process::id() as i32, &Cancellation::default());
        assert!(helper.join().unwrap().is_err());
        assert_eq!(
            result.unwrap_err().to_string(),
            "registered folder replaced"
        );
        Ok(())
    }

    #[test]
    fn cancellation_with_helper_waiting_withholds_exec_authorization() -> io::Result<()> {
        let startup = test_startup()?;
        let path = startup.path().to_path_buf();
        let cancel = Cancellation::default();
        let (connected, wait) = std::sync::mpsc::sync_channel(0);
        let helper = thread::spawn(move || {
            Startup::report(&path, std::process::id() as i32, |ready| {
                connected.send(()).unwrap();
                ready()?;
                panic!("cancelled helper was authorized to execute")
            })
        });
        wait.recv_timeout(LIMIT).map_err(io::Error::other)?;
        cancel.cancel();
        let result = startup.check(std::process::id() as i32, &cancel);
        drop(startup);
        assert!(helper.join().unwrap().is_err());
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Interrupted);
        Ok(())
    }

    #[test]
    fn helper_refuses_to_run_against_a_server_with_the_wrong_pid() -> io::Result<()> {
        let startup = test_startup()?;
        let error = Startup::report(startup.path(), -1, |_| panic!("unexpected exec permission"))
            .unwrap_err();
        assert!(error.to_string().contains("launcher parent"));
        Ok(())
    }

    #[test]
    fn unix_socket_identifies_actual_connecting_process() -> io::Result<()> {
        let startup = test_startup()?;
        let _client = UnixStream::connect(startup.path())?;
        let (peer, _) = startup.listener.accept()?;
        assert!(peer_matches(&peer, std::process::id() as i32)?);
        assert!(!peer_matches(&peer, -1)?);
        Ok(())
    }
}
