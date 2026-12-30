//! Which coding harness runs in each pane, and which of its sessions, so a
//! restored pane can take that session up again when it is started.
//!
//! A probe looks at the processes under a pane's own shell (or under the
//! program a project console runs): the nearest one that is an interactive
//! Claude Code, OpenCode, Codex or Prime Agent is the pane's harness, and the
//! harness's own records say which session it has (see `sources` for each
//! harness's source and how exact it is). Ids only: no conversation is read.
//!
//! Cadence: the probe runs on its own thread, at most once every
//! [`PROBE_EVERY`], and only when the UI loop is awake anyway (it adds no timer
//! and no wake-up), and once more, on the UI thread, when the window closes. The
//! result is kept per pane and saved with the layout (`layout.sessions`).
//!
//! Resuming: when a restored pane that has a record is started, a project
//! console whose own harness is the recorded one starts it with the resume
//! arguments; any other pane starts its shell as before and, once the shell has
//! drawn its prompt, the resume command is typed into it as a user would, so
//! leaving the harness returns to that shell. Ids are checked against
//! [`valid_id`] before they can reach a command line, and arguments are passed
//! as separate words, never through a shell string.
mod sources;
mod sqlite;

use super::ConsoleId;
use crate::process_probe::{self, Process};
use serde_json::{json, Value};
use sources::Pairing;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::mpsc,
    time::{Duration, Instant},
};

/// The shortest time between two probes.
pub(super) const PROBE_EVERY: Duration = Duration::from_secs(5);

/// The harnesses that are recognised.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Harness {
    Claude,
    OpenCode,
    Codex,
    Prime,
}

impl Harness {
    pub(super) const ALL: [Harness; 4] = [Self::Claude, Self::OpenCode, Self::Codex, Self::Prime];

    /// The name written to the preferences file.
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::OpenCode => "opencode",
            Self::Codex => "codex",
            Self::Prime => "prime",
        }
    }

    pub(super) fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|harness| harness.key() == text)
    }

    /// The name shown to the user.
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::OpenCode => "OpenCode",
            Self::Codex => "Codex",
            Self::Prime => "Prime Agent",
        }
    }

    /// The program typed into a shell (and looked up on `PATH`).
    pub(super) fn program(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::OpenCode => "opencode",
            Self::Codex => "codex",
            Self::Prime => "prime-agent",
        }
    }

    /// The project-console harness kind that runs this harness directly.
    pub(super) fn project_kind(self) -> Option<super::registration::harness::HarnessKind> {
        use super::registration::harness::HarnessKind;
        match self {
            Self::Claude => Some(HarnessKind::ClaudeCode),
            Self::OpenCode => Some(HarnessKind::OpenCode),
            Self::Codex => Some(HarnessKind::Codex),
            Self::Prime => Some(HarnessKind::PrimeAgent),
        }
    }

    /// A program or script name that is this harness.
    fn from_name(token: &str) -> Option<Self> {
        let base = process_probe::base_name(token).to_ascii_lowercase();
        let stem = [".exe", ".cmd", ".js", ".mjs", ".cjs"]
            .iter()
            .find_map(|suffix| base.strip_suffix(suffix))
            .unwrap_or(&base);
        match stem {
            "claude" | "claude-code" => Some(Self::Claude),
            "opencode" => Some(Self::OpenCode),
            "codex" => Some(Self::Codex),
            "prime-agent" | "prime" => Some(Self::Prime),
            _ => None,
        }
    }

    /// Subcommands and options under which the program is not the interactive
    /// harness (a server, a one-shot run, a maintenance command).
    fn is_interactive(self, arguments: &[String]) -> bool {
        if arguments.iter().any(|argument| matches!(argument.as_str(), "-p" | "--print")) {
            return false;
        }
        let Some(first) = arguments.iter().find(|argument| !argument.starts_with('-')) else {
            return true;
        };
        let excluded: &[&str] = match self {
            Self::Claude => &[
                "mcp", "config", "doctor", "update", "upgrade", "install", "setup-token",
                "migrate-installer", "plugin", "api-key", "auth",
            ],
            Self::OpenCode => &[
                "serve", "service", "acp", "api", "debug", "auth", "mcp", "plugin", "models",
                "stats", "run", "session", "upgrade", "update", "uninstall", "export", "import",
                "github", "web", "agent", "generate", "pr",
            ],
            Self::Codex => &[
                "exec", "e", "mcp", "mcp-server", "app-server", "login", "logout", "completion",
                "debug", "apply", "a", "sandbox", "proto", "cloud", "responses-api-proxy",
                "generate-ts", "help", "features",
            ],
            Self::Prime => &[
                "sessions", "install", "update", "config", "login", "logout", "mcp", "daemon",
                "help",
            ],
        };
        !excluded.contains(&first.as_str())
    }
}

/// Interpreters a harness may run under (a Node script, a shell wrapper).
fn is_interpreter(name: &str) -> bool {
    let base = process_probe::base_name(name).to_ascii_lowercase();
    let stem = base.strip_suffix(".exe").unwrap_or(&base);
    matches!(stem, "node" | "nodejs" | "bun" | "deno" | "sh" | "bash" | "dash" | "zsh" | "python" | "python3")
}

/// The harness `process` is, when it is one running interactively: by its
/// executable, by `argv[0]` (a program that renamed itself), or by the script
/// an interpreter runs (`node .../prime-agent`). A process known to have no
/// terminal (a background server) is never a pane's harness.
pub(super) fn classify(process: &Process) -> Option<Harness> {
    if process.has_tty == Some(false) {
        return None;
    }
    let by_script = || -> Option<(Harness, &[String])> {
        if !is_interpreter(&process.name) && !process.argv.first().is_some_and(|zero| is_interpreter(zero)) {
            return None;
        }
        let (index, script) = process
            .argv
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, argument)| !argument.starts_with('-'))?;
        let base = process_probe::base_name(script);
        let harness = Harness::from_name(base).or_else(|| {
            // `node .../claude-code/cli.js`: the package folder names it.
            matches!(base, "cli.js" | "index.js" | "main.js" | "cli.mjs")
                .then(|| {
                    let parent = std::path::Path::new(script).parent()?.file_name()?.to_str()?;
                    Harness::from_name(parent)
                })
                .flatten()
        })?;
        Some((harness, process.argv.get(index + 1..).unwrap_or_default()))
    };
    let rest_after_zero = process.argv.get(1..).unwrap_or_default();
    let (harness, rest) = Harness::from_name(&process.name)
        .map(|harness| (harness, rest_after_zero))
        .or_else(by_script)
        .or_else(|| Some((Harness::from_name(process.argv.first()?)?, rest_after_zero)))?;
    harness.is_interactive(rest).then_some(harness)
}

/// The harness process of a pane rooted at `root`: the recognised one nearest
/// the root (a harness that starts another keeps the pane), the earlier one
/// when two are equally near.
pub(super) fn pane_harness(processes: &[Process], root: u32) -> Option<(Harness, &Process)> {
    processes
        .iter()
        .filter_map(|process| Some((classify(process)?, process)))
        .filter_map(|(harness, process)| {
            Some((process_probe::depth(processes, root, process.pid)?, harness, process))
        })
        .min_by_key(|(depth, _, process)| (*depth, process.started_ms.unwrap_or(u64::MAX), process.pid))
        .map(|(_, harness, process)| (harness, process))
}

/// Whether `text` may be used as a session id on a command line: 1 to 128
/// ASCII letters, digits, `-` and `_`, starting with a letter or digit (so it
/// can never be read as an option).
pub(super) fn valid_id(text: &str) -> bool {
    (1..=128).contains(&text.len())
        && text.chars().next().is_some_and(|first| first.is_ascii_alphanumeric())
        && text.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

/// What is remembered of a pane's harness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Record {
    pub(super) harness: Harness,
    /// The session, when it could be told; always valid per [`valid_id`].
    id: Option<String>,
    /// Without an id: whether the harness's own "continue the latest session
    /// in this folder" is the right session (see `sources::Pairing`).
    continue_last: bool,
}

impl Record {
    /// A record; an id that is not valid is dropped.
    pub(super) fn new(harness: Harness, id: Option<&str>, continue_last: bool) -> Self {
        let id = id.filter(|id| valid_id(id)).map(str::to_owned);
        let continue_last = continue_last && id.is_none();
        Self { harness, id, continue_last }
    }

    #[cfg(test)]
    pub(super) fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// The arguments that resume this record's session, after the program.
    pub(super) fn arguments(&self) -> Vec<String> {
        let id = self.id.clone();
        match (self.harness, id) {
            (Harness::Claude | Harness::Prime, Some(id)) => vec!["--resume".into(), id],
            (Harness::OpenCode, Some(id)) => vec!["--session".into(), id],
            (Harness::Codex, Some(id)) => vec!["resume".into(), id],
            (Harness::Codex, None) if self.continue_last => vec!["resume".into(), "--last".into()],
            (_, None) if self.continue_last => vec!["--continue".into()],
            (_, None) => Vec::new(),
        }
    }

    /// The line typed into a shell: the program and the resume arguments,
    /// separated by spaces. Every word is a fixed name or a valid id, so no
    /// shell (POSIX, PowerShell, cmd) reads anything into it.
    pub(super) fn typed_line(&self) -> String {
        std::iter::once(self.harness.program().to_owned())
            .chain(self.arguments())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// What the pane says when the record is used.
    pub(super) fn notice(&self) -> String {
        match (&self.id, self.continue_last) {
            (Some(_), _) => format!("Resuming the {} session this pane had", self.harness.label()),
            (None, true) => format!("Continuing the latest {} session in this folder", self.harness.label()),
            (None, false) => format!("Starting {} again: its session could not be told apart", self.harness.label()),
        }
    }

    pub(super) fn encode(&self) -> Value {
        let mut value = json!({ "harness": self.harness.key() });
        if let Some(id) = &self.id {
            value["id"] = json!(id);
        }
        if self.continue_last {
            value["continue"] = json!(true);
        }
        value
    }

    /// A saved record, or `None` when it is damaged in any way.
    pub(super) fn decode(value: &Value) -> Option<Self> {
        let harness = Harness::parse(value.get("harness")?.as_str()?)?;
        let id = match value.get("id") {
            None | Some(Value::Null) => None,
            Some(id) => Some(id.as_str().filter(|id| valid_id(id))?),
        };
        let continue_last = match value.get("continue") {
            None | Some(Value::Null) => false,
            Some(flag) => flag.as_bool()?,
        };
        Some(Self::new(harness, id, continue_last))
    }
}

/// Where the harnesses keep their records, from the environment the app (and
/// so every pane) runs in.
#[derive(Clone, Debug, Default)]
pub(super) struct Roots {
    claude_sessions: Option<PathBuf>,
    prime_leases: Option<PathBuf>,
    codex_sessions: Option<PathBuf>,
    opencode_db: Option<PathBuf>,
}

impl Roots {
    pub(super) fn from_environment() -> Self {
        let absolute = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|path| path.is_absolute());
        let home = super::registration::harness::user_home();
        let under_home = |parts: &[&str]| home.as_ref().map(|home| parts.iter().fold(home.clone(), |path, part| path.join(part)));
        Self {
            claude_sessions: absolute("CLAUDE_CONFIG_DIR")
                .or_else(|| under_home(&[".claude"]))
                .map(|root| root.join("sessions")),
            prime_leases: under_home(&[".prime", "agent", "session-leases"]),
            codex_sessions: absolute("CODEX_HOME")
                .or_else(|| under_home(&[".codex"]))
                .map(|root| root.join("sessions")),
            opencode_db: absolute("XDG_DATA_HOME")
                .or_else(|| under_home(&[".local", "share"]))
                .map(|root| root.join("opencode").join("opencode.db")),
        }
    }
}

/// The probe's state between runs: what does not change is not read again.
#[derive(Default)]
pub(super) struct Prober {
    roots: Roots,
    codex_meta: HashMap<PathBuf, Option<sources::CodexMeta>>,
    /// OpenCode's rows, with the database and log stamps they were read at.
    opencode: Option<(Stamp, Vec<sources::OpenCodeRow>)>,
}

type Stamp = Vec<(Option<std::time::SystemTime>, u64)>;

fn stamp(paths: &[PathBuf]) -> Stamp {
    paths
        .iter()
        .map(|path| match std::fs::metadata(path) {
            Ok(metadata) => (metadata.modified().ok(), metadata.len()),
            Err(_) => (None, 0),
        })
        .collect()
}

/// The most processes of one harness looked at system-wide for pairing.
const MAX_NAMED: usize = 256;

impl Prober {
    pub(super) fn new(roots: Roots) -> Self {
        Self { roots, ..Self::default() }
    }

    /// The record of each pane in `panes` (console, root process id): `None`
    /// when no harness runs in it.
    pub(super) fn probe(&mut self, panes: &[(ConsoleId, u32)]) -> Vec<(ConsoleId, Option<Record>)> {
        let roots: Vec<u32> = panes.iter().map(|(_, pid)| *pid).collect();
        let processes = process_probe::sample(&roots);
        let mut out = Vec::with_capacity(panes.len());
        // The processes of each harness in each folder, gathered once per probe.
        let mut folders: HashMap<Harness, Vec<(u32, Option<u64>, Option<String>)>> = HashMap::new();
        for (console, root) in panes {
            let record = pane_harness(&processes, *root).map(|(harness, process)| {
                self.resolve(harness, process, &mut folders)
            });
            out.push((*console, record));
        }
        out
    }

    fn resolve(
        &mut self,
        harness: Harness,
        process: &Process,
        folders: &mut HashMap<Harness, Vec<(u32, Option<u64>, Option<String>)>>,
    ) -> Record {
        match harness {
            Harness::Claude => {
                let id = self.roots.claude_sessions.as_deref().and_then(|dir| sources::claude_session(dir, process));
                Record::new(harness, id.as_deref(), false)
            }
            Harness::Prime => {
                let id = self.roots.prime_leases.as_deref().and_then(|dir| sources::prime_session(dir, process));
                Record::new(harness, id.as_deref(), false)
            }
            Harness::Codex => {
                let open = self
                    .roots
                    .codex_sessions
                    .as_deref()
                    .and_then(|dir| sources::codex_open_session(dir, process.pid));
                if let Some(id) = open {
                    return Record::new(harness, Some(&id), false);
                }
                self.paired(harness, process, folders)
            }
            Harness::OpenCode => self.paired(harness, process, folders),
        }
    }

    /// OpenCode, and Codex without an open file: pair by time with every
    /// process of the harness in the same folder.
    fn paired(
        &mut self,
        harness: Harness,
        process: &Process,
        folders: &mut HashMap<Harness, Vec<(u32, Option<u64>, Option<String>)>>,
    ) -> Record {
        let Some(folder) = crate::process_cwd::of(process.pid)
            .ok()
            .and_then(|path| path.to_str().map(str::to_owned))
        else {
            return Record::new(harness, None, false);
        };
        let everyone = folders.entry(harness).or_insert_with(|| {
            process_probe::named(&[harness.program()], MAX_NAMED)
                .into_iter()
                .filter(|other| classify(other) == Some(harness))
                .map(|other| {
                    let cwd = crate::process_cwd::of(other.pid)
                        .ok()
                        .and_then(|path| path.to_str().map(str::to_owned));
                    (other.pid, other.started_ms, cwd)
                })
                .collect()
        });
        // This process is always among them, even when the system-wide list
        // could not see it.
        if !everyone.iter().any(|(pid, ..)| *pid == process.pid) {
            everyone.push((process.pid, process.started_ms, Some(folder.clone())));
        }
        let mut starts = Vec::new();
        let mut mine = None;
        for (pid, started, cwd) in everyone.iter() {
            if cwd.as_deref() != Some(folder.as_str()) {
                continue;
            }
            let Some(started) = started else {
                return Record::new(harness, None, false);
            };
            if *pid == process.pid {
                mine = Some(starts.len());
            }
            starts.push(*started);
        }
        let Some(mine) = mine else {
            return Record::new(harness, None, false);
        };
        let candidates = match harness {
            Harness::OpenCode => self.opencode_rows().map(|rows| sources::opencode_candidates(rows, &folder)),
            _ => self.roots.codex_sessions.clone().and_then(|dir| {
                let since = starts.iter().copied().min().unwrap_or(0);
                sources::codex_candidates(&dir, &folder, since, &mut self.codex_meta).ok()
            }),
        };
        match sources::pair(&starts, mine, candidates.as_deref()) {
            Pairing::Id(id) => Record::new(harness, Some(&id), false),
            Pairing::Continue => Record::new(harness, None, true),
            Pairing::Fresh => Record::new(harness, None, false),
        }
    }

    fn opencode_rows(&mut self) -> Option<&[sources::OpenCodeRow]> {
        let db = self.roots.opencode_db.clone()?;
        let mut wal = db.clone().into_os_string();
        wal.push("-wal");
        let now = stamp(&[db.clone(), PathBuf::from(wal)]);
        let fresh = self.opencode.as_ref().is_some_and(|(seen, _)| *seen == now);
        if !fresh {
            let rows = sources::opencode_rows(&db).ok()?;
            self.opencode = Some((now, rows));
        }
        self.opencode.as_ref().map(|(_, rows)| rows.as_slice())
    }
}

/// A pane's slot: a record saved with the layout and not yet used, or what the
/// last probe saw while the pane ran.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Slot {
    Saved(Record),
    Live(Option<Record>),
}

/// A resume command waiting for its pane's shell.
#[derive(Debug)]
struct Typed {
    line: String,
    queued: Instant,
    /// When the pane's shell was first seen to have drawn something.
    drawn: Option<Instant>,
}

/// How long after its prompt appears a shell is given before the command is
/// typed, and how long a pane is waited for at most.
const TYPE_AFTER_PROMPT: Duration = Duration::from_millis(300);
const TYPE_WITHOUT_PROMPT: Duration = Duration::from_secs(4);
const TYPE_GIVE_UP: Duration = Duration::from_secs(30);
/// How long after a direct resume start (the harness itself, given the resume
/// arguments) a failing exit counts as "could not resume" rather than as the
/// end of a session.
const DIRECT_FAIL_WINDOW: Duration = Duration::from_secs(45);

/// The per-pane records, the probe's cadence and its worker thread.
pub(super) struct Watch {
    slots: HashMap<ConsoleId, Slot>,
    last_request: Option<Instant>,
    worker: Option<(mpsc::Sender<Vec<(ConsoleId, u32)>>, mpsc::Receiver<Vec<(ConsoleId, Option<Record>)>>)>,
    in_flight: bool,
    changed: bool,
    typed: HashMap<ConsoleId, Typed>,
    /// Panes started with the harness itself resuming a saved session: when
    /// it started and the folder to fall back to.
    direct: HashMap<ConsoleId, (Instant, PathBuf)>,
    /// A wake-up is armed for a waiting resume command (only while one waits).
    typed_timer: std::rc::Rc<std::cell::Cell<bool>>,
    /// Builds the prober for the worker and the final probe (tests swap it).
    roots: fn() -> Roots,
}

impl Default for Watch {
    fn default() -> Self {
        Self {
            slots: HashMap::new(),
            last_request: None,
            worker: None,
            in_flight: false,
            changed: false,
            typed: HashMap::new(),
            direct: HashMap::new(),
            typed_timer: std::rc::Rc::default(),
            roots: Roots::from_environment,
        }
    }
}

impl Watch {
    /// A record read from the saved layout for a restored (stopped) pane.
    pub(super) fn restore(&mut self, console: ConsoleId, record: Record) {
        self.slots.insert(console, Slot::Saved(record));
    }

    /// The record saved with the layout for `console`.
    pub(super) fn record(&self, console: ConsoleId) -> Option<&Record> {
        match self.slots.get(&console)? {
            Slot::Saved(record) => Some(record),
            Slot::Live(record) => record.as_ref(),
        }
    }

    /// The saved record of a restored pane that is being started; from now on
    /// the pane is live and only a probe gives it a record again.
    pub(super) fn take_saved(&mut self, console: ConsoleId) -> Option<Record> {
        match self.slots.get(&console) {
            Some(Slot::Saved(_)) => match self.slots.insert(console, Slot::Live(None)) {
                Some(Slot::Saved(record)) => {
                    self.changed = true;
                    Some(record)
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// A console closed for good: nothing about it is kept (its record, a typed
    /// resume still waiting, a direct resume being watched).
    pub(super) fn forget(&mut self, console: ConsoleId) {
        if self.slots.remove(&console).is_some() {
            self.changed = true;
        }
        self.typed.remove(&console);
        self.direct.remove(&console);
    }

    /// A start that failed gives the record back to the stopped pane.
    pub(super) fn put_back(&mut self, console: ConsoleId, record: Record) {
        self.slots.insert(console, Slot::Saved(record));
    }

    /// Whether any record changed since the layout was restored or last
    /// asked, so the layout is saved even when nothing else in it moved.
    pub(super) fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    fn apply(&mut self, results: Vec<(ConsoleId, Option<Record>)>, live: &[ConsoleId]) {
        for (console, record) in results {
            // A pane that stopped or closed since the request keeps its own
            // state; only panes still running take the answer.
            if !live.contains(&console) {
                continue;
            }
            let slot = Slot::Live(record);
            if self.slots.get(&console).is_none_or(|old| *old != slot) {
                if !(slot == Slot::Live(None) && !self.slots.contains_key(&console)) {
                    self.changed = true;
                }
                self.slots.insert(console, slot);
            }
        }
        // A pane whose program ended runs no harness any more.
        for (console, slot) in self.slots.iter_mut() {
            if matches!(slot, Slot::Live(Some(_))) && !live.contains(console) {
                *slot = Slot::Live(None);
                self.changed = true;
            }
        }
    }

    /// Called on every pass of the UI loop: takes a finished probe's answer
    /// and, at most every [`PROBE_EVERY`], asks for the next one. `live`
    /// lists the running panes with their root process; it is only called
    /// when a probe is due.
    pub(super) fn tick(&mut self, now: Instant, live: impl FnOnce() -> Vec<(ConsoleId, Option<u32>)>) {
        let due = self.last_request.is_none_or(|last| now.duration_since(last) >= PROBE_EVERY);
        if !due && !self.in_flight {
            return;
        }
        if self.in_flight {
            let answer = self.worker.as_ref().map(|(_, results)| results.try_recv());
            match answer {
                Some(Ok(results)) => {
                    self.in_flight = false;
                    let live: Vec<ConsoleId> = results.iter().map(|(console, _)| *console).collect();
                    self.apply(results, &live);
                }
                Some(Err(mpsc::TryRecvError::Empty)) => return,
                _ => {
                    self.in_flight = false;
                    self.worker = None;
                }
            }
            if !due {
                return;
            }
        }
        let panes = live();
        self.last_request = Some(now);
        let running: Vec<ConsoleId> = panes.iter().map(|(console, _)| *console).collect();
        let roots: Vec<(ConsoleId, u32)> = panes.iter().filter_map(|(console, pid)| Some((*console, (*pid)?))).collect();
        // Panes that stopped lose their live record right away.
        self.apply(Vec::new(), &running);
        if roots.is_empty() {
            return;
        }
        if self.worker.is_none() {
            self.worker = Self::spawn_worker(self.roots);
        }
        if let Some((requests, _)) = &self.worker {
            if requests.send(roots).is_ok() {
                self.in_flight = true;
            } else {
                self.worker = None;
            }
        }
    }

    fn spawn_worker(
        roots: fn() -> Roots,
    ) -> Option<(mpsc::Sender<Vec<(ConsoleId, u32)>>, mpsc::Receiver<Vec<(ConsoleId, Option<Record>)>>)> {
        let (request_tx, request_rx) = mpsc::channel::<Vec<(ConsoleId, u32)>>();
        let (result_tx, result_rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("cypress-harness-probe".into())
            .spawn(move || {
                let mut prober = Prober::new(roots());
                // Blocks without waking anyone until a request arrives; ends
                // when the window drops its sender.
                while let Ok(panes) = request_rx.recv() {
                    if result_tx.send(prober.probe(&panes)).is_err() {
                        break;
                    }
                }
            })
            .ok()?;
        Some((request_tx, result_rx))
    }

    /// The last probe, on the calling thread, when the window closes: what
    /// runs now is what is saved.
    pub(super) fn final_probe(&mut self, panes: Vec<(ConsoleId, Option<u32>)>) {
        self.worker = None;
        self.in_flight = false;
        let running: Vec<ConsoleId> = panes.iter().map(|(console, _)| *console).collect();
        let roots: Vec<(ConsoleId, u32)> = panes.iter().filter_map(|(console, pid)| Some((*console, (*pid)?))).collect();
        let results = if roots.is_empty() { Vec::new() } else { Prober::new((self.roots)()).probe(&roots) };
        self.apply(results, &running);
    }

    /// Type `record`'s resume command into `console`'s shell once it is ready.
    pub(super) fn queue_typed(&mut self, console: ConsoleId, record: &Record, now: Instant) {
        self.typed.insert(console, Typed { line: record.typed_line(), queued: now, drawn: None });
    }

    /// `console` was started with the harness resuming a saved session
    /// directly, in `folder`: if that process fails at once, the pane falls
    /// back to a plain terminal there (see `failed_direct`).
    pub(super) fn note_direct(&mut self, console: ConsoleId, folder: PathBuf, now: Instant) {
        self.direct.insert(console, (now, folder));
    }

    /// The direct resumes that failed (the harness exited with an error, or
    /// could not be waited for, within the window and not by the user's stop),
    /// as `(console, folder)`. Each is reported once; entries of panes that
    /// are gone, ended cleanly or outlived the window are dropped.
    pub(super) fn failed_direct(
        &mut self,
        panes: &HashMap<ConsoleId, super::Pane>,
        now: Instant,
    ) -> Vec<(ConsoleId, PathBuf)> {
        let mut failed = Vec::new();
        self.direct.retain(|console, (started, folder)| {
            let Some(pane) = panes.get(console) else { return false };
            if now.duration_since(*started) > DIRECT_FAIL_WINDOW {
                return false;
            }
            let Some(session) = pane.session.as_ref().and_then(|session| session.try_borrow().ok()) else {
                // Still the placeholder (the start is under way) or busy.
                return true;
            };
            if session.user_stop_requested {
                return false;
            }
            match &session.exit_status {
                None => !session.connection_closed || {
                    failed.push((*console, folder.clone()));
                    false
                },
                Some(Ok(status)) if status.success() => false,
                Some(_) => {
                    failed.push((*console, folder.clone()));
                    false
                }
            }
        });
        failed
    }

    /// Whether a direct resume is still being watched (the loop then checks
    /// each such pane when it wakes).
    pub(super) fn has_direct(&self) -> bool {
        !self.direct.is_empty()
    }

    /// Whether a typed resume still waits for some pane (the loop then checks
    /// each such pane's readiness).
    pub(super) fn has_typed(&self) -> bool {
        !self.typed.is_empty()
    }

    /// The bytes to type into `console` now, if its turn has come. `running`
    /// says whether the pane runs at all yet, `drawn` whether its shell has
    /// drawn something (its prompt).
    pub(super) fn typed_due(
        &mut self,
        console: ConsoleId,
        running: bool,
        drawn: bool,
        now: Instant,
    ) -> Option<Vec<u8>> {
        let typed = self.typed.get_mut(&console)?;
        if now.duration_since(typed.queued) > TYPE_GIVE_UP {
            self.typed.remove(&console);
            return None;
        }
        if !running {
            return None;
        }
        if drawn && typed.drawn.is_none() {
            typed.drawn = Some(now);
        }
        let ready = typed.drawn.is_some_and(|shown| now.duration_since(shown) >= TYPE_AFTER_PROMPT)
            || now.duration_since(typed.queued) >= TYPE_WITHOUT_PROMPT;
        if !ready {
            return None;
        }
        let typed = self.typed.remove(&console)?;
        let mut bytes = typed.line.into_bytes();
        bytes.push(b'\r');
        Some(bytes)
    }
}

/// The running panes and the process each one started, for a probe.
pub(super) fn running_roots(panes: &HashMap<ConsoleId, super::Pane>) -> Vec<(ConsoleId, Option<u32>)> {
    panes
        .iter()
        .filter(|(_, pane)| pane.remote.is_none() && pane.is_running())
        .map(|(id, pane)| {
            let pid = pane
                .session
                .as_ref()
                .and_then(|session| session.try_borrow().ok().and_then(|session| session.shell_process_id()));
            (*id, pid)
        })
        .collect()
}

/// How often the loop is woken while a resume command waits for its prompt
/// (nothing else may wake it once the prompt is drawn).
const TYPED_WAKE: Duration = Duration::from_millis(150);

/// Type each waiting resume command whose pane is ready, and keep the loop
/// waking while one still waits.
pub(super) fn type_due(watch: &mut Watch, panes: &HashMap<ConsoleId, super::Pane>, now: Instant) {
    for console in watch.typed.keys().copied().collect::<Vec<_>>() {
        let session = panes.get(&console).filter(|pane| pane.remote.is_none() && pane.is_running()).and_then(|pane| pane.session.clone());
        let drawn = session
            .as_ref()
            .and_then(|session| session.try_borrow().ok().map(|session| session.has_drawn()))
            .unwrap_or(false);
        if let Some(bytes) = watch.typed_due(console, session.is_some(), drawn, now) {
            if let Some(session) = session {
                if let Ok(mut session) = session.try_borrow_mut() {
                    let _ = session.write(&bytes);
                }
            }
        }
    }
    if watch.has_typed() && !watch.typed_timer.replace(true) {
        let armed = watch.typed_timer.clone();
        fltk::app::add_timeout3(TYPED_WAKE.as_secs_f64(), move |_| {
            armed.set(false);
            fltk::app::awake();
        });
    }
}

/// Whether `program` is on the app's `PATH` (which every pane inherits).
pub(super) fn on_path(program: &str) -> bool {
    super::registration::harness::find_on_path(program, std::env::var_os("PATH").as_deref()).is_some()
}

/// How a restored pane with a record starts.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Plan {
    /// The project console's own harness is the recorded one: these
    /// arguments go after its program.
    Arguments(Vec<String>),
    /// The pane's shell starts as before and the command is typed into it.
    Typed,
    /// The program is not on `PATH`: the pane starts as before, and says so.
    Missing(String),
    /// The project console runs another harness directly, with no shell to
    /// type into: it starts as before.
    Unsuitable,
}

/// Decide how a restored pane resumes `record`. `project_kind` is the project
/// console's stored harness (`None` for a plain terminal); `on_path` says
/// whether a program can be found.
pub(super) fn plan(
    record: &Record,
    project_kind: Option<super::registration::harness::HarnessKind>,
    on_path: impl Fn(&str) -> bool,
) -> Plan {
    use super::registration::harness::HarnessKind;
    if project_kind.is_some() && project_kind == record.harness.project_kind() {
        return Plan::Arguments(record.arguments());
    }
    if project_kind.is_some_and(|kind| kind != HarnessKind::Shell) {
        return Plan::Unsuitable;
    }
    if !on_path(record.harness.program()) {
        return Plan::Missing(format!(
            "Could not resume {}: {} was not found on PATH",
            record.harness.label(),
            record.harness.program()
        ));
    }
    Plan::Typed
}

/// Records as saved beside the layout: `[[console index, record], ...]`,
/// tolerantly (a damaged pair, an index past `consoles` or a repeated index is
/// dropped, never the layout).
pub(super) fn decode_saved(value: &Value, consoles: usize) -> Vec<(usize, Record)> {
    let mut out: Vec<(usize, Record)> = Vec::new();
    for pair in value.as_array().into_iter().flatten().take(super::registration::MAX_SAVED_CONSOLES) {
        let Some(pair) = pair.as_array().filter(|pair| pair.len() == 2) else {
            continue;
        };
        let (Some(index), Some(record)) = (
            pair[0].as_u64().and_then(|index| usize::try_from(index).ok()),
            Record::decode(&pair[1]),
        ) else {
            continue;
        };
        if index < consoles && out.iter().all(|(seen, _)| *seen != index) {
            out.push((index, record));
        }
    }
    out.sort_by_key(|(index, _)| *index);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(pid: u32, ppid: u32, name: &str, argv: &[&str]) -> Process {
        Process {
            pid,
            ppid,
            name: name.into(),
            argv: argv.iter().map(|text| (*text).to_owned()).collect(),
            started_ms: Some(u64::from(pid) * 1000),
            start_stamp: Some(pid.to_string()),
            has_tty: Some(true),
        }
    }

    #[test]
    fn harnesses_are_told_by_executable_script_or_renamed_argv0() {
        let cases: &[(&str, &[&str], Option<Harness>)] = &[
            ("claude", &["claude"], Some(Harness::Claude)),
            ("claude", &["claude", "--resume", "x"], Some(Harness::Claude)),
            ("node", &["node", "/usr/lib/node_modules/@anthropic-ai/claude-code/cli.js"], Some(Harness::Claude)),
            ("node", &["claude"], Some(Harness::Claude)),
            ("opencode", &["opencode"], Some(Harness::OpenCode)),
            ("opencode.exe", &[], Some(Harness::OpenCode)),
            ("codex", &["codex", "resume", "--last"], Some(Harness::Codex)),
            ("node", &["node", "--no-warnings", "/opt/node/bin/prime-agent"], Some(Harness::Prime)),
            ("bash", &["/bin/bash", "/tmp/fake/codex"], Some(Harness::Codex)),
            // Not the interactive harness.
            ("opencode", &["opencode", "serve", "--service"], None),
            ("opencode", &["/x/opencode", "run", "hello"], None),
            ("claude", &["claude", "-p", "hi"], None),
            ("claude", &["claude", "mcp", "serve"], None),
            ("codex", &["codex", "exec", "x"], None),
            ("codex", &["codex", "mcp-server"], None),
            // Not a harness at all.
            ("node", &["node", "/srv/app/server.js"], None),
            ("bash", &["bash"], None),
            ("claudette", &["claudette"], None),
            ("vim", &["vim", "claude"], None),
        ];
        for (name, argv, expected) in cases {
            assert_eq!(classify(&process(10, 1, name, argv)), *expected, "{name} {argv:?}");
        }
        // A background helper without a terminal is never a pane's harness.
        let mut daemon = process(11, 1, "opencode", &["opencode"]);
        daemon.has_tty = Some(false);
        assert_eq!(classify(&daemon), None);
        daemon.has_tty = None;
        assert_eq!(classify(&daemon), Some(Harness::OpenCode));
    }

    #[test]
    fn the_harness_nearest_the_panes_shell_is_the_panes() {
        let processes = vec![
            process(100, 1, "bash", &["-bash"]),
            process(101, 100, "claude", &["claude"]),
            // Claude ran Codex through a tool: the pane is still Claude's.
            process(102, 101, "bash", &["bash", "-c", "codex"]),
            process(103, 102, "codex", &["codex"]),
            // Another pane's harness.
            process(200, 1, "bash", &["-bash"]),
            process(201, 200, "opencode", &["opencode"]),
        ];
        let (harness, found) = pane_harness(&processes, 100).unwrap();
        assert_eq!((harness, found.pid), (Harness::Claude, 101));
        assert_eq!(pane_harness(&processes, 200).unwrap().0, Harness::OpenCode);
        // A project console runs the harness itself: the root is the harness.
        assert_eq!(pane_harness(&processes, 101).unwrap().1.pid, 101);
        // A pane with only a shell has none.
        let shell = vec![process(300, 1, "bash", &["-bash"]), process(301, 300, "vim", &["vim"])];
        assert!(pane_harness(&shell, 300).is_none());
    }

    #[test]
    fn ids_that_could_be_options_or_carry_shell_syntax_are_refused() {
        for good in ["3f2c8d4e-1b2a-4c5d-9e8f-0a1b2c3d4e5f", "ses_f10b0416cffeCNYN8daZO8Boq0", "a", &"x".repeat(128)] {
            assert!(valid_id(good), "{good}");
        }
        for bad in ["", "-r", "--resume", "_x", "a b", "a;rm -rf ~", "$(id)", "a`b`", "a|b", "a\nb", "é", &"x".repeat(129), "a/b", "a'b", "a\"b"] {
            assert!(!valid_id(bad), "{bad:?}");
        }
        // A record never keeps an invalid id.
        assert_eq!(Record::new(Harness::Claude, Some("$(id)"), false).id(), None);
    }

    #[test]
    fn resume_commands_are_built_per_harness_from_fixed_words() {
        let id = "3f2c8d4e-1b2a-4c5d-9e8f-0a1b2c3d4e5f";
        let line = |harness, id, cont| Record::new(harness, id, cont).typed_line();
        assert_eq!(line(Harness::Claude, Some(id), false), format!("claude --resume {id}"));
        assert_eq!(line(Harness::OpenCode, Some("ses_abc"), false), "opencode --session ses_abc");
        assert_eq!(line(Harness::Codex, Some(id), false), format!("codex resume {id}"));
        assert_eq!(line(Harness::Prime, Some(id), false), format!("prime-agent --resume {id}"));
        assert_eq!(line(Harness::Claude, None, true), "claude --continue");
        assert_eq!(line(Harness::OpenCode, None, true), "opencode --continue");
        assert_eq!(line(Harness::Codex, None, true), "codex resume --last");
        assert_eq!(line(Harness::Prime, None, true), "prime-agent --continue");
        assert_eq!(line(Harness::Codex, None, false), "codex");
        // An id wins over continue; arguments are separate words.
        let record = Record::new(Harness::Claude, Some(id), true);
        assert_eq!(record.arguments(), ["--resume", id]);
        // Nothing but fixed names and the checked id ever reaches the line.
        let hostile = Record::new(Harness::Claude, Some("x; rm -rf ~"), false);
        assert_eq!(hostile.typed_line(), "claude");
    }

    #[test]
    fn a_project_console_of_the_same_harness_gets_arguments_others_get_typing() {
        use super::super::registration::harness::HarnessKind;
        let claude = Record::new(Harness::Claude, Some("abc"), false);
        assert_eq!(
            plan(&claude, Some(HarnessKind::ClaudeCode), |_| true),
            Plan::Arguments(vec!["--resume".into(), "abc".into()])
        );
        // A shell project console, or a plain terminal: typed into the shell.
        assert_eq!(plan(&claude, Some(HarnessKind::Shell), |_| true), Plan::Typed);
        assert_eq!(plan(&claude, None, |_| true), Plan::Typed);
        let codex = Record::new(Harness::Codex, Some("abc"), false);
        assert_eq!(plan(&codex, None, |_| true), Plan::Typed);
        assert_eq!(
            plan(&codex, Some(HarnessKind::Codex), |_| false),
            Plan::Arguments(vec!["resume".into(), "abc".into()])
        );
        // A project console that runs another harness has no shell to type
        // into: it starts as before.
        assert_eq!(plan(&codex, Some(HarnessKind::ClaudeCode), |_| true), Plan::Unsuitable);
        // Not installed any more: say so, start as before.
        match plan(&codex, None, |_| false) {
            Plan::Missing(text) => assert_eq!(text, "Could not resume Codex: codex was not found on PATH"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn records_round_trip_and_damaged_ones_are_dropped_one_by_one() {
        let records = [
            Record::new(Harness::Claude, Some("3f2c8d4e-1b2a-4c5d-9e8f-0a1b2c3d4e5f"), false),
            Record::new(Harness::OpenCode, None, true),
            Record::new(Harness::Codex, None, false),
            Record::new(Harness::Prime, Some("01a19c1d-c8f4-769f-b3b4-42f87e2afb47"), false),
        ];
        for record in &records {
            assert_eq!(Record::decode(&record.encode()).as_ref(), Some(record));
        }
        assert_eq!(records[1].encode(), json!({"harness": "opencode", "continue": true}));
        assert_eq!(records[2].encode(), json!({"harness": "codex"}));
        let saved = json!([
            [0, {"harness": "claude", "id": "abc"}],
            [1, {"harness": "vim"}],
            [2, {"harness": "claude", "id": "$(id)"}],
            [3, {"harness": "codex", "continue": "yes"}],
            [0, {"harness": "codex"}],
            [9, {"harness": "codex"}],
            "junk",
            [4],
            [4, {"harness": "prime", "id": null, "extra": 1}],
        ]);
        let decoded = decode_saved(&saved, 5);
        assert_eq!(
            decoded,
            [(0, Record::new(Harness::Claude, Some("abc"), false)), (4, Record::new(Harness::Prime, None, false))]
        );
        assert!(decode_saved(&json!("nope"), 5).is_empty());
        assert!(decode_saved(&Value::Null, 5).is_empty());
    }

    fn console(n: u64) -> ConsoleId {
        let mut layout = crate::pane_layout::Layout::default();
        let mut last = layout.open_first().unwrap();
        for _ in 0..n {
            last = layout.split(last, crate::pane_layout::Axis::Vertical).unwrap().0;
        }
        last
    }

    #[test]
    fn a_restored_record_waits_for_its_start_and_a_live_pane_follows_the_probe() {
        let mut watch = Watch::default();
        let (a, b) = (console(0), console(1));
        let claude = Record::new(Harness::Claude, Some("abc"), false);
        watch.restore(a, claude.clone());
        assert_eq!(watch.record(a), Some(&claude));
        assert!(!watch.take_changed());
        // Starting it hands the record over once; it is live from then on.
        assert_eq!(watch.take_saved(a), Some(claude.clone()));
        assert_eq!(watch.take_saved(a), None);
        assert_eq!(watch.record(a), None);
        assert!(watch.take_changed());
        // A failed start gives it back.
        watch.put_back(a, claude.clone());
        assert_eq!(watch.record(a), Some(&claude));
        // Live panes take what the probe saw; a stopped pane loses its record.
        let codex = Record::new(Harness::Codex, Some("def"), false);
        watch.apply(vec![(b, Some(codex.clone()))], &[b]);
        assert_eq!(watch.record(b), Some(&codex));
        assert!(watch.take_changed());
        watch.apply(Vec::new(), &[]);
        assert_eq!(watch.record(b), None);
        assert!(watch.take_changed());
        // The saved record of a stopped pane is untouched by probes.
        assert_eq!(watch.record(a), Some(&claude));
        // Nothing seen in a new pane is no change.
        watch.apply(vec![(console(2), None)], &[console(2)]);
        assert!(!watch.take_changed());
    }

    #[test]
    fn the_final_probe_saves_only_what_runs_now() {
        let mut watch = Watch { roots: Roots::default, ..Watch::default() };
        let (a, b) = (console(0), console(1));
        watch.apply(vec![(a, Some(Record::new(Harness::Claude, None, false)))], &[a]);
        watch.restore(b, Record::new(Harness::Codex, None, true));
        // This test process is no harness: the live pane ends with none, the
        // stopped one keeps its saved record.
        watch.final_probe(vec![(a, Some(std::process::id()))]);
        assert_eq!(watch.record(a), None);
        assert!(watch.record(b).is_some());
    }

    #[test]
    fn typing_waits_for_the_prompt_and_gives_up_eventually() {
        let mut watch = Watch::default();
        let a = console(0);
        let start = Instant::now();
        let record = Record::new(Harness::OpenCode, Some("ses_x"), false);
        watch.queue_typed(a, &record, start);
        assert!(watch.has_typed());
        // Not running yet, or the prompt only just appeared: wait.
        assert_eq!(watch.typed_due(a, false, false, start), None);
        assert_eq!(watch.typed_due(a, true, true, start), None);
        assert_eq!(watch.typed_due(a, true, true, start + Duration::from_millis(100)), None);
        assert_eq!(
            watch.typed_due(a, true, true, start + Duration::from_millis(400)),
            Some(b"opencode --session ses_x\r".to_vec())
        );
        assert!(!watch.has_typed());
        // No prompt at all: typed after a while anyway.
        watch.queue_typed(a, &record, start);
        assert!(watch.typed_due(a, true, false, start + TYPE_WITHOUT_PROMPT).is_some());
        // A pane that never runs is given up on.
        watch.queue_typed(a, &record, start);
        assert_eq!(watch.typed_due(a, false, false, start + TYPE_GIVE_UP + Duration::from_secs(1)), None);
        assert!(!watch.has_typed());
    }

    #[test]
    fn probing_this_test_process_finds_no_harness_and_costs_no_thread_until_asked() {
        let mut watch = Watch { roots: Roots::default, ..Watch::default() };
        let a = console(0);
        let now = Instant::now();
        // No running pane: no worker is started.
        watch.tick(now, Vec::new);
        assert!(watch.worker.is_none());
        watch.tick(now + PROBE_EVERY, || vec![(a, Some(std::process::id()))]);
        assert!(watch.in_flight);
        // Not due again before the interval, whatever the loop does.
        let deadline = Instant::now() + Duration::from_secs(10);
        while watch.in_flight && Instant::now() < deadline {
            watch.tick(now + PROBE_EVERY, || panic!("not due"));
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(!watch.in_flight);
        assert_eq!(watch.record(a), None);
    }
}
