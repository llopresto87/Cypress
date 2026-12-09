//! The processes running under a pane: its shell (or the program a project
//! console runs) and everything that shell started, sampled when asked and never
//! on a timer of its own.
//!
//! A sample walks down from the roots it is given: on Linux through the
//! kernel's list of each process's children, elsewhere (and on a Linux kernel
//! without that list) by reading every process's parent once. Names,
//! arguments, the start time and whether the process has a terminal are read
//! only for the processes under the roots. Nothing here reads a process's
//! memory, environment or open files.
//!
//! Linux reads `/proc/<pid>/stat`, `task/*/children`, `cmdline` and `exe`. macOS asks the kernel
//! through `proc_listallpids` and `proc_pidinfo(PROC_PIDTBSDINFO)`, with the
//! arguments from `sysctl(KERN_PROCARGS2)`. Windows takes a Toolhelp snapshot
//! (executable name and parent only: the arguments of another process are not
//! readable there without reading its memory, so a harness started through an
//! interpreter such as `node.exe` is not recognised) and the start time from
//! `GetProcessTimes`. Other systems report no processes.
use std::collections::{HashMap, HashSet};

/// One process as a sample sees it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Process {
    pub(crate) pid: u32,
    pub(crate) ppid: u32,
    /// The executable's file name (`claude`, `node`, `opencode.exe`), empty
    /// when it could not be read.
    pub(crate) name: String,
    /// The first few command-line arguments, `argv[0]` included, when the
    /// platform lets them be read.
    pub(crate) argv: Vec<String>,
    /// When the process started, in milliseconds since the Unix epoch.
    pub(crate) started_ms: Option<u64>,
    /// The platform's own start stamp (Linux: the `starttime` field of
    /// `/proc/<pid>/stat`), which a harness may also write beside its process
    /// id so a reused id can be told apart.
    pub(crate) start_stamp: Option<String>,
    /// Whether the process has a controlling terminal; `None` when unknown.
    pub(crate) has_tty: Option<bool>,
}

/// How many arguments a sample keeps for each process. A harness is told by its
/// executable or its first script argument; the subcommand right after decides
/// whether it is the interactive program.
// Windows reads no arguments (see the module comment).
#[cfg_attr(windows, allow(dead_code))]
pub(crate) const KEPT_ARGUMENTS: usize = 4;

/// The longest argument a sample keeps, in bytes.
#[cfg_attr(windows, allow(dead_code))]
const MAX_ARGUMENT_BYTES: usize = 512;

/// `pid -> parent` for every process, as one sample saw them.
pub(crate) type Parents = Vec<(u32, u32, Option<u64>)>;

/// The processes under `roots` (each root included), children only when they
/// started no earlier than their parent, so a parent id that was reused after
/// the real parent ended never adopts an older process.
pub(crate) fn under(parents: &Parents, roots: &[u32]) -> HashSet<u32> {
    let mut children: HashMap<u32, Vec<(u32, Option<u64>)>> = HashMap::new();
    let mut started: HashMap<u32, Option<u64>> = HashMap::new();
    for &(pid, ppid, start) in parents {
        started.insert(pid, start);
        if pid != ppid {
            children.entry(ppid).or_default().push((pid, start));
        }
    }
    let mut found = HashSet::new();
    let mut pending: Vec<u32> = roots
        .iter()
        .copied()
        .filter(|root| started.contains_key(root))
        .collect();
    while let Some(pid) = pending.pop() {
        if !found.insert(pid) {
            continue;
        }
        let parent_start = started.get(&pid).copied().flatten();
        for &(child, child_start) in children.get(&pid).into_iter().flatten() {
            let older = matches!((parent_start, child_start), (Some(parent), Some(child)) if child + 1_000 < parent);
            if !older {
                pending.push(child);
            }
        }
    }
    found
}

/// How many generations `pid` is below `root` (0 for the root itself), along
/// the parent links of `processes`.
pub(crate) fn depth(processes: &[Process], root: u32, pid: u32) -> Option<usize> {
    let parent: HashMap<u32, u32> = processes.iter().map(|process| (process.pid, process.ppid)).collect();
    let mut current = pid;
    for generation in 0..=processes.len() {
        if current == root {
            return Some(generation);
        }
        current = *parent.get(&current)?;
    }
    None
}

/// The last path component of `text`, with either separator.
pub(crate) fn base_name(text: &str) -> &str {
    text.rsplit(['/', '\\']).next().unwrap_or(text)
}

#[cfg_attr(windows, allow(dead_code))]
fn keep_argument(text: &str) -> String {
    let mut end = text.len().min(MAX_ARGUMENT_BYTES);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

/// A sample of the processes under `roots`, each root included. Empty on a
/// system the probe does not know, and whenever the process table cannot be
/// read.
pub(crate) fn sample(roots: &[u32]) -> Vec<Process> {
    if roots.is_empty() {
        return Vec::new();
    }
    platform::sample(roots)
}

/// Every process of the system with only what pairing needs (id, parent,
/// name, arguments, start time, terminal), for the harnesses that are matched
/// across all the processes in one folder. Bounded by `limit` named processes.
pub(crate) fn named(names: &[&str], limit: usize) -> Vec<Process> {
    platform::named(names, limit)
}

#[cfg(target_os = "linux")]
mod platform {
    use super::{keep_argument, under, Parents, Process, KEPT_ARGUMENTS};
    use std::fs;

    /// What `/proc/<pid>/stat` tells: parent, start ticks and terminal.
    #[derive(Debug, PartialEq, Eq)]
    pub(super) struct Stat {
        pub(super) comm: String,
        pub(super) ppid: u32,
        pub(super) tty: bool,
        pub(super) start_ticks: u64,
    }

    /// Parse one `stat` line. The command name sits in parentheses and may
    /// itself hold spaces and parentheses, so the fields are counted from the
    /// last `)`.
    pub(super) fn parse_stat(line: &str) -> Option<Stat> {
        let open = line.find('(')?;
        let close = line.rfind(')')?;
        let comm = line.get(open + 1..close)?.to_owned();
        let fields: Vec<&str> = line.get(close + 1..)?.split_whitespace().collect();
        // Field 3 (state) is fields[0]; field n is fields[n - 3].
        Some(Stat {
            comm,
            ppid: fields.get(1)?.parse().ok()?,
            tty: fields.get(4)?.parse::<i64>().ok()? != 0,
            start_ticks: fields.get(19)?.parse().ok()?,
        })
    }

    fn boot_ms() -> Option<u64> {
        let stat = fs::read_to_string("/proc/stat").ok()?;
        let seconds: u64 = stat
            .lines()
            .find_map(|line| line.strip_prefix("btime "))?
            .trim()
            .parse()
            .ok()?;
        Some(seconds * 1000)
    }

    fn ticks_per_second() -> u64 {
        // SAFETY: sysconf reads a constant of the running system.
        let ticks = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
        u64::try_from(ticks).ok().filter(|ticks| *ticks > 0).unwrap_or(100)
    }

    fn all_stats() -> Vec<(u32, Stat)> {
        let Ok(entries) = fs::read_dir("/proc") else {
            return Vec::new();
        };
        entries
            .flatten()
            .filter_map(|entry| {
                let pid: u32 = entry.file_name().to_str()?.parse().ok()?;
                let line = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
                Some((pid, parse_stat(&line)?))
            })
            .collect()
    }

    fn describe(pid: u32, stat: &Stat, boot: Option<u64>, ticks: u64) -> Process {
        let argv: Vec<String> = fs::read(format!("/proc/{pid}/cmdline"))
            .map(|bytes| {
                bytes
                    .split(|byte| *byte == 0)
                    .filter(|part| !part.is_empty())
                    .take(KEPT_ARGUMENTS)
                    .map(|part| keep_argument(&String::from_utf8_lossy(part)))
                    .collect()
            })
            .unwrap_or_default();
        // The executable's own name; `comm` (cut at 15 bytes, and renamed by
        // programs that set their title) only when the link cannot be read.
        let name = fs::read_link(format!("/proc/{pid}/exe"))
            .ok()
            .and_then(|path| path.file_name().map(|name| name.to_string_lossy().into_owned()))
            .map(|name| name.trim_end_matches(" (deleted)").to_owned())
            .unwrap_or_else(|| stat.comm.clone());
        Process {
            pid,
            ppid: stat.ppid,
            name,
            argv,
            started_ms: boot.map(|boot| boot + stat.start_ticks * 1000 / ticks),
            start_stamp: Some(stat.start_ticks.to_string()),
            has_tty: Some(stat.tty),
        }
    }

    /// The direct children of `pid`, from `/proc/<pid>/task/<tid>/children`
    /// (one file per thread). `None` when the kernel does not offer the file.
    fn children(pid: u32) -> Option<Vec<u32>> {
        let mut out = Vec::new();
        let mut any = false;
        for task in fs::read_dir(format!("/proc/{pid}/task")).ok()?.flatten() {
            let Ok(text) = fs::read_to_string(task.path().join("children")) else {
                continue;
            };
            any = true;
            out.extend(text.split_whitespace().filter_map(|child| child.parse::<u32>().ok()));
        }
        any.then_some(out)
    }

    /// The most processes one sample describes.
    const MAX_UNDER: usize = 4096;

    pub(super) fn sample(roots: &[u32]) -> Vec<Process> {
        let boot = boot_ms();
        let ticks = ticks_per_second();
        // Only the panes' own trees are read where the kernel lists children;
        // otherwise every process's parent is read once to find them.
        let mut stats: Vec<(u32, Stat)> = Vec::new();
        let mut pending: Vec<u32> = roots.to_vec();
        let mut seen = std::collections::HashSet::new();
        let mut walked = true;
        while let Some(pid) = pending.pop() {
            if !seen.insert(pid) || seen.len() > MAX_UNDER {
                continue;
            }
            let Some(stat) = fs::read_to_string(format!("/proc/{pid}/stat")).ok().and_then(|line| parse_stat(&line)) else {
                continue;
            };
            match children(pid) {
                Some(children) => pending.extend(children),
                None => {
                    walked = false;
                    break;
                }
            }
            stats.push((pid, stat));
        }
        if !walked {
            stats = all_stats();
        }
        let parents: Parents = stats
            .iter()
            .map(|(pid, stat)| (*pid, stat.ppid, Some(stat.start_ticks * 1000 / ticks)))
            .collect();
        let wanted = under(&parents, roots);
        stats
            .iter()
            .filter(|(pid, _)| wanted.contains(pid))
            .map(|(pid, stat)| describe(*pid, stat, boot, ticks))
            .collect()
    }

    pub(super) fn named(names: &[&str], limit: usize) -> Vec<Process> {
        let boot = boot_ms();
        let ticks = ticks_per_second();
        all_stats()
            .iter()
            .filter(|(_, stat)| {
                // `comm` is the first 15 bytes of the name a program runs
                // under; an interpreter (`node`) is described in full below.
                names.iter().any(|name| name.starts_with(&stat.comm) || stat.comm == *name)
                    || matches!(stat.comm.as_str(), "node" | "bun" | "MainThread")
            })
            .map(|(pid, stat)| describe(*pid, stat, boot, ticks))
            .take(limit)
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_stat_line_is_read_from_the_last_parenthesis() {
            let line = "4242 (a (weird) name) S 17 4242 4242 34816 4242 4194560 1 0 0 0 0 0 0 0 20 0 1 0 889336 1000 10 0";
            let stat = parse_stat(line).expect("parsed");
            assert_eq!(stat.comm, "a (weird) name");
            assert_eq!(stat.ppid, 17);
            assert!(stat.tty);
            assert_eq!(stat.start_ticks, 889336);
            // No terminal: tty_nr is 0.
            let daemon = "9 (opencode) S 1 9 9 0 -1 4194560 1 0 0 0 0 0 0 0 20 0 1 0 77 1000 10 0";
            assert!(!parse_stat(daemon).unwrap().tty);
            assert_eq!(parse_stat("garbage"), None);
            assert_eq!(parse_stat("1 (x) S"), None);
        }

        #[test]
        fn a_child_of_this_test_is_found_under_it_with_its_arguments() {
            let mut child = std::process::Command::new("sleep")
                .arg("30")
                .spawn()
                .expect("sleep starts");
            let me = std::process::id();
            let found = super::super::sample(&[me]);
            let _ = child.kill();
            let _ = child.wait();
            let sleep = found
                .iter()
                .find(|process| process.pid == child.id())
                .expect("the child is under this process");
            assert_eq!(sleep.ppid, me);
            // The executable's name, unless a multi-call binary provides sleep.
            assert!(sleep.name == "sleep" || sleep.argv[0].ends_with("sleep"), "{sleep:?}");
            assert_eq!(sleep.argv.get(1).map(String::as_str), Some("30"));
            assert!(sleep.started_ms.is_some() && sleep.start_stamp.is_some());
            assert!(found.iter().any(|process| process.pid == me));
            // Processes outside the tree are not described.
            assert!(found.iter().all(|process| process.pid != 1));
        }
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::{keep_argument, under, Parents, Process, KEPT_ARGUMENTS};

    fn all_pids() -> Vec<libc::pid_t> {
        // SAFETY: a null buffer asks for the count only.
        let count = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
        if count <= 0 {
            return Vec::new();
        }
        let mut pids: Vec<libc::pid_t> = vec![0; count as usize + 64];
        let bytes = (pids.len() * std::mem::size_of::<libc::pid_t>()) as libc::c_int;
        // SAFETY: the buffer holds `bytes` bytes of pid_t storage.
        let written = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), bytes) };
        if written <= 0 {
            return Vec::new();
        }
        pids.truncate(written as usize);
        pids.retain(|pid| *pid > 0);
        pids
    }

    fn bsd_info(pid: libc::pid_t) -> Option<libc::proc_bsdinfo> {
        // SAFETY: `info` is plain data the kernel fills; the size passed is its own.
        let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
        let size = std::mem::size_of::<libc::proc_bsdinfo>() as libc::c_int;
        let written = unsafe {
            libc::proc_pidinfo(
                pid,
                libc::PROC_PIDTBSDINFO,
                0,
                (&mut info as *mut libc::proc_bsdinfo).cast(),
                size,
            )
        };
        (written == size).then_some(info)
    }

    fn arguments(pid: libc::pid_t) -> Vec<String> {
        let mut mib = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
        let mut size: libc::size_t = 0;
        // SAFETY: a null buffer asks for the size only.
        let asked = unsafe {
            libc::sysctl(mib.as_mut_ptr(), 3, std::ptr::null_mut(), &mut size, std::ptr::null_mut(), 0)
        };
        if asked != 0 || size == 0 || size > 1 << 20 {
            return Vec::new();
        }
        let mut buffer = vec![0u8; size];
        // SAFETY: the buffer holds `size` bytes.
        let read = unsafe {
            libc::sysctl(
                mib.as_mut_ptr(),
                3,
                buffer.as_mut_ptr().cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if read != 0 || size < 4 {
            return Vec::new();
        }
        buffer.truncate(size);
        // argc, the executable path, padding NULs, then argv.
        let argc = i32::from_ne_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]).max(0) as usize;
        let mut rest = &buffer[4..];
        let Some(end) = rest.iter().position(|byte| *byte == 0) else {
            return Vec::new();
        };
        rest = &rest[end..];
        let start = rest.iter().position(|byte| *byte != 0).unwrap_or(rest.len());
        rest[start..]
            .split(|byte| *byte == 0)
            .take(argc.min(KEPT_ARGUMENTS))
            .map(|part| keep_argument(&String::from_utf8_lossy(part)))
            .collect()
    }

    fn executable_name(pid: libc::pid_t, info: &libc::proc_bsdinfo) -> String {
        let mut path = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
        // SAFETY: the buffer holds PROC_PIDPATHINFO_MAXSIZE bytes.
        let written = unsafe { libc::proc_pidpath(pid, path.as_mut_ptr().cast(), path.len() as u32) };
        if written > 0 {
            path.truncate(written as usize);
            let text = String::from_utf8_lossy(&path).into_owned();
            return super::base_name(&text).to_owned();
        }
        let name: Vec<u8> = info
            .pbi_name
            .iter()
            .take_while(|byte| **byte != 0)
            .map(|byte| *byte as u8)
            .collect();
        String::from_utf8_lossy(&name).into_owned()
    }

    fn started_ms(info: &libc::proc_bsdinfo) -> u64 {
        info.pbi_start_tvsec * 1000 + info.pbi_start_tvusec / 1000
    }

    fn describe(pid: libc::pid_t, info: &libc::proc_bsdinfo) -> Process {
        Process {
            pid: pid as u32,
            ppid: info.pbi_ppid,
            name: executable_name(pid, info),
            argv: arguments(pid),
            started_ms: Some(started_ms(info)),
            start_stamp: Some(format!("{}.{}", info.pbi_start_tvsec, info.pbi_start_tvusec)),
            // e_tdev is the controlling terminal's device, or NODEV (-1).
            has_tty: Some(info.e_tdev != u32::MAX && info.e_tdev != 0),
        }
    }

    pub(super) fn sample(roots: &[u32]) -> Vec<Process> {
        let infos: Vec<(libc::pid_t, libc::proc_bsdinfo)> = all_pids()
            .into_iter()
            .filter_map(|pid| Some((pid, bsd_info(pid)?)))
            .collect();
        let parents: Parents = infos
            .iter()
            .map(|(pid, info)| (*pid as u32, info.pbi_ppid, Some(started_ms(info))))
            .collect();
        let wanted = under(&parents, roots);
        infos
            .iter()
            .filter(|(pid, _)| wanted.contains(&(*pid as u32)))
            .map(|(pid, info)| describe(*pid, info))
            .collect()
    }

    pub(super) fn named(names: &[&str], limit: usize) -> Vec<Process> {
        all_pids()
            .into_iter()
            .filter_map(|pid| Some((pid, bsd_info(pid)?)))
            .map(|(pid, info)| describe(pid, &info))
            .filter(|process| {
                names.iter().any(|name| process.name == *name)
                    || matches!(process.name.as_str(), "node" | "bun")
            })
            .take(limit)
            .collect()
    }
}

#[cfg(windows)]
mod platform {
    use super::{under, Parents, Process};
    use windows_sys::Win32::{
        Foundation::{CloseHandle, FILETIME, INVALID_HANDLE_VALUE},
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
                TH32CS_SNAPPROCESS,
            },
            Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
        },
    };

    fn entries() -> Vec<(u32, u32, String)> {
        let mut out = Vec::new();
        // SAFETY: the snapshot handle is closed below; each entry is plain data
        // whose size field is set before the first call.
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snapshot == INVALID_HANDLE_VALUE {
                return out;
            }
            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            let mut more = Process32FirstW(snapshot, &mut entry) != 0;
            while more {
                let length = entry.szExeFile.iter().position(|unit| *unit == 0).unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..length]);
                out.push((entry.th32ProcessID, entry.th32ParentProcessID, name));
                more = Process32NextW(snapshot, &mut entry) != 0;
            }
            CloseHandle(snapshot);
        }
        out
    }

    /// Milliseconds since the Unix epoch the process was created, when it may
    /// be asked.
    fn started_ms(pid: u32) -> Option<u64> {
        // SAFETY: the handle is closed before returning; FILETIME is plain data.
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle.is_null() {
                return None;
            }
            let mut created: FILETIME = std::mem::zeroed();
            let mut exited: FILETIME = std::mem::zeroed();
            let mut kernel: FILETIME = std::mem::zeroed();
            let mut user: FILETIME = std::mem::zeroed();
            let ok = GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user) != 0;
            CloseHandle(handle);
            if !ok {
                return None;
            }
            let ticks = (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime);
            // 100 ns ticks since 1601-01-01.
            ticks.checked_sub(116_444_736_000_000_000).map(|ticks| ticks / 10_000)
        }
    }

    fn describe(pid: u32, ppid: u32, name: &str, started: Option<u64>) -> Process {
        Process {
            pid,
            ppid,
            name: name.to_owned(),
            argv: Vec::new(),
            started_ms: started,
            start_stamp: started.map(|ms| ms.to_string()),
            has_tty: None,
        }
    }

    pub(super) fn sample(roots: &[u32]) -> Vec<Process> {
        let all = entries();
        // A start time for every process would open each one; the tree is
        // walked first and the guard against a reused parent id uses the
        // times of the processes under the roots only.
        let parents: Parents = all.iter().map(|(pid, ppid, _)| (*pid, *ppid, None)).collect();
        let wanted = under(&parents, roots);
        let described: Vec<(u32, u32, &str, Option<u64>)> = all
            .iter()
            .filter(|(pid, _, _)| wanted.contains(pid))
            .map(|(pid, ppid, name)| (*pid, *ppid, name.as_str(), started_ms(*pid)))
            .collect();
        let timed: Parents = described.iter().map(|(pid, ppid, _, start)| (*pid, *ppid, *start)).collect();
        let kept = under(&timed, roots);
        described
            .into_iter()
            .filter(|(pid, ..)| kept.contains(pid))
            .map(|(pid, ppid, name, start)| describe(pid, ppid, name, start))
            .collect()
    }

    pub(super) fn named(names: &[&str], limit: usize) -> Vec<Process> {
        entries()
            .into_iter()
            .filter(|(_, _, name)| {
                let stem = name.strip_suffix(".exe").unwrap_or(name);
                names.iter().any(|wanted| stem.eq_ignore_ascii_case(wanted))
            })
            .take(limit)
            .map(|(pid, ppid, name)| describe(pid, ppid, &name, started_ms(pid)))
            .collect()
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod platform {
    use super::Process;

    pub(super) fn sample(_roots: &[u32]) -> Vec<Process> {
        Vec::new()
    }

    pub(super) fn named(_names: &[&str], _limit: usize) -> Vec<Process> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tree_under_a_root_follows_parents_and_skips_strangers() {
        // 10 is the pane's shell; 11 its child; 12 a grandchild; 20 belongs to
        // another pane; 13 claims 10 as parent but is older (a reused id).
        let parents: Parents = vec![
            (1, 0, Some(0)),
            (10, 1, Some(1_000_000)),
            (11, 10, Some(1_000_500)),
            (12, 11, Some(1_001_000)),
            (20, 1, Some(1_000_100)),
            (21, 20, Some(1_000_200)),
            (13, 10, Some(10)),
        ];
        let found = under(&parents, &[10]);
        let mut found: Vec<u32> = found.into_iter().collect();
        found.sort_unstable();
        assert_eq!(found, [10, 11, 12]);
        // A root that is gone finds nothing; several roots find both trees.
        assert!(under(&parents, &[99]).is_empty());
        assert_eq!(under(&parents, &[10, 20]).len(), 5);
        // Unknown start times never exclude a child.
        let untimed: Parents = vec![(10, 1, None), (11, 10, None)];
        assert_eq!(under(&untimed, &[10]).len(), 2);
    }

    #[test]
    fn depth_counts_generations_from_the_root() {
        let process = |pid, ppid| Process { pid, ppid, ..Process::default() };
        let processes = [process(10, 1), process(11, 10), process(12, 11)];
        assert_eq!(depth(&processes, 10, 10), Some(0));
        assert_eq!(depth(&processes, 10, 12), Some(2));
        assert_eq!(depth(&processes, 11, 10), None);
        // A loop in damaged data ends.
        let looped = [process(5, 6), process(6, 5)];
        assert_eq!(depth(&looped, 1, 5), None);
    }

    #[test]
    fn base_names_take_either_separator_and_arguments_are_capped() {
        assert_eq!(base_name("/usr/lib/node_modules/x/cli.js"), "cli.js");
        assert_eq!(base_name(r"C:\tools\codex.exe"), "codex.exe");
        assert_eq!(base_name("claude"), "claude");
        let long = "é".repeat(600);
        let kept = keep_argument(&long);
        assert!(kept.len() <= MAX_ARGUMENT_BYTES && kept.chars().all(|ch| ch == 'é'));
    }

    #[test]
    fn nothing_is_sampled_without_a_root() {
        assert!(sample(&[]).is_empty());
    }
}
