//! Small Windows-only helpers: file identity and reparse-point detection.
//! The Unix build uses descriptor-relative opens and `dev`/`ino` instead.
use std::{fs, io, os::windows::{fs::MetadataExt, io::AsRawHandle}};
use windows_sys::Win32::{
    Foundation::HANDLE,
    Storage::FileSystem::{
        GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_REPARSE_POINT,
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

/// Number of hard links to an open file.
pub(crate) fn link_count(file: &fs::File) -> io::Result<u32> {
    Ok(information(file)?.nNumberOfLinks)
}
