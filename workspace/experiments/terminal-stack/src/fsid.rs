//! Filesystem identity and private-directory creation, one meaning per platform.
//! Unix identity is (device, inode); Windows identity is (volume serial number,
//! file index). Both name the object itself, so a replaced path changes it.
use std::{fs, io, path::Path};

/// Identity of the object at `path`, without following a final link.
#[cfg(unix)]
pub(crate) fn path_identity(path: &Path) -> io::Result<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let metadata = fs::symlink_metadata(path)?;
    Ok((metadata.dev(), metadata.ino()))
}

#[cfg(windows)]
pub(crate) fn path_identity(path: &Path) -> io::Result<(u64, u64)> {
    use std::os::windows::fs::OpenOptionsExt;
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(crate::winsys::FILE_FLAG_BACKUP_SEMANTICS | crate::winsys::FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    crate::winsys::file_identity(&file)
}

/// Identity of an already open file or directory.
#[cfg(unix)]
pub(crate) fn file_identity(file: &fs::File) -> io::Result<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let metadata = file.metadata()?;
    Ok((metadata.dev(), metadata.ino()))
}

#[cfg(windows)]
pub(crate) fn file_identity(file: &fs::File) -> io::Result<(u64, u64)> {
    crate::winsys::file_identity(file)
}

/// Create one directory that only the current user can enter. Unix sets mode
/// 0700; a Windows directory inherits its parent's ACL, which under the user's
/// profile or temporary directory is already limited to that user.
pub(crate) fn create_private_dir(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)
}

/// Fill `bytes` from the operating system's random source.
#[cfg(unix)]
pub(crate) fn random_bytes(bytes: &mut [u8]) -> io::Result<()> {
    use std::io::Read;
    fs::File::open("/dev/urandom")?.read_exact(bytes)
}

#[cfg(windows)]
pub(crate) fn random_bytes(bytes: &mut [u8]) -> io::Result<()> {
    use windows_sys::Win32::Security::Cryptography::{
        BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG,
    };
    let length = u32::try_from(bytes.len()).map_err(|_| io::Error::other("random request too large"))?;
    // SAFETY: the buffer is writable for `length` bytes and no algorithm handle is used.
    let status = unsafe {
        BCryptGenRandom(std::ptr::null_mut(), bytes.as_mut_ptr(), length, BCRYPT_USE_SYSTEM_PREFERRED_RNG)
    };
    if status == 0 {
        Ok(())
    } else {
        Err(io::Error::other(format!("system random source failed ({status:#x})")))
    }
}

/// Canonical absolute path. Windows canonicalization yields `\\?\C:\...`; the
/// prefix is removed when it is the plain drive form, so paths display and
/// serve as a working directory like the ones users type.
pub(crate) fn canonicalize(path: &Path) -> io::Result<std::path::PathBuf> {
    let canonical = fs::canonicalize(path)?;
    #[cfg(windows)]
    {
        if let Some(text) = canonical.to_str() {
            if let Some(rest) = text.strip_prefix(r"\\?\") {
                let bytes = rest.as_bytes();
                if bytes.len() >= 3 && bytes[1] == b':' && bytes[2] == b'\\' && bytes[0].is_ascii_alphabetic() {
                    return Ok(std::path::PathBuf::from(rest));
                }
            }
        }
    }
    Ok(canonical)
}
