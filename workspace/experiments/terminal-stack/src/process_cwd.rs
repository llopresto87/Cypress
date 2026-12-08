//! The working directory of a running process, asked only on an explicit action
//! (bookmarking a terminal's folder) or when a terminal closes: nothing here
//! polls, and nothing runs while no one asks.
//!
//! Linux reads `/proc/<pid>/cwd`. macOS asks the kernel through `proc_pidinfo`
//! (`PROC_PIDVNODEPATHINFO`). Other systems, Windows included, have no
//! comparable call the application uses, and say so instead of guessing.
use std::path::PathBuf;

/// Why a process's folder could not be had.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unavailable {
    /// This operating system offers no way to ask (Windows, and systems other
    /// than Linux and macOS). Never constructed where the question can be asked.
    #[cfg_attr(any(target_os = "linux", target_os = "macos"), allow(dead_code))]
    Unsupported,
    /// The process is gone or its folder could not be read.
    Gone,
}

impl Unavailable {
    /// The sentence shown to the user.
    pub(crate) fn message(&self) -> &'static str {
        match self {
            #[cfg(windows)]
            Self::Unsupported => {
                "The folder of this terminal is not available on Windows: use Add folder…"
            }
            #[cfg(not(windows))]
            Self::Unsupported => {
                "The folder of this terminal cannot be read on this system: use Add folder…"
            }
            Self::Gone => "The folder of this terminal could not be read: its shell has ended.",
        }
    }
}

/// The folder `pid` runs in.
#[cfg(target_os = "linux")]
pub(crate) fn of(pid: u32) -> Result<PathBuf, Unavailable> {
    std::fs::read_link(format!("/proc/{pid}/cwd")).map_err(|_| Unavailable::Gone)
}

#[cfg(target_os = "macos")]
pub(crate) fn of(pid: u32) -> Result<PathBuf, Unavailable> {
    use std::os::unix::ffi::OsStringExt;
    let pid = libc::c_int::try_from(pid).map_err(|_| Unavailable::Gone)?;
    // SAFETY: `info` is plain data the kernel fills; the size passed is its own.
    let mut info: libc::proc_vnodepathinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_vnodepathinfo>() as libc::c_int;
    let written = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDVNODEPATHINFO,
            0,
            (&mut info as *mut libc::proc_vnodepathinfo).cast(),
            size,
        )
    };
    if written != size {
        return Err(Unavailable::Gone);
    }
    // SAFETY: the kernel wrote a NUL-terminated path into the fixed buffer.
    let path = unsafe { std::ffi::CStr::from_ptr(info.pvi_cdir.vip_path.as_ptr().cast()) };
    let bytes = path.to_bytes().to_vec();
    if bytes.is_empty() {
        return Err(Unavailable::Gone);
    }
    Ok(PathBuf::from(std::ffi::OsString::from_vec(bytes)))
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn of(_pid: u32) -> Result<PathBuf, Unavailable> {
    Err(Unavailable::Unsupported)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn a_child_started_in_a_scratch_folder_reports_that_folder() {
        let scratch = crate::dynamic_panes::SyntheticProjects::create().expect("scratch folders");
        let folder = std::fs::canonicalize(scratch.working_directory(false).unwrap()).unwrap();
        let mut child = std::process::Command::new("sleep")
            .arg("30")
            .current_dir(&folder)
            .spawn()
            .expect("sleep starts");
        let reported = of(child.id());
        let _ = child.kill();
        let _ = child.wait();
        assert_eq!(reported, Ok(folder));
    }

    #[test]
    fn a_process_that_is_gone_is_unavailable_not_home() {
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let pid = child.id();
        child.wait().unwrap();
        assert_eq!(of(pid), Err(Unavailable::Gone));
    }
}
