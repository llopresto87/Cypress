//! Cycle readiness: the seed's data-only export (SPEC-0027), shown as authored
//! facts plus an explicit list of what it cannot say.
//!
//! The workspace never runs a plant's code. The export is the seed's own
//! `tools/cycle-export.py`, embedded here with the two seed files it loads, and
//! written to a fresh private directory for each run. It runs under the system
//! Python in isolated mode with an empty environment, a hard timeout and capped
//! output. A null hold is "no hold recorded here", never "ready": every status
//! that needs git, the plant's specs or a bounded usage reader is listed as
//! unavailable with the export's own reason.

use super::{
    catalog::{CatalogView, Row},
    record_metadata::Record,
};
use crate::plant::{is_batch_record_path, Plant};
use serde_json::Value;
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

const SCHEMA: &str = "cypress.cycle-export/1";
/// The export prints at most 256 KiB of JSON; anything more is not its output.
const MAX_JSON: usize = 256 * 1024;
const MAX_STDERR: usize = 4096;
const RUN_TIMEOUT: Duration = Duration::from_secs(10);
const PROBE_TIMEOUT: Duration = Duration::from_secs(5);
const ROW_LIMIT: usize = 4096;
const LABEL_BYTES: usize = 640;
const DETAIL_BYTES: usize = 2048;
const PLAN: &str = "docs/graph/plans/grill.md";
/// Measured: the export's output is byte-identical on Python 3.10, 3.11, 3.12
/// and 3.14, and the tool fails to import on 3.9. The seed's own declared floor
/// for its other tools is higher; this surface needs only what was measured.
pub(super) const PYTHON_FLOOR: (u32, u32) = (3, 10);

const EXPORT_PY: &str = include_str!("../../../../../../tools/cycle-export.py");
const CYCLE_PY: &str = include_str!("../../../../../../tools/cycle.py");
const ENGINE_PY: &str = include_str!("../../../../../../templates/knowledge-graph/grill-lint.py");

#[derive(Clone)]
struct Python {
    path: PathBuf,
    prefix: Vec<&'static str>,
}

enum Search {
    Found(Python),
    TooOld((u32, u32)),
    Missing,
}

static FOUND: Mutex<Option<Python>> = Mutex::new(None);

fn clean(text: &str, limit: usize) -> String {
    let end = text.floor_char_boundary((limit - '…'.len_utf8()).min(text.len()));
    let mut out: String = text[..end]
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    if end < text.len() {
        out.push('…');
    }
    out
}

// ---------------------------------------------------------------- process

struct Run {
    code: Option<i32>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    overflow: bool,
    timed_out: bool,
}

/// Output collected by a reader thread. The thread is never joined without a
/// bound: a descendant that inherited the pipe can keep it open long after the
/// child it was started by is gone.
struct Drain {
    data: Arc<Mutex<Vec<u8>>>,
    done: Arc<AtomicBool>,
}

impl Drain {
    /// Wait up to `grace` for the pipe to reach EOF, then take what was read.
    /// A thread still blocked on a surviving descendant's pipe is abandoned;
    /// it ends when that pipe closes and keeps nothing alive but its buffer.
    fn collect(&self, grace: Duration) -> Vec<u8> {
        let end = Instant::now() + grace;
        while !self.done.load(Ordering::Acquire) && Instant::now() < end {
            thread::sleep(Duration::from_millis(2));
        }
        std::mem::take(&mut *self.data.lock().unwrap())
    }
}

fn drain(mut pipe: impl Read + Send + 'static, cap: usize, overflow: Arc<AtomicBool>) -> Drain {
    let data = Arc::new(Mutex::new(Vec::new()));
    let done = Arc::new(AtomicBool::new(false));
    let (sink, finished) = (data.clone(), done.clone());
    thread::spawn(move || {
        let mut total = 0usize;
        let mut chunk = [0u8; 8192];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let keep = n.min(cap - total);
                    sink.lock().unwrap().extend_from_slice(&chunk[..keep]);
                    total += keep;
                    if keep < n {
                        overflow.store(true, Ordering::Release);
                        break;
                    }
                }
            }
        }
        finished.store(true, Ordering::Release);
    });
    Drain { data, done }
}

/// How long to wait for the pipes to close after the child was killed, and
/// after it exited on its own. Both bound only the reader threads.
const KILLED_GRACE: Duration = Duration::from_millis(250);
const EXITED_GRACE: Duration = Duration::from_millis(500);

/// Stops the child and everything it started. On Unix the child leads its own
/// process group, so the whole group is signalled while the child is still
/// unreaped (its pid cannot be reused yet). On Windows the child is in a
/// kill-on-close job object.
struct Tree {
    #[cfg(windows)]
    job: Option<crate::winsys::Job>,
}

impl Tree {
    fn contain(command: &mut Command) {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // The GUI-subsystem app has no console to share: without this the
            // Python child would flash a console window.
            command.creation_flags(crate::winsys::CREATE_NO_WINDOW);
        }
        #[cfg(not(any(unix, windows)))]
        let _ = command;
    }

    fn adopt(child: &std::process::Child) -> Self {
        #[cfg(windows)]
        {
            use std::os::windows::io::AsRawHandle;
            let job = crate::winsys::Job::kill_on_close().ok();
            if let Some(job) = &job {
                let _ = job.assign(child.as_raw_handle());
            }
            Self { job }
        }
        #[cfg(not(windows))]
        {
            let _ = child;
            Self {}
        }
    }

    fn kill(&self, child: &mut std::process::Child) {
        #[cfg(unix)]
        if let Some(pid) = rustix::process::Pid::from_raw(child.id() as i32) {
            let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
        }
        #[cfg(windows)]
        if let Some(job) = &self.job {
            job.terminate();
        }
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Run `command` with null stdin, capped output, a deadline and cancellation.
/// A child that overruns any bound is killed with its descendants and reaped,
/// and the call returns within the grace periods whatever the descendants hold.
fn run_capped(
    mut command: Command,
    stdout_cap: usize,
    stderr_cap: usize,
    timeout: Duration,
    cancel: &AtomicBool,
) -> io::Result<Run> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    Tree::contain(&mut command);
    let mut child = command.spawn()?;
    let tree = Tree::adopt(&child);
    let overflow = Arc::new(AtomicBool::new(false));
    let out = drain(child.stdout.take().unwrap(), stdout_cap, overflow.clone());
    let err = drain(
        child.stderr.take().unwrap(),
        stderr_cap,
        Arc::new(AtomicBool::new(false)),
    );
    let deadline = Instant::now() + timeout;
    let mut timed_out = false;
    let (status, grace) = loop {
        if let Some(status) = child.try_wait()? {
            break (Some(status), EXITED_GRACE);
        }
        if cancel.load(Ordering::Acquire) {
            tree.kill(&mut child);
            let _ = (out.collect(KILLED_GRACE), err.collect(KILLED_GRACE));
            return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
        }
        if overflow.load(Ordering::Acquire) || Instant::now() >= deadline {
            timed_out = !overflow.load(Ordering::Acquire);
            tree.kill(&mut child);
            break (None, KILLED_GRACE);
        }
        thread::sleep(Duration::from_millis(5));
    };
    let stdout = out.collect(grace);
    let stderr = err.collect(grace);
    Ok(Run {
        code: status.and_then(|s| s.code()),
        stdout,
        stderr,
        overflow: overflow.load(Ordering::Acquire),
        timed_out,
    })
}

fn minimal_env(command: &mut Command) {
    command.env_clear();
    #[cfg(windows)]
    for key in ["SYSTEMROOT", "SystemRoot"] {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
}

// ----------------------------------------------------------------- python

fn probe(python: &Python, cwd: &Path, cancel: &AtomicBool) -> Option<(u32, u32)> {
    let mut command = Command::new(&python.path);
    command
        .args(&python.prefix)
        .args([
            "-I",
            "-X",
            "utf8",
            "-B",
            "-c",
            "import sys; print(sys.version_info[0], sys.version_info[1])",
        ])
        .current_dir(cwd);
    minimal_env(&mut command);
    let run = run_capped(command, 64, 64, PROBE_TIMEOUT, cancel).ok()?;
    if run.code != Some(0) {
        return None;
    }
    let text = String::from_utf8(run.stdout).ok()?;
    let mut parts = text.split_whitespace().map(|p| p.parse::<u32>());
    Some((parts.next()?.ok()?, parts.next()?.ok()?))
}

fn candidates() -> Vec<Python> {
    let Some(path) = std::env::var_os("PATH") else {
        return Vec::new();
    };
    // Only absolute PATH entries: a relative one would resolve against the
    // working directory, which may be inside a plant.
    let dirs: Vec<PathBuf> = std::env::split_paths(&path)
        .filter(|p| p.is_absolute())
        .collect();
    #[cfg(windows)]
    let names: [(&str, Vec<&str>); 3] = [
        ("py.exe", vec!["-3"]),
        ("python3.exe", vec![]),
        ("python.exe", vec![]),
    ];
    #[cfg(not(windows))]
    let names: [(&str, Vec<&str>); 2] = [("python3", vec![]), ("python", vec![])];
    let mut found = Vec::new();
    for (name, prefix) in names {
        for dir in &dirs {
            let candidate = dir.join(name);
            if fs::metadata(&candidate).is_ok_and(|m| m.is_file()) {
                found.push(Python {
                    path: candidate,
                    prefix: prefix.clone(),
                });
            }
        }
    }
    found
}

fn find_python(cwd: &Path, cancel: &AtomicBool) -> Search {
    if let Some(python) = FOUND.lock().unwrap().clone() {
        return Search::Found(python);
    }
    let search = search(candidates(), cwd, cancel);
    if let Search::Found(python) = &search {
        *FOUND.lock().unwrap() = Some(python.clone());
    }
    search
}

fn search(candidates: Vec<Python>, cwd: &Path, cancel: &AtomicBool) -> Search {
    let mut oldest_seen = None;
    for python in candidates {
        if cancel.load(Ordering::Acquire) {
            break;
        }
        match probe(&python, cwd, cancel) {
            Some(version) if version >= PYTHON_FLOOR => return Search::Found(python),
            Some(version) => oldest_seen = oldest_seen.max(Some(version)),
            None => {}
        }
    }
    oldest_seen.map_or(Search::Missing, Search::TooOld)
}

// ---------------------------------------------------------------- workdir

/// A fresh private directory holding the embedded seed tools for one run.
struct Workdir {
    root: PathBuf,
    files: Vec<PathBuf>,
    dirs: Vec<PathBuf>,
}

impl Workdir {
    fn create() -> io::Result<Self> {
        // A fixed system scratch root, never the caller's TMPDIR (which may
        // point into a registered plant). Tests use the process's own temp
        // directory instead: the macOS build sandbox only allows that one, and
        // no plant is involved there.
        #[cfg(all(unix, not(test)))]
        let base = PathBuf::from(crate::SHELL_SCRATCH_BASE);
        #[cfg(any(not(unix), test))]
        let base = std::env::temp_dir();
        let mut last = io::Error::other("no private directory");
        for _ in 0..8 {
            let mut bytes = [0u8; 12];
            crate::fsid::random_bytes(&mut bytes)?;
            let name: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            let root = base.join(format!("cypress-readiness-{name}"));
            match crate::fsid::create_private_dir(&root) {
                Ok(()) => {
                    return Ok(Self {
                        root,
                        files: Vec::new(),
                        dirs: Vec::new(),
                    });
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => last = error,
                Err(error) => return Err(error),
            }
        }
        Err(last)
    }

    fn write(&mut self, relative: &str, contents: &str) -> io::Result<PathBuf> {
        let path = self.root.join(relative);
        if let Some(parent) = path.parent() {
            if parent != self.root && !self.dirs.iter().any(|d| d == parent) {
                fs::create_dir_all(parent)?;
                // Remember each directory below the root, deepest first on drop.
                let mut chain = Vec::new();
                let mut at = parent;
                while at != self.root {
                    chain.push(at.to_path_buf());
                    at = at.parent().unwrap();
                }
                for dir in chain.into_iter().rev() {
                    if !self.dirs.contains(&dir) {
                        self.dirs.push(dir);
                    }
                }
            }
        }
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        file.write_all(contents.as_bytes())?;
        self.files.push(path.clone());
        Ok(path)
    }
}

impl Drop for Workdir {
    fn drop(&mut self) {
        for file in &self.files {
            let _ = fs::remove_file(file);
        }
        for dir in self.dirs.iter().rev() {
            let _ = fs::remove_dir(dir);
        }
        let _ = fs::remove_dir(&self.root);
    }
}

// ----------------------------------------------------------------- parser

pub(super) struct Entry {
    pub caption: String,
    pub detail: Option<String>,
}

pub(super) struct Parsed {
    pub unit: String,
    pub entries: Vec<Entry>,
    pub truncated: bool,
}

fn text<'a>(value: &'a Value, key: &str) -> Result<Option<&'a str>, String> {
    match value.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(_) => Err(format!("field {key} is not text")),
    }
}

/// A list the export may have reduced to a count when it cut the document.
fn items(value: &Value, key: &str) -> Result<(Vec<String>, Option<u64>), String> {
    match value.get(key) {
        None | Some(Value::Null) => Ok((Vec::new(), None)),
        Some(Value::Number(count)) => Ok((Vec::new(), count.as_u64())),
        Some(Value::Array(list)) => {
            let mut out = Vec::new();
            for item in list {
                out.push(match item {
                    Value::String(text) => text.clone(),
                    Value::Number(number) => number.to_string(),
                    _ => {
                        return Err(format!(
                            "field {key} holds a value this reader does not know"
                        ))
                    }
                });
            }
            Ok((out, None))
        }
        Some(_) => Err(format!("field {key} has an unknown shape")),
    }
}

/// The snapshot identifies individual assessments, never which revision
/// they cover. Keep the two roles and all blocking causes distinct.
fn recorded_reviews(inc: &Value, detail: &mut Vec<String>) -> Result<Option<u64>, String> {
    let Some(reviews) = inc.get("reviews") else {
        return Ok(None);
    };
    if let Some(count) = reviews.as_u64() {
        detail.push(format!("Recorded reviews · {count} (reduced to counts)"));
        return Ok(Some(count));
    }
    let rows = reviews.as_array().ok_or("unknown review list format")?;
    if !rows.is_empty() {
        detail.push("Recorded reviews · revision unavailable".into());
    }
    for row in rows {
        let role = text(row, "role")?.ok_or("review role missing")?;
        let verdict = text(row, "verdict")?.ok_or("review verdict missing")?;
        let spawn = text(row, "spawn")?.ok_or("review spawn missing")?;
        if !matches!(role, "reviewer" | "security") || !matches!(verdict, "accepted" | "blocked") {
            return Err("unrecognized review role or verdict".into());
        }
        let mut line = format!("{role} · {verdict} · {}", clean(spawn, 120));
        let (causes, _) = items(row, "causes")?;
        for cause in causes {
            line.push_str(" · ");
            line.push_str(&clean(&cause, 120));
        }
        detail.push(line);
    }
    Ok(Some(rows.len() as u64))
}

pub(super) fn parse(bytes: &[u8]) -> Result<Parsed, String> {
    if bytes.len() > MAX_JSON {
        return Err("the export is larger than its 256 KiB limit".into());
    }
    let value: Value =
        serde_json::from_slice(bytes).map_err(|_| "the export is not valid JSON".to_string())?;
    match value.get("schema").and_then(Value::as_str) {
        Some(SCHEMA) => {}
        Some(other) => {
            return Err(format!(
                "export schema {} is not {SCHEMA}",
                clean(other, 80)
            ));
        }
        None => return Err("the export names no schema".into()),
    }
    let unit = text(&value, "unit")?
        .ok_or("the export names no unit")?
        .to_owned();
    let increments = value
        .get("increments")
        .and_then(Value::as_array)
        .ok_or("the export has no increment list")?;
    // Without the unavailable list a null hold could be read as readiness, so
    // an export that lacks it is refused rather than shown.
    let unavailable = value
        .get("unavailable")
        .and_then(Value::as_object)
        .filter(|map| !map.is_empty())
        .ok_or("the export lacks its list of unavailable statuses")?;
    let mut entries = Vec::new();
    let mut truncated = false;
    if let Some(cut) = value.get("truncated").filter(|v| !v.is_null()) {
        truncated = true;
        let reason = cut
            .get("reason")
            .and_then(Value::as_str)
            .unwrap_or("unspecified");
        let detail = cut.get("detail").and_then(Value::as_str).unwrap_or("");
        entries.push(Entry {
            caption: format!("Truncated · {} · {}", clean(reason, 80), clean(detail, 200)),
            detail: Some("The export cut its own document to stay within its size limit.".into()),
        });
    }
    // The caveat comes before the data: a reader on the first page sees what
    // this view cannot say before any increment's (possibly empty) hold.
    let mut names: Vec<&String> = unavailable.keys().collect();
    names.sort();
    entries.push(Entry {
        caption: clean(
            &format!(
                "Not computed here · {} · A missing hold is not readiness",
                names
                    .iter()
                    .map(|n| n.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            LABEL_BYTES,
        ),
        detail: Some(clean(
            &names
                .iter()
                .map(|name| {
                    format!(
                        "{name} · {}",
                        unavailable[name.as_str()]
                            .as_str()
                            .unwrap_or("reason not given")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n"),
            DETAIL_BYTES * 2,
        )),
    });
    for inc in increments {
        let number = match inc.get("number") {
            Some(Value::Number(n)) if n.is_u64() => n.to_string(),
            Some(Value::String(id))
                if id.starts_with(|c: char| c.is_ascii_digit())
                    && id.bytes().any(|b| b.is_ascii_lowercase())
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()) =>
            {
                id.clone()
            }
            _ => return Err("an increment has no number".to_owned()),
        };
        let phase = text(inc, "phase")?.ok_or("an increment has no phase")?;
        let hold = text(inc, "ruling_hold")?;
        let status = match hold {
            Some(hold) => format!("Hold · {}", clean(hold, 400)),
            None => "No hold recorded here · not a readiness result".to_owned(),
        };
        let mut detail = Vec::new();
        if let Some(title) = text(inc, "title")? {
            detail.push(format!("Title · {}", clean(title, 200)));
        }
        let (deps, _) = items(inc, "depends_on")?;
        if !deps.is_empty() {
            detail.push(format!("Depends on · {}", deps.join(", ")));
        }
        let (contracts, _) = items(inc, "contracts")?;
        if !contracts.is_empty() {
            detail.push(format!("Contracts · {}", clean(&contracts.join(", "), 400)));
        }
        let (tip, _) = items(inc, "tip_failures")?;
        for failure in &tip {
            detail.push(format!("Tip failure · {}", clean(failure, 200)));
        }
        let (holds, _) = items(inc, "review_holds")?;
        for hold in &holds {
            detail.push(format!("Review hold · {}", clean(hold, 200)));
        }
        if let Some(line) = inc.get("design_line").filter(|line| !line.is_null()) {
            let flag = |key| match line.get(key).and_then(Value::as_bool) {
                Some(true) => Ok("yes"),
                Some(false) => Ok("no"),
                None => Err("invalid design record"),
            };
            detail.push(format!(
                "Design line · {} · challenge recorded · {} · resolution recorded · {}",
                flag("recorded")?,
                flag("challenge_recorded")?,
                flag("resolution_recorded")?,
            ));
        }
        let reviews = recorded_reviews(inc, &mut detail)?;
        let mut red_note = String::new();
        if let Some(red) = inc.get("red").filter(|v| !v.is_null()) {
            match red {
                Value::Object(_) => {
                    let recorded = red
                        .get("recorded")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    red_note = if recorded {
                        " · RED recorded".into()
                    } else {
                        String::new()
                    };
                    detail.push(format!(
                        "RED observed · {}",
                        if recorded { "yes" } else { "no" }
                    ));
                    if let Some(wrong) = text(red, "wrong_reason")? {
                        detail.push(format!("RED wrong reason · {}", clean(wrong, 200)));
                    }
                    let mut differs = false;
                    match red.get("files") {
                        Some(Value::Array(files)) => {
                            for file in files {
                                let path = text(file, "path")?.unwrap_or("?");
                                let state = text(file, "state")?.unwrap_or("?");
                                detail.push(format!("RED file · {} · {}", clean(path, 200), state));
                                differs |= state != "match";
                            }
                        }
                        Some(Value::Number(count)) => {
                            detail.push(format!("RED files · {count} (reduced to counts)"));
                            if let Some(mismatch) = red.get("mismatched") {
                                let n = mismatch.as_u64().ok_or("invalid RED mismatch count")?;
                                differs = n > 0;
                                detail.push(format!("RED file states differing · {n}"));
                            }
                        }
                        _ => {}
                    }
                    if differs {
                        red_note.push_str(" · RED file state differs");
                    }
                    let (tests, count) = items(red, "tests")?;
                    if let Some(n) = count {
                        detail.push(format!("Recorded tests · {n} (reduced to counts)"));
                    }
                    for test in tests {
                        detail.push(format!("Recorded test · {}", clean(&test, 200)));
                    }
                }
                _ => return Err("field red has an unknown shape".into()),
            }
        }
        let mut caption = format!(
            "Increment {number} · {} · {status}{red_note}",
            clean(phase, 40)
        );
        if !tip.is_empty() {
            caption.push_str(" · tip failure recorded");
        }
        if let Some(count) = reviews.filter(|&n| n > 0) {
            caption.push_str(&format!(" · recorded reviews {count}"));
        }
        entries.push(Entry {
            caption: clean(&caption, LABEL_BYTES),
            detail: (!detail.is_empty()).then(|| clean(&detail.join("\n"), DETAIL_BYTES)),
        });
    }
    if let Some(questions) = value.get("questions") {
        if let Some(list) = questions.get("unruled").and_then(Value::as_array) {
            for question in list {
                let id = text(question, "id")?.unwrap_or("?");
                let file = text(question, "file")?.unwrap_or("?");
                let provisional = question
                    .get("provisional")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                entries.push(Entry {
                    caption: clean(
                        &format!(
                            "Unruled question · {id} · {file}{}",
                            if provisional { " · provisional" } else { "" }
                        ),
                        LABEL_BYTES,
                    ),
                    detail: None,
                });
            }
        }
        if let Some(list) = questions.get("unattributed").and_then(Value::as_array) {
            for id in list.iter().filter_map(Value::as_str) {
                entries.push(Entry {
                    caption: clean(&format!("Unattributed question · {id}"), LABEL_BYTES),
                    detail: None,
                });
            }
        }
    }
    if let Some(list) = value.get("not_run").and_then(Value::as_array) {
        for test in list.iter().filter_map(Value::as_str) {
            entries.push(Entry {
                caption: clean(&format!("Not run · {test}"), LABEL_BYTES),
                detail: None,
            });
        }
    }
    let mut keys: Vec<&String> = unavailable.keys().collect();
    keys.sort();
    for key in keys {
        let reason = unavailable[key].as_str().unwrap_or("reason not given");
        entries.push(Entry {
            caption: clean(&format!("Unavailable · {key} · {reason}"), LABEL_BYTES),
            detail: Some(
                "This status is not computed by the workspace and is never inferred.".into(),
            ),
        });
    }
    Ok(Parsed {
        unit,
        entries,
        truncated,
    })
}

// ------------------------------------------------------------------- load

fn unit_of(path: &Path) -> Option<String> {
    let relative = path.strip_prefix("docs/graph/plans").ok()?;
    relative
        .components()
        .next()?
        .as_os_str()
        .to_str()
        .map(str::to_owned)
}

fn notice(path: &Path, version: crate::plant::FileVersion, caption: String, detail: &str) -> Row {
    let mut row = Row::graph(path.to_path_buf(), caption, Some(version));
    row.record_metadata = Some(detail.to_owned());
    row
}

pub(super) fn load(plant: &Plant, record: &Record, cancel: &AtomicBool) -> io::Result<CatalogView> {
    let (path, version) = record;
    if !is_batch_record_path(path) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Not a direct plan unit batch record",
        ));
    }
    let unit = unit_of(path).ok_or_else(|| io::Error::other("Not a plan unit"))?;
    plant.validate_single_link_document_version(path, *version)?;
    let plan_path = Path::new(PLAN);
    let plan_before = plant.single_link_document_version(plan_path).ok();

    let mut rows = vec![Row::graph(
        path.clone(),
        "Open batch record source".into(),
        Some(*version),
    )];
    let mut workdir = Workdir::create()?;
    let python = match find_python(&workdir.root, cancel) {
        Search::Found(python) => python,
        Search::TooOld((major, minor)) => {
            rows.push(notice(
                path,
                *version,
                format!(
                    "Unavailable · Readiness unavailable · needs Python {}.{} or newer (found {major}.{minor})",
                    PYTHON_FLOOR.0, PYTHON_FLOOR.1
                ),
                "Authored records stay available. No readiness status is inferred.",
            ));
            return Ok(CatalogView::ready(rows, false));
        }
        Search::Missing => {
            rows.push(notice(
                path,
                *version,
                format!(
                    "Unavailable · Readiness unavailable · needs Python {}.{} or newer (none found on PATH)",
                    PYTHON_FLOOR.0, PYTHON_FLOOR.1
                ),
                "Authored records stay available. No readiness status is inferred.",
            ));
            return Ok(CatalogView::ready(rows, false));
        }
    };
    if cancel.load(Ordering::Acquire) {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
    }
    let entry = workdir.write("tools/cycle-export.py", EXPORT_PY)?;
    workdir.write("tools/cycle.py", CYCLE_PY)?;
    workdir.write("templates/knowledge-graph/grill-lint.py", ENGINE_PY)?;
    let root = plant.root_path().to_path_buf();
    let mut command = Command::new(&python.path);
    command
        .args(&python.prefix)
        .args(["-I", "-X", "utf8", "-B"])
        .arg(&entry)
        .arg("--plant")
        .arg(&root)
        .args(["--unit", &unit, "--plan", PLAN])
        .current_dir(&workdir.root);
    minimal_env(&mut command);
    let run = match run_capped(command, MAX_JSON + 1, MAX_STDERR, RUN_TIMEOUT, cancel) {
        Ok(run) => run,
        Err(error) if error.kind() == io::ErrorKind::Interrupted => return Err(error),
        Err(error) => {
            rows.push(notice(
                path,
                *version,
                format!(
                    "Failed · Readiness export did not start · {}",
                    clean(&error.to_string(), 200)
                ),
                "No readiness status is inferred.",
            ));
            return Ok(CatalogView::ready(rows, false));
        }
    };
    drop(workdir);
    // The plant must be the one the workspace opened, and the sources the
    // export read must not have changed while it ran.
    plant.validate_single_link_document_version(path, *version)?;
    let plan_after = plant.single_link_document_version(plan_path).ok();
    let stale = plan_before != plan_after;
    if run.timed_out {
        rows.push(notice(
            path,
            *version,
            format!(
                "Failed · Readiness export timed out after {} s",
                RUN_TIMEOUT.as_secs()
            ),
            "The export was stopped. No readiness status is inferred.",
        ));
        return Ok(CatalogView::ready(rows, false));
    }
    if run.overflow {
        rows.push(notice(
            path,
            *version,
            "Refused · Readiness export exceeded its 256 KiB output limit".into(),
            "The output was discarded unread. No readiness status is inferred.",
        ));
        return Ok(CatalogView::ready(rows, false));
    }
    if run.code != Some(0) {
        let stderr = String::from_utf8_lossy(&run.stderr);
        let reason = stderr.lines().next().unwrap_or("no reason given");
        rows.push(notice(
            path,
            *version,
            format!("Refused · {}", clean(reason, 300)),
            "The export refused this unit. No readiness status is inferred.",
        ));
        return Ok(CatalogView::ready(rows, false));
    }
    if stale {
        rows.push(notice(
            path,
            *version,
            "Stale · The plan changed while the export ran · Refresh to run it again".into(),
            "The result was discarded. No readiness status is inferred.",
        ));
        return Ok(CatalogView::ready(rows, false));
    }
    let parsed = match parse(&run.stdout) {
        Ok(parsed) => parsed,
        Err(reason) => {
            rows.push(notice(
                path,
                *version,
                format!("Failed · {reason}"),
                "The export's output was refused. No readiness status is inferred.",
            ));
            return Ok(CatalogView::ready(rows, false));
        }
    };
    rows[0] = Row::graph(
        path.clone(),
        format!(
            "Cycle export · unit {} · open batch record source",
            clean(&parsed.unit, 120)
        ),
        Some(*version),
    );
    let mut incomplete = parsed.truncated;
    for item in parsed.entries {
        if rows.len() >= ROW_LIMIT {
            incomplete = true;
            break;
        }
        let mut row = Row::graph(path.clone(), item.caption, Some(*version));
        row.record_metadata = item.detail;
        rows.push(row);
    }
    Ok(CatalogView::ready(rows, incomplete))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(extra: &str) -> String {
        format!(
            r#"{{"schema":"cypress.cycle-export/1","unit":"u","increments":[
              {{"number":1,"title":"RED alpha","phase":"RED","depends_on":[],"contracts":["ALPHA"],
                "red":{{"recorded":true,"wrong_reason":null,"tests":["a"],"files":[
                  {{"path":"tests/a.sh","recorded":"abc","now":"abd","state":"mismatch"}}]}},
                "ruling_hold":"condition 1: unruled Q1.1 touches it","tip_failures":[],"reviews":[],"review_holds":[]}},
              {{"number":2,"phase":"GREEN","ruling_hold":null}}],
              "questions":{{"unruled":[{{"id":"Q1.1","file":"batch-1.md","provisional":true}}],"unattributed":["Q9"]}},
              "not_run":["t.one"],
              "unavailable":{{"landed":"needs git","ready":"needs git: a batch is ready only when"}},
              "truncated":null{extra}}}"#
        )
    }

    #[test]
    fn lettered_increment_ids_survive_the_export() {
        let data = doc("").replace(
            r#""number":2"#,
            r#""number":"12b3","depends_on":[1,"12b2"]"#,
        );
        let parsed = parse(data.as_bytes()).unwrap();
        assert!(parsed.entries[2]
            .caption
            .starts_with("Increment 12b3 · GREEN"));
        assert!(parsed.entries[2]
            .detail
            .as_deref()
            .unwrap()
            .contains("Depends on · 1, 12b2"));
        for invalid in ["abc", "-1", "3 4", "1.5", ""] {
            assert!(parse(data.replace("12b3", invalid).as_bytes()).is_err());
        }
    }

    #[test]
    fn a_null_hold_is_never_shown_as_ready() {
        let parsed = parse(doc("").as_bytes()).unwrap();
        let captions: Vec<&str> = parsed.entries.iter().map(|e| e.caption.as_str()).collect();
        assert!(captions[0].starts_with("Not computed here · landed, ready"));
        assert!(captions[0].ends_with("A missing hold is not readiness"));
        assert!(captions[1].starts_with("Increment 1 · RED · Hold · condition 1"));
        assert!(captions[1].contains("RED file state differs"));
        assert!(captions[2].contains("No hold recorded here · not a readiness result"));
        // Nothing is ever presented as a ready or accepted state.
        assert!(!captions
            .iter()
            .any(|c| c.starts_with("Ready")
                || c.contains("· ready ·") && !c.starts_with("Unavailable")));
        assert!(captions.contains(&"Unruled question · Q1.1 · batch-1.md · provisional"));
        assert!(captions.contains(&"Unattributed question · Q9"));
        assert!(captions.contains(&"Not run · t.one"));
        assert!(captions.contains(&"Unavailable · landed · needs git"));
        assert!(captions
            .iter()
            .any(|c| c.starts_with("Unavailable · ready · needs git")));
        assert!(!parsed.truncated);
    }

    #[test]
    fn recorded_design_and_test_names_are_not_a_readiness_decision() {
        let design = r#""design_line":{"recorded":true,"challenge_recorded":true,"resolution_recorded":false},"reviews":[]"#;
        let data = doc("").replace(r#""reviews":[]"#, design);
        let parsed = parse(data.as_bytes()).unwrap();
        let detail = parsed.entries[1].detail.as_deref().unwrap();
        assert!(detail.contains("challenge recorded · yes · resolution recorded · no"));
        assert!(detail.contains("Recorded test · a"));
        assert!(parsed.entries[1].caption.contains("Hold"));
        assert!(parse(data.replace("false", "null").as_bytes()).is_err());
    }

    #[test]
    fn separate_recorded_reviews_never_imply_a_current_acceptance() {
        let reviews = r#""reviews":[{"role":"reviewer","verdict":"accepted","spawn":"r1","causes":[]},
            {"role":"security","verdict":"blocked","spawn":"s1","causes":["implementation:boundary"]}]"#;
        let data = doc("").replace(r#""reviews":[]"#, reviews);
        let parsed = parse(data.as_bytes()).unwrap();
        let detail = parsed.entries[1].detail.as_deref().unwrap();
        assert!(detail.contains("reviewer · accepted · r1"), "{detail}");
        assert!(detail.contains("security · blocked · s1 · implementation:boundary"));
        assert!(detail.contains("revision unavailable"));
        assert!(parsed.entries[1].caption.contains("Hold"));
        assert!(parse(data.replace("\"blocked\"", "null").as_bytes()).is_err());
    }

    #[test]
    fn a_truncated_export_says_so_first() {
        let cut = doc("").replace(
            r#""truncated":null"#,
            r#""truncated":{"reason":"size","detail":"per-increment lists are counts"}"#,
        );
        let parsed = parse(cut.as_bytes()).unwrap();
        assert!(parsed.truncated);
        assert!(parsed.entries[0].caption.starts_with("Truncated · size"));
        assert!(parsed.entries[1].caption.starts_with("Not computed here"));
    }

    #[test]
    fn reduced_increments_and_counts_still_parse() {
        let reduced = r#"{"schema":"cypress.cycle-export/1","unit":"u","increments":[
          {"number":3,"phase":"GREEN","ruling_hold":null},
          {"number":4,"phase":"RED","red":{"recorded":true,"files":2,"tests":1,"mismatched":1},"reviews":2}],
          "unavailable":{"landed":"needs git"},"truncated":{"reason":"size","detail":"x"}}"#;
        let parsed = parse(reduced.as_bytes()).unwrap();
        // truncated notice, not-computed summary, two increments, one unavailable status
        assert_eq!(parsed.entries.len(), 5);
        assert!(parsed.entries[3].caption.contains("RED file state differs"));
        let detail = parsed.entries[3].detail.as_deref().unwrap();
        assert!(detail.contains("Recorded tests · 1"));
        assert!(detail.contains("Recorded reviews · 2"));
        assert!(detail.contains("RED file states differing · 1"));
        assert!(detail.contains("reduced to counts"));
    }

    #[test]
    fn schema_size_shape_and_missing_unavailable_list_are_refused() {
        assert!(parse(doc("").replace("export/1", "export/2").as_bytes())
            .err()
            .unwrap()
            .contains("is not cypress.cycle-export/1"));
        assert!(parse(b"{}").err().unwrap().contains("no schema"));
        assert!(parse(b"not json").err().unwrap().contains("not valid JSON"));
        assert!(parse(&vec![b' '; MAX_JSON + 1])
            .err()
            .unwrap()
            .contains("256 KiB"));
        let without = doc("").replace(
            r#""unavailable":{"landed":"needs git","ready":"needs git: a batch is ready only when"},"#,
            "",
        );
        assert!(parse(without.as_bytes())
            .err()
            .unwrap()
            .contains("unavailable"));
        let empty = doc("").replace(
            r#"{"landed":"needs git","ready":"needs git: a batch is ready only when"}"#,
            "{}",
        );
        assert!(parse(empty.as_bytes()).is_err());
        let wrong = doc("").replace(r#""phase":"RED""#, r#""phase":7"#);
        assert!(parse(wrong.as_bytes()).is_err());
    }

    #[test]
    fn controls_and_length_in_authored_text_are_cleaned() {
        let long = "x".repeat(5000);
        let hostile = doc("").replace(
            "condition 1: unruled Q1.1 touches it",
            &format!("a\\u0007b\\nc {long}"),
        );
        let parsed = parse(hostile.as_bytes()).unwrap();
        let caption = &parsed.entries[0].caption;
        assert!(caption.len() <= LABEL_BYTES + 4);
        assert!(!caption.chars().any(char::is_control));
    }

    #[cfg(unix)]
    fn shell(script: &str) -> Command {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]);
        minimal_env(&mut command);
        command
    }

    #[cfg(unix)]
    #[test]
    fn a_child_that_runs_too_long_is_killed_and_reaped() {
        let started = Instant::now();
        let run = run_capped(
            shell("sleep 30"),
            1024,
            1024,
            Duration::from_millis(200),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(run.timed_out && run.code.is_none());
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[cfg(unix)]
    #[test]
    fn a_grandchild_holding_the_pipe_cannot_outlive_the_deadline() {
        // The shell backgrounds a sleeper that inherits stdout, then waits.
        // Killing only the shell would leave the pipe open for 30 s.
        let started = Instant::now();
        let run = run_capped(
            shell("sleep 30 & printf started; wait"),
            1024,
            1024,
            Duration::from_millis(300),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(run.timed_out && run.code.is_none());
        assert_eq!(run.stdout, b"started");
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[cfg(unix)]
    #[test]
    fn a_descendant_outliving_a_finished_child_does_not_hold_the_caller() {
        let started = Instant::now();
        let run = run_capped(
            shell("sleep 5 & printf done"),
            1024,
            1024,
            Duration::from_secs(10),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(run.code, Some(0));
        assert_eq!(run.stdout, b"done");
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[cfg(unix)]
    #[test]
    fn cancellation_with_a_pipe_holding_descendant_returns_promptly() {
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let stopper = thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            flag.store(true, Ordering::Release);
        });
        let started = Instant::now();
        let result = run_capped(
            shell("sleep 30 & wait"),
            1024,
            1024,
            Duration::from_secs(20),
            &cancel,
        );
        stopper.join().unwrap();
        assert!(matches!(result, Err(error) if error.kind() == io::ErrorKind::Interrupted));
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[cfg(unix)]
    #[test]
    fn output_beyond_the_cap_kills_the_child_and_is_flagged() {
        let run = run_capped(
            shell("while :; do printf xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx; done"),
            4096,
            1024,
            Duration::from_secs(5),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(run.overflow && !run.timed_out);
        assert!(run.stdout.len() <= 4096);
    }

    #[cfg(unix)]
    #[test]
    fn cancellation_stops_a_running_child() {
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let stopper = thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            flag.store(true, Ordering::Release);
        });
        let result = run_capped(
            shell("sleep 30"),
            1024,
            1024,
            Duration::from_secs(20),
            &cancel,
        );
        stopper.join().unwrap();
        assert!(matches!(result, Err(error) if error.kind() == io::ErrorKind::Interrupted));
    }

    #[cfg(unix)]
    #[test]
    fn the_child_environment_is_empty_and_stdin_is_closed() {
        let run = run_capped(
            shell("env | wc -l; cat | wc -c"),
            1024,
            1024,
            Duration::from_secs(5),
            &AtomicBool::new(false),
        )
        .unwrap();
        let text = String::from_utf8(run.stdout).unwrap();
        let mut lines = text.split_whitespace();
        // /bin/sh may export PWD and the like; nothing from this process leaks.
        assert!(lines.next().unwrap().parse::<u32>().unwrap() <= 3);
        assert_eq!(lines.next(), Some("0"));
    }

    #[cfg(unix)]
    #[test]
    fn a_missing_interpreter_is_a_start_failure_not_a_panic() {
        let mut command = Command::new("/nonexistent/cypress-python");
        minimal_env(&mut command);
        assert!(run_capped(
            command,
            64,
            64,
            Duration::from_secs(1),
            &AtomicBool::new(false)
        )
        .is_err());
    }

    #[test]
    fn the_workdir_is_private_and_removes_itself() {
        let root;
        {
            let mut work = Workdir::create().unwrap();
            root = work.root.clone();
            let file = work.write("tools/x.py", "print(1)").unwrap();
            assert!(file.is_file());
            assert!(work.write("tools/x.py", "again").is_err());
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(
                    fs::metadata(&root).unwrap().permissions().mode() & 0o777,
                    0o700
                );
            }
        }
        assert!(!root.exists());
    }

    #[test]
    fn the_embedded_tools_are_the_seed_files() {
        assert!(EXPORT_PY.contains("cypress.cycle-export/1"));
        assert!(CYCLE_PY.contains("class Cycle"));
        assert!(ENGINE_PY.contains("def plan_graph"));
    }

    #[test]
    fn the_embedded_export_agrees_with_its_documented_schema_constant() {
        assert!(EXPORT_PY.contains(&format!("SCHEMA = \"{SCHEMA}\"")));
    }

    // ---- integration: the real export against a disposable plant ----------

    #[cfg(unix)]
    mod integration {
        use super::*;
        use crate::plant::Plant;

        /// The seed's own cycle fixture, read at run time from the checkout.
        /// A source tree without `tests/` (a package build) skips these tests.
        fn fixture(relative: &str) -> Option<String> {
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
            fs::read_to_string(root.join("tests/fixtures/cycle").join(relative)).ok()
        }
        const UNIT_RECORD: &str = "docs/graph/plans/u/batch-record.txt";

        struct Scratch(PathBuf);

        impl Scratch {
            fn new(case: &str) -> Option<Self> {
                let (plan, questions) = (fixture("grill.md")?, fixture("questions/batch-1.md")?);
                let path = std::env::temp_dir()
                    .join(format!("cypress-readiness-{case}-{}", std::process::id()));
                let _ = fs::remove_dir_all(&path);
                fs::create_dir(&path).unwrap();
                fs::create_dir_all(path.join(".cypress")).unwrap();
                fs::write(path.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
                fs::create_dir_all(path.join("docs/graph/plans/u/questions")).unwrap();
                fs::create_dir_all(path.join("tests")).unwrap();
                fs::write(path.join("docs/graph/plans/grill.md"), plan).unwrap();
                fs::write(
                    path.join("docs/graph/plans/u/questions/batch-1.md"),
                    questions,
                )
                .unwrap();
                fs::write(path.join("tests/test_alpha.sh"), "echo alpha\n").unwrap();
                fs::write(
                    path.join(UNIT_RECORD),
                    format!(
                        "red 1 {} tests/test_alpha.sh\ntest 1 alpha.case_one\nwrong 8 fails on a missing fixture\nfail 7 guide.links\n\
                         review 3 r1 reviewer {rev} accepted\n\
                         review 3 s1 security {rev} blocked implementation:boundary\n",
                        "0".repeat(64),
                        rev = "a".repeat(40)
                    ),
                )
                .unwrap();
                Some(Self(path))
            }
        }

        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        fn listing(root: &Path) -> Vec<(PathBuf, u64)> {
            let mut out = Vec::new();
            let mut stack = vec![root.to_path_buf()];
            while let Some(dir) = stack.pop() {
                for entry in fs::read_dir(&dir).unwrap() {
                    let entry = entry.unwrap();
                    let meta = fs::symlink_metadata(entry.path()).unwrap();
                    if meta.is_dir() {
                        stack.push(entry.path());
                    }
                    out.push((entry.path(), if meta.is_dir() { 0 } else { meta.len() }));
                }
            }
            out.sort();
            out
        }

        fn captions(view: &CatalogView) -> Vec<String> {
            let mut view = match view {
                CatalogView::Ready {
                    paths, incomplete, ..
                } => CatalogView::ready(paths.clone(), *incomplete),
                _ => return Vec::new(),
            };
            let mut out = Vec::new();
            loop {
                out.extend(view.visible().iter().filter_map(|r| r.graph_label.clone()));
                if !view.paging().1 {
                    return out;
                }
                view.turn(1);
            }
        }

        fn python_available() -> bool {
            let work = Workdir::create().unwrap();
            matches!(
                find_python(&work.root, &AtomicBool::new(false)),
                Search::Found(_)
            )
        }

        #[test]
        fn the_export_runs_confined_and_reports_authored_facts_only() {
            if !python_available() {
                eprintln!(
                    "skipped: no Python {}.{} or newer on PATH",
                    PYTHON_FLOOR.0, PYTHON_FLOOR.1
                );
                return;
            }
            let Some(scratch) = Scratch::new("run") else {
                eprintln!("skipped: the seed's tests/fixtures/cycle is not in this tree");
                return;
            };
            // Plant-supplied code the workspace must never run.
            let marker = scratch.0.join("RAN");
            let hostile = format!(
                "import pathlib; pathlib.Path({:?}).write_text('x')\n",
                marker.to_str().unwrap()
            );
            for hook in [
                "docs/graph/grill-lint.py",
                "docs/graph/cycle.py",
                "sitecustomize.py",
                "json.py",
            ] {
                fs::write(scratch.0.join(hook), &hostile).unwrap();
            }
            let plant = Plant::open(&scratch.0).unwrap();
            let version = plant
                .single_link_document_version(Path::new(UNIT_RECORD))
                .unwrap();
            let before = listing(&scratch.0);
            let view = load(
                &plant,
                &(PathBuf::from(UNIT_RECORD), version),
                &AtomicBool::new(false),
            )
            .unwrap();
            let rows = captions(&view);
            assert!(rows[0].starts_with("Cycle export · unit u"), "{rows:?}");
            assert!(rows.iter().any(|r| r.starts_with("Increment 3 ·")
                && r.contains("recorded reviews 2")), "{rows:?}");
            assert!(
                rows.iter().any(|r| r.starts_with("Increment 1 · RED")),
                "{rows:?}"
            );
            assert!(
                rows.iter().any(|r| r.contains("RED file state differs")),
                "{rows:?}"
            );
            assert!(rows
                .iter()
                .any(|r| r.starts_with("Increment 7 ·") && r.contains("tip failure")));
            assert!(
                rows.iter()
                    .any(|r| r.starts_with("Unruled question · Q1.1")),
                "{rows:?}"
            );
            for status in ["landed", "ready", "in_flight", "acceptance", "usage"] {
                assert!(
                    rows.iter()
                        .any(|r| r.starts_with(&format!("Unavailable · {status} ·"))),
                    "{status}"
                );
            }
            assert!(!rows
                .iter()
                .any(|r| r.starts_with("Ready") || r.contains("Accepted")));
            assert!(rows
                .iter()
                .any(|r| r.contains("No hold recorded here · not a readiness result")));
            assert!(!marker.exists(), "plant code ran");
            assert_eq!(listing(&scratch.0), before, "the plant changed");
        }

        #[test]
        fn a_missing_plan_is_a_refusal_row_not_a_status() {
            if !python_available() {
                eprintln!("skipped: no suitable Python");
                return;
            }
            let Some(scratch) = Scratch::new("noplan") else {
                eprintln!("skipped: the seed's tests/fixtures/cycle is not in this tree");
                return;
            };
            fs::remove_file(scratch.0.join("docs/graph/plans/grill.md")).unwrap();
            let plant = Plant::open(&scratch.0).unwrap();
            let version = plant
                .single_link_document_version(Path::new(UNIT_RECORD))
                .unwrap();
            let view = load(
                &plant,
                &(PathBuf::from(UNIT_RECORD), version),
                &AtomicBool::new(false),
            )
            .unwrap();
            let rows = captions(&view);
            assert_eq!(rows.len(), 2, "{rows:?}");
            assert!(rows[1].starts_with("Refused ·"), "{rows:?}");
        }

        #[test]
        fn an_interpreter_below_the_floor_or_none_is_reported_as_unavailable() {
            let work = Workdir::create().unwrap();
            // /bin/sh stands in for an interpreter: its -c script answers the
            // version probe. No script file is written and executed, which
            // would race with other tests forking while the file is open.
            let fake = |script: &'static str| Python {
                path: PathBuf::from("/bin/sh"),
                prefix: vec!["-c", script],
            };
            let cancel = AtomicBool::new(false);
            assert!(matches!(
                search(vec![fake("echo 3 9")], &work.root, &cancel),
                Search::TooOld((3, 9))
            ));
            assert!(matches!(
                search(vec![fake("exit 1")], &work.root, &cancel),
                Search::Missing
            ));
            assert!(matches!(
                search(Vec::new(), &work.root, &cancel),
                Search::Missing
            ));
            assert!(matches!(
                search(
                    vec![fake("echo 3 9"), fake("echo 3 11")],
                    &work.root,
                    &cancel
                ),
                Search::Found(_)
            ));
        }
    }
}
