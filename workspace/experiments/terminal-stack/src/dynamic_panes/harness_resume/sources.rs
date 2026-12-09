//! Where each harness says which session a running process has, read for ids
//! only. Every reader tolerates a missing, damaged or changed file by
//! answering "no id"; none reads a conversation.
//!
//! The most exact source is used for each harness:
//!
//! Claude Code writes `<config>/sessions/<pid>.json` for every interactive
//! process, with the process id, the session id and (on Linux) the process's
//! start ticks: an exact process-to-session map. The start ticks are compared so
//! a reused process id never borrows an old file.
//!
//! Prime Agent holds a lease per running process in
//! `~/.prime/agent/session-leases/<hash>.lock/owner.json`, with the process id,
//! its start (`proc:<ticks>` on Linux) and the session file it writes. Also
//! exact.
//!
//! Codex keeps its session file open while it runs: on Linux the open
//! descriptors of the process name the `rollout-*.jsonl` file, whose name ends
//! in the session id. Where that cannot be read (another system, or a Codex that
//! opens the file later), the session files of the process's folder are paired
//! with the Codex processes running there, by time.
//!
//! OpenCode's processes carry no session id at all, and its sessions live in
//! an SQLite database (`opencode.db`, table `session`): they are paired, by
//! time, with the OpenCode processes running in the same folder.
use super::sqlite;
use crate::process_probe::Process;
use serde_json::Value;
use std::{
    fs,
    io::{self, BufRead, Read},
    path::{Path, PathBuf},
};

/// The largest metadata file read whole (a pid file, a lease).
const MAX_SMALL_FILE: u64 = 64 * 1024;
/// The longest first line of a Codex session file that is read.
const MAX_FIRST_LINE: u64 = 1 << 20;
/// How early a session may be stamped before its process's own start time
/// and still belong to it (clocks and stamps are not taken at one instant).
pub(super) const SLACK_MS: u64 = 2_000;

fn read_small(path: &Path) -> Option<Value> {
    let file = fs::File::open(path).ok()?;
    if file.metadata().ok()?.len() > MAX_SMALL_FILE {
        return None;
    }
    let mut text = String::new();
    file.take(MAX_SMALL_FILE).read_to_string(&mut text).ok()?;
    serde_json::from_str(&text).ok()
}

/// Whether a harness's own record of a process's start agrees with the
/// sample's. Compared only where both are the same kind of stamp (Linux start
/// ticks); elsewhere the process id alone has to do.
fn same_start(recorded: Option<&str>, process: &Process) -> bool {
    if !cfg!(target_os = "linux") {
        return true;
    }
    match (recorded, process.start_stamp.as_deref()) {
        (Some(recorded), Some(sampled)) => recorded == sampled,
        _ => true,
    }
}

/// Claude Code: `<sessions>/<pid>.json`.
pub(super) fn claude_session(sessions: &Path, process: &Process) -> Option<String> {
    let value = read_small(&sessions.join(format!("{}.json", process.pid)))?;
    if value["pid"].as_u64() != Some(u64::from(process.pid)) {
        return None;
    }
    let recorded = match &value["procStart"] {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    };
    if !same_start(recorded.as_deref(), process) {
        return None;
    }
    value["sessionId"].as_str().filter(|id| super::valid_id(id)).map(str::to_owned)
}

/// The most leases looked at, so a folder of stale ones costs little.
const MAX_LEASES: usize = 512;

/// Prime Agent: the lease whose owner is this process.
pub(super) fn prime_session(leases: &Path, process: &Process) -> Option<String> {
    for entry in fs::read_dir(leases).ok()?.flatten().take(MAX_LEASES) {
        let Some(value) = read_small(&entry.path().join("owner.json")) else {
            continue;
        };
        if value["pid"].as_u64() != Some(u64::from(process.pid)) {
            continue;
        }
        let recorded = value["processStartId"].as_str().and_then(|text| text.strip_prefix("proc:"));
        if !same_start(recorded, process) {
            continue;
        }
        // The session file's own name is the full id; the short active id only
        // when there is no path.
        let from_path = value["sessionPath"]
            .as_str()
            .map(Path::new)
            .and_then(|path| path.file_stem())
            .and_then(|stem| stem.to_str())
            .filter(|stem| super::valid_id(stem));
        let id = from_path.or_else(|| value["activeSessionId"].as_str().filter(|id| super::valid_id(id)));
        return id.map(str::to_owned);
    }
    None
}

/// The session id at the end of a Codex session file name,
/// `rollout-<date>T<time>-<uuid>.jsonl`.
pub(super) fn codex_id_from_name(name: &str) -> Option<String> {
    let stem = name.strip_prefix("rollout-")?.strip_suffix(".jsonl")?;
    let id = stem.get(stem.len().checked_sub(36)?..)?;
    let shaped = id.len() == 36
        && id.char_indices().all(|(index, ch)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                ch == '-'
            } else {
                ch.is_ascii_hexdigit()
            }
        });
    shaped.then(|| id.to_owned())
}

/// Codex on Linux: the session file the process holds open.
#[cfg(target_os = "linux")]
pub(super) fn codex_open_session(sessions: &Path, pid: u32) -> Option<String> {
    let entries = fs::read_dir(format!("/proc/{pid}/fd")).ok()?;
    entries.flatten().take(4096).find_map(|entry| {
        let target = fs::read_link(entry.path()).ok()?;
        if !target.starts_with(sessions) {
            return None;
        }
        codex_id_from_name(target.file_name()?.to_str()?)
    })
}

#[cfg(not(target_os = "linux"))]
pub(super) fn codex_open_session(_sessions: &Path, _pid: u32) -> Option<String> {
    None
}

/// What the first line of a Codex session file says about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CodexMeta {
    pub(super) id: String,
    pub(super) cwd: String,
    pub(super) created_ms: u64,
}

/// Parse the first line of a Codex session file (`session_meta`): only its id,
/// folder and timestamp are kept.
pub(super) fn codex_meta(line: &str) -> Option<CodexMeta> {
    let value: Value = serde_json::from_str(line).ok()?;
    if value["type"].as_str().is_some_and(|kind| kind != "session_meta") {
        return None;
    }
    let payload = &value["payload"];
    let id = payload["id"].as_str().filter(|id| super::valid_id(id))?.to_owned();
    let cwd = payload["cwd"].as_str()?.to_owned();
    let created_ms = payload["timestamp"]
        .as_str()
        .or(value["timestamp"].as_str())
        .and_then(rfc3339_ms)?;
    Some(CodexMeta { id, cwd, created_ms })
}

fn codex_first_line(path: &Path) -> Option<CodexMeta> {
    let file = fs::File::open(path).ok()?;
    let mut line = String::new();
    io::BufReader::new(file.take(MAX_FIRST_LINE)).read_line(&mut line).ok()?;
    codex_meta(line.trim_end())
}

/// A session that may belong to a process: its id, when it was created and
/// when it last changed, in milliseconds since the epoch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Candidate {
    pub(super) id: String,
    pub(super) created_ms: u64,
    pub(super) updated_ms: u64,
}

/// Codex session files in `folder` changed since `since_ms`. The dated
/// subfolders (`YYYY/MM/DD`) from the day before `since_ms` on are listed;
/// `cache` keeps each file's first line, which never changes.
pub(super) fn codex_candidates(
    sessions: &Path,
    folder: &str,
    since_ms: u64,
    cache: &mut std::collections::HashMap<PathBuf, Option<CodexMeta>>,
) -> io::Result<Vec<Candidate>> {
    let first_day = civil_date(since_ms.saturating_sub(86_400_000) / 1000);
    let mut found = Vec::new();
    let mut listed = 0usize;
    for (year_name, year_path) in dated(sessions, 4)? {
        if year_name.as_str() < first_day.0.as_str() {
            continue;
        }
        for (month_name, month_path) in dated(&year_path, 2)? {
            if (year_name.as_str(), month_name.as_str()) < (first_day.0.as_str(), first_day.1.as_str()) {
                continue;
            }
            for (day_name, day_path) in dated(&month_path, 2)? {
                let day = (year_name.as_str(), month_name.as_str(), day_name.as_str());
                if day < (first_day.0.as_str(), first_day.1.as_str(), first_day.2.as_str()) {
                    continue;
                }
                for entry in fs::read_dir(&day_path)?.flatten() {
                    listed += 1;
                    if listed > 20_000 {
                        return Err(io::Error::other("too many session files"));
                    }
                    let path = entry.path();
                    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                        continue;
                    };
                    if codex_id_from_name(name).is_none() {
                        continue;
                    }
                    let Some(updated_ms) = entry
                        .metadata()
                        .ok()
                        .and_then(|metadata| metadata.modified().ok())
                        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|elapsed| elapsed.as_millis() as u64)
                    else {
                        continue;
                    };
                    if updated_ms + SLACK_MS < since_ms {
                        continue;
                    }
                    if cache.len() > 4096 {
                        cache.clear();
                    }
                    let meta = cache.entry(path.clone()).or_insert_with(|| codex_first_line(&path));
                    if let Some(meta) = meta.as_ref().filter(|meta| meta.cwd == folder) {
                        found.push(Candidate {
                            id: meta.id.clone(),
                            created_ms: meta.created_ms,
                            updated_ms,
                        });
                    }
                }
            }
        }
    }
    Ok(found)
}

/// The subfolders of `path` whose names are `digits` decimal digits.
fn dated(path: &Path, digits: usize) -> io::Result<Vec<(String, PathBuf)>> {
    let mut out = Vec::new();
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(out),
        Err(error) => return Err(error),
    };
    for entry in entries.flatten() {
        if let Some(name) = entry.file_name().to_str() {
            if name.len() == digits && name.bytes().all(|byte| byte.is_ascii_digit()) {
                out.push((name.to_owned(), entry.path()));
            }
        }
    }
    Ok(out)
}

/// The UTC calendar date of `seconds` since the epoch, as zero-padded
/// (year, month, day) text.
fn civil_date(seconds: u64) -> (String, String, String) {
    // Howard Hinnant's days-to-civil algorithm.
    let days = (seconds / 86_400) as i64 + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let mp = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (format!("{year:04}"), format!("{month:02}"), format!("{day:02}"))
}

/// Days since the epoch of a civil date (the inverse of `civil_date`).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * mp + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// `2026-12-07T18:22:35.293Z` (UTC, optional fraction) in milliseconds since
/// the epoch. Offsets other than `Z` are not used by the harnesses and are
/// refused.
pub(super) fn rfc3339_ms(text: &str) -> Option<u64> {
    let text = text.strip_suffix('Z')?;
    let (date, time) = text.split_once('T')?;
    let mut date_parts = date.split('-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: i64 = date_parts.next()?.parse().ok()?;
    let day: i64 = date_parts.next()?.parse().ok()?;
    let (clock, fraction) = time.split_once('.').unwrap_or((time, ""));
    let mut clock_parts = clock.split(':');
    let hour: i64 = clock_parts.next()?.parse().ok()?;
    let minute: i64 = clock_parts.next()?.parse().ok()?;
    let second: i64 = clock_parts.next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let millis: i64 = if fraction.is_empty() {
        0
    } else {
        let digits: String = fraction.chars().take(3).collect();
        if !digits.chars().all(|ch| ch.is_ascii_digit()) {
            return None;
        }
        format!("{digits:0<3}").parse().ok()?
    };
    let seconds = days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second;
    u64::try_from(seconds * 1000 + millis).ok()
}

/// OpenCode: the top-level sessions of `folder`.
pub(super) fn opencode_candidates(rows: &[OpenCodeRow], folder: &str) -> Vec<Candidate> {
    rows.iter()
        .filter(|row| row.top_level && row.directory == folder)
        .map(|row| Candidate {
            id: row.id.clone(),
            created_ms: row.created_ms,
            updated_ms: row.updated_ms,
        })
        .collect()
}

/// One row of OpenCode's `session` table, the columns pairing needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OpenCodeRow {
    pub(super) id: String,
    pub(super) top_level: bool,
    pub(super) directory: String,
    pub(super) created_ms: u64,
    pub(super) updated_ms: u64,
}

/// Read OpenCode's sessions from its database (and write-ahead log).
pub(super) fn opencode_rows(db: &Path) -> io::Result<Vec<OpenCodeRow>> {
    let rows = sqlite::read_columns(
        db,
        "session",
        &["id", "parent_id", "directory", "time_created", "time_updated"],
        200_000,
    )?;
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            let id = row[0].text().filter(|id| super::valid_id(id))?.to_owned();
            Some(OpenCodeRow {
                id,
                top_level: matches!(row[1], sqlite::Value::Null),
                directory: row[2].text()?.to_owned(),
                created_ms: u64::try_from(row[3].integer()?).ok()?,
                updated_ms: u64::try_from(row[4].integer()?).ok()?,
            })
        })
        .collect())
}

/// What pairing decided for one process.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Pairing {
    /// This session is the process's.
    Id(String),
    /// The sessions could not be read, and the process is the only one of its
    /// harness in its folder: the harness's own "continue the latest session
    /// here" is the right session.
    Continue,
    /// No session of this process could be told apart (none yet, or the
    /// pairing is ambiguous): the harness starts fresh.
    Fresh,
}

/// Pair the process started at `starts[mine]` with one of `candidates`, given
/// every process of the same harness in the same folder (`starts`, in any
/// order). `None` candidates mean the sessions could not be read.
///
/// One process alone in its folder takes the session it was most recently
/// active in since it started (so a session it switched to also counts).
/// Several processes pair in start order, and only when each one's window
/// (from its start to the next process's start; the last runs on) holds
/// exactly one newly created session and no created session is left over;
/// anything else is ambiguous and nobody gets an id.
pub(super) fn pair(starts: &[u64], mine: usize, candidates: Option<&[Candidate]>) -> Pairing {
    let Some(candidates) = candidates else {
        return if starts.len() == 1 {
            Pairing::Continue
        } else {
            Pairing::Fresh
        };
    };
    let Some(&start) = starts.get(mine) else {
        return Pairing::Fresh;
    };
    if starts.len() == 1 {
        return candidates
            .iter()
            .filter(|candidate| candidate.updated_ms + SLACK_MS >= start)
            .max_by_key(|candidate| (candidate.updated_ms, candidate.created_ms))
            .map_or(Pairing::Fresh, |candidate| Pairing::Id(candidate.id.clone()));
    }
    let mut order: Vec<usize> = (0..starts.len()).collect();
    order.sort_by_key(|index| (starts[*index], *index));
    let first = starts[order[0]];
    let created: Vec<&Candidate> = candidates
        .iter()
        .filter(|candidate| candidate.created_ms + SLACK_MS >= first)
        .collect();
    let mut mine_id = None;
    let mut used = 0;
    for (position, index) in order.iter().enumerate() {
        let from = starts[*index];
        let to = order.get(position + 1).map(|next| starts[*next]);
        let inside: Vec<&&Candidate> = created
            .iter()
            .filter(|candidate| {
                candidate.created_ms + SLACK_MS >= from && to.is_none_or(|to| candidate.created_ms + SLACK_MS < to)
            })
            .collect();
        if inside.len() != 1 {
            return Pairing::Fresh;
        }
        used += 1;
        if *index == mine {
            mine_id = Some(inside[0].id.clone());
        }
    }
    if used != created.len() {
        return Pairing::Fresh;
    }
    mine_id.map_or(Pairing::Fresh, Pairing::Id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let mut random = [0u8; 8];
        crate::fsid::random_bytes(&mut random).expect("random bytes");
        let tag: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
        let path = std::env::temp_dir().join(format!("cypress-sources-{name}-{tag}"));
        fs::create_dir_all(&path).expect("scratch directory");
        path
    }

    fn process(pid: u32, stamp: &str) -> Process {
        Process {
            pid,
            start_stamp: Some(stamp.to_owned()),
            ..Process::default()
        }
    }

    #[test]
    fn a_claude_pid_file_names_the_session_of_that_process_only() {
        let dir = scratch("claude");
        let id = "3f2c8d4e-1b2a-4c5d-9e8f-0a1b2c3d4e5f";
        fs::write(
            dir.join("4242.json"),
            format!(r#"{{"pid":4242,"sessionId":"{id}","cwd":"/w","procStart":"889336","kind":"interactive"}}"#),
        )
        .unwrap();
        assert_eq!(claude_session(&dir, &process(4242, "889336")).as_deref(), Some(id));
        // Another process, or the same id reused by a later process: no id.
        assert_eq!(claude_session(&dir, &process(4343, "889336")), None);
        if cfg!(target_os = "linux") {
            assert_eq!(claude_session(&dir, &process(4242, "999999")), None);
        }
        // A file that names another pid, an id that could be an option, junk.
        fs::write(dir.join("5.json"), r#"{"pid":6,"sessionId":"abc"}"#).unwrap();
        assert_eq!(claude_session(&dir, &process(5, "1")), None);
        fs::write(dir.join("7.json"), r#"{"pid":7,"sessionId":"--dangerous"}"#).unwrap();
        assert_eq!(claude_session(&dir, &process(7, "1")), None);
        fs::write(dir.join("8.json"), "not json").unwrap();
        assert_eq!(claude_session(&dir, &process(8, "1")), None);
        // A numeric procStart is compared as text.
        fs::write(dir.join("9.json"), r#"{"pid":9,"sessionId":"abc","procStart":12}"#).unwrap();
        assert_eq!(claude_session(&dir, &process(9, "12")).as_deref(), Some("abc"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_prime_lease_names_the_session_file_of_its_owner() {
        let dir = scratch("prime");
        let lease = dir.join("aa11.lock");
        fs::create_dir_all(&lease).unwrap();
        fs::write(
            lease.join("owner.json"),
            r#"{"version":1,"token":"secret","pid":777,"processStartId":"proc:5150","activeSessionId":"01a19c1dc8f4","sessionPath":"/h/.prime/agent/sessions/01a19c1d-c8f4-769f-b3b4-42f87e2afb47.jsonl","createdAt":"2026-11-02T11:56:00.117Z"}"#,
        )
        .unwrap();
        assert_eq!(
            prime_session(&dir, &process(777, "5150")).as_deref(),
            Some("01a19c1d-c8f4-769f-b3b4-42f87e2afb47")
        );
        assert_eq!(prime_session(&dir, &process(778, "5150")), None);
        if cfg!(target_os = "linux") {
            assert_eq!(prime_session(&dir, &process(777, "1")), None);
        }
        // Without a path the short active id is used.
        let other = dir.join("bb22.lock");
        fs::create_dir_all(&other).unwrap();
        fs::write(other.join("owner.json"), r#"{"pid":900,"activeSessionId":"01a19c1dc8f4"}"#).unwrap();
        assert_eq!(prime_session(&dir, &process(900, "1")).as_deref(), Some("01a19c1dc8f4"));
        // A damaged lease is skipped, a missing folder is no id.
        fs::create_dir_all(dir.join("cc.lock")).unwrap();
        fs::write(dir.join("cc.lock").join("owner.json"), "{").unwrap();
        assert_eq!(prime_session(&dir.join("missing"), &process(777, "5150")), None);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn codex_ids_come_from_the_file_name_and_the_first_line_only() {
        assert_eq!(
            codex_id_from_name("rollout-2026-12-07T19-22-35-01a251be-4b1a-7cf3-b945-0da31753a472.jsonl").as_deref(),
            Some("01a251be-4b1a-7cf3-b945-0da31753a472")
        );
        assert_eq!(codex_id_from_name("rollout-short.jsonl"), None);
        assert_eq!(codex_id_from_name("notes-2026-01a251be-4b1a-7cf3-b945-0da31753a472.jsonl"), None);
        let line = r#"{"timestamp":"2026-12-07T18:22:52.466Z","type":"session_meta","payload":{"id":"01a251be-4b1a-7cf3-b945-0da31753a472","timestamp":"2026-12-07T18:22:35.293Z","cwd":"/work/alpha","base_instructions":{"text":"long"}}}"#;
        let meta = codex_meta(line).expect("meta");
        assert_eq!(meta.id, "01a251be-4b1a-7cf3-b945-0da31753a472");
        assert_eq!(meta.cwd, "/work/alpha");
        assert_eq!(meta.created_ms, rfc3339_ms("2026-12-07T18:22:35.293Z").unwrap());
        assert_eq!(codex_meta(r#"{"type":"response_item","payload":{}}"#), None);
        assert_eq!(codex_meta("{garbage"), None);
    }

    #[test]
    fn timestamps_and_dates_convert_both_ways() {
        assert_eq!(rfc3339_ms("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(rfc3339_ms("2026-12-07T18:22:35.293Z"), Some(1_796_667_755_293));
        assert_eq!(rfc3339_ms("2026-12-07T18:22:35.2Z"), Some(1_796_667_755_200));
        assert_eq!(rfc3339_ms("2026-12-07T18:22:35+01:00"), None);
        assert_eq!(rfc3339_ms("2026-13-07T18:22:35Z"), None);
        let date = civil_date(1_796_667_755);
        assert_eq!((date.0.as_str(), date.1.as_str(), date.2.as_str()), ("2026", "12", "07"));
        let leap = civil_date(951_782_400); // 2000-02-29
        assert_eq!((leap.0.as_str(), leap.1.as_str(), leap.2.as_str()), ("2000", "02", "29"));
    }

    #[test]
    fn codex_candidates_are_the_folders_recent_session_files() {
        let root = scratch("codex");
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        let (year, month, day) = civil_date(now_ms / 1000);
        let today = root.join(&year).join(&month).join(&day);
        fs::create_dir_all(&today).unwrap();
        let write = |id: &str, cwd: &str| {
            let name = format!("rollout-2026-12-07T19-22-35-{id}.jsonl");
            let stamp = "2026-12-07T18:22:35.293Z";
            fs::write(
                today.join(name),
                format!("{{\"type\":\"session_meta\",\"payload\":{{\"id\":\"{id}\",\"cwd\":\"{cwd}\",\"timestamp\":\"{stamp}\"}}}}\n{{\"type\":\"response_item\",\"payload\":\"private\"}}\n"),
            )
            .unwrap();
        };
        write("11111111-1111-4111-8111-111111111111", "/work/alpha");
        write("22222222-2222-4222-8222-222222222222", "/work/beta");
        fs::write(today.join("unrelated.txt"), "x").unwrap();
        let mut cache = std::collections::HashMap::new();
        let found = codex_candidates(&root, "/work/alpha", now_ms - 60_000, &mut cache).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "11111111-1111-4111-8111-111111111111");
        // Files last changed before the process started are not candidates.
        assert!(codex_candidates(&root, "/work/alpha", now_ms + 3_600_000, &mut cache)
            .unwrap()
            .is_empty());
        // No sessions folder at all is simply nothing.
        assert!(codex_candidates(&root.join("none"), "/w", 0, &mut cache).unwrap().is_empty());
        let _ = fs::remove_dir_all(root);
    }

    fn candidate(id: &str, created_ms: u64, updated_ms: u64) -> Candidate {
        Candidate { id: id.into(), created_ms, updated_ms }
    }

    #[test]
    fn one_process_takes_the_session_it_was_last_active_in() {
        let sessions = [
            candidate("old", 1_000, 2_000),
            candidate("new", 100_000, 150_000),
            candidate("switched", 5_000, 190_000),
        ];
        // Started at 90 s: "switched" was resumed in it and used last.
        assert_eq!(pair(&[90_000], 0, Some(&sessions)), Pairing::Id("switched".into()));
        // Nothing since its start: a fresh start, not somebody else's session.
        assert_eq!(pair(&[500_000], 0, Some(&sessions)), Pairing::Fresh);
        // Unreadable sessions: the harness's own "continue" for the only one.
        assert_eq!(pair(&[90_000], 0, None), Pairing::Continue);
        assert_eq!(pair(&[90_000, 95_000], 0, None), Pairing::Fresh);
    }

    #[test]
    fn several_processes_in_one_folder_pair_in_start_order_or_not_at_all() {
        // A started at 10 s, B at 20 s; A created a session at 12 s, B at 25 s.
        let clean = [candidate("a", 12_000, 30_000), candidate("b", 25_000, 26_000)];
        assert_eq!(pair(&[10_000, 20_000], 0, Some(&clean)), Pairing::Id("a".into()));
        assert_eq!(pair(&[10_000, 20_000], 1, Some(&clean)), Pairing::Id("b".into()));
        // The order of `starts` does not matter.
        assert_eq!(pair(&[20_000, 10_000], 0, Some(&clean)), Pairing::Id("b".into()));
        // An old session of the folder is ignored.
        let with_old = [candidate("old", 1_000, 40_000), candidate("a", 12_000, 30_000), candidate("b", 25_000, 26_000)];
        assert_eq!(pair(&[10_000, 20_000], 1, Some(&with_old)), Pairing::Id("b".into()));
        // Both sessions created after B started: either could be either's.
        let late = [candidate("x", 21_000, 22_000), candidate("y", 23_000, 24_000)];
        assert_eq!(pair(&[10_000, 20_000], 0, Some(&late)), Pairing::Fresh);
        assert_eq!(pair(&[10_000, 20_000], 1, Some(&late)), Pairing::Fresh);
        // One of the two has no session yet: nobody is told apart.
        let one = [candidate("a", 12_000, 30_000)];
        assert_eq!(pair(&[10_000, 20_000], 0, Some(&one)), Pairing::Fresh);
        // A third session left over (A made a second one): ambiguous.
        let extra = [candidate("a", 12_000, 30_000), candidate("b", 25_000, 26_000), candidate("c", 40_000, 41_000)];
        assert_eq!(pair(&[10_000, 20_000], 1, Some(&extra)), Pairing::Fresh);
        // Three in one folder, cleanly separated.
        let three = [candidate("a", 11_000, 1), candidate("b", 21_000, 1), candidate("c", 31_000, 1)];
        assert_eq!(pair(&[10_000, 20_000, 30_000], 2, Some(&three)), Pairing::Id("c".into()));
        assert_eq!(pair(&[10_000], 3, Some(&three)), Pairing::Fresh);
    }

    #[test]
    fn opencode_rows_keep_top_level_sessions_of_the_folder() {
        let rows = vec![
            OpenCodeRow { id: "ses_a".into(), top_level: true, directory: "/w".into(), created_ms: 1, updated_ms: 2 },
            OpenCodeRow { id: "ses_child".into(), top_level: false, directory: "/w".into(), created_ms: 3, updated_ms: 4 },
            OpenCodeRow { id: "ses_b".into(), top_level: true, directory: "/other".into(), created_ms: 5, updated_ms: 6 },
        ];
        let found = opencode_candidates(&rows, "/w");
        assert_eq!(found, [candidate("ses_a", 1, 2)]);
    }

    #[test]
    fn opencode_rows_read_from_the_database_fixture() {
        // The database and log of `sqlite`'s tests, built into the executable.
        let dir = scratch("opencode");
        let db = dir.join("opencode.db");
        fs::write(&db, include_bytes!("fixtures/opencode.db")).unwrap();
        fs::write(dir.join("opencode.db-wal"), include_bytes!("fixtures/opencode.db-wal")).unwrap();
        let rows = opencode_rows(&db).expect("rows");
        // 150 checkpointed rows and 5 more in the write-ahead log beside it.
        assert_eq!(rows.len(), 155);
        // Odd rows are in alpha: 75 of the first 150, and three of the log's.
        let alpha = opencode_candidates(&rows, "/work/alpha");
        assert_eq!(alpha.len(), 78);
        assert!(rows.iter().any(|row| row.id == "ses_0010" && !row.top_level));
        let _ = fs::remove_dir_all(dir);
    }
}
