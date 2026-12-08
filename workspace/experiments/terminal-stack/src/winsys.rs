//! Small Windows-only helpers: file identity and reparse-point detection.
//! The Unix build uses descriptor-relative opens and `dev`/`ino` instead.
use std::{fs, io, os::windows::{fs::MetadataExt, io::AsRawHandle}};
use windows_sys::Win32::{
    Foundation::HANDLE,
    Storage::FileSystem::{
        FileAttributeTagInfo, GetFileInformationByHandle, GetFileInformationByHandleEx,
        BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_REPARSE_POINT, FILE_ATTRIBUTE_TAG_INFO,
    },
};

pub(crate) const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
pub(crate) const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

/// True for symlinks, junctions and other reparse points.
pub(crate) fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

fn information(file: &fs::File) -> io::Result<BY_HANDLE_FILE_INFORMATION> {
    let mut info = std::mem::MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::zeroed();
    // SAFETY: the handle is valid for the call and `info` is writable.
    let ok = unsafe { GetFileInformationByHandle(file.as_raw_handle() as HANDLE, info.as_mut_ptr()) };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a nonzero result initialized the structure.
    Ok(unsafe { info.assume_init() })
}

/// Stable identity of an open file: (volume serial number, file index).
pub(crate) fn file_identity(file: &fs::File) -> io::Result<(u64, u64)> {
    let info = information(file)?;
    Ok((
        u64::from(info.dwVolumeSerialNumber),
        (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
    ))
}

/// Reparse tags that only change how an object's bytes are stored or fetched
/// and never redirect a path: cloud placeholders (OneDrive and similar,
/// 0x9000?01A), Windows Overlay Filter, data deduplication, single-instance
/// storage and the hierarchical storage manager.
fn is_transparent_tag(tag: u32) -> bool {
    (tag & 0xFFFF_0FFF) == 0x9000_001A
        || matches!(tag, 0x8000_0017 | 0x8000_0013 | 0x8000_0007 | 0xC000_0004 | 0x8000_0006)
}

/// Decide from a reparse tag whether the object is (or may be) a link.
/// Symlinks, junctions, DFS and any tag not known to be transparent count as
/// links, so an unknown case fails closed.
pub(crate) fn tag_is_link(attributes: u32, tag: u32) -> bool {
    attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 && !is_transparent_tag(tag)
}

/// True when the open object is a link, or when that cannot be established.
/// Unlike `is_reparse_point`, a transparent placeholder is not a link.
pub(crate) fn is_link_handle(file: &fs::File) -> bool {
    let mut info = FILE_ATTRIBUTE_TAG_INFO { FileAttributes: 0, ReparseTag: 0 };
    // SAFETY: the handle is valid for the call and `info` is a writable
    // structure of exactly the size passed.
    let ok = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle() as HANDLE,
            FileAttributeTagInfo,
            (&mut info as *mut FILE_ATTRIBUTE_TAG_INFO).cast(),
            std::mem::size_of::<FILE_ATTRIBUTE_TAG_INFO>() as u32,
        )
    };
    ok == 0 || tag_is_link(info.FileAttributes, info.ReparseTag)
}

/// A job object that kills every process in it when its last handle closes.
/// A console's shell is placed in one, so processes the shell started outside
/// the pseudoconsole die with the console instead of outliving it.
pub(crate) struct Job(HANDLE);

// SAFETY: a job handle is a kernel object reference usable from any thread.
unsafe impl Send for Job {}
unsafe impl Sync for Job {}

impl Job {
    pub(crate) fn kill_on_close() -> io::Result<Self> {
        use windows_sys::Win32::System::JobObjects::{
            CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        };
        // SAFETY: null attributes and name create an unnamed job with default security.
        let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        let job = Self(handle);
        // SAFETY: an all-zero limit structure is valid; only the flag is set.
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: the handle is valid and the structure size is the one passed.
        let ok = unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(job)
    }

    /// Put a running process, and so everything it later starts, in the job.
    pub(crate) fn assign(&self, process: std::os::windows::io::RawHandle) -> io::Result<()> {
        use windows_sys::Win32::System::JobObjects::AssignProcessToJobObject;
        // SAFETY: both handles are valid for the call.
        if unsafe { AssignProcessToJobObject(self.0, process as HANDLE) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Kill every process now in the job.
    pub(crate) fn terminate(&self) {
        use windows_sys::Win32::System::JobObjects::TerminateJobObject;
        // SAFETY: the handle is valid; failure only means nothing was left to kill.
        let _ = unsafe { TerminateJobObject(self.0, 1) };
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: the handle is owned here and closed exactly once.
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) };
    }
}

/// Number of hard links to an open file.
pub(crate) fn link_count(file: &fs::File) -> io::Result<u32> {
    Ok(information(file)?.nNumberOfLinks)
}

/// `CREATE_NO_WINDOW`: a child of the GUI-subsystem executable must not get a
/// console window of its own.
pub(crate) const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// The release executable is built for the GUI subsystem, so it has no console.
/// When a command-line mode was asked for, attach to the parent's console and
/// point the standard output and error handles at it, but only for a handle
/// that is not already valid: a pipe or file handed over by the parent (CI, a
/// redirect) is left untouched. Failure to attach is harmless (an Explorer
/// start has no parent console; a console-subsystem build already has one).
pub(crate) fn attach_parent_console() {
    use std::os::windows::io::IntoRawHandle;
    use windows_sys::Win32::{
        Foundation::INVALID_HANDLE_VALUE,
        System::Console::{
            AttachConsole, GetStdHandle, SetStdHandle, ATTACH_PARENT_PROCESS, STD_ERROR_HANDLE,
            STD_OUTPUT_HANDLE,
        },
    };
    let missing = |which| {
        // SAFETY: GetStdHandle only reads the process's standard handle slot.
        let handle = unsafe { GetStdHandle(which) };
        handle.is_null() || handle == INVALID_HANDLE_VALUE
    };
    let (need_out, need_err) = (missing(STD_OUTPUT_HANDLE), missing(STD_ERROR_HANDLE));
    if !need_out && !need_err {
        return;
    }
    // SAFETY: no pointers; fails harmlessly when there is no parent console
    // or this process already has one.
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    for (needed, which) in [(need_out, STD_OUTPUT_HANDLE), (need_err, STD_ERROR_HANDLE)] {
        if !needed {
            continue;
        }
        if let Ok(console) = fs::OpenOptions::new().write(true).open("CONOUT$") {
            // The handle stays open for the life of the process on purpose.
            let raw = console.into_raw_handle() as HANDLE;
            // SAFETY: `raw` is a valid, open console output handle.
            unsafe { SetStdHandle(which, raw) };
        }
    }
}

/// Show a startup failure where a GUI start has no console to print it to.
/// The text is cut to a bounded length; callers pass no secrets.
pub(crate) fn message_box(title: &str, text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
    let wide = |s: &str, max: usize| -> Vec<u16> {
        s.chars()
            .take(max)
            .collect::<String>()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect()
    };
    let (title, text) = (wide(title, 120), wide(text, 1200));
    // SAFETY: both buffers are NUL-terminated and outlive the call; a null
    // owner window is allowed.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR) };
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPARSE: u32 = FILE_ATTRIBUTE_REPARSE_POINT;

    #[test]
    fn name_surrogate_and_unknown_tags_are_links() {
        for tag in [
            0xA000_000C, // symbolic link
            0xA000_0003, // mount point (junction)
            0x8000_000A, // DFS
            0x8000_001B, // app execution alias
            0x8000_0099, // unknown
            0,
        ] {
            assert!(tag_is_link(REPARSE, tag), "{tag:#x} must count as a link");
        }
    }

    #[test]
    fn data_only_tags_are_not_links() {
        for tag in [
            0x9000_001A, // cloud files placeholder (OneDrive)
            0x9000_701A, // cloud files, another variant
            0x9000_F01A,
            0x8000_0017, // Windows Overlay Filter
            0x8000_0013, // data deduplication
            0x8000_0007, // single-instance storage
            0xC000_0004, // hierarchical storage manager
            0x8000_0006,
        ] {
            assert!(!tag_is_link(REPARSE, tag), "{tag:#x} is data only");
        }
    }

    #[test]
    fn an_object_without_the_reparse_attribute_is_never_a_link() {
        assert!(!tag_is_link(0, 0xA000_000C));
    }

    #[test]
    fn ordinary_files_and_a_real_junction_are_classified_by_handle() {
        let dir = std::env::temp_dir().join(format!("cypress-winsys-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("target")).unwrap();
        fs::write(dir.join("target/file.txt"), "x").unwrap();
        let open = |path: &std::path::Path| {
            use std::os::windows::fs::OpenOptionsExt;
            fs::OpenOptions::new()
                .read(true)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
                .open(path)
                .unwrap()
        };
        assert!(!is_link_handle(&open(&dir.join("target"))));
        assert!(!is_link_handle(&open(&dir.join("target/file.txt"))));
        let status = std::process::Command::new("cmd")
            .arg("/C")
            .arg("mklink")
            .arg("/J")
            .arg(dir.join("junction"))
            .arg(dir.join("target"))
            .output()
            .unwrap()
            .status;
        assert!(status.success());
        assert!(is_link_handle(&open(&dir.join("junction"))));
        let _ = fs::remove_dir(dir.join("junction"));
        fs::remove_dir_all(dir).unwrap();
    }
}
