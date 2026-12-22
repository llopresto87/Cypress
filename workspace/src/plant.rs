//! Demand-driven, read-only plant inspection for the UI integration preview.
//! No project-local code is executed and no plant files are written.
#[cfg(unix)]
use rustix::fs::{open, openat, statat, AtFlags, Dir, FileType, Mode, OFlags};
#[cfg(windows)]
use sys::{open, openat, statat, AtFlags, Dir, FileType, Mode, OFlags};
use std::{
    fs,
    io::{self, Read, Seek, SeekFrom},
    path::{Component, Path, PathBuf},
    time::SystemTime,
};
#[cfg(any(unix, windows))]
use std::sync::Arc;
#[cfg(unix)]
use std::os::unix::{ffi::OsStrExt, fs::MetadataExt};

const MAX_PREVIEW_BYTES: u64 = 8 * 1024;
const MAX_DOCUMENTS: usize = 2_000;
const MAX_DEPTH: usize = 16;
#[cfg(any(unix, windows))]
const MAX_DIRS: usize = 2_000;
#[cfg(any(unix, windows))]
const MAX_ENTRIES: usize = 20_000;

/// Metadata of an open file with the identity fields the confinement checks
/// compare. Unix uses the standard type directly.
#[cfg(unix)]
type Meta = fs::Metadata;

#[cfg(unix)]
type Stat = rustix::fs::Stat;

#[cfg(unix)]
fn file_meta(file: &fs::File) -> io::Result<Meta> {
    file.metadata()
}

#[cfg(windows)]
use sys::{file_meta, Meta, Stat};

/// The name of a directory-stream entry, without any separators.
#[cfg(unix)]
fn entry_name(entry: &rustix::fs::DirEntry) -> &std::ffi::OsStr {
    std::ffi::OsStr::from_bytes(entry.file_name().to_bytes())
}

#[cfg(windows)]
fn entry_name(entry: &sys::DirEntry) -> &std::ffi::OsStr {
    entry.file_name()
}

#[cfg(unix)]
fn path_identity(path: &Path) -> io::Result<(u64, u64)> {
    let metadata = fs::metadata(path)?;
    Ok((metadata.dev(), metadata.ino()))
}

#[cfg(windows)]
use sys::path_identity;

#[cfg(unix)]
fn is_not_found(error: &rustix::io::Errno) -> bool {
    *error == rustix::io::Errno::NOENT
}

#[cfg(windows)]
fn is_not_found(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound
}

/// Windows emulation of the descriptor-relative primitives the confinement
/// logic is written against. A directory is an open handle; a child is opened
/// by the handle's final path plus one name, never through a link, and the
/// opened child's own final path is then required to be exactly that parent
/// plus that name. A parent swapped for a junction or symlink after the
/// handle was taken therefore fails closed instead of redirecting the read.
/// The window between resolving the parent and opening the child is not
/// closed the way a descriptor-relative open closes it on Unix.
#[cfg(windows)]
mod sys {
    use std::{
        ffi::{OsStr, OsString},
        fs, io,
        os::windows::{
            ffi::{OsStrExt, OsStringExt},
            fs::{MetadataExt, OpenOptionsExt},
            io::AsRawHandle,
        },
        path::{Component, Path, PathBuf},
    };
    use windows_sys::Win32::{
        Foundation::HANDLE,
        Storage::FileSystem::{
            FileBasicInfo, GetFileInformationByHandle, GetFileInformationByHandleEx,
            GetFinalPathNameByHandleW, BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_DIRECTORY,
            FILE_ATTRIBUTE_REPARSE_POINT, FILE_BASIC_INFO, FILE_NAME_NORMALIZED,
            VOLUME_NAME_DOS,
        },
    };

    const BACKUP_SEMANTICS: u32 = 0x0200_0000;
    const OPEN_REPARSE_POINT: u32 = 0x0020_0000;

    #[derive(Clone, Copy)]
    pub struct OFlags(u32);
    impl OFlags {
        pub const RDONLY: Self = Self(0);
        pub const DIRECTORY: Self = Self(1);
        pub const NOFOLLOW: Self = Self(2);
        pub const CLOEXEC: Self = Self(0);
        pub const NONBLOCK: Self = Self(0);
        fn has(self, flag: Self) -> bool {
            self.0 & flag.0 != 0
        }
    }
    impl std::ops::BitOr for OFlags {
        type Output = Self;
        fn bitor(self, other: Self) -> Self {
            Self(self.0 | other.0)
        }
    }

    pub struct Mode;
    impl Mode {
        pub fn empty() -> Self {
            Self
        }
    }

    pub struct AtFlags;
    impl AtFlags {
        pub const SYMLINK_NOFOLLOW: Self = Self;
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum FileType {
        Directory,
        RegularFile,
        Symlink,
        Unknown,
    }
    impl FileType {
        /// `mode` carries the type in the same bits Unix uses.
        pub fn from_raw_mode(mode: u32) -> Self {
            match mode & 0o170000 {
                0o040000 => Self::Directory,
                0o100000 => Self::RegularFile,
                0o120000 => Self::Symlink,
                _ => Self::Unknown,
            }
        }
    }

    /// What `statat` reports, under the Unix field names the callers use.
    pub struct Stat {
        pub st_mode: u32,
        pub st_nlink: u64,
        pub st_size: i64,
        pub st_mtime: i64,
        pub st_mtime_nsec: i64,
        pub st_ctime: i64,
        pub st_ctime_nsec: i64,
        pub st_dev: u64,
        pub st_ino: u64,
    }

    /// An open file's metadata plus the identity and link count only a handle gives.
    pub struct Meta {
        std: fs::Metadata,
        info: Info,
    }
    impl std::ops::Deref for Meta {
        type Target = fs::Metadata;
        fn deref(&self) -> &fs::Metadata {
            &self.std
        }
    }
    impl Meta {
        pub fn nlink(&self) -> u64 {
            u64::from(self.info.nlink)
        }
        pub fn dev(&self) -> u64 {
            self.info.dev
        }
        pub fn ino(&self) -> u64 {
            self.info.ino
        }
        pub fn ctime(&self) -> i64 {
            self.info.ctime.0
        }
        pub fn ctime_nsec(&self) -> i64 {
            self.info.ctime.1
        }
    }

    struct Info {
        nlink: u32,
        dev: u64,
        ino: u64,
        attributes: u32,
        size: u64,
        mtime: (i64, i64),
        ctime: (i64, i64),
    }

    /// 100 ns ticks since 1601 -> (seconds, nanoseconds) since 1970.
    fn unix_time(ticks: i64) -> (i64, i64) {
        const EPOCH_DIFFERENCE: i64 = 11_644_473_600;
        let seconds = ticks.div_euclid(10_000_000) - EPOCH_DIFFERENCE;
        let nanos = ticks.rem_euclid(10_000_000) * 100;
        (seconds, nanos)
    }

    fn information(file: &fs::File) -> io::Result<Info> {
        let handle = file.as_raw_handle() as HANDLE;
        let mut info = std::mem::MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::zeroed();
        // SAFETY: the handle is valid for the call and `info` is writable.
        if unsafe { GetFileInformationByHandle(handle, info.as_mut_ptr()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a nonzero result initialized the structure.
        let info = unsafe { info.assume_init() };
        let mut basic = std::mem::MaybeUninit::<FILE_BASIC_INFO>::zeroed();
        // SAFETY: the buffer is exactly one FILE_BASIC_INFO.
        let ok = unsafe {
            GetFileInformationByHandleEx(
                handle,
                FileBasicInfo,
                basic.as_mut_ptr().cast(),
                std::mem::size_of::<FILE_BASIC_INFO>() as u32,
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a nonzero result initialized the structure.
        let basic = unsafe { basic.assume_init() };
        let ticks = |high: u32, low: u32| ((i64::from(high)) << 32) | i64::from(low);
        Ok(Info {
            nlink: info.nNumberOfLinks,
            dev: u64::from(info.dwVolumeSerialNumber),
            ino: (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
            attributes: info.dwFileAttributes,
            size: (u64::from(info.nFileSizeHigh) << 32) | u64::from(info.nFileSizeLow),
            mtime: unix_time(ticks(info.ftLastWriteTime.dwHighDateTime, info.ftLastWriteTime.dwLowDateTime)),
            ctime: unix_time(basic.ChangeTime),
        })
    }

    pub fn file_meta(file: &fs::File) -> io::Result<Meta> {
        Ok(Meta {
            std: file.metadata()?,
            info: information(file)?,
        })
    }

    /// The final, normalized path of an open handle, in `\\?\` form.
    fn final_path(file: &fs::File) -> io::Result<PathBuf> {
        let handle = file.as_raw_handle() as HANDLE;
        let mut buffer = vec![0u16; 1024];
        loop {
            // SAFETY: the buffer is writable for its stated length.
            let length = unsafe {
                GetFinalPathNameByHandleW(
                    handle,
                    buffer.as_mut_ptr(),
                    buffer.len() as u32,
                    FILE_NAME_NORMALIZED | VOLUME_NAME_DOS,
                )
            } as usize;
            if length == 0 {
                return Err(io::Error::last_os_error());
            }
            if length < buffer.len() {
                buffer.truncate(length);
                return Ok(PathBuf::from(OsString::from_wide(&buffer)));
            }
            buffer.resize(length + 1, 0);
        }
    }

    fn same_path(left: &Path, right: &Path) -> bool {
        let fold = |path: &Path| -> Vec<u16> {
            path.as_os_str()
                .encode_wide()
                .map(|unit| {
                    if (0x41..=0x5a).contains(&unit) {
                        unit + 0x20
                    } else {
                        unit
                    }
                })
                .collect()
        };
        fold(left) == fold(right)
    }

    /// The opened entry must carry the requested name, apart from letter case.
    /// An 8.3 short name or a trailing-dot spelling opens the same file under a
    /// different name, which would slip past the name-based exclusions.
    fn is_requested_name(file: &fs::File, requested: &OsStr) -> io::Result<bool> {
        let actual = final_path(file)?;
        let Some(actual) = actual.file_name() else {
            return Ok(false);
        };
        Ok(actual.to_string_lossy().to_lowercase() == requested.to_string_lossy().to_lowercase())
    }

    fn single_component(name: &OsStr) -> io::Result<()> {
        let mut components = Path::new(name).components();
        match (components.next(), components.next()) {
            (Some(Component::Normal(only)), None) if only == name => Ok(()),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "A directory-relative name must be one ordinary component",
            )),
        }
    }

    fn open_raw(path: &Path, access: Option<u32>) -> io::Result<fs::File> {
        let mut options = fs::OpenOptions::new();
        match access {
            Some(mask) => options.access_mode(mask),
            None => options.read(true),
        };
        options
            .custom_flags(BACKUP_SEMANTICS | OPEN_REPARSE_POINT)
            .open(path)
    }

    /// Open `path` itself (never through a final link) as `open` and `openat` do.
    pub fn open(path: &Path, flags: OFlags, _mode: Mode) -> io::Result<fs::File> {
        let file = open_raw(path, None)?;
        check_kind(&file, flags)?;
        Ok(file)
    }

    fn check_kind(file: &fs::File, flags: OFlags) -> io::Result<()> {
        let attributes = file.metadata()?.file_attributes();
        // A name-surrogate (symlink, junction) or unknown reparse point is a
        // link; cloud placeholders and dedup files are ordinary data.
        if flags.has(OFlags::NOFOLLOW) && crate::winsys::is_link_handle(file) {
            return Err(io::Error::other("Refusing to open a link"));
        }
        let is_directory = attributes & FILE_ATTRIBUTE_DIRECTORY != 0;
        if flags.has(OFlags::DIRECTORY) && !is_directory {
            return Err(io::Error::new(
                io::ErrorKind::NotADirectory,
                "Not a directory",
            ));
        }
        Ok(())
    }

    pub fn openat(
        directory: &fs::File,
        name: impl AsRef<OsStr>,
        flags: OFlags,
        _mode: Mode,
    ) -> io::Result<fs::File> {
        let name = name.as_ref();
        single_component(name)?;
        let parent = final_path(directory)?;
        let file = open_raw(&parent.join(name), None)?;
        check_kind(&file, flags)?;
        if !same_path(final_path(&file)?.parent().unwrap_or(Path::new("")), &parent) {
            return Err(io::Error::other(
                "The opened entry is not directly inside its directory",
            ));
        }
        if !is_requested_name(&file, name)? {
            return Err(io::Error::other(
                "The opened entry has a different name than requested",
            ));
        }
        Ok(file)
    }

    pub fn statat(
        directory: &fs::File,
        name: impl AsRef<OsStr>,
        _flags: AtFlags,
    ) -> io::Result<Stat> {
        let name = name.as_ref();
        single_component(name)?;
        let parent = final_path(directory)?;
        // FILE_READ_ATTRIBUTES only: no data access is requested.
        let file = open_raw(&parent.join(name), Some(0x0080))?;
        if !same_path(final_path(&file)?.parent().unwrap_or(Path::new("")), &parent) {
            return Err(io::Error::other(
                "The entry is not directly inside its directory",
            ));
        }
        if !is_requested_name(&file, name)? {
            return Err(io::Error::other("The entry has a different name than requested"));
        }
        let info = information(&file)?;
        let kind = if info.attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
            && crate::winsys::is_link_handle(&file)
        {
            0o120000
        } else if info.attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
            0o040000
        } else {
            0o100000
        };
        Ok(Stat {
            st_mode: kind,
            st_nlink: u64::from(info.nlink),
            st_size: i64::try_from(info.size).unwrap_or(i64::MAX),
            st_mtime: info.mtime.0,
            st_mtime_nsec: info.mtime.1,
            st_ctime: info.ctime.0,
            st_ctime_nsec: info.ctime.1,
            st_dev: info.dev,
            st_ino: info.ino,
        })
    }

    /// Identity of the object `path` names, following links, as `fs::metadata` does.
    pub fn path_identity(path: &Path) -> io::Result<(u64, u64)> {
        let file = fs::OpenOptions::new()
            .access_mode(0x0080)
            .custom_flags(BACKUP_SEMANTICS)
            .open(path)?;
        let info = information(&file)?;
        Ok((info.dev, info.ino))
    }

    pub struct DirEntry {
        name: OsString,
    }
    impl DirEntry {
        pub fn file_name(&self) -> &OsStr {
            &self.name
        }
    }

    /// A directory stream over the handle's own final path.
    pub struct Dir {
        entries: fs::ReadDir,
    }
    impl Dir {
        pub fn read_from(directory: &fs::File) -> io::Result<Self> {
            Ok(Self {
                entries: fs::read_dir(final_path(directory)?)?,
            })
        }

        pub fn read(&mut self) -> Option<io::Result<DirEntry>> {
            self.entries.next().map(|entry| {
                entry.map(|entry| DirEntry {
                    name: entry.file_name(),
                })
            })
        }
    }
}

pub(crate) fn excluded_directory(name: &std::ffi::OsStr) -> bool {
    // Alternate ASCII case can identify the same directory on the plant volume.
    let text = name.to_string_lossy().to_ascii_lowercase();
    if text.starts_with(".venv-")
        || text.starts_with(".graft-backup-")
        || text.starts_with(".graft-snapshot-")
    {
        return true;
    }
    [
        ".git",
        ".hg",
        ".svn",
        "node_modules",
        "target",
        ".build",
        "build",
        "dist",
        ".venv",
        "venv",
        "__pycache__",
        ".cache",
        ".tmp",
        "tmp",
        "vendor",
    ]
    .contains(&text.as_str())
}

#[derive(Debug, Clone)]
pub struct Plant {
    root: PathBuf,
    #[cfg(any(unix, windows))]
    root_handle: Arc<fs::File>,
    #[cfg(any(unix, windows))]
    graph_handle: Arc<fs::File>,
    #[cfg(any(unix, windows))]
    seed_version: FileVersion,
    /// Non-Markdown project files the user opened by clicking their path; the
    /// document reader reads exactly these, besides the Markdown it always may.
    #[cfg(any(unix, windows))]
    admitted: Arc<std::sync::Mutex<Vec<PathBuf>>>,
    pub name: String,
    pub version: String,
}
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum GitHead {
    Branch(String),
    Detached(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Collection {
    Index,
    Changelog,
    Specifications,
    Plans,
    DefaultPlan,
    Decisions,
    Design,
    Nodes,
    Architecture,
    Runbooks,
    Documents,
    Verification,
    RecordedEvidence,
    RecordedBatchRows,
    CycleReadiness,
    Evaluations,
    Sessions,
    Api,
    Data,
}

#[cfg(any(unix, windows))]
enum Scope {
    GraphFile(&'static str),
    GraphDirectory(&'static str),
    Project,
}

impl Collection {
    fn from_legacy_index(index: usize) -> io::Result<Self> {
        Ok(match index {
            0 => Self::Index,
            1 => Self::Specifications,
            2 => Self::Plans,
            3 => Self::Decisions,
            4 => Self::Design,
            5 => {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "Verification projection is not available",
                ));
            }
            6 => Self::Nodes,
            7 => Self::Architecture,
            8 => Self::Runbooks,
            9 => Self::Documents,
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Unknown collection",
                ));
            }
        })
    }

    #[cfg(any(unix, windows))]
    fn scope(self) -> Scope {
        match self {
            Self::Index => Scope::GraphFile("index.md"),
            Self::Changelog => Scope::GraphFile("changelog.md"),
            Self::Specifications => Scope::GraphDirectory("specs"),
            Self::Plans => Scope::GraphDirectory("plans"),
            Self::DefaultPlan => Scope::GraphFile("plans/grill.md"),
            Self::Decisions => Scope::GraphDirectory("decisions"),
            Self::Design => Scope::GraphDirectory("design"),
            Self::Nodes => Scope::GraphDirectory("nodes"),
            Self::Architecture => Scope::GraphDirectory("architecture"),
            Self::Runbooks => Scope::GraphDirectory("runbooks"),
            Self::Documents => Scope::Project,
            Self::Verification => Scope::GraphFile("runbooks/verification.md"),
            Self::RecordedEvidence | Self::RecordedBatchRows | Self::CycleReadiness => {
                Scope::GraphDirectory("plans")
            }
            Self::Evaluations => Scope::GraphDirectory("evaluations"),
            Self::Sessions => Scope::GraphDirectory("plans/sessions"),
            Self::Api => Scope::GraphDirectory("api"),
            Self::Data => Scope::GraphDirectory("data"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Catalog {
    pub paths: Vec<PathBuf>,
    pub incomplete: bool,
}
#[derive(Debug, Clone)]
pub(crate) struct CatalogEntry {
    pub(crate) path: PathBuf,
    pub(crate) version: FileVersion,
}

pub(crate) struct VersionedCatalog {
    pub(crate) records: Vec<CatalogEntry>,
    pub(crate) incomplete: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileVersion {
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub change_time: Option<(i64, u32)>,
    pub device: u64,
    pub inode: u64,
}
#[cfg(any(unix, windows))]
struct DocumentDirectory {
    relative: PathBuf,
    file: fs::File,
    version: FileVersion,
    stream: Dir,
}

#[cfg(any(unix, windows))]
impl DocumentDirectory {
    fn new(relative: PathBuf, file: fs::File) -> io::Result<Self> {
        let version = FileVersion::from_metadata(&file_meta(&file)?);
        let stream = Dir::read_from(&file)?;
        Ok(Self {
            relative,
            file,
            version,
            stream,
        })
    }
}

/// A demand-driven traversal tied to the open directory streams of one plant.
#[cfg(any(unix, windows))]
pub(crate) struct DocumentCursor {
    plant: Plant,
    directories: Vec<DocumentDirectory>,
    incomplete: bool,
}

pub(crate) struct DocumentPage {
    pub(crate) records: Vec<CatalogEntry>,
    pub(crate) more: bool,
    pub(crate) incomplete: bool,
}

#[cfg(any(unix, windows))]
impl DocumentCursor {
    pub(crate) fn start(plant: Plant) -> io::Result<Self> {
        plant.validate_identity()?;
        let root = DocumentDirectory::new(PathBuf::new(), plant.root_handle.try_clone()?)?;
        Ok(Self {
            plant,
            directories: vec![root],
            incomplete: false,
        })
    }

    pub(crate) fn next(
        &mut self,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> io::Result<DocumentPage> {
        const PAGE_ROWS: usize = 8;
        const TURN_ENTRIES: usize = 512;

        let check_cancel = || {
            if cancel.load(std::sync::atomic::Ordering::Acquire) {
                Err(io::Error::new(
                    io::ErrorKind::Interrupted,
                    "Document scan cancelled",
                ))
            } else {
                Ok(())
            }
        };
        check_cancel()?;
        self.validate_directories(check_cancel)?;
        let mut records = Vec::with_capacity(PAGE_ROWS);
        for _ in 0..TURN_ENTRIES {
            check_cancel()?;
            let depth = self.directories.len();
            let Some(directory) = self.directories.last_mut() else {
                break;
            };
            let entry = directory.stream.read();
            let entry = match entry {
                Some(Ok(entry)) => entry,
                Some(Err(_)) => {
                    self.incomplete = true;
                    self.finish_directory(check_cancel)?;
                    continue;
                }
                None => {
                    self.finish_directory(check_cancel)?;
                    continue;
                }
            };
            let name = entry_name(&entry);
            if name == "." || name == ".." || excluded_directory(name) {
                continue;
            }
            let stat = match statat(&directory.file, name, AtFlags::SYMLINK_NOFOLLOW) {
                Ok(stat) => stat,
                Err(_) => {
                    self.incomplete = true;
                    continue;
                }
            };
            let path = directory.relative.join(name);
            match FileType::from_raw_mode(stat.st_mode) {
                FileType::Directory if depth <= MAX_DEPTH => {
                    let child = open_scoped_directory(&self.plant.root_handle, &path, true)
                        .and_then(|file| {
                            file.map(|file| DocumentDirectory::new(path, file))
                                .transpose()
                        });
                    match child {
                        Ok(Some(child)) => self.directories.push(child),
                        Ok(None) => {}
                        Err(_) => self.incomplete = true,
                    }
                }
                FileType::Directory => self.incomplete = true,
                FileType::RegularFile
                    if path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("md")) =>
                {
                    records.push(CatalogEntry {
                        path,
                        version: FileVersion::from_stat(&stat),
                    });
                    if records.len() == PAGE_ROWS {
                        break;
                    }
                }
                _ => {}
            }
        }
        self.validate_directories(check_cancel)?;
        let catalog = self
            .plant
            .recheck_catalog(records, self.incomplete, check_cancel)?;
        self.incomplete = catalog.incomplete;
        Ok(DocumentPage {
            records: catalog.records,
            more: !self.directories.is_empty(),
            incomplete: self.incomplete,
        })
    }

    fn finish_directory(&mut self, check_cancel: impl Fn() -> io::Result<()>) -> io::Result<()> {
        if let Some(directory) = self.directories.pop() {
            self.validate_directory(&directory, check_cancel)?;
        }
        Ok(())
    }

    fn validate_directories(&self, check_cancel: impl Fn() -> io::Result<()>) -> io::Result<()> {
        self.plant.validate_identity()?;
        for directory in &self.directories {
            self.validate_directory(directory, &check_cancel)?;
        }
        Ok(())
    }

    fn validate_directory(
        &self,
        directory: &DocumentDirectory,
        check_cancel: impl Fn() -> io::Result<()>,
    ) -> io::Result<()> {
        check_cancel()?;
        let version = open_scoped_directory(&self.plant.root_handle, &directory.relative, true)
            .and_then(|file| file_meta(&file.ok_or_else(nested_plant_error)?))
            .map(|metadata| FileVersion::from_metadata(&metadata));
        if version.is_ok_and(|version| version == directory.version) {
            Ok(())
        } else {
            Err(io::Error::other(
                "Document scan changed. Refresh to restart.",
            ))
        }
    }
}

#[cfg(any(unix, windows))]
impl FileVersion {
    fn from_metadata(metadata: &Meta) -> Self {
        Self {
            size: metadata.len(),
            modified: metadata.modified().ok(),
            change_time: Some(metadata.ctime()).zip(Self::nanoseconds(metadata.ctime_nsec())),
            device: metadata.dev(),
            inode: metadata.ino(),
        }
    }

    fn from_stat(stat: &Stat) -> Self {
        use std::time::{Duration, UNIX_EPOCH};
        let seconds = i64::try_from(stat.st_mtime).ok();
        let nanos = Self::nanoseconds(stat.st_mtime_nsec);
        let modified = seconds.zip(nanos).and_then(|(seconds, nanos)| {
            let whole = Duration::from_secs(seconds.unsigned_abs());
            let timestamp = if seconds < 0 {
                UNIX_EPOCH.checked_sub(whole)
            } else {
                UNIX_EPOCH.checked_add(whole)
            }?;
            timestamp.checked_add(Duration::from_nanos(u64::from(nanos)))
        });
        Self {
            size: u64::try_from(stat.st_size).unwrap_or_default(),
            modified,
            change_time: i64::try_from(stat.st_ctime)
                .ok()
                .zip(Self::nanoseconds(stat.st_ctime_nsec)),
            device: stat.st_dev as u64,
            inode: stat.st_ino as u64,
        }
    }

    fn nanoseconds(value: impl TryInto<u32>) -> Option<u32> {
        value.try_into().ok().filter(|nanos| *nanos < 1_000_000_000)
    }
}

#[derive(Debug, Clone)]
pub struct Preview {
    pub path: PathBuf,
    pub text: String,
    pub start: u64,
    pub end: u64,
    pub total: u64,
    pub version: FileVersion,
    pub lossy: bool,
    /// Bytes before the first invalid UTF-8 sequence in the source segment.
    pub(crate) valid_prefix_bytes: usize,
    pub(crate) evidence_starts_on_line: bool,
}

/// How a clicked project file is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProjectFile {
    /// Rendered and Source, as the plant's own documents.
    Markdown,
    /// Paged Source (admitted for reading).
    Text { size: u64 },
    /// NUL bytes or invalid UTF-8 in the first `SNIFF_BYTES`.
    Binary,
    /// Over `MAX_PROJECT_TEXT_BYTES`.
    TooLarge(u64),
}

/// The largest non-Markdown file shown, and the most scanned for a line.
pub(crate) const MAX_PROJECT_TEXT_BYTES: u64 = 8 * 1024 * 1024;
const SNIFF_BYTES: usize = 8 * 1024;
/// Admitted files kept per plant; the oldest goes first.
#[cfg(any(unix, windows))]
const MAX_ADMITTED: usize = 128;

pub(crate) fn is_evidence_path(path: &Path) -> bool {
    is_unit_record_path(path, "evidence.jsonl")
}

pub(crate) fn is_batch_record_path(path: &Path) -> bool {
    is_unit_record_path(path, "batch-record.txt")
}

fn is_unit_record_path(path: &Path, filename: &str) -> bool {
    let Ok(relative) = path.strip_prefix("docs/graph/plans") else {
        return false;
    };
    let mut parts = relative.components();
    matches!(parts.next(), Some(Component::Normal(unit)) if !excluded_directory(unit))
        && matches!(parts.next(), Some(Component::Normal(name)) if name == filename)
        && parts.next().is_none()
}

#[cfg(any(unix, windows))]
fn single_link_document(path: &Path) -> Option<&'static str> {
    if path == Path::new("docs/graph/changelog.md") {
        Some("Hard-linked changelog is unavailable")
    } else if is_evidence_path(path) {
        Some("Hard-linked evidence is unavailable")
    } else if is_batch_record_path(path) {
        Some("Hard-linked batch record is unavailable")
    } else {
        None
    }
}
impl Plant {
    #[cfg(any(unix, windows))]
    pub(crate) fn contains_directory(&self, directory: &Path) -> io::Result<bool> {
        let held = file_meta(&self.root_handle)?;
        // Compare file identities so path aliases and alternate case on
        // case-insensitive volumes cannot hide containment.
        for ancestor in directory.canonicalize()?.ancestors() {
            if (held.dev(), held.ino()) == path_identity(ancestor)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The registered root path. Callers that hand it to another process must
    /// treat it as a name, not as the confined handle this reader holds.
    #[cfg(any(unix, windows))]
    pub(crate) fn root_path(&self) -> &Path {
        &self.root
    }

    #[cfg(any(unix, windows))]
    pub fn open(path: &Path) -> io::Result<Self> {
        Self::open_expected(path, None)
    }

    #[cfg(any(unix, windows))]
    pub(crate) fn open_expected(path: &Path, expected: Option<(u64, u64)>) -> io::Result<Self> {
        let root = path.canonicalize()?;
        let root_handle = fs::File::from(open(
            &root,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )?);
        if let Some(expected) = expected {
            let metadata = file_meta(&root_handle)?;
            if (metadata.dev(), metadata.ino()) != expected {
                return Err(io::Error::other(
                    "The registered project folder was replaced",
                ));
            }
        }
        let graph_handle = open_scoped_directory(&root_handle, Path::new("docs/graph"), true)?
            .ok_or_else(nested_plant_error)?;
        let marker = Path::new(".cypress/seed.json");
        let mut stamp = open_regular(&root_handle, marker).map_err(|error| {
            if error.kind() == io::ErrorKind::NotFound {
                io::Error::new(io::ErrorKind::NotFound, MISSING_SEED_MARKER)
            } else {
                error
            }
        })?;
        let seed_version = FileVersion::from_metadata(&file_meta(&stamp)?);
        let mut bytes = Vec::new();
        (&mut stamp).take(65_537).read_to_end(&mut bytes)?;
        if seed_version
            != FileVersion::from_metadata(&file_meta(&open_regular(&root_handle, marker)?)?)
        {
            return Err(io::Error::other(
                "Plant seed metadata changed while reading it",
            ));
        }
        if bytes.len() > 65_536 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Plant metadata is too large",
            ));
        }
        let metadata: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Malformed plant metadata"))?;
        if metadata.get("seed").and_then(|v| v.as_str()) != Some("cypress") {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Directory is not identified as a CYPRESS plant",
            ));
        }
        let version = metadata
            .get("version")
            .and_then(|v| v.as_str())
            .unwrap_or("unavailable")
            .to_owned();
        let name = root
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        Ok(Self {
            root,
            root_handle: Arc::new(root_handle),
            graph_handle: Arc::new(graph_handle),
            seed_version,
            admitted: Arc::new(std::sync::Mutex::new(Vec::new())),
            name,
            version,
        })
    }
    #[cfg(not(any(unix, windows)))]
    pub fn open(_path: &Path) -> io::Result<Self> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Safe plant inspection is not available on this platform",
        ))
    }
    #[cfg(any(unix, windows))]
    fn validate_identity(&self) -> io::Result<()> {
        let root = fs::File::from(open(
            &self.root,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )?);
        let held = file_meta(&self.root_handle)?;
        let current = file_meta(&root)?;
        if (held.dev(), held.ino()) != (current.dev(), current.ino()) {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "Plant directory changed; reopen the plant",
            ));
        }
        let graph = open_scoped_directory(&root, Path::new("docs/graph"), true)?
            .ok_or_else(nested_plant_error)?;
        let held = file_meta(&self.graph_handle)?;
        let current = file_meta(&graph)?;
        if (held.dev(), held.ino()) != (current.dev(), current.ino()) {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "Plant graph changed; reopen the plant",
            ));
        }
        let stamp = open_regular(&root, Path::new(".cypress/seed.json"))?;
        if self.seed_version != FileVersion::from_metadata(&file_meta(&stamp)?) {
            return Err(io::Error::other(
                "Plant seed metadata changed; refresh the project",
            ));
        }
        Ok(())
    }
    #[cfg(any(unix, windows))]
    pub fn list(&self, section: usize) -> io::Result<Catalog> {
        self.list_cancellable(section, &std::sync::atomic::AtomicBool::new(false))
    }
    pub fn list_cancellable(
        &self,
        section: usize,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> io::Result<Catalog> {
        self.list_collection_cancellable(section, cancel, false)
    }

    pub(crate) fn list_optional_collection_cancellable(
        &self,
        section: usize,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> io::Result<Catalog> {
        self.list_collection_cancellable(section, cancel, true)
    }

    fn list_collection_cancellable(
        &self,
        section: usize,
        cancel: &std::sync::atomic::AtomicBool,
        allow_missing: bool,
    ) -> io::Result<Catalog> {
        let catalog = self.list_versioned(
            Collection::from_legacy_index(section)?,
            cancel,
            allow_missing,
        )?;
        Ok(Catalog {
            paths: catalog
                .records
                .into_iter()
                .map(|record| record.path)
                .collect(),
            incomplete: catalog.incomplete,
        })
    }

    pub(crate) fn list_versioned_cancellable(
        &self,
        collection: Collection,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> io::Result<VersionedCatalog> {
        self.list_versioned(collection, cancel, false)
    }

    #[cfg(any(unix, windows))]
    fn list_versioned(
        &self,
        collection: Collection,
        cancel: &std::sync::atomic::AtomicBool,
        allow_missing: bool,
    ) -> io::Result<VersionedCatalog> {
        let check_cancel = || {
            if cancel.load(std::sync::atomic::Ordering::Acquire) {
                Err(io::Error::new(
                    io::ErrorKind::Interrupted,
                    "Collection scan cancelled",
                ))
            } else {
                Ok(())
            }
        };
        check_cancel()?;
        self.validate_identity()?;
        let graph = Path::new("docs/graph");
        let (base, relative, project_documents) = match collection.scope() {
            Scope::GraphFile(relative) => {
                let path = graph.join(relative);
                let file = self.open_owned_document(&path)?;
                let record = CatalogEntry {
                    path,
                    version: FileVersion::from_metadata(&file_meta(&file)?),
                };
                return self.recheck_catalog(vec![record], false, check_cancel);
            }
            Scope::GraphDirectory(relative) => (&self.graph_handle, relative, false),
            Scope::Project => (&self.root_handle, "", true),
        };
        let unit_record = match collection {
            Collection::RecordedEvidence => Some("evidence.jsonl"),
            Collection::RecordedBatchRows | Collection::CycleReadiness => Some("batch-record.txt"),
            _ => None,
        };
        let mut records = Vec::new();
        let mut stack = vec![(PathBuf::from(relative), 0usize)];
        let mut incomplete = false;
        let mut directories = 1usize;
        let mut visited_entries = 0usize;
        'directories: while let Some((relative_dir, depth)) = stack.pop() {
            check_cancel()?;
            let directory = match open_scoped_directory(base, &relative_dir, true) {
                Ok(Some(dir)) => dir,
                Ok(None) if depth == 0 => return Err(nested_plant_error()),
                Ok(None) => continue,
                Err(error)
                    if depth == 0 && allow_missing && error.kind() == io::ErrorKind::NotFound =>
                {
                    break;
                }
                Err(error) if depth == 0 => return Err(error),
                Err(_) => {
                    incomplete = true;
                    continue;
                }
            };
            let mut reader = match Dir::read_from(&directory) {
                Ok(reader) => reader,
                Err(_) => {
                    incomplete = true;
                    continue;
                }
            };
            let mut entries = Vec::new();
            while let Some(entry) = reader.read() {
                check_cancel()?;
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(_) => {
                        incomplete = true;
                        continue;
                    }
                };
                let name = entry_name(&entry);
                if name == "." || name == ".." {
                    continue;
                }
                visited_entries += 1;
                if visited_entries > MAX_ENTRIES {
                    incomplete = true;
                    break;
                }
                entries.push(name.to_os_string());
            }
            entries.sort();
            let mut children = Vec::new();
            for name in entries {
                check_cancel()?;
                let stat = match statat(&directory, &name, AtFlags::SYMLINK_NOFOLLOW) {
                    Ok(stat) => stat,
                    Err(_) => {
                        incomplete = true;
                        continue;
                    }
                };
                let kind = FileType::from_raw_mode(stat.st_mode);
                let path = relative_dir.join(&name);
                if let Some(filename) = unit_record {
                    if depth == 0 && kind != FileType::Directory && kind != FileType::Symlink {
                        continue;
                    }
                    if depth != 0 && name != filename {
                        continue;
                    }
                    if depth != 0 && (kind != FileType::RegularFile || stat.st_nlink != 1) {
                        incomplete = true;
                        continue;
                    }
                }
                if collection == Collection::Sessions
                    && kind == FileType::RegularFile
                    && relative_dir == Path::new("plans/sessions")
                    && name.eq_ignore_ascii_case("_session-record.template.md")
                {
                    continue;
                }
                if kind == FileType::Directory {
                    if excluded_directory(&name) {
                        continue;
                    }
                    if depth >= MAX_DEPTH || directories >= MAX_DIRS {
                        incomplete = true;
                    } else {
                        directories += 1;
                        children.push((path, depth + 1));
                    }
                } else if kind == FileType::RegularFile
                    && (unit_record.is_some()
                        || path
                            .extension()
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("md")))
                {
                    if records.len() >= MAX_DOCUMENTS {
                        incomplete = true;
                        break 'directories;
                    }
                    let path = if project_documents {
                        path
                    } else {
                        graph.join(path)
                    };
                    records.push(CatalogEntry {
                        path,
                        version: FileVersion::from_stat(&stat),
                    });
                } else if kind == FileType::Symlink {
                    incomplete = true;
                }
            }
            if visited_entries > MAX_ENTRIES {
                break;
            }
            if project_documents && depth == 0 {
                // Documentation must not be starved by large source or backup
                // trees when the bounded catalog reaches its limit.
                children.sort_by_key(|(path, _)| if path == Path::new("docs") { 0 } else { 1 });
            }
            children.reverse();
            stack.extend(children);
        }
        records.sort_by(|first, second| first.path.cmp(&second.path));
        self.recheck_catalog(records, incomplete, check_cancel)
    }

    #[cfg(any(unix, windows))]
    pub(crate) fn read_git_head(&self) -> io::Result<GitHead> {
        const MAX_HEAD_BYTES: u64 = 1024;
        let path = Path::new(".git/HEAD");
        self.validate_identity()?;
        let file = open_regular(&self.root_handle, path)?;
        let version = FileVersion::from_metadata(&file_meta(&file)?);
        let mut bytes = Vec::new();
        (&file).take(MAX_HEAD_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_HEAD_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Git HEAD is too large",
            ));
        }
        let current = open_regular(&self.root_handle, path)?;
        self.validate_identity()?;
        if FileVersion::from_metadata(&file_meta(&file)?) != version
            || FileVersion::from_metadata(&file_meta(&current)?) != version
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Git HEAD changed while reading",
            ));
        }
        parse_git_head(&bytes)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Unsupported Git HEAD"))
    }

    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(crate) fn watch_git_head(&self) -> io::Result<(fs::File, FileVersion)> {
        let file = open_regular(&self.root_handle, Path::new(".git/HEAD"))?;
        let version = FileVersion::from_metadata(&file_meta(&file)?);
        Ok((file, version))
    }

    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(crate) fn watch_root(&self) -> io::Result<fs::File> {
        self.validate_identity()?;
        self.root_handle.try_clone()
    }

    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(crate) fn watch_directory(&self, path: &Path) -> io::Result<fs::File> {
        open_scoped_directory(&self.root_handle, path, true)?.ok_or_else(nested_plant_error)
    }

    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(crate) fn watch_seed(&self) -> io::Result<fs::File> {
        open_regular(&self.root_handle, Path::new(".cypress/seed.json"))
    }

    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(crate) fn watch_document(&self, path: &Path) -> io::Result<(fs::File, FileVersion)> {
        self.validate_identity()?;
        let file = self.open_owned_document(path)?;
        let version = FileVersion::from_metadata(&file_meta(&file)?);
        Ok((file, version))
    }

    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(crate) fn collection_watch_path(collection: Collection) -> PathBuf {
        match collection.scope() {
            Scope::Project => PathBuf::new(),
            Scope::GraphDirectory(directory) => Path::new("docs/graph").join(directory),
            Scope::GraphFile(path) => Path::new("docs/graph")
                .join(Path::new(path).parent().expect("graph file is relative")),
        }
    }

    #[cfg(any(unix, windows))]
    fn recheck_catalog(
        &self,
        records: Vec<CatalogEntry>,
        mut incomplete: bool,
        check_cancel: impl Fn() -> io::Result<()>,
    ) -> io::Result<VersionedCatalog> {
        check_cancel()?;
        self.validate_identity()?;
        let mut verified = Vec::with_capacity(records.len());
        for record in records {
            check_cancel()?;
            let current = self
                .open_owned_document(&record.path)
                .and_then(|file| file_meta(&file))
                .map(|metadata| FileVersion::from_metadata(&metadata));
            if current.is_ok_and(|version| version == record.version) {
                verified.push(record);
            } else {
                incomplete = true;
            }
        }
        Ok(VersionedCatalog {
            records: verified,
            incomplete,
        })
    }

    #[cfg(any(unix, windows))]
    fn is_admitted(&self, relative: &Path) -> bool {
        self.admitted
            .lock()
            .is_ok_and(|admitted| admitted.iter().any(|path| path == relative))
    }

    /// Look at the project file `relative` (a path inside the plant, as the
    /// terminal printed it) through the plant's confined handles and say how it
    /// can be shown. A text file is admitted to the reader by this call, and
    /// only by it: nothing but a click on its path reaches here. Refused, with
    /// an error: a path with a `..`, root or prefix component, one through an
    /// excluded directory or a nested plant, a symbolic link on the way or as the
    /// file, and anything that is not a regular file (a FIFO or a device is
    /// never read: the open does not block and the type is checked first).
    #[cfg(any(unix, windows))]
    pub(crate) fn admit_project_file(&self, relative: &Path) -> io::Result<ProjectFile> {
        self.validate_identity()?;
        if !relative
            .components()
            .all(|c| matches!(c, Component::Normal(name) if !excluded_directory(name)))
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "File is outside the project's readable scope",
            ));
        }
        let mut file = self.open_owned_document(relative)?;
        let metadata = file_meta(&file)?;
        let size = metadata.len();
        let markdown = relative
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
        if markdown {
            return Ok(ProjectFile::Markdown);
        }
        if size > MAX_PROJECT_TEXT_BYTES {
            return Ok(ProjectFile::TooLarge(size));
        }
        let mut head = Vec::with_capacity(SNIFF_BYTES);
        (&mut file).take(SNIFF_BYTES as u64).read_to_end(&mut head)?;
        let binary = head.contains(&0)
            || std::str::from_utf8(&head).is_err_and(|error| error.error_len().is_some());
        if binary {
            return Ok(ProjectFile::Binary);
        }
        if let Ok(mut admitted) = self.admitted.lock() {
            if !admitted.iter().any(|path| path == relative) {
                if admitted.len() >= MAX_ADMITTED {
                    admitted.remove(0);
                }
                admitted.push(relative.to_path_buf());
            }
        }
        Ok(ProjectFile::Text { size })
    }

    /// The byte offset where `line` (1-based) of the admitted project text file
    /// starts, counted by reading at most `MAX_PROJECT_TEXT_BYTES`; a line past
    /// the end gives the start of the last line.
    #[cfg(any(unix, windows))]
    pub(crate) fn project_line_offset(&self, relative: &Path, line: u64) -> io::Result<u64> {
        if !self.is_admitted(relative) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "File was not opened from a path",
            ));
        }
        let file = self.open_owned_document(relative)?;
        let mut file = file.take(MAX_PROJECT_TEXT_BYTES);
        let mut buffer = [0u8; 16 * 1024];
        let (mut position, mut current, mut last_start) = (0u64, 1u64, 0u64);
        loop {
            let read = file.read(&mut buffer)?;
            if read == 0 {
                return Ok(last_start);
            }
            for (index, byte) in buffer[..read].iter().enumerate() {
                if *byte == b'\n' {
                    let next = position + index as u64 + 1;
                    if current >= line {
                        return Ok(last_start);
                    }
                    current += 1;
                    last_start = next;
                    if current == line {
                        return Ok(last_start);
                    }
                }
            }
            position += read as u64;
        }
    }

    #[cfg(any(unix, windows))]
    fn open_owned_document(&self, relative: &Path) -> io::Result<fs::File> {
        let file = if let Ok(within) = relative.strip_prefix(Path::new("docs/graph")) {
            open_scoped_regular(&self.graph_handle, within, true)
        } else {
            open_scoped_regular(&self.root_handle, relative, true)
        }?;
        if let Some(message) = single_link_document(relative) {
            if file_meta(&file)?.nlink() != 1 {
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, message));
            }
        }
        Ok(file)
    }

    #[cfg(any(unix, windows))]
    fn checked_image_file(&self, path: &Path) -> io::Result<(fs::File, FileVersion)> {
        self.validate_identity()?;
        if path
            .extension()
            .is_none_or(|ext| !ext.eq_ignore_ascii_case("png"))
            || !path
                .components()
                .all(|c| matches!(c, Component::Normal(name) if !excluded_directory(name)))
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Image path is outside the supported project scope",
            ));
        }
        let file = self.open_owned_document(path)?;
        let metadata = file_meta(&file)?;
        if metadata.nlink() != 1 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Hard-linked images are unavailable",
            ));
        }
        Ok((file, FileVersion::from_metadata(&metadata)))
    }

    #[cfg(any(unix, windows))]
    pub(crate) fn watch_png(&self, path: &Path) -> io::Result<(fs::File, FileVersion)> {
        self.checked_image_file(path)
    }

    #[cfg(any(unix, windows))]
    pub(crate) fn read_png(&self, path: &Path, limit: u64) -> io::Result<(Vec<u8>, FileVersion)> {
        let (file, version) = self.checked_image_file(path)?;
        if version.size > limit {
            return Err(io::Error::other("Encoded image exceeds 4 MiB"));
        }
        let mut bytes = Vec::with_capacity(version.size as usize);
        (&file)
            .take(limit.saturating_add(1))
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 != version.size
            || FileVersion::from_metadata(&file_meta(&file)?) != version
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Image changed while reading; reopen it",
            ));
        }
        self.validate_png_version(path, version)?;
        Ok((bytes, version))
    }

    #[cfg(any(unix, windows))]
    pub(crate) fn validate_png_version(
        &self,
        path: &Path,
        expected: FileVersion,
    ) -> io::Result<()> {
        if !self
            .checked_image_file(path)
            .is_ok_and(|(_, version)| version == expected)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Image changed or became unavailable; reopen it",
            ));
        }
        Ok(())
    }

    #[cfg(any(unix, windows))]
    pub(crate) fn validate_document_version(
        &self,
        path: &Path,
        expected: FileVersion,
    ) -> io::Result<()> {
        self.validate_document_identity(path, expected, false)
    }

    #[cfg(any(unix, windows))]
    pub(crate) fn single_link_document_version(&self, path: &Path) -> io::Result<FileVersion> {
        self.validate_identity()?;
        let metadata = file_meta(&self.open_owned_document(path)?)?;
        if metadata.nlink() != 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "The authored document is not a single-link regular file",
            ));
        }
        Ok(FileVersion::from_metadata(&metadata))
    }

    #[cfg(any(unix, windows))]
    pub(crate) fn validate_single_link_document_version(
        &self,
        path: &Path,
        expected: FileVersion,
    ) -> io::Result<()> {
        self.validate_document_identity(path, expected, true)
    }

    #[cfg(any(unix, windows))]
    fn validate_document_identity(
        &self,
        path: &Path,
        expected: FileVersion,
        single_link: bool,
    ) -> io::Result<()> {
        self.validate_identity()?;
        if !self
            .open_owned_document(path)
            .and_then(|file| file_meta(&file))
            .is_ok_and(|metadata| {
                (!single_link || metadata.nlink() == 1)
                    && FileVersion::from_metadata(&metadata) == expected
            })
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                if single_link {
                    "The authored document changed or is not a single-link regular file"
                } else {
                    "The source document changed; reopen the document"
                },
            ));
        }
        Ok(())
    }

    #[cfg(not(any(unix, windows)))]
    pub fn list(&self, _section: usize) -> io::Result<Catalog> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Safe plant inspection is not available on this platform",
        ))
    }
    #[cfg(not(any(unix, windows)))]
    fn list_versioned(
        &self,
        _collection: Collection,
        _cancel: &std::sync::atomic::AtomicBool,
        _allow_missing: bool,
    ) -> io::Result<VersionedCatalog> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Safe plant inspection is not available on this platform",
        ))
    }
    pub fn read(&self, relative: &Path) -> io::Result<Preview> {
        self.read_segment(relative, 0, None, None)
    }
    #[cfg(any(unix, windows))]
    pub fn read_segment(
        &self,
        relative: &Path,
        boundary: u64,
        previous: Option<bool>,
        expected: Option<FileVersion>,
    ) -> io::Result<Preview> {
        self.read_segment_impl(relative, boundary, previous, expected, None)
    }

    #[cfg(any(unix, windows))]
    pub(crate) fn read_source_window(
        &self,
        relative: &Path,
        expected: FileVersion,
        start: u64,
        end: u64,
    ) -> io::Result<Preview> {
        self.read_segment_impl(relative, start, None, Some(expected), Some((start, end)))
    }

    #[cfg(any(unix, windows))]
    fn read_segment_impl(
        &self,
        relative: &Path,
        boundary: u64,
        previous: Option<bool>,
        expected: Option<FileVersion>,
        recorded: Option<(u64, u64)>,
    ) -> io::Result<Preview> {
        let evidence = is_evidence_path(relative);
        let mut file = {
            self.validate_identity()?;
            if !relative
                .components()
                .all(|c| matches!(c, Component::Normal(_)))
            {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "Invalid document path",
                ));
            }
            if relative.components().any(|component| matches!(component, Component::Normal(name) if excluded_directory(name))) {
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Document is in an excluded dependency or build directory"));
            }
            if !evidence
                && !is_batch_record_path(relative)
                && relative
                    .extension()
                    .is_none_or(|ext| !ext.eq_ignore_ascii_case("md"))
                && !self.is_admitted(relative)
            {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "Document is not Markdown",
                ));
            }
            self.open_owned_document(relative)?
        };
        let metadata = file_meta(&file)?;
        let single_link = single_link_document(relative);
        if let Some(message) = single_link.filter(|_| metadata.nlink() != 1) {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, message));
        }
        let total = metadata.len();
        let version = FileVersion::from_metadata(&metadata);
        if expected.is_some_and(|expected| expected != version) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Document changed since it was opened; return to the collection and reopen it",
            ));
        }
        if boundary > total {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Document position is no longer available",
            ));
        }
        // Do not divide a valid UTF-8 character at a segment boundary. Invalid
        // bytes are preserved and reported through the lossy flag.
        fn align(file: &mut fs::File, position: u64, total: u64, forward: bool) -> io::Result<u64> {
            if position == 0 || position >= total {
                return Ok(position);
            }
            let window_start = position.saturating_sub(3);
            let window_end = total.min(position.saturating_add(3));
            file.seek(SeekFrom::Start(window_start))?;
            let mut window = vec![0; (window_end - window_start) as usize];
            file.read_exact(&mut window)?;
            let cut = (position - window_start) as usize;
            for i in 0..cut {
                let size = match window[i] {
                    0xC2..=0xDF => 2,
                    0xE0..=0xEF => 3,
                    0xF0..=0xF4 => 4,
                    _ => continue,
                };
                if i + size > cut
                    && i + size <= window.len()
                    && std::str::from_utf8(&window[i..i + size]).is_ok()
                {
                    return Ok(window_start + if forward { (i + size) as u64 } else { i as u64 });
                }
            }
            Ok(position)
        }
        let backwards = previous == Some(true);
        // A user-entered byte may land inside a valid UTF-8 character.
        // Include that character from its leading byte. Edges returned by a
        // previous page already land between characters.
        let boundary = align(&mut file, boundary, total, false)?;
        let (mut start, mut end) = if let Some((start, end)) = recorded {
            if boundary != start
                || end <= start
                || end > total
                || end - start > MAX_PREVIEW_BYTES
                || align(&mut file, end, total, false)? != end
            {
                return Err(io::Error::other(
                    "Recorded source window boundaries are no longer available",
                ));
            }
            (start, end)
        } else if backwards {
            let start = align(
                &mut file,
                boundary.saturating_sub(MAX_PREVIEW_BYTES),
                total,
                true,
            )?;
            (start, boundary)
        } else {
            let end = align(
                &mut file,
                total.min(boundary.saturating_add(MAX_PREVIEW_BYTES)),
                total,
                false,
            )?;
            (boundary, end)
        };
        file.seek(SeekFrom::Start(start))?;
        let mut bytes = vec![0; (end - start) as usize];
        file.read_exact(&mut bytes)?;
        if evidence && recorded.is_none() {
            if backwards {
                if start > 0 {
                    if let Some(index) = bytes.iter().position(|byte| *byte == b'\n') {
                        if index + 1 < bytes.len() {
                            bytes.drain(..=index);
                            start += (index + 1) as u64;
                        }
                    }
                }
            } else if end < total {
                if let Some(index) = bytes.iter().rposition(|byte| *byte == b'\n') {
                    bytes.truncate(index + 1);
                    end = start + bytes.len() as u64;
                }
            }
        }
        let evidence_starts_on_line = if evidence && start > 0 {
            let mut last = [0];
            file.seek(SeekFrom::Start(start - 1))?;
            file.read_exact(&mut last)?;
            last[0] == b'\n'
        } else {
            evidence
        };
        let after = file_meta(&file)?;
        self.validate_identity()?;
        let current = file_meta(&self.open_owned_document(relative)?)?;
        if let Some(message) = single_link.filter(|_| after.nlink() != 1 || current.nlink() != 1) {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, message));
        }
        if FileVersion::from_metadata(&after) != version
            || FileVersion::from_metadata(&current) != version
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Document changed while it was being read; reopen it",
            ));
        }
        let (text, valid_prefix_bytes, lossy) = match std::str::from_utf8(&bytes) {
            Ok(text) => (text.to_owned(), bytes.len(), false),
            Err(error) => (
                String::from_utf8_lossy(&bytes).into_owned(),
                error.valid_up_to(),
                true,
            ),
        };
        Ok(Preview {
            path: relative.to_path_buf(),
            text,
            start,
            end,
            total,
            version,
            lossy,
            valid_prefix_bytes,
            evidence_starts_on_line,
        })
    }
}

#[cfg(not(any(unix, windows)))]
impl Plant {
    pub fn read_segment(
        &self,
        _relative: &Path,
        _boundary: u64,
        _previous: Option<bool>,
        _expected: Option<FileVersion>,
    ) -> io::Result<Preview> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Safe plant inspection is not available on this platform",
        ))
    }
}

/// The load error of a folder with a graph and no seed marker, named so that it
/// never reads as a missing records folder (SPEC-0002 MISSING_SEED_MARKER_IS_NAMED).
pub(crate) const MISSING_SEED_MARKER: &str = "It has no CYPRESS seed marker (.cypress/seed.json)";

#[cfg(any(unix, windows))]
fn nested_plant_error() -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        "Path belongs to a nested CYPRESS plant or seed checkout",
    )
}

#[cfg(any(unix, windows))]
fn marker_type(directory: &fs::File, name: &std::ffi::OsStr) -> io::Result<Option<FileType>> {
    match statat(directory, name, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat) => match FileType::from_raw_mode(stat.st_mode) {
            FileType::Symlink => Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Cannot determine plant scope through a symbolic link",
            )),
            kind => Ok(Some(kind)),
        },
        Err(error) if is_not_found(&error) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

#[cfg(any(unix, windows))]
fn marker_present(directory: &fs::File, relative: &Path) -> io::Result<bool> {
    let name = relative.file_name().expect("fixed marker has a filename");
    if let Some(parent) = relative
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        // Fixed marker parents contain one component. Check its type before
        // opening: a symlink is ambiguous, but a regular file rules out a child.
        if marker_type(directory, parent.as_os_str())? != Some(FileType::Directory) {
            return Ok(false);
        }
        let parent = open_scoped_directory(directory, parent, false)?
            .expect("marker probe does not traverse plant scopes");
        return Ok(marker_type(&parent, name)? == Some(FileType::RegularFile));
    }
    Ok(marker_type(directory, name)? == Some(FileType::RegularFile))
}

/// Match the foreign-directory markers in tools/plant_walk.py without
/// following marker symlinks or reading marker contents.
#[cfg(any(unix, windows))]
fn has_foreign_marker(directory: &fs::File) -> io::Result<bool> {
    let present = |name| marker_present(directory, Path::new(name));
    if present(".cypress/seed.json")? {
        return Ok(true);
    }
    let mut ambiguous = None;
    for name in ["manifest.json", "install.sh", "core/AGENTS.md"] {
        match present(name) {
            Ok(false) => return Ok(false),
            Ok(true) => {}
            Err(error) => {
                if ambiguous.is_none() {
                    ambiguous = Some(error);
                }
            }
        }
    }
    ambiguous.map_or(Ok(true), Err)
}

#[cfg(any(unix, windows))]
fn open_scoped_directory(
    base: &fs::File,
    relative: &Path,
    exclude_nested: bool,
) -> io::Result<Option<fs::File>> {
    let mut directory = base.try_clone()?;
    for component in relative.components() {
        let Component::Normal(name) = component else {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Invalid directory path",
            ));
        };
        directory = fs::File::from(openat(
            &directory,
            name,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )?);
        if exclude_nested && has_foreign_marker(&directory)? {
            return Ok(None);
        }
    }
    Ok(Some(directory))
}

#[cfg(any(unix, windows))]
fn parse_git_head(bytes: &[u8]) -> Option<GitHead> {
    let line = std::str::from_utf8(bytes).ok()?;
    let line = line.strip_suffix('\n').unwrap_or(line);
    if let Some(branch) = line.strip_prefix("ref: refs/heads/") {
        let valid = !branch.ends_with('.')
            && !branch.contains("..")
            && !branch.contains("@{")
            && !branch.chars().any(|ch| {
                ch.is_control()
                    || ch.is_whitespace()
                    || matches!(ch, '~' | '^' | ':' | '?' | '*' | '[' | '\\'
                        | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
            })
            && branch
                .split('/')
                .all(|part| !part.is_empty() && !part.starts_with('.') && !part.ends_with(".lock"));
        return valid.then(|| GitHead::Branch(branch.to_owned()));
    }
    (matches!(line.len(), 40 | 64) && line.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .then(|| GitHead::Detached(line.to_owned()))
}

#[cfg(any(unix, windows))]
fn open_regular(base: &fs::File, relative: &Path) -> io::Result<fs::File> {
    open_scoped_regular(base, relative, false)
}

#[cfg(any(unix, windows))]
fn open_scoped_regular(
    base: &fs::File,
    relative: &Path,
    exclude_nested: bool,
) -> io::Result<fs::File> {
    if !relative
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Invalid file path",
        ));
    }
    let name = relative
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Missing file name"))?;
    let parent = open_scoped_directory(
        base,
        relative.parent().unwrap_or_else(|| Path::new("")),
        exclude_nested,
    )?
    .ok_or_else(nested_plant_error)?;
    let file = fs::File::from(openat(
        &parent,
        name,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
        Mode::empty(),
    )?);
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Not a regular file",
        ));
    }
    Ok(file)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn recorded_head_is_bounded_and_never_follows_git_pointers() {
        use std::os::unix::fs::symlink;

        let root = std::env::temp_dir().join(format!("cypress-git-head-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::create_dir(root.join(".git")).unwrap();
        let head = root.join(".git/HEAD");
        let plant = Plant::open(&root).unwrap();

        fs::write(&head, "ref: refs/heads/team/évidence\n").unwrap();
        assert_eq!(
            plant.read_git_head().unwrap(),
            GitHead::Branch("team/évidence".into())
        );
        let oid = "ab".repeat(32);
        fs::write(&head, format!("{oid}\n")).unwrap();
        assert_eq!(plant.read_git_head().unwrap(), GitHead::Detached(oid));
        for malformed in [
            "ref: refs/remotes/main\n".to_owned(),
            "ref: refs/heads/../elsewhere\n".into(),
            "ref: refs/heads/default\nline\n".into(),
            format!("ref: refs/heads/{}", "a".repeat(1024)),
        ] {
            fs::write(&head, malformed).unwrap();
            assert!(plant.read_git_head().is_err());
        }

        fs::remove_file(&head).unwrap();
        fs::write(root.join("elsewhere"), "ref: refs/heads/outside\n").unwrap();
        symlink(root.join("elsewhere"), &head).unwrap();
        assert!(plant.read_git_head().is_err());
        fs::rename(root.join(".git"), root.join("git-data")).unwrap();
        fs::write(root.join(".git"), "gitdir: git-data\n").unwrap();
        assert!(plant.read_git_head().is_err());
        fs::remove_file(root.join(".git")).unwrap();
        symlink(root.join("git-data"), root.join(".git")).unwrap();
        assert!(plant.read_git_head().is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn regular_marker_parents_are_absent_but_symlink_parents_are_ambiguous() {
        use std::{os::unix::fs::symlink, sync::atomic::AtomicBool};
        let root =
            std::env::temp_dir().join(format!("cypress-marker-parent-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let local = Path::new("docs/graph/nodes/local");
        fs::create_dir_all(root.join(local)).unwrap();
        for path in [".cypress", "core", "manifest.json", "install.sh", "kept.md"] {
            fs::write(root.join(local).join(path), "ordinary file").unwrap();
        }
        let plant = Plant::open(&root).unwrap();
        let doc = local.join("kept.md");
        let cancel = AtomicBool::new(false);
        let catalog = plant
            .list_versioned_cancellable(Collection::Nodes, &cancel)
            .unwrap();
        assert!(!catalog.incomplete);
        assert_eq!(catalog.records.len(), 1);
        assert_eq!(catalog.records[0].path, doc);
        assert_eq!(plant.read(&doc).unwrap().text, "ordinary file");

        for parent in [".cypress", "core"] {
            let path = root.join(local).join(parent);
            fs::remove_file(&path).unwrap();
            symlink(root.join(parent), &path).unwrap();
            assert!(plant.read(&doc).is_err());
            let catalog = plant
                .list_versioned_cancellable(Collection::Nodes, &cancel)
                .unwrap();
            assert!(catalog.incomplete && catalog.records.is_empty());
            fs::remove_file(&path).unwrap();
            fs::write(path, "ordinary file").unwrap();
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn nested_plant_marker_bounds_catalogs_and_versioned_opens() {
        use std::{os::unix::fs::symlink, sync::atomic::AtomicBool};

        let root =
            std::env::temp_dir().join(format!("cypress-nested-catalog-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let marker = br#"{"seed":"cypress"}"#;
        fs::create_dir(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), marker).unwrap();

        let local = Path::new("docs/graph/nodes/local");
        let nested = Path::new("docs/graph/nodes/separate");
        for directory in [local, nested] {
            fs::create_dir_all(root.join(directory).join(".cypress")).unwrap();
        }
        let local_doc = local.join("kept.md");
        let nested_doc = nested.join("inside.md");
        let manifest = root.join("local-manifest.json");
        fs::write(&manifest, "{}").unwrap();
        let local_manifest = root.join(local.join("manifest.json"));
        fs::write(&local_manifest, "{}").unwrap();
        fs::write(root.join(local.join("install.sh")), "").unwrap();
        fs::write(root.join(&local_doc), "ordinary local Markdown").unwrap();
        fs::write(root.join(&nested_doc), "separate fixture Markdown").unwrap();
        let outer = Plant::open(&root).unwrap();
        let listed_version = outer.read(&nested_doc).unwrap().version;

        let nested_marker = root.join(nested.join(".cypress/seed.json"));
        fs::write(&nested_marker, marker).unwrap();
        let seed = Path::new("docs/graph/nodes/seed-checkout");
        fs::create_dir_all(root.join(seed.join("core"))).unwrap();
        for name in ["manifest.json", "install.sh", "core/AGENTS.md", "inside.md"] {
            fs::write(root.join(seed.join(name)), "seed checkout").unwrap();
        }
        let cancel = AtomicBool::new(false);
        for collection in [Collection::Nodes, Collection::Documents] {
            let catalog = outer
                .list_versioned_cancellable(collection, &cancel)
                .unwrap();
            assert!(!catalog.incomplete);
            let paths = catalog
                .records
                .into_iter()
                .map(|row| row.path)
                .collect::<Vec<_>>();
            assert_eq!(paths, [local_doc.clone()]);
        }
        assert_eq!(
            outer
                .read_segment(&nested_doc, 0, None, Some(listed_version))
                .unwrap_err()
                .kind(),
            io::ErrorKind::PermissionDenied,
        );
        let rechecked = outer
            .recheck_catalog(
                vec![CatalogEntry {
                    path: nested_doc.clone(),
                    version: listed_version,
                }],
                false,
                || Ok(()),
            )
            .unwrap();
        assert!(rechecked.incomplete && rechecked.records.is_empty());
        assert!(outer.read(&seed.join("inside.md")).is_err());
        fs::create_dir_all(root.join(nested.join("docs/graph"))).unwrap();
        let explicit = Plant::open(&root.join(nested)).unwrap();
        assert_eq!(
            explicit.read(Path::new("inside.md")).unwrap().version,
            listed_version
        );

        // A symlinked manifest is inconclusive, but the absence of the
        // seed kernel proves this ordinary directory is not a checkout.
        fs::remove_file(&local_manifest).unwrap();
        symlink(&manifest, &local_manifest).unwrap();
        assert_eq!(
            outer.read(&local_doc).unwrap().text,
            "ordinary local Markdown"
        );
        let catalog = outer
            .list_versioned_cancellable(Collection::Nodes, &cancel)
            .unwrap();
        assert!(catalog.records.iter().any(|row| row.path == local_doc));

        fs::remove_file(root.join(seed.join("manifest.json"))).unwrap();
        symlink(&manifest, root.join(seed.join("manifest.json"))).unwrap();
        assert!(outer.read(&seed.join("inside.md")).is_err());
        fs::remove_file(&nested_marker).unwrap();
        symlink(root.join(".cypress/seed.json"), &nested_marker).unwrap();
        assert!(outer.read(&nested_doc).is_err());
        assert!(
            outer
                .list_versioned_cancellable(Collection::Nodes, &cancel)
                .unwrap()
                .incomplete
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn engineering_collections_use_authored_paths_and_distinguish_missing_from_empty() {
        use std::{os::unix::fs::symlink, sync::atomic::AtomicBool};

        let root = std::env::temp_dir().join(format!(
            "cypress-engineering-catalog-{}",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let graph = root.join("docs/graph");
        for directory in ["plans/sessions", "runbooks", "evaluations", "api"] {
            fs::create_dir_all(graph.join(directory)).unwrap();
        }
        let paths = [
            "index.md",
            "runbooks/verification.md",
            "runbooks/operations.md",
            "evaluations/check.md",
            "plans/sessions/2026-01-02-fixture.md",
            "plans/sessions/_Session-Record.Template.MD",
            "plans/grill.md",
        ];
        for file in paths {
            fs::write(graph.join(file), "authored text").unwrap();
        }
        let plant = Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        for (collection, expected) in [
            (Collection::Index, paths[0]),
            (Collection::Verification, paths[1]),
            (Collection::Evaluations, paths[3]),
            (Collection::Sessions, paths[4]),
            (Collection::DefaultPlan, paths[6]),
        ] {
            let returned = plant
                .list_versioned_cancellable(collection, &cancel)
                .unwrap();
            assert!(!returned.incomplete);
            let [row] = returned.records.as_slice() else {
                panic!("expected one catalog row")
            };
            assert_eq!(row.path, Path::new("docs/graph").join(expected));
            assert_eq!(plant.read(&row.path).unwrap().version, row.version);
        }
        let all = plant
            .list_versioned_cancellable(Collection::Documents, &cancel)
            .unwrap();
        assert!(all.records.iter().any(|row| row.path.ends_with(paths[5])));
        assert!(plant
            .list_versioned_cancellable(Collection::Api, &cancel)
            .unwrap()
            .records
            .is_empty());
        assert_eq!(
            plant
                .list_versioned_cancellable(Collection::Data, &cancel)
                .err()
                .unwrap()
                .kind(),
            io::ErrorKind::NotFound,
        );

        let plans = plant
            .list_versioned_cancellable(Collection::Plans, &cancel)
            .unwrap();
        assert!(plans.records.iter().any(|row| row.path.ends_with(paths[6])));
        fs::remove_file(graph.join(paths[6])).unwrap();
        assert_eq!(
            plant
                .list_versioned_cancellable(Collection::DefaultPlan, &cancel)
                .err()
                .unwrap()
                .kind(),
            io::ErrorKind::NotFound
        );
        symlink(graph.join(paths[4]), graph.join(paths[6])).unwrap();
        assert!(plant
            .list_versioned_cancellable(Collection::DefaultPlan, &cancel)
            .is_err());

        fs::remove_file(graph.join(paths[1])).unwrap();
        symlink(graph.join(paths[2]), graph.join(paths[1])).unwrap();
        assert!(plant
            .list_versioned_cancellable(Collection::Verification, &cancel)
            .is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn versioned_catalog_rejects_replaced_rows_and_scoped_exclusions() {
        let root =
            std::env::temp_dir().join(format!("cypress-versioned-catalog-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/decisions/VENDOR")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/decisions/adr.md");
        fs::write(root.join(path), "original").unwrap();
        fs::write(
            root.join("docs/graph/decisions/VENDOR/hidden.md"),
            "excluded",
        )
        .unwrap();
        let plant = Plant::open(&root).unwrap();
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let catalog = plant
            .list_versioned_cancellable(Collection::Decisions, &cancel)
            .unwrap();
        assert_eq!(catalog.records.len(), 1);
        assert!(!catalog.incomplete);
        let row = &catalog.records[0];
        assert_eq!(row.path, path);
        assert_eq!(plant.read(path).unwrap().version, row.version);
        fs::write(root.join("replacement.md"), "replaced").unwrap();
        fs::rename(root.join("replacement.md"), root.join(path)).unwrap();
        assert_eq!(
            plant
                .read_segment(path, 0, None, Some(row.version))
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData,
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn document_cursor_reaches_every_supported_record_beyond_legacy_cap() {
        let root =
            std::env::temp_dir().join(format!("cypress-paged-catalog-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/nested")).unwrap();
        fs::create_dir_all(root.join("foreign/.cypress")).unwrap();
        fs::create_dir_all(root.join("node_modules")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        fs::write(
            root.join("foreign/.cypress/seed.json"),
            br#"{"seed":"cypress"}"#,
        )
        .unwrap();
        fs::write(root.join("foreign/hidden.md"), "").unwrap();
        fs::write(root.join("node_modules/hidden.md"), "").unwrap();
        std::os::unix::fs::symlink("foreign/hidden.md", root.join("alias.md")).unwrap();
        let directory = root.join("docs/graph/nested");
        for i in 0..MAX_DOCUMENTS + 17 {
            fs::write(directory.join(format!("doc-{i:04}.md")), "fixture").unwrap();
        }
        let plant = Plant::open(&root).unwrap();
        let mut cursor = DocumentCursor::start(plant.clone()).unwrap();
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let mut found = std::collections::BTreeSet::new();
        loop {
            let page = cursor.next(&cancel).unwrap();
            assert!(page.records.len() <= 8);
            assert!(!page.incomplete);
            for row in page.records {
                assert!(row.path.starts_with("docs/graph/nested"));
                assert!(found.insert(row.path.clone()));
                assert_eq!(plant.read(&row.path).unwrap().version, row.version);
            }
            if !page.more {
                break;
            }
        }
        assert_eq!(found.len(), MAX_DOCUMENTS + 17);
        drop(cursor);
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn document_cursor_yields_empty_work_batch_and_stops_on_cancel_or_mutation() {
        let root =
            std::env::temp_dir().join(format!("cypress-paged-cancel-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        for i in 0..520 {
            fs::write(root.join(format!("file-{i:04}.txt")), "").unwrap();
        }
        let mut cursor = DocumentCursor::start(Plant::open(&root).unwrap()).unwrap();
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let page = cursor.next(&cancel).unwrap();
        assert!(page.records.is_empty() && page.more && !page.incomplete);
        cancel.store(true, std::sync::atomic::Ordering::Release);
        assert!(
            matches!(cursor.next(&cancel), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
        cancel.store(false, std::sync::atomic::Ordering::Release);
        fs::write(root.join("late.md"), "# Change").unwrap();
        assert!(
            matches!(cursor.next(&cancel), Err(error) if error.to_string().contains("scan changed"))
        );
        drop(cursor);
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn catalog_at_exact_cap_reports_an_extra_document_in_a_pending_directory() {
        let root = std::env::temp_dir().join(format!("cypress-catalog-cap-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        let collection = root.join("docs/graph/decisions");
        fs::create_dir_all(collection.join("nested")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        for i in 0..MAX_DOCUMENTS {
            fs::write(collection.join(format!("adr-{i:04}.md")), "").unwrap();
        }
        let plant = Plant::open(&root).unwrap();
        let exact = plant.list(3).unwrap();
        assert_eq!(exact.paths.len(), MAX_DOCUMENTS);
        assert!(!exact.incomplete);
        fs::write(collection.join("nested/extra.md"), "").unwrap();
        let truncated = plant.list(3).unwrap();
        assert_eq!(truncated.paths.len(), MAX_DOCUMENTS);
        assert!(truncated.incomplete);
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn case_variants_cannot_read_excluded_directories() {
        let root =
            std::env::temp_dir().join(format!("cypress-case-exclusions-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let plant = Plant::open(&root).unwrap();
        for (lowercase, alternate) in [
            ("node_modules", "NODE_MODULES"),
            (".graft-snapshot-fixture", ".GRAFT-SNAPSHOT-fixture"),
        ] {
            fs::create_dir(root.join(lowercase)).unwrap();
            fs::write(root.join(lowercase).join("README.md"), "excluded").unwrap();
            let path = Path::new(alternate).join("README.md");
            // On a case-sensitive filesystem create the mixed-case spelling
            // explicitly. Otherwise this resolves to the lowercase file.
            if !root.join(&path).is_file() {
                fs::create_dir(root.join(alternate)).unwrap();
                fs::write(root.join(&path), "excluded").unwrap();
            }
            let error = plant.read(&path).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::PermissionDenied, "{path:?}");
        }
        let catalog = plant.list(9).unwrap();
        assert!(catalog.paths.is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_and_replaced_graph_are_not_followed() {
        use std::os::unix::fs::symlink;
        let temp = std::env::temp_dir().join(format!("cypress-boundary-{}", std::process::id()));
        let root = temp.join("plant");
        let outside = temp.join("outside");
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(
            root.join(".cypress/seed.json"),
            br#"{"seed":"cypress","version":"fixture"}"#,
        )
        .unwrap();
        fs::write(root.join("docs/graph/specs/inside.md"), "inside").unwrap();
        fs::write(root.join("docs/README.md"), "outside graph, inside plant").unwrap();
        fs::create_dir_all(root.join("node_modules/package")).unwrap();
        fs::write(root.join("node_modules/package/README.md"), "dependency").unwrap();
        fs::write(outside.join("outside.md"), "outside").unwrap();
        symlink(
            outside.join("outside.md"),
            root.join("docs/graph/specs/link.md"),
        )
        .unwrap();
        symlink(&outside, root.join("docs/graph/specs/link-dir")).unwrap();
        symlink(&outside, root.join("docs/external-link")).unwrap();
        let plant = Plant::open(&root).unwrap();
        assert_eq!(
            plant
                .read(Path::new("docs/graph/specs/inside.md"))
                .unwrap()
                .text,
            "inside"
        );
        assert!(plant.read(Path::new("docs/graph/specs/link.md")).is_err());
        assert!(plant
            .read(Path::new("docs/graph/specs/link-dir/outside.md"))
            .is_err());
        assert!(plant
            .read(Path::new("docs/graph/specs/../../outside.md"))
            .is_err());
        assert_eq!(
            plant.read(Path::new("docs/README.md")).unwrap().text,
            "outside graph, inside plant"
        );
        assert!(plant
            .read(Path::new("docs/external-link/outside.md"))
            .is_err());
        assert!(plant
            .read(Path::new("node_modules/package/README.md"))
            .is_err());
        let all = plant.list(9).unwrap();
        assert!(all.paths.contains(&PathBuf::from("docs/README.md")));
        assert!(all
            .paths
            .contains(&PathBuf::from("docs/graph/specs/inside.md")));
        assert!(!all
            .paths
            .iter()
            .any(|path| path.starts_with("node_modules")));
        let catalog = plant.list(1).unwrap();
        assert!(catalog.incomplete);
        assert!(catalog
            .paths
            .iter()
            .all(|p| !p.to_string_lossy().contains("link")));
        fs::rename(root.join("docs/graph"), root.join("docs/old-graph")).unwrap();
        symlink(&outside, root.join("docs/graph")).unwrap();
        assert!(plant.read(Path::new("docs/graph/specs/inside.md")).is_err());
        assert!(plant.list(1).is_err());
        let unsafe_metadata = temp.join("metadata-link-plant");
        fs::create_dir_all(unsafe_metadata.join("docs/graph")).unwrap();
        symlink(root.join(".cypress"), unsafe_metadata.join(".cypress")).unwrap();
        assert!(Plant::open(&unsafe_metadata).is_err());
        let unsafe_graph = temp.join("graph-link-plant");
        fs::create_dir_all(unsafe_graph.join(".cypress")).unwrap();
        fs::create_dir_all(unsafe_graph.join("docs")).unwrap();
        fs::write(
            unsafe_graph.join(".cypress/seed.json"),
            br#"{"seed":"cypress","version":"fixture"}"#,
        )
        .unwrap();
        symlink(&outside, unsafe_graph.join("docs/graph")).unwrap();
        assert!(Plant::open(&unsafe_graph).is_err());
        fs::remove_dir_all(temp).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn concurrent_symlink_swaps_cannot_redirect_document_reads() {
        use std::{
            os::unix::fs::symlink,
            sync::{
                atomic::{AtomicBool, Ordering},
                Arc,
            },
            thread,
        };
        let temp = std::env::temp_dir().join(format!("cypress-race-{}", std::process::id()));
        let root = temp.join("plant");
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::write(
            root.join(".cypress/seed.json"),
            br#"{"seed":"cypress","version":"fixture"}"#,
        )
        .unwrap();
        let document = root.join("docs/graph/specs/source.md");
        let saved = root.join("docs/graph/specs/saved.md");
        let outside = temp.join("outside.md");
        fs::write(&document, "inside").unwrap();
        fs::write(&outside, "outside").unwrap();
        let plant = Plant::open(&root).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let attacker = thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                fs::rename(&document, &saved).unwrap();
                symlink(&outside, &document).unwrap();
                fs::remove_file(&document).unwrap();
                fs::rename(&saved, &document).unwrap();
            }
        });
        for _ in 0..1_000 {
            if let Ok(preview) = plant.read(Path::new("docs/graph/specs/source.md")) {
                assert_eq!(preview.text, "inside", "reader escaped its graph directory");
            }
        }
        stop.store(true, Ordering::Relaxed);
        attacker.join().unwrap();
        fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn source_segments_cover_every_byte_in_both_directions_and_align_numeric_jumps() {
        let root =
            std::env::temp_dir().join(format!("cypress-source-coverage-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("source.md");
        let text = format!("{}🔍{}界tail", "x".repeat(8191), "y".repeat(8190));
        fs::write(root.join(path), &text).unwrap();
        let plant = Plant::open(&root).unwrap();
        let first = plant.read(path).unwrap();
        let mut forward = String::new();
        let mut offset = 0;
        while offset < first.total {
            let segment = plant
                .read_segment(path, offset, Some(false), Some(first.version))
                .unwrap();
            assert_eq!(segment.start, offset);
            assert!(segment.end > offset && !segment.lossy);
            forward.push_str(&segment.text);
            offset = segment.end;
        }
        let mut reverse = String::new();
        while offset > 0 {
            let segment = plant
                .read_segment(path, offset, Some(true), Some(first.version))
                .unwrap();
            assert_eq!(segment.end, offset);
            assert!(segment.start < offset && !segment.lossy);
            reverse.insert_str(0, &segment.text);
            offset = segment.start;
        }
        assert_eq!(forward, text);
        assert_eq!(reverse, text);
        let jump = plant
            .read_segment(path, 8193, None, Some(first.version))
            .unwrap();
        assert_eq!(jump.start, 8191);
        assert!(jump.text.starts_with('🔍'));
        assert!(!jump.lossy);
        fs::write(root.join(path), b"ok\xff\0more").unwrap();
        let malformed = plant.read(path).unwrap();
        assert_eq!((malformed.start, malformed.end), (0, 8));
        assert!(malformed.lossy);
        assert!(malformed.text.contains('�'));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn segments_preserve_utf8_and_reject_changed_files() {
        let root = std::env::temp_dir().join(format!("cypress-segments-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::write(
            root.join(".cypress/seed.json"),
            br#"{"seed":"cypress","version":"test"}"#,
        )
        .unwrap();
        let path = Path::new("docs/graph/specs/test.md");
        let source = format!(
            "{}💡{}é{}",
            "a".repeat(8191),
            "b".repeat(8190),
            "c".repeat(40)
        );
        fs::write(root.join(path), &source).unwrap();
        let plant = Plant::open(&root).unwrap();
        let first = plant.read(path).unwrap();
        assert_eq!(first.end, 8191);
        assert!(!first.lossy);
        let second = plant
            .read_segment(path, first.end, Some(false), Some(first.version))
            .unwrap();
        assert_eq!(second.start, first.end);
        assert!(!second.lossy);
        let previous = plant
            .read_segment(path, second.start, Some(true), Some(second.version))
            .unwrap();
        assert_eq!(previous.end, second.start);
        assert_eq!(previous.text, first.text);
        let replacement = root.join("docs/graph/specs/replacement.md");
        fs::write(&replacement, source.as_bytes()).unwrap();
        let replacement_file = fs::OpenOptions::new()
            .write(true)
            .open(&replacement)
            .unwrap();
        replacement_file
            .set_modified(first.version.modified.unwrap())
            .unwrap();
        drop(replacement_file);
        fs::rename(replacement, root.join(path)).unwrap();
        let current = fs::metadata(root.join(path)).unwrap();
        assert_eq!(
            (current.len(), current.modified().ok()),
            (first.total, first.version.modified)
        );
        assert!(
            plant
                .read_segment(path, first.end, Some(false), Some(first.version))
                .is_err(),
            "replacement with matching size and timestamp must be stale"
        );
        fs::write(root.join(path), "changed").unwrap();
        assert!(plant
            .read_segment(path, second.end, Some(false), Some(second.version))
            .is_err());
        fs::remove_dir_all(root).unwrap();
    }

    /// Windows confinement: the Unix tests above rely on symlinks and Unix
    /// directory descriptors; these use junctions (always creatable), file
    /// symlinks where the account may create them, and rename races.
    #[cfg(windows)]
    mod windows_confinement {
        use super::*;
        use std::process::Command;

        fn fixture(name: &str) -> (PathBuf, PathBuf, PathBuf) {
            let temp = std::env::temp_dir().join(format!("cypress-win-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&temp);
            let root = temp.join("plant");
            let outside = temp.join("outside");
            fs::create_dir_all(root.join(".cypress")).unwrap();
            fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
            fs::create_dir_all(&outside).unwrap();
            fs::write(
                root.join(".cypress/seed.json"),
                br#"{"seed":"cypress","version":"fixture"}"#,
            )
            .unwrap();
            (temp, root, outside)
        }

        fn junction(link: &Path, target: &Path) {
            // cmd reads a `/` as a switch, so give mklink backslash-only paths.
            let native = |path: &Path| path.to_string_lossy().replace('/', "\\");
            let output = Command::new("cmd")
                .arg("/C")
                .arg("mklink")
                .arg("/J")
                .arg(native(link))
                .arg(native(target))
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "mklink /J failed: {} {}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
        }

        #[test]
        fn junctions_are_not_followed_and_a_replaced_graph_is_refused() {
            let (temp, root, outside) = fixture("junction");
            fs::write(outside.join("outside.md"), "outside").unwrap();
            fs::write(root.join("docs/graph/specs/inside.md"), "inside").unwrap();
            fs::write(root.join("docs/README.md"), "outside graph, inside plant").unwrap();
            let specs_link = root.join("docs/graph/specs/link-dir");
            let docs_link = root.join("docs/external-link");
            junction(&specs_link, &outside);
            junction(&docs_link, &outside);

            let plant = Plant::open(&root).unwrap();
            assert_eq!(
                plant.read(Path::new("docs/graph/specs/inside.md")).unwrap().text,
                "inside"
            );
            assert!(plant.read(Path::new("docs/graph/specs/link-dir/outside.md")).is_err());
            assert!(plant.read(Path::new("docs/external-link/outside.md")).is_err());
            let all = plant.list(9).unwrap();
            assert!(all.paths.contains(&PathBuf::from("docs/graph/specs/inside.md")));
            assert!(all
                .paths
                .iter()
                .all(|path| !path.to_string_lossy().contains("link")));

            // Replace the graph directory with a junction while the plant is open.
            fs::rename(root.join("docs/graph"), root.join("docs/old-graph")).unwrap();
            let graph_link = root.join("docs/graph");
            junction(&graph_link, &outside);
            assert!(plant.read(Path::new("docs/graph/specs/inside.md")).is_err());
            assert!(plant.list(1).is_err());

            // A junction as plant metadata or as the graph root refuses to open.
            let unsafe_metadata = temp.join("metadata-link-plant");
            fs::create_dir_all(unsafe_metadata.join("docs/graph")).unwrap();
            junction(&unsafe_metadata.join(".cypress"), &root.join(".cypress"));
            assert!(Plant::open(&unsafe_metadata).is_err());
            let unsafe_graph = temp.join("graph-link-plant");
            fs::create_dir_all(unsafe_graph.join(".cypress")).unwrap();
            fs::create_dir_all(unsafe_graph.join("docs")).unwrap();
            fs::write(
                unsafe_graph.join(".cypress/seed.json"),
                br#"{"seed":"cypress","version":"fixture"}"#,
            )
            .unwrap();
            junction(&unsafe_graph.join("docs/graph"), &outside);
            assert!(Plant::open(&unsafe_graph).is_err());

            for link in [
                specs_link,
                docs_link,
                graph_link,
                unsafe_metadata.join(".cypress"),
                unsafe_graph.join("docs/graph"),
            ] {
                let _ = fs::remove_dir(link);
            }
            fs::remove_dir_all(temp).unwrap();
        }

        #[test]
        fn file_symlinks_are_not_followed_where_they_can_be_created() {
            use std::os::windows::fs::{symlink_dir, symlink_file};
            let (temp, root, outside) = fixture("symlink");
            fs::write(outside.join("outside.md"), "outside").unwrap();
            let file_link = root.join("docs/graph/specs/link.md");
            match symlink_file(outside.join("outside.md"), &file_link) {
                Ok(()) => assert!(plant_read_err(&root, "docs/graph/specs/link.md")),
                // Creating symlinks needs a privilege some accounts lack.
                Err(error) => eprintln!("file symlink not created, case not exercised: {error}"),
            }
            let dir_link = root.join("docs/dir-link");
            match symlink_dir(&outside, &dir_link) {
                Ok(()) => {
                    assert!(plant_read_err(&root, "docs/dir-link/outside.md"));
                    let _ = fs::remove_dir(&dir_link);
                }
                Err(error) => eprintln!("dir symlink not created, case not exercised: {error}"),
            }
            fs::remove_dir_all(temp).unwrap();
        }

        fn plant_read_err(root: &Path, relative: &str) -> bool {
            Plant::open(root).unwrap().read(Path::new(relative)).is_err()
        }

        #[test]
        fn parent_drive_unc_and_device_forms_are_refused() {
            let (temp, root, outside) = fixture("forms");
            fs::write(outside.join("outside.md"), "outside").unwrap();
            let plant = Plant::open(&root).unwrap();
            for form in [
                "..\\outside.md",
                "docs\\..\\..\\outside.md",
                "C:\\Windows\\win.md",
                "C:win.md",
                "\\\\?\\C:\\Windows\\win.md",
                "\\\\localhost\\c$\\win.md",
                "\\rooted.md",
                "docs\\NUL.md",
                "docs\\CON.md",
                "docs\\aux.md",
            ] {
                let result = plant.read(Path::new(form));
                assert!(result.is_err(), "{form} was readable: {:?}", result.map(|p| p.text));
            }
            fs::remove_dir_all(temp).unwrap();
        }

        #[test]
        fn alternate_data_streams_never_expose_outside_content() {
            let (temp, root, _outside) = fixture("streams");
            fs::write(root.join("docs/host.md"), "host").unwrap();
            let stream = root.join("docs/host.md:secret.md");
            fs::write(&stream, "stream").unwrap();
            let plant = Plant::open(&root).unwrap();
            // Whether the stream is refused or read, it stays inside the file.
            if let Ok(preview) = plant.read(Path::new("docs/host.md:secret.md")) {
                assert_eq!(preview.text, "stream");
            }
            let all = plant.list(9).unwrap();
            assert!(all.paths.iter().all(|path| !path.to_string_lossy().contains(':')));
            fs::remove_dir_all(temp).unwrap();
        }

        /// The 8.3 alias of `path`, if the volume keeps short names.
        fn short_name(path: &Path) -> Option<std::ffi::OsString> {
            use std::os::windows::ffi::{OsStrExt, OsStringExt};
            use windows_sys::Win32::Storage::FileSystem::GetShortPathNameW;
            let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
            let mut buffer = vec![0u16; 1024];
            // SAFETY: both buffers are valid for the stated lengths.
            let length = unsafe {
                GetShortPathNameW(wide.as_ptr(), buffer.as_mut_ptr(), buffer.len() as u32)
            } as usize;
            if length == 0 || length >= buffer.len() {
                return None;
            }
            let short = PathBuf::from(std::ffi::OsString::from_wide(&buffer[..length]));
            let name = short.file_name()?.to_owned();
            (name.to_string_lossy().to_lowercase()
                != path.file_name()?.to_string_lossy().to_lowercase())
            .then_some(name)
        }

        #[test]
        fn short_name_aliases_cannot_bypass_directory_exclusions() {
            let (temp, root, _outside) = fixture("short");
            let excluded = root.join("node_modules");
            fs::create_dir_all(excluded.join("package")).unwrap();
            fs::write(excluded.join("package/README.md"), "dependency").unwrap();
            let long = root.join("documents-with-a-long-name");
            fs::create_dir_all(&long).unwrap();
            fs::write(long.join("note.md"), "note").unwrap();
            let plant = Plant::open(&root).unwrap();
            assert!(plant.read(Path::new("node_modules/package/README.md")).is_err());
            assert_eq!(
                plant.read(Path::new("documents-with-a-long-name/note.md")).unwrap().text,
                "note"
            );
            let mut exercised = false;
            for (real, rest) in [(&excluded, "package/README.md"), (&long, "note.md")] {
                if let Some(alias) = short_name(real) {
                    exercised = true;
                    let path = Path::new(&alias).join(rest);
                    let result = plant.read(&path);
                    assert!(result.is_err(), "{path:?} was readable: {:?}", result.map(|p| p.text));
                }
            }
            if !exercised {
                eprintln!("this volume keeps no 8.3 names; the alias case was not exercised");
            }
            fs::remove_dir_all(temp).unwrap();
        }

        #[test]
        fn concurrent_junction_swaps_cannot_redirect_document_reads() {
            use std::sync::{
                atomic::{AtomicBool, Ordering},
                Arc,
            };
            let (temp, root, outside) = fixture("race");
            fs::write(outside.join("source.md"), "outside").unwrap();
            let specs = root.join("docs/graph/specs");
            fs::write(specs.join("source.md"), "inside").unwrap();
            let saved = root.join("docs/graph/saved");
            let junction_path = root.join("docs/graph/junction");
            junction(&junction_path, &outside);
            let plant = Plant::open(&root).unwrap();
            let stop = Arc::new(AtomicBool::new(false));
            let flag = stop.clone();
            let attacker = {
                let (specs, saved, junction_path) = (specs.clone(), saved.clone(), junction_path.clone());
                std::thread::spawn(move || {
                    while !flag.load(Ordering::Relaxed) {
                        // Every step may fail on a sharing violation; the cycle
                        // restores the directory whenever its first rename worked.
                        if fs::rename(&specs, &saved).is_ok() {
                            if fs::rename(&junction_path, &specs).is_ok() {
                                let _ = fs::rename(&specs, &junction_path);
                            }
                            let _ = fs::rename(&saved, &specs);
                        }
                    }
                })
            };
            for _ in 0..300 {
                if let Ok(preview) = plant.read(Path::new("docs/graph/specs/source.md")) {
                    assert_eq!(preview.text, "inside", "reader escaped its graph directory");
                }
            }
            stop.store(true, Ordering::Relaxed);
            attacker.join().unwrap();
            let _ = fs::remove_dir(&junction_path);
            fs::remove_dir_all(temp).unwrap();
        }
    }
}
