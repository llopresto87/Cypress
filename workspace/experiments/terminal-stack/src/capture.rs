//! Explicit, private screenshot capture for the terminal experiment.
//!
//! This helper performs no capture unless its caller invokes it. The caller
//! must provide an existing absolute output directory whose components are not
//! symlinks. Captures contain potentially sensitive terminal and document text;
//! they are never logged or deleted automatically.
use fltk::{draw, prelude::*, window::Window};
#[cfg(unix)]
use rustix::fs::{open, openat, Mode, OFlags};
use std::{
    fs::File,
    io::{self, BufWriter, Write},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_RGB_BYTES: usize = 128 * 1024 * 1024;
static NEXT_CAPTURE: AtomicU64 = AtomicU64::new(0);

fn rgb_size(width: u32, height: u32) -> io::Result<usize> {
    let size = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(3))
        .filter(|size| *size > 0 && *size <= MAX_RGB_BYTES && *size <= i32::MAX as usize)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Screenshot dimensions exceed the capture limit",
            )
        })?;
    Ok(size)
}

/// Traverse every component with no-follow semantics; never create directories.
#[cfg(unix)]
fn open_output_dir(path: &Path) -> io::Result<File> {
    if !path.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Screenshot directory must be an absolute path",
        ));
    }
    let mut directory = File::from(open(
        Path::new("/"),
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?);
    for component in path.components() {
        match component {
            Component::RootDir => {}
            Component::Normal(name) => {
                directory = File::from(openat(
                    &directory,
                    name,
                    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                    Mode::empty(),
                )?);
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Screenshot directory contains an unsupported path component",
                ))
            }
        }
    }
    Ok(directory)
}

/// Windows: every component must be an ordinary directory, not a reparse point
/// (symlink or junction), and the final directory is returned as an open handle.
#[cfg(windows)]
fn open_output_dir(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    if !path.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Screenshot directory must be an absolute path",
        ));
    }
    let mut walked = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(_) | Component::RootDir => walked.push(component.as_os_str()),
            Component::Normal(name) => {
                walked.push(name);
                let metadata = std::fs::symlink_metadata(&walked)?;
                if !metadata.is_dir() || crate::winsys::is_reparse_point(&metadata) {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "Screenshot directory contains a link or a non-directory",
                    ));
                }
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Screenshot directory contains an unsupported path component",
                ))
            }
        }
    }
    std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(crate::winsys::FILE_FLAG_BACKUP_SEMANTICS)
        .open(&walked)
}

#[cfg(unix)]
fn create_private_file(parent: &File, _directory: &Path, name: &str) -> io::Result<File> {
    Ok(File::from(openat(
        parent,
        name,
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::RUSR | Mode::WUSR,
    )?))
}

#[cfg(windows)]
fn create_private_file(_parent: &File, directory: &Path, name: &str) -> io::Result<File> {
    // A new file inherits the directory's ACL, which is the user's profile by
    // default; create_new never opens or overwrites an existing path.
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(directory.join(name))
}

/// Write an RGB image as a new, owner-only PPM file in the supplied directory.
/// A collision is retried and an existing path is never opened or overwritten.
fn write_ppm(directory: &Path, width: u32, height: u32, pixels: &[u8]) -> io::Result<PathBuf> {
    if pixels.len() != rgb_size(width, height)? {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Screenshot pixel data has an unexpected length",
        ));
    }
    let parent = open_output_dir(directory)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    for _ in 0..8 {
        let sequence = NEXT_CAPTURE.fetch_add(1, Ordering::Relaxed);
        let name = format!(
            "cypress-capture-{}-{stamp}-{sequence}.ppm",
            std::process::id()
        );
        let file = match create_private_file(&parent, directory, &name) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        let mut writer = BufWriter::new(file);
        // If a write fails, a private partial file may remain. Do not remove it
        // by name: a directory owner could replace the path concurrently.
        write!(writer, "P6\n{width} {height}\n255\n")?;
        writer.write_all(pixels)?;
        writer.flush()?;
        return Ok(directory.join(name));
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "Unable to allocate a unique screenshot filename",
    ))
}

/// Capture the window on the graphical main thread and write one private PPM.
/// FLTK's capture function shows the window, so callers should invoke this
/// only for an explicitly requested capture of a visible window.
pub fn capture_window(window: &mut Window, directory: &Path) -> io::Result<PathBuf> {
    // Validate before asking the toolkit to expose or capture the window.
    let _ = open_output_dir(directory)?;
    let width = u32::try_from(window.width())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "Invalid screenshot width"))?;
    let height = u32::try_from(window.height())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "Invalid screenshot height"))?;
    let _ = rgb_size(width, height)?;
    let image = draw::capture_window(window)
        .map_err(|error| io::Error::other(format!("Window capture failed: {error}")))?;
    if image.width() != width as i32 || image.height() != height as i32 {
        return Err(io::Error::other("Window capture dimensions changed"));
    }
    write_ppm(directory, width, height, &image.to_rgb_data())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{
        fs,
        os::unix::fs::{symlink, PermissionsExt},
        time::Duration,
    };

    fn temp_dir() -> PathBuf {
        let base = fs::canonicalize(std::env::temp_dir()).unwrap();
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_nanos();
        let root = base.join(format!(
            "cypress-capture-test-{}-{stamp}-{}",
            std::process::id(),
            NEXT_CAPTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        root
    }
    #[test]
    fn writes_private_distinct_files_with_exact_pixels() {
        let root = temp_dir();
        let a = write_ppm(&root, 1, 1, &[1, 2, 3]).unwrap();
        let b = write_ppm(&root, 1, 1, &[4, 5, 6]).unwrap();
        assert_ne!(a, b);
        assert_eq!(fs::read(&a).unwrap(), b"P6\n1 1\n255\n\x01\x02\x03");
        assert_eq!(fs::metadata(&a).unwrap().permissions().mode() & 0o077, 0);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn rejects_symlink_directories_and_invalid_input() {
        let root = temp_dir();
        fs::create_dir(root.join("real")).unwrap();
        fs::create_dir(root.join("real/nested")).unwrap();
        symlink(root.join("real"), root.join("link")).unwrap();
        assert!(write_ppm(&root.join("link"), 1, 1, &[1, 2, 3]).is_err());
        assert!(write_ppm(&root.join("link/nested"), 1, 1, &[1, 2, 3]).is_err());
        assert!(write_ppm(Path::new("relative"), 1, 1, &[1, 2, 3]).is_err());
        assert!(write_ppm(&root, 1, 1, &[1, 2]).is_err());
        assert!(write_ppm(&root, u32::MAX, u32::MAX, &[]).is_err());
        assert!(fs::read_dir(root.join("real/nested"))
            .unwrap()
            .next()
            .is_none());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn existing_symlink_target_is_never_opened() {
        let root = temp_dir();
        let target = root.join("target");
        fs::write(&target, b"unchanged").unwrap();
        symlink(&target, root.join("capture.ppm")).unwrap();
        let parent = open_output_dir(&root).unwrap();
        assert!(create_private_file(&parent, &root, "capture.ppm").is_err());
        assert_eq!(fs::read(target).unwrap(), b"unchanged");
        fs::remove_dir_all(root).unwrap();
    }
}
