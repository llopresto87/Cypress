//! Which printed path is a file of the project.
//!
//! A token that looks like a project-relative or in-project absolute path is a
//! link only when it names a regular, readable file inside the console's
//! project folder right now. Nothing else is marked, so ordinary prose stays
//! plain and no directory is ever scanned: one token costs one `lstat` per path
//! component and one non-blocking open, and the answer (also a negative one) is
//! remembered for a few seconds. This is the cheap, read-only first look on the
//! UI thread; the reader opens the file again through the plant's confined
//! handles (`Plant::admit_project_file`), which is the check that counts.
//!
//! Refused here, whatever the file system says: a `..` component, a path that
//! is not inside the project root, a symbolic link anywhere on the way, a
//! directory, device or FIFO, a path through an excluded directory (`.git`,
//! `node_modules`, `target`, ... as in `plant::excluded_directory`), control
//! characters, and a token over `MAX_PATH_TOKEN` bytes.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    path::{Component, Path, PathBuf},
    time::{Duration, Instant},
};

/// How long an answer, positive or negative, is trusted.
pub const ANSWER_TTL: Duration = Duration::from_secs(3);
/// Answers kept; past it the memory is emptied rather than grown.
const MAX_ANSWERS: usize = 512;
/// Uncached look-ups one scan (or one pointer event) may make. A screenful of
/// output holds far fewer path-like tokens; past this the rest of the scan
/// treats an unknown token as no link rather than stall the UI thread.
pub const LOOKUPS_PER_SCAN: u32 = 48;
const MAX_COMPONENTS: usize = 40;
const MAX_LINE: u32 = 9_999_999;

/// The file a token names, relative to the project root, and where in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub relative: PathBuf,
    pub line: Option<u32>,
    pub column: Option<u32>,
}

struct Answer {
    at: Instant,
    target: Option<Target>,
}

pub struct Probe {
    root: PathBuf,
    canonical: PathBuf,
    home: Option<PathBuf>,
    ttl: Duration,
    answers: RefCell<HashMap<String, Answer>>,
    budget: Cell<u32>,
    lookups: Cell<u64>,
}

impl Probe {
    /// A probe for the project at `root`; `None` when the root cannot be
    /// resolved (it is then no plant to read either).
    pub fn new(root: &Path) -> Option<Self> {
        Self::with_ttl(root, ANSWER_TTL)
    }

    pub fn with_ttl(root: &Path, ttl: Duration) -> Option<Self> {
        let canonical = root.canonicalize().ok().filter(|path| path.is_dir())?;
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .filter(|path| path.is_absolute());
        Some(Self {
            root: root.to_path_buf(),
            canonical,
            home,
            ttl,
            answers: RefCell::new(HashMap::new()),
            budget: Cell::new(LOOKUPS_PER_SCAN),
            lookups: Cell::new(0),
        })
    }

    /// The home folder `~/` stands for (the environment's, unless set here).
    #[cfg(test)]
    pub fn with_home(mut self, home: PathBuf) -> Self {
        self.home = Some(home);
        self.answers.borrow_mut().clear();
        self
    }

    /// The root the probe was made for (to keep one probe per console).
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Start a scan or a pointer event: it may make `LOOKUPS_PER_SCAN` fresh
    /// look-ups.
    pub fn begin_scan(&self) {
        self.budget.set(LOOKUPS_PER_SCAN);
    }

    /// Look-ups that reached the file system so far (for tests and measurement).
    pub fn lookups(&self) -> u64 {
        self.lookups.get()
    }

    /// Whether `token` names a file of the project (the include predicate).
    pub fn accepts(&self, token: &str) -> bool {
        self.resolve(token).is_some()
    }

    /// The file `token` names, or `None` (not path-shaped, not there, not
    /// inside the project, not a regular readable file).
    pub fn resolve(&self, token: &str) -> Option<Target> {
        let parsed = parse(token)?;
        if let Some(answer) = self.answers.borrow().get(token) {
            if answer.at.elapsed() < self.ttl {
                return answer.target.clone();
            }
        }
        if self.budget.get() == 0 {
            return None;
        }
        self.budget.set(self.budget.get() - 1);
        self.lookups.set(self.lookups.get() + 1);
        let target = self.locate(&parsed);
        let mut answers = self.answers.borrow_mut();
        if answers.len() >= MAX_ANSWERS {
            answers.clear();
        }
        answers.insert(
            token.to_owned(),
            Answer {
                at: Instant::now(),
                target: target.clone(),
            },
        );
        target
    }

    fn locate(&self, parsed: &Parsed<'_>) -> Option<Target> {
        let relative = self.relative(parsed.path)?;
        regular_readable_file(&self.canonical, &relative)?;
        Some(Target {
            relative,
            line: parsed.line,
            column: parsed.column,
        })
    }

    /// The path inside the root that `path` names, by name alone.
    fn relative(&self, path: &str) -> Option<PathBuf> {
        let expanded;
        let path = if let Some(rest) = path.strip_prefix("~/") {
            expanded = self.home.as_ref()?.join(rest);
            expanded.as_path()
        } else {
            Path::new(path)
        };
        let inside = if path.is_absolute() {
            // A terminal prints a plain drive path, never the verbatim form
            // `canonicalize` gives on Windows.
            path.strip_prefix(&without_verbatim(self.canonical.clone()))
                .or_else(|_| path.strip_prefix(&self.canonical))
                .or_else(|_| path.strip_prefix(&self.root))
                .ok()?
        } else {
            path
        };
        let mut names = Vec::new();
        // A leading `./` is the project folder itself; a `.` anywhere else (and
        // every `..`) is refused below.
        for (index, component) in inside.components().enumerate() {
            match component {
                Component::CurDir if index == 0 => {}
                Component::Normal(name) => {
                    if crate::plant::excluded_directory(name) || name.len() > 255 {
                        return None;
                    }
                    names.push(name);
                }
                _ => return None,
            }
        }
        if names.is_empty() || names.len() > MAX_COMPONENTS {
            return None;
        }
        Some(names.iter().collect())
    }
}

/// The verbatim prefix taken off a Windows drive path (what `canonicalize`
/// returns and no terminal shows); any other path, and every path elsewhere,
/// unchanged.
pub fn without_verbatim(path: PathBuf) -> PathBuf {
    if cfg!(windows) {
        if let Some(rest) = path.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
            if windows_drive(rest) {
                return PathBuf::from(rest);
            }
        }
    }
    path
}

struct Parsed<'a> {
    path: &'a str,
    line: Option<u32>,
    column: Option<u32>,
}

/// A token with its `:line` / `:line:column` suffix taken off, when the rest is
/// shaped like a path: it has a slash, or it is a bare name with an extension.
fn parse(token: &str) -> Option<Parsed<'_>> {
    if token.is_empty()
        || token.len() > crate::hit_test::MAX_PATH_TOKEN
        || token.contains("://")
        || token.chars().any(|c| {
            c.is_control() || matches!(c, '*' | '?' | '<' | '>' | '|' | '"' | '`') || c == '\u{FFFD}'
        })
    {
        return None;
    }
    let mut path = token;
    let mut numbers = Vec::new();
    for _ in 0..2 {
        match path.rsplit_once(':') {
            Some((head, tail))
                if !head.is_empty()
                    && (1..=7).contains(&tail.len())
                    && tail.bytes().all(|byte| byte.is_ascii_digit()) =>
            {
                numbers.push(tail.parse::<u32>().ok()?);
                path = head;
            }
            _ => break,
        }
    }
    numbers.reverse();
    if path.contains(':') && !windows_drive(path) {
        return None;
    }
    if !cfg!(windows) && path.contains('\\') {
        return None;
    }
    if path.contains("//") || path.ends_with('/') || path == "~" {
        return None;
    }
    if !path.contains('/') && !bare_file_name(path) {
        return None;
    }
    let first = path.chars().next()?;
    if !(first.is_alphanumeric() || matches!(first, '.' | '/' | '~' | '_' | '@' | '#') || cfg!(windows) && windows_drive(path)) {
        return None;
    }
    if path.starts_with("~") && !path.starts_with("~/") {
        return None;
    }
    let (line, column) = match numbers[..] {
        [] => (None, None),
        [line] => (Some(line), None),
        [line, column] => (Some(line), Some(column)),
        _ => return None,
    };
    let valid = |number: Option<u32>| number.is_none_or(|n| n <= MAX_LINE);
    if !valid(line) || !valid(column) {
        return None;
    }
    // A zero position names no line: the file opens at its start.
    let nonzero = |number: Option<u32>| number.filter(|n| *n > 0);
    Some(Parsed {
        path,
        line: nonzero(line),
        column: nonzero(column),
    })
}

fn windows_drive(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() > 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && matches!(bytes[2], b'/' | b'\\')
}

/// `name.ext`: a stem, then an extension of at most 10 letters and digits that
/// holds a letter (so `3.14`, `10.0.0.1` and `v1.2` are not file names).
fn bare_file_name(name: &str) -> bool {
    let Some((stem, extension)) = name.rsplit_once('.') else {
        return false;
    };
    !stem.is_empty()
        && (1..=10).contains(&extension.len())
        && extension.bytes().all(|byte| byte.is_ascii_alphanumeric())
        && extension.bytes().any(|byte| byte.is_ascii_alphabetic())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_' | b'+' | b'@'))
        && name
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

/// The size of the regular, readable file at `relative` under `root`, with no
/// symbolic link on the way (each component is looked at without following).
fn regular_readable_file(root: &Path, relative: &Path) -> Option<u64> {
    let mut current = root.to_path_buf();
    let count = relative.components().count();
    for (index, component) in relative.components().enumerate() {
        current.push(component);
        let metadata = std::fs::symlink_metadata(&current).ok()?;
        if metadata.file_type().is_symlink() {
            return None;
        }
        if index + 1 < count {
            if !metadata.is_dir() {
                return None;
            }
        } else if !metadata.is_file() {
            return None;
        } else {
            open_for_reading(&current)?;
            return Some(metadata.len());
        }
    }
    None
}

#[cfg(unix)]
fn open_for_reading(path: &Path) -> Option<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    // Non-blocking and no-follow: a FIFO swapped in since the look cannot hang
    // the UI thread, nor a link swapped in be followed.
    std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(path)
        .ok()
}

#[cfg(not(unix))]
fn open_for_reading(path: &Path) -> Option<std::fs::File> {
    std::fs::File::open(path).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    struct Project {
        root: PathBuf,
    }

    impl Project {
        fn new() -> Self {
            let root = tempdir();
            for (path, text) in [
                ("benchmarks/results/run-20260101/report.md", "# r\n"),
                ("reports/summary.md", "s\n"),
                ("src/app/main.rs", "fn main() {}\n"),
                ("src/lib.rs", "pub fn a() {}\n"),
                ("docs/notes/todo.txt", "todo\n"),
                ("docs/a.md", "# a\n"),
                ("scripts/run.sh", "echo\n"),
                ("README.md", "# readme\n"),
                (".cypress/seed.json", "{}"),
                ("node_modules/pkg/index.js", "x"),
                ("target/out.txt", "x"),
                ("space dir/a b.md", "x"),
            ] {
                let path = root.join(path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, text).unwrap();
            }
            Self { root }
        }
        fn probe(&self) -> Probe {
            Probe::new(&self.root).unwrap()
        }
        fn open(&self, token: &str) -> Option<PathBuf> {
            self.probe().resolve(token).map(|target| target.relative)
        }
    }

    impl Drop for Project {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn tempdir() -> PathBuf {
        static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "cypress-paths-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn project_relative_files_are_found() {
        let project = Project::new();
        for (token, relative) in [
            ("benchmarks/results/run-20260101/report.md", "benchmarks/results/run-20260101/report.md"),
            ("reports/summary.md", "reports/summary.md"),
            ("src/app/main.rs", "src/app/main.rs"),
            ("./scripts/run.sh", "scripts/run.sh"),
            ("README.md", "README.md"),
            (".cypress/seed.json", ".cypress/seed.json"),
        ] {
            assert_eq!(project.open(token), Some(PathBuf::from(relative)), "{token}");
        }
    }

    #[test]
    fn a_missing_file_and_prose_are_not_links() {
        let project = Project::new();
        for token in [
            "src/missing.rs",
            "benchmarks/results/run-20260101",
            "benchmarks",
            "the",
            "e.g",
            "3.14",
            "10.0.0.1",
            "v1.2",
            "and/or",
            "src/",
            "src/app",
            "https://example.com/a.md",
            "a//b.md",
        ] {
            assert_eq!(project.open(token), None, "{token}");
        }
    }

    #[test]
    fn a_position_suffix_is_read_and_kept_off_the_path() {
        let project = Project::new();
        let probe = project.probe();
        let at = |token: &str| probe.resolve(token).map(|t| (t.line, t.column));
        assert_eq!(at("src/lib.rs:123"), Some((Some(123), None)));
        assert_eq!(at("src/lib.rs:123:9"), Some((Some(123), Some(9))));
        assert_eq!(at("src/lib.rs"), Some((None, None)));
        assert_eq!(at("src/lib.rs:0"), Some((None, None)));
        assert_eq!(at("src/lib.rs:12:3:4"), None);
        assert_eq!(at("src/lib.rs:abc"), None);
        assert_eq!(at("src/lib.rs:99999999"), None);
        assert_eq!(at("src/missing.rs:3"), None);
    }

    #[test]
    fn dot_dot_and_outside_paths_never_open() {
        let project = Project::new();
        let outside = tempdir();
        fs::write(outside.join("file.md"), "x").unwrap();
        let name = outside.file_name().unwrap().to_str().unwrap().to_owned();
        assert_eq!(project.open("../outside/file.md"), None);
        assert_eq!(project.open(&format!("../{name}/file.md")), None);
        assert_eq!(project.open("src/../README.md"), None);
        assert_eq!(project.open(&format!("{}/file.md", outside.display())), None);
        let _ = fs::remove_dir_all(outside);
    }

    #[test]
    fn an_absolute_path_opens_inside_the_root_only() {
        let project = Project::new();
        let inside = project.root.join("src/lib.rs");
        assert_eq!(
            project.open(inside.to_str().unwrap()),
            Some(PathBuf::from("src/lib.rs"))
        );
        let canonical = without_verbatim(project.root.canonicalize().unwrap()).join("src/lib.rs");
        assert_eq!(
            project.open(&format!("{}:7", canonical.display())),
            Some(PathBuf::from("src/lib.rs"))
        );
    }

    #[test]
    fn home_paths_open_when_they_are_inside_the_project() {
        let project = Project::new();
        let mut probe = project.probe();
        probe.home = Some(project.root.clone());
        assert_eq!(
            probe.resolve("~/src/lib.rs").map(|t| t.relative),
            Some(PathBuf::from("src/lib.rs"))
        );
        let mut probe = project.probe();
        probe.home = Some(tempdir());
        assert_eq!(probe.resolve("~/src/lib.rs"), None);
        assert_eq!(probe.resolve("~/../x.md"), None);
        assert_eq!(probe.resolve("~"), None);
        assert_eq!(probe.resolve("~other/a.md"), None);
        let _ = fs::remove_dir_all(probe.home.take().unwrap());
    }

    #[test]
    fn excluded_directories_do_not_open() {
        let project = Project::new();
        assert_eq!(project.open("node_modules/pkg/index.js"), None);
        assert_eq!(project.open("target/out.txt"), None);
    }

    #[test]
    fn control_characters_and_long_tokens_are_refused() {
        let project = Project::new();
        assert_eq!(project.open("src/lib.rs\u{0}"), None);
        assert_eq!(project.open("src/\u{1b}lib.rs"), None);
        let long = format!("{}/lib.rs", "a".repeat(300));
        assert_eq!(project.open(&long), None);
    }

    #[cfg(unix)]
    #[test]
    fn symbolic_links_are_never_followed() {
        use std::os::unix::fs::symlink;
        let project = Project::new();
        let outside = tempdir();
        fs::write(outside.join("secret.txt"), "x").unwrap();
        symlink(&outside, project.root.join("link-dir")).unwrap();
        symlink(outside.join("secret.txt"), project.root.join("link.txt")).unwrap();
        symlink(project.root.join("src/lib.rs"), project.root.join("inner.rs")).unwrap();
        assert_eq!(project.open("link-dir/secret.txt"), None);
        assert_eq!(project.open("link.txt"), None);
        assert_eq!(project.open("inner.rs"), None);
        let _ = fs::remove_dir_all(outside);
    }

    #[cfg(unix)]
    #[test]
    fn fifos_and_directories_are_not_files() {
        let project = Project::new();
        let fifo = project.root.join("pipe.txt");
        let made = std::process::Command::new("mkfifo").arg(&fifo).status();
        if made.is_ok_and(|status| status.success()) {
            assert_eq!(project.open("pipe.txt"), None);
        }
        assert_eq!(project.open("src/app"), None);
        assert_eq!(project.open("/dev/null"), None);
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_file_is_not_a_link() {
        use std::os::unix::fs::PermissionsExt;
        let project = Project::new();
        let file = project.root.join("secret.md");
        fs::write(&file, "x").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
        // Root can read anything; the check is about the mode.
        let readable = fs::File::open(&file).is_ok();
        assert_eq!(project.open("secret.md").is_some(), readable);
    }

    #[test]
    fn answers_are_remembered_and_expire() {
        let project = Project::new();
        let probe = Probe::new(&project.root).unwrap();
        assert!(probe.accepts("src/lib.rs"));
        assert!(!probe.accepts("src/new.rs"));
        let first = probe.lookups();
        // A repeat costs nothing, and does not see a change inside the TTL.
        fs::write(project.root.join("src/new.rs"), "x").unwrap();
        fs::remove_file(project.root.join("src/lib.rs")).unwrap();
        assert!(probe.accepts("src/lib.rs"));
        assert!(!probe.accepts("src/new.rs"));
        assert_eq!(probe.lookups(), first);
        let fresh = Probe::with_ttl(&project.root, Duration::ZERO).unwrap();
        assert!(fresh.accepts("src/new.rs"));
        assert!(!fresh.accepts("src/lib.rs"));
        let before = fresh.lookups();
        assert!(fresh.accepts("src/new.rs"));
        assert_eq!(fresh.lookups(), before + 1);
    }

    #[test]
    fn a_scan_makes_a_bounded_number_of_lookups() {
        let project = Project::new();
        let probe = project.probe();
        probe.begin_scan();
        for index in 0..200 {
            probe.accepts(&format!("src/none-{index}.rs"));
        }
        assert_eq!(probe.lookups(), u64::from(LOOKUPS_PER_SCAN));
        probe.begin_scan();
        probe.accepts("src/lib.rs");
        assert_eq!(probe.lookups(), u64::from(LOOKUPS_PER_SCAN) + 1);
    }

    #[test]
    fn a_probe_needs_a_real_directory() {
        let project = Project::new();
        assert!(Probe::new(&project.root.join("missing")).is_none());
        assert!(Probe::new(&project.root.join("README.md")).is_none());
    }
}
