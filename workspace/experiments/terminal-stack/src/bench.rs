//! Built-in stress benchmark.
//!
//! `cypress-workspace --bench <scenario> [--panes N] [--seconds T] [--json FILE]
//! [--target NAME] [--budget FILE] [--scrollback LINES]` opens the real window
//! with N shell-less panes (1, 2, 4, 6, 8 or 16 in a grid), starts a
//! deterministic workload in each one, measures for T seconds and prints a text
//! and JSON summary. The workloads are this same binary re-executed as
//! `--bench-child <kind> <seed>`, so no shell, Python or other tool is needed.
//! Everything here is inert unless `--bench` was given: the hooks in the
//! terminal paint and parse paths test one relaxed atomic.

use crate::pane_layout::Axis;
use std::cell::RefCell;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::time::{Duration, Instant};

pub(crate) const SCENARIOS: [&str; 19] = [
    "flood-ascii",
    "flood-sgr",
    "wide-text",
    "scroll",
    "alt-redraw",
    "links",
    "resize",
    "many-panes",
    "idle",
    "mixed",
    "stream",
    "memory",
    "typing",
    "trickle",
    "blink",
    "unfocused",
    "minimized",
    "minimized-stream",
    "inspector",
];
pub(crate) const PANE_COUNTS: [usize; 6] = [1, 2, 4, 6, 8, 16];
const PROBE_MARK: &[u8] = b"\x1b]777;cypress-bench-probe\x07";
const WARMUP: Duration = Duration::from_millis(1500);

static ENABLED: AtomicBool = AtomicBool::new(false);
static EXIT_CODE: AtomicI32 = AtomicI32::new(0);
/// Pixels a partial repaint left different from a full one at the end of the
/// run (see `dynamic_panes::repaint_check`); negative when not measured.
static REPAINT_MISMATCH: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(-1);

pub(crate) fn note_repaint_check(pixels: Option<usize>) {
    REPAINT_MISMATCH.store(pixels.map_or(-1, |p| p as i64), Ordering::Relaxed);
}

pub(crate) fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub(crate) fn exit_code() -> i32 {
    EXIT_CODE.load(Ordering::Relaxed)
}

#[derive(Clone, Debug)]
pub(crate) struct Options {
    pub scenario: String,
    pub panes: usize,
    pub seconds: f64,
    pub json: Option<PathBuf>,
    pub target: String,
    pub budget: Option<PathBuf>,
    pub scrollback: Option<u64>,
}

thread_local! {
    static OPTIONS: RefCell<Option<Options>> = const { RefCell::new(None) };
    static METRICS: RefCell<Metrics> = RefCell::new(Metrics::default());
}

pub(crate) fn scrollback_override() -> Option<u64> {
    OPTIONS.with(|options| options.borrow().as_ref().and_then(|o| o.scrollback))
}

/// The child workload for the next pane, or None outside the benchmark.
pub(crate) fn child_command() -> Option<portable_pty::CommandBuilder> {
    let kind = OPTIONS.with(|options| {
        options.borrow().as_ref().map(|o| {
            match o.scenario.as_str() {
                "many-panes" | "resize" => "flood-sgr".to_owned(),
                // Typing: a program at rest that echoes each probe key.
                "typing" | "inspector" => "idle".to_owned(),
                // A program at rest that asked for a blinking cursor.
                "unfocused" | "minimized" => "blink".to_owned(),
                "minimized-stream" => "stream".to_owned(),
                _ => o.scenario.clone(),
            }
        })
    })?;
    let seed = METRICS.with(|m| {
        let mut m = m.borrow_mut();
        m.spawned += 1;
        m.spawned
    });
    let exe = std::env::current_exe().ok()?;
    let mut command = portable_pty::CommandBuilder::new(exe);
    command.arg("--bench-child");
    command.arg(kind);
    command.arg(seed.to_string());
    // The memory scenario floods for the first 60 % of the measured window.
    if let Some(seconds) = OPTIONS.with(|o| o.borrow().as_ref().map(|o| o.seconds)) {
        command.env(
            "CYPRESS_BENCH_FLOOD_SECS",
            format!("{:.1}", seconds * 0.6 + 4.0 + WARMUP.as_secs_f64()),
        );
    }
    Some(command)
}

pub(crate) fn parse(args: impl Iterator<Item = std::ffi::OsString>) -> Result<Options, String> {
    let mut args = args.map(|a| a.to_string_lossy().into_owned());
    let usage = format!(
        "usage: --bench <{}> [--panes {:?}] [--seconds T] [--json FILE] [--target NAME] [--budget FILE] [--scrollback LINES]",
        SCENARIOS.join("|"),
        PANE_COUNTS
    );
    let scenario = args.next().ok_or_else(|| usage.clone())?;
    if !SCENARIOS.contains(&scenario.as_str()) {
        return Err(usage);
    }
    let mut options = Options {
        scenario,
        panes: 1,
        seconds: 10.0,
        json: None,
        target: "default".into(),
        budget: None,
        scrollback: None,
    };
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--panes" => {
                options.panes = value()?.parse().map_err(|_| usage.clone())?;
                if !PANE_COUNTS.contains(&options.panes) {
                    return Err(format!("--panes must be one of {PANE_COUNTS:?}"));
                }
            }
            "--seconds" => {
                options.seconds = value()?.parse().map_err(|_| usage.clone())?;
                if !(1.0..=3600.0).contains(&options.seconds) {
                    return Err("--seconds must be 1 to 3600".into());
                }
            }
            "--json" => options.json = Some(value()?.into()),
            "--target" => options.target = value()?,
            "--budget" => options.budget = Some(value()?.into()),
            "--scrollback" => {
                options.scrollback = Some(value()?.parse().map_err(|_| usage.clone())?)
            }
            _ => return Err(usage),
        }
    }
    Ok(options)
}

pub(crate) fn install(options: Options) {
    OPTIONS.with(|slot| *slot.borrow_mut() = Some(options));
    METRICS.with(|m| m.borrow_mut().process_start = Some(Instant::now()));
    ENABLED.store(true, Ordering::Relaxed);
}

// ---- metrics ---------------------------------------------------------------

#[derive(Default)]
struct Metrics {
    spawned: u64,
    process_start: Option<Instant>,
    first_paint_ms: Option<f64>,
    measuring: bool,
    paint_us: Vec<u32>,
    /// One whole pane draw each: header, grid and what is drawn over it.
    pane_paint_us: Vec<u32>,
    parse_us: Vec<u32>,
    chunks: u64,
    bytes: u64,
    redraws: u64,
    latency_us: Vec<u32>,
    probe_sent: Option<Instant>,
    probe_parsed: bool,
}

const CAP: usize = 500_000;

pub(crate) fn paint_begin() -> Option<Instant> {
    enabled().then(Instant::now)
}

pub(crate) fn paint_end(start: Option<Instant>) {
    let Some(start) = start else { return };
    let now = Instant::now();
    METRICS.with(|m| {
        let mut m = m.borrow_mut();
        if m.first_paint_ms.is_none() {
            m.first_paint_ms = m
                .process_start
                .map(|s| now.duration_since(s).as_secs_f64() * 1e3);
        }
        if m.measuring && m.paint_us.len() < CAP {
            m.paint_us.push(now.duration_since(start).as_micros() as u32);
        }
        if m.probe_parsed {
            if let Some(sent) = m.probe_sent.take() {
                if m.measuring && m.latency_us.len() < CAP {
                    m.latency_us.push(now.duration_since(sent).as_micros() as u32);
                }
            }
            m.probe_parsed = false;
        }
    });
}

/// Times one terminal grid paint; inert unless the benchmark is on.
pub(crate) struct PaintTimer(Option<Instant>);

impl PaintTimer {
    pub(crate) fn start() -> Self {
        Self(paint_begin())
    }
}

impl Drop for PaintTimer {
    fn drop(&mut self) {
        paint_end(self.0.take());
    }
}

/// Times one whole pane draw (header, grid and the outlines over it), which
/// `PaintTimer` leaves out: the draw_* metrics stay the grid alone, as the
/// budgets were measured; inert unless the benchmark is on.
pub(crate) struct PanePaintTimer(Option<Instant>);

impl PanePaintTimer {
    pub(crate) fn start() -> Self {
        Self(enabled().then(Instant::now))
    }
}

impl Drop for PanePaintTimer {
    fn drop(&mut self) {
        let Some(start) = self.0.take() else { return };
        let elapsed = start.elapsed().as_micros() as u32;
        METRICS.with(|m| {
            let mut m = m.borrow_mut();
            if m.measuring && m.pane_paint_us.len() < CAP {
                m.pane_paint_us.push(elapsed);
            }
        });
    }
}

pub(crate) fn parse_begin() -> Option<Instant> {
    enabled().then(Instant::now)
}

pub(crate) fn parse_end(start: Option<Instant>, bytes: &[u8]) {
    let Some(start) = start else { return };
    let elapsed = start.elapsed().as_micros() as u32;
    METRICS.with(|m| {
        let mut m = m.borrow_mut();
        if m.probe_sent.is_some()
            && !m.probe_parsed
            && bytes.windows(PROBE_MARK.len()).any(|w| w == PROBE_MARK)
        {
            m.probe_parsed = true;
        }
        if m.measuring {
            m.chunks += 1;
            m.bytes += bytes.len() as u64;
            if m.parse_us.len() < CAP {
                m.parse_us.push(elapsed);
            }
        }
    });
}

pub(crate) fn redraw_requested() {
    if enabled() {
        METRICS.with(|m| {
            let mut m = m.borrow_mut();
            if m.measuring {
                m.redraws += 1;
            }
        });
    }
}

// ---- /proc sampling ---------------------------------------------------------

#[derive(Clone, Default)]
struct Snap {
    at: Option<Instant>,
    /// (tid, name, CPU ticks, context switches: voluntary + involuntary).
    threads: Vec<(u64, String, u64, u64)>,
    ctx: u64,
    rss_kb: u64,
    hwm_kb: u64,
    pss_kb: u64,
}

fn snap() -> Snap {
    let mut s = Snap {
        at: Some(Instant::now()),
        ..Snap::default()
    };
    if let Ok(dir) = std::fs::read_dir("/proc/self/task") {
        for entry in dir.flatten() {
            let Some(tid) = entry.file_name().to_str().and_then(|t| t.parse::<u64>().ok()) else {
                continue;
            };
            let Ok(stat) = std::fs::read_to_string(entry.path().join("stat")) else {
                continue;
            };
            let (Some(open), Some(close)) = (stat.find('('), stat.rfind(')')) else {
                continue;
            };
            let fields: Vec<&str> = stat[close + 1..].split_whitespace().collect();
            let ticks = fields.get(11).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0)
                + fields.get(12).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
            // Every context switch of a thread is a wake-up (voluntary: it
            // blocked and was woken; involuntary: it was preempted).
            let switches = std::fs::read_to_string(entry.path().join("status"))
                .map(|status| {
                    status
                        .lines()
                        .filter(|line| line.contains("ctxt_switches:"))
                        .filter_map(|line| line.split_whitespace().nth(1)?.parse::<u64>().ok())
                        .sum()
                })
                .unwrap_or(0);
            s.threads.push((tid, stat[open + 1..close].to_owned(), ticks, switches));
        }
    }
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            let number = |l: &str| l.split_whitespace().nth(1).and_then(|v| v.parse::<u64>().ok());
            if line.starts_with("VmRSS:") {
                s.rss_kb = number(line).unwrap_or(0);
            } else if line.starts_with("VmHWM:") {
                s.hwm_kb = number(line).unwrap_or(0);
            } else if line.starts_with("voluntary_ctxt_switches:")
                || line.starts_with("nonvoluntary_ctxt_switches:")
            {
                s.ctx += number(line).unwrap_or(0);
            }
        }
    }
    if let Ok(rollup) = std::fs::read_to_string("/proc/self/smaps_rollup") {
        for line in rollup.lines() {
            if line.starts_with("Pss:") {
                s.pss_kb = line.split_whitespace().nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
            }
        }
    }
    s
}

fn read_number(path: &str) -> Option<f64> {
    std::fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn percentile(sorted: &[u32], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    f64::from(sorted[((sorted.len() as f64 * p) as usize).min(sorted.len() - 1)]) / 1e3
}

// ---- driver ----------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub(crate) struct SlotPlan {
    /// Index of the slot this one splits (None: the first pane).
    pub parent: Option<usize>,
    pub axis: Axis,
}

pub(crate) fn grid_for(panes: usize) -> (usize, usize) {
    match panes {
        1 => (1, 1),
        2 => (2, 1),
        4 => (2, 2),
        6 => (3, 2),
        8 => (4, 2),
        _ => (4, 4),
    }
}

/// The ordered splits that build a `cols` x `rows` grid by always halving the
/// widest column, then the tallest cell of each column.
pub(crate) fn plan(panes: usize) -> Vec<SlotPlan> {
    let (cols, rows) = grid_for(panes);
    let mut plan = vec![SlotPlan {
        parent: None,
        axis: Axis::Vertical,
    }];
    let mut widths = vec![1.0_f64];
    while widths.len() < cols {
        let widest = (0..widths.len())
            .fold(0, |best, i| if widths[i] > widths[best] + 1e-9 { i } else { best });
        plan.push(SlotPlan {
            parent: Some(widest),
            axis: Axis::Vertical,
        });
        widths[widest] /= 2.0;
        widths.push(widths[widest]);
    }
    for column in 0..cols {
        let mut heights = vec![(column, 1.0_f64)];
        while heights.len() < rows {
            let tallest = (0..heights.len()).fold(0, |best, i| {
                if heights[i].1 > heights[best].1 + 1e-9 {
                    i
                } else {
                    best
                }
            });
            let parent = heights[tallest].0;
            plan.push(SlotPlan {
                parent: Some(parent),
                axis: Axis::Horizontal,
            });
            heights[tallest].1 /= 2.0;
            let half = heights[tallest].1;
            heights.push((plan.len() - 1, half));
        }
    }
    plan
}

pub(crate) enum Step {
    Wait,
    Launch(SlotPlan),
    Scroll(i32),
    Resize(i32, i32),
    Probe,
    ClearHistory,
    /// The window loses keyboard focus as when the system moves it elsewhere.
    Unfocus,
    /// Every pane goes to the dock.
    MinimizeAll,
    /// The first pane's console opens a document in the reader.
    OpenDocument,
    Finish,
}

pub(crate) struct Driver {
    options: Options,
    plan: Vec<SlotPlan>,
    launched: usize,
    started: Instant,
    ready_at: Option<Instant>,
    end_at: Option<Instant>,
    first: Option<Snap>,
    last_scroll: Instant,
    last_resize: Instant,
    last_probe: Instant,
    resize_phase: usize,
    scroll_dir: i32,
    screen: (i32, i32),
    window: (i32, i32),
    pub finished: bool,
    failed: bool,
    memory_marks: Vec<(&'static str, f64)>,
    cleared: bool,
    set_up: bool,
}

thread_local! {
    /// The earliest wake-up the driver has armed and not yet seen fire.
    static NEXT_WAKE: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

/// Wake the loop after `delay`, unless a wake-up at or before then is already
/// armed. `step` runs on every pass of the event loop; arming a timeout on each
/// pass made every wake-up arm another, so pending timeouts piled up and FLTK's
/// sorted insert and expiry walk took most of a core on their own.
///
/// The timeout only bounds FLTK's poll, which returns at it and runs the loop;
/// the callback runs at the start of the next wait and only forgets the armed
/// time (an `app::awake` there would buy a second, empty pass of the loop and
/// count as the app's wake-up). A time already past counts as unarmed, since
/// its callback no longer bounds a poll.
fn wake_after(delay: Duration) {
    let now = Instant::now();
    let at = now + delay;
    if NEXT_WAKE
        .with(|next| next.get())
        .is_some_and(|next| next > now && next <= at)
    {
        return;
    }
    NEXT_WAKE.with(|next| next.set(Some(at)));
    fltk::app::add_timeout3(delay.as_secs_f64(), move |_| {
        NEXT_WAKE.with(|next| {
            if next.get() == Some(at) {
                next.set(None);
            }
        });
    });
}

impl Driver {
    pub(crate) fn new(options: Options) -> Self {
        let plan = plan(options.panes);
        let now = Instant::now();
        Self {
            options,
            plan,
            launched: 0,
            started: now,
            ready_at: None,
            end_at: None,
            first: None,
            last_scroll: now,
            last_resize: now,
            last_probe: now,
            resize_phase: 0,
            scroll_dir: 1,
            screen: (0, 0),
            window: (0, 0),
            finished: false,
            failed: false,
            memory_marks: Vec::new(),
            cleared: false,
            set_up: false,
        }
    }

    pub(crate) fn set_screen(&mut self, screen: (i32, i32), window: (i32, i32)) {
        self.screen = screen;
        self.window = window;
    }

    fn period(&self) -> Option<Duration> {
        match self.options.scenario.as_str() {
            "scroll" => Some(Duration::from_millis(16)),
            "memory" => Some(Duration::from_millis(500)),
            "resize" => Some(Duration::from_millis(200)),
            "mixed" => Some(Duration::from_millis(250)),
            "flood-ascii" | "flood-sgr" | "alt-redraw" | "links" | "wide-text" | "stream" => {
                Some(Duration::from_millis(250))
            }
            // Ten keys a second.
            "typing" => Some(Duration::from_millis(100)),
            _ => None,
        }
    }

    /// One decision per loop pass. Timers only wake the loop; nothing here
    /// blocks or holds a borrow.
    pub(crate) fn step(&mut self, panes: usize) -> Step {
        let now = Instant::now();
        if self.finished {
            return Step::Wait;
        }
        if self.launched < self.plan.len() {
            if now.duration_since(self.started) > Duration::from_secs(60) {
                eprintln!(
                    "bench: only {panes} of {} panes opened within 60 s; the layout does not fit this window or the launch failed",
                    self.plan.len()
                );
                EXIT_CODE.store(3, Ordering::Relaxed);
                self.finished = true;
                self.failed = true;
                return Step::Finish;
            }
            if panes == self.launched {
                let slot = self.plan[self.launched];
                self.launched += 1;
                wake_after(Duration::from_millis(50));
                return Step::Launch(slot);
            }
            wake_after(Duration::from_millis(50));
            return Step::Wait;
        }
        if !self.set_up {
            // One action that puts the window in the scenario's state, before
            // the warm-up so what it costs once is not measured.
            self.set_up = true;
            let step = match self.options.scenario.as_str() {
                "unfocused" => Some(Step::Unfocus),
                "minimized" | "minimized-stream" => Some(Step::MinimizeAll),
                "inspector" => Some(Step::OpenDocument),
                _ => None,
            };
            if let Some(step) = step {
                wake_after(Duration::from_millis(50));
                return step;
            }
        }
        // The reader's fixture answers a reference after two seconds.
        let settle = if self.options.scenario == "inspector" {
            Duration::from_millis(2500)
        } else {
            Duration::ZERO
        };
        let ready = *self.ready_at.get_or_insert_with(|| now + WARMUP + settle);
        if now < ready {
            wake_after(ready.duration_since(now) + Duration::from_millis(10));
            return Step::Wait;
        }
        if self.end_at.is_none() {
            METRICS.with(|m| m.borrow_mut().measuring = true);
            self.first = Some(snap());
            self.end_at = Some(now + Duration::from_secs_f64(self.options.seconds));
            // The idle scenario arms only this one timer.
            fltk::app::add_timeout3(self.options.seconds, |_| {});
        }
        if now >= self.end_at.unwrap_or(now) {
            self.finished = true;
            METRICS.with(|m| m.borrow_mut().measuring = false);
            return Step::Finish;
        }
        let Some(period) = self.period() else {
            return Step::Wait;
        };
        wake_after(period);
        if self.options.scenario == "memory" {
            let since = now.duration_since(ready).as_secs_f64();
            let t = self.options.seconds;
            let mark = |marks: &mut Vec<(&'static str, f64)>, name: &'static str| {
                if !marks.iter().any(|m| m.0 == name) {
                    marks.push((name, snap().rss_kb as f64 / 1024.0));
                }
            };
            if since >= t * 0.6 {
                mark(&mut self.memory_marks, "rss_after_flood_mb");
            }
            if since >= t * 0.8 {
                mark(&mut self.memory_marks, "rss_after_quiet_mb");
                if !self.cleared {
                    self.cleared = true;
                    return Step::ClearHistory;
                }
            }
            if since >= t * 0.95 {
                mark(&mut self.memory_marks, "rss_after_clear_mb");
            }
            return Step::Wait;
        }
        match self.options.scenario.as_str() {
            "scroll" if now.duration_since(self.last_scroll) >= period => {
                self.last_scroll = now;
                // Sweep the viewport up through the history and back.
                self.scroll_dir = if (now.duration_since(self.started).as_millis() / 1500) % 2 == 0 {
                    1
                } else {
                    -1
                };
                Step::Scroll(self.scroll_dir * 12)
            }
            "resize" if now.duration_since(self.last_resize) >= period => {
                self.last_resize = now;
                self.resize_phase += 1;
                let (sw, sh) = self.screen;
                let (w, h) = [(sw, sh), (sw * 3 / 4, sh * 3 / 4), (sw * 5 / 8, sh * 4 / 5)]
                    [self.resize_phase % 3];
                Step::Resize(w, h)
            }
            "mixed" | "flood-ascii" | "flood-sgr" | "alt-redraw" | "links" | "wide-text" | "stream"
            | "typing"
                if now.duration_since(self.last_probe) >= period =>
            {
                self.last_probe = now;
                let pending = METRICS.with(|m| m.borrow().probe_sent.is_some());
                if pending {
                    Step::Wait
                } else {
                    METRICS.with(|m| m.borrow_mut().probe_sent = Some(Instant::now()));
                    Step::Probe
                }
            }
            _ => Step::Wait,
        }
    }

    pub(crate) fn probe_failed(&mut self) {
        METRICS.with(|m| m.borrow_mut().probe_sent = None);
    }

    /// Print the summary, write the JSON, evaluate budgets.
    /// `repaint_check` runs after the last sample, so what it allocates is not in
    /// the memory figures.
    pub(crate) fn report(&mut self, window: (i32, i32), repaint_check: impl FnOnce() -> Option<usize>) {
        if self.failed {
            return;
        }
        let end = snap();
        close_decoy();
        note_repaint_check(repaint_check());
        let first = self.first.clone().unwrap_or_default();
        let wall = end
            .at
            .zip(first.at)
            .map_or(self.options.seconds, |(e, f)| e.duration_since(f).as_secs_f64())
            .max(0.001);
        let hz = 100.0;
        let mut total_ticks = 0u64;
        let mut main_ticks = 0u64;
        let mut others = serde_json::Map::new();
        let mut wakeups = serde_json::Map::new();
        let mut total_switches = 0u64;
        let mut main_switches = 0u64;
        for (tid, name, ticks, switches) in &end.threads {
            let earlier = first.threads.iter().find(|t| t.0 == *tid);
            let before = earlier.map_or(0, |t| t.2);
            let delta = ticks.saturating_sub(before);
            total_ticks += delta;
            let switched = switches.saturating_sub(earlier.map_or(0, |t| t.3));
            total_switches += switched;
            if *tid == u64::from(std::process::id()) {
                main_switches = switched;
            }
            if switched as f64 / wall >= 0.05 {
                wakeups.insert(
                    format!("{name}/{tid}"),
                    serde_json::json!(round(switched as f64 / wall)),
                );
            }
            if *tid == u64::from(std::process::id()) {
                main_ticks = delta;
            } else if delta as f64 / hz / wall * 100.0 >= 0.5 {
                others.insert(
                    format!("{name}/{tid}"),
                    serde_json::json!(round(delta as f64 / hz / wall * 100.0)),
                );
            }
        }
        let (mut paints, mut pane_paints, mut parses, chunks, bytes, redraws, mut latency, first_paint) =
            METRICS.with(|m| {
                let m = m.borrow();
                (
                    m.paint_us.clone(),
                    m.pane_paint_us.clone(),
                    m.parse_us.clone(),
                    m.chunks,
                    m.bytes,
                    m.redraws,
                    m.latency_us.clone(),
                    m.first_paint_ms,
                )
            });
        paints.sort_unstable();
        pane_paints.sort_unstable();
        parses.sort_unstable();
        latency.sort_unstable();
        let painted = paints.len() as f64;
        let panes = self.options.panes as f64;
        let rss_mb = end.rss_kb as f64 / 1024.0;
        let report = serde_json::json!({
            "scenario": self.options.scenario,
            "panes": self.options.panes,
            "target": self.options.target,
            "window": format!("{}x{}", window.0, window.1),
            "screen": format!("{}x{}", self.screen.0, self.screen.1),
            "scrollback_lines": self.options.scrollback,
            "seconds": round(wall),
            "first_paint_ms": first_paint.map(round),
            "app_cpu_pct": round(total_ticks as f64 / hz / wall * 100.0),
            "main_thread_cpu_pct": round(main_ticks as f64 / hz / wall * 100.0),
            "other_threads_cpu_pct": others,
            "paints_per_s": round(painted / wall),
            "paints_per_pane_per_s": round(painted / wall / panes),
            "draw_p50_ms": round(percentile(&paints, 0.5)),
            "draw_p95_ms": round(percentile(&paints, 0.95)),
            "draw_max_ms": round(percentile(&paints, 1.0)),
            "draw_ms_per_s": round(paints.iter().map(|&u| f64::from(u)).sum::<f64>() / 1e3 / wall),
            "chunks_per_s": round(chunks as f64 / wall),
            "bytes_per_s": round(bytes as f64 / wall),
            "parse_p50_ms": round(percentile(&parses, 0.5)),
            "parse_p95_ms": round(percentile(&parses, 0.95)),
            "parse_max_ms": round(percentile(&parses, 1.0)),
            "parse_ms_per_s": round(parses.iter().map(|&u| f64::from(u)).sum::<f64>() / 1e3 / wall),
            "redraw_requests_per_s": round(redraws as f64 / wall),
            "chunks_per_paint": round(chunks as f64 / painted.max(1.0)),
            "latency_samples": latency.len(),
            "latency_p50_ms": round(percentile(&latency, 0.5)),
            "latency_p95_ms": round(percentile(&latency, 0.95)),
            "latency_max_ms": round(percentile(&latency, 1.0)),
            "rss_mb": round(rss_mb),
            "rss_peak_mb": round(end.hwm_kb as f64 / 1024.0),
            "pss_mb": round(end.pss_kb as f64 / 1024.0),
            "rss_per_pane_mb": round(rss_mb / panes),
            "ctx_switches_per_s": round(end.ctx.saturating_sub(first.ctx) as f64 / wall),
            "wakeups_per_s": round(total_switches as f64 / wall),
            "main_thread_wakeups_per_s": round(main_switches as f64 / wall),
            "thread_wakeups_per_s": wakeups,
            "threads": end.threads.len(),
            "repaint_mismatch_px": Some(REPAINT_MISMATCH.load(Ordering::Relaxed)).filter(|p| *p >= 0),
            "temp_c": read_number("/sys/class/thermal/thermal_zone0/temp").map(|t| round(t / 1000.0)),
            "cpu_mhz": read_number("/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq")
                .map(|k| round(k / 1000.0)),
        });
        let violations = self.budget_violations(&report);
        let mut report = report;
        // The whole pane draw (header and grid), next to the grid-only draw_*.
        report["pane_paints_per_s"] = serde_json::json!(round(pane_paints.len() as f64 / wall));
        report["pane_paint_p50_ms"] = serde_json::json!(round(percentile(&pane_paints, 0.5)));
        report["pane_paint_p95_ms"] = serde_json::json!(round(percentile(&pane_paints, 0.95)));
        report["pane_paint_max_ms"] = serde_json::json!(round(percentile(&pane_paints, 1.0)));
        report["pane_paint_ms_per_s"] = serde_json::json!(round(
            pane_paints.iter().map(|&u| f64::from(u)).sum::<f64>() / 1e3 / wall
        ));
        for (name, value) in &self.memory_marks {
            report[*name] = serde_json::json!(round(*value));
        }
        report["budget_violations"] = serde_json::json!(violations);
        let text = serde_json::to_string_pretty(&report).unwrap_or_default();
        println!("{text}");
        if let Some(path) = &self.options.json {
            if let Err(error) = std::fs::write(path, &text) {
                eprintln!("could not write {}: {error}", path.display());
                EXIT_CODE.store(2, Ordering::Relaxed);
            }
        }
        if !violations.is_empty() {
            for violation in &violations {
                eprintln!("BUDGET EXCEEDED: {violation}");
            }
            EXIT_CODE.store(1, Ordering::Relaxed);
        }
    }

    /// Budgets file: {"<target>": {"<scenario>@<panes>": {"<metric>_max": n, "<metric>_min": n}}}.
    /// A row `<scenario>` without `@` applies to every pane count.
    fn budget_violations(&self, report: &serde_json::Value) -> Vec<String> {
        let Some(path) = &self.options.budget else {
            return Vec::new();
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            return vec![format!("cannot read budget file {}", path.display())];
        };
        let Ok(budgets) = serde_json::from_str::<serde_json::Value>(&text) else {
            return vec!["budget file is not JSON".into()];
        };
        let rows = &budgets[self.options.target.as_str()];
        let exact = format!("{}@{}", self.options.scenario, self.options.panes);
        let Some(row) = rows
            .get(exact.as_str())
            .or_else(|| rows.get(self.options.scenario.as_str()))
            .and_then(|r| r.as_object())
        else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (key, limit) in row {
            let (Some(limit), Some((metric, kind))) = (limit.as_f64(), key.rsplit_once('_')) else {
                continue;
            };
            let Some(value) = report[metric].as_f64() else {
                continue;
            };
            if (kind == "max" && value > limit) || (kind == "min" && value < limit) {
                out.push(format!("{metric}={value} violates {key}={limit}"));
            }
        }
        out
    }
}

fn round(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

// ---- child workloads ---------------------------------------------------------

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

const WORDS: [&str; 16] = [
    "terminal", "render", "scrollback", "workspace", "cypress", "plant", "pane", "buffer", "alpha",
    "grid", "cell", "token", "reader", "kernel", "graph", "signal",
];

fn size() -> (usize, usize) {
    #[cfg(unix)]
    {
        let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
        if unsafe { libc::ioctl(1, libc::TIOCGWINSZ, &mut ws) } == 0 && ws.ws_col > 0 {
            return (usize::from(ws.ws_col), usize::from(ws.ws_row));
        }
    }
    (80, 24)
}

#[cfg(unix)]
fn raw_input_probe_thread() {
    use std::io::Read;
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        if libc::tcgetattr(0, &mut t) == 0 {
            libc::cfmakeraw(&mut t);
            t.c_oflag |= libc::OPOST | libc::ONLCR;
            libc::tcsetattr(0, libc::TCSANOW, &t);
        }
    }
    std::thread::spawn(|| {
        let mut byte = [0u8; 1];
        let mut input = std::io::stdin();
        let mut echo = 0u8;
        while input.read(&mut byte).map(|n| n > 0).unwrap_or(false) {
            let mut out = std::io::stdout().lock();
            let _ = out.write_all(PROBE_MARK);
            // A visible echo, as a typed key gives: the mark alone changes no
            // cell, and a pane that repaints only changed rows would show it
            // only with the next unrelated change, inflating the latency.
            echo = (echo + 1) % 10;
            let _ = write!(out, "\x1b7\x1b[1;1H{echo}\x1b8");
            let _ = out.flush();
        }
    });
}

#[cfg(not(unix))]
fn raw_input_probe_thread() {}

thread_local! {
    /// The window of another process that took the keyboard (`unfocused`).
    static DECOY: RefCell<Option<std::process::Child>> = const { RefCell::new(None) };
}

/// Start `--bench-decoy`, a separate process whose window takes the keyboard
/// focus from the app's, as when the user switches to another application.
/// A compositor that focuses new windows (labwc does) moves the focus; a bare
/// X server without a window manager does not, so `unfocused` is meaningful
/// only under a compositor or window manager.
pub(crate) fn open_decoy() {
    let Ok(exe) = std::env::current_exe() else { return };
    if let Ok(child) = std::process::Command::new(exe)
        .arg("--bench-decoy")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .spawn()
    {
        DECOY.with(|decoy| *decoy.borrow_mut() = Some(child));
    }
}

fn close_decoy() {
    if let Some(mut child) = DECOY.with(|decoy| decoy.borrow_mut().take()) {
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Entry for `--bench-decoy`: one small window that stays open until killed.
pub(crate) fn decoy_main() -> i32 {
    use fltk::prelude::*;
    let app = fltk::app::App::default();
    let mut window = fltk::window::Window::new(0, 0, 200, 100, "bench decoy");
    window.end();
    window.show();
    let _ = app.run();
    0
}

/// Entry for `--bench-child <kind> <seed>`: write until the PTY closes.
pub(crate) fn child_main(kind: &str, seed: u64) -> i32 {
    raw_input_probe_thread();
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ seed.wrapping_mul(0x1000_0000_01B3) | 1);
    let mut out = std::io::BufWriter::with_capacity(64 * 1024, std::io::stdout());
    let mut n: u64 = 0;
    let result: std::io::Result<()> = (|| {
        match kind {
            "memory" => {
                let seconds: f64 = std::env::var("CYPRESS_BENCH_FLOOD_SECS")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(30.0);
                let until = Instant::now() + Duration::from_secs_f64(seconds);
                while Instant::now() < until {
                    for _ in 0..200 {
                        n += 1;
                        let mut line = String::with_capacity(200);
                        for j in 0..10 {
                            line.push_str(&format!(
                                "\x1b[38;5;{}m{:06} {}",
                                (j * 20 + rng.next() % 20) % 256,
                                n,
                                WORDS[(rng.next() % 16) as usize]
                            ));
                        }
                        writeln!(out, "{line}\x1b[0m")?;
                    }
                    out.flush()?;
                }
                out.flush()?;
                loop {
                    std::thread::sleep(Duration::from_secs(3600));
                }
            }
            "idle" => loop {
                std::thread::sleep(Duration::from_secs(3600));
            },
            // At rest with a blinking block cursor (DECSCUSR 1).
            "blink" => {
                out.write_all(b"$ \x1b[1 q")?;
                out.flush()?;
                loop {
                    std::thread::sleep(Duration::from_secs(3600));
                }
            }
            // One line a second: a log being followed.
            "trickle" => loop {
                n += 1;
                writeln!(out, "{n:08} {}", WORDS[(rng.next() % 16) as usize])?;
                out.flush()?;
                std::thread::sleep(Duration::from_secs(1));
            },
            "alt-redraw" => {
                out.write_all(b"\x1b[?1049h\x1b[?1000h\x1b[?1006h\x1b[?25l")?;
                let mut frame = 0u64;
                let started = Instant::now();
                loop {
                    let (cols, rows) = size();
                    let mut buf = String::with_capacity(cols * rows * 4);
                    buf.push_str("\x1b[H");
                    for row in 0..rows {
                        for col in 0..cols {
                            if col % 8 == 0 {
                                let v = (row * 7 + col * 3 + frame as usize) % 256;
                                buf.push_str(&format!("\x1b[48;5;{v};38;5;{}m", 255 - v));
                            }
                            buf.push((b'!' + ((row + col + frame as usize) % 90) as u8) as char);
                        }
                        if row + 1 < rows {
                            buf.push_str("\x1b[0m\r\n");
                        }
                    }
                    out.write_all(buf.as_bytes())?;
                    out.flush()?;
                    frame += 1;
                    let due = started + Duration::from_secs_f64(frame as f64 / 30.0);
                    if let Some(wait) = due.checked_duration_since(Instant::now()) {
                        std::thread::sleep(wait);
                    }
                }
            }
            // Output at the pace of a program that prints as it works: eight
            // lines every 16 ms, a few lines of scroll per paint.
            "stream" => {
                let started = Instant::now();
                let mut tick = 0u64;
                loop {
                    for _ in 0..8 {
                        n += 1;
                        let mut line = format!("{n:08}");
                        for _ in 0..(6 + rng.next() % 8) {
                            line.push(' ');
                            line.push_str(WORDS[(rng.next() % 16) as usize]);
                        }
                        writeln!(out, "{line}")?;
                    }
                    out.flush()?;
                    tick += 1;
                    let due = started + Duration::from_millis(16 * tick);
                    if let Some(wait) = due.checked_duration_since(Instant::now()) {
                        std::thread::sleep(wait);
                    }
                }
            }
            "mixed" => loop {
                for _ in 0..6 {
                    writeln!(out, "$ ls -l /srv/plant/{}", WORDS[(rng.next() % 16) as usize])?;
                    for _ in 0..(3 + rng.next() % 10) {
                        writeln!(
                            out,
                            "-rw-r--r-- 1 user user {:6} Dec  7 12:{:02} {}-{}.md",
                            rng.next() % 99999,
                            rng.next() % 60,
                            WORDS[(rng.next() % 16) as usize],
                            rng.next() % 100
                        )?;
                    }
                    out.flush()?;
                    std::thread::sleep(Duration::from_millis(150));
                }
                for i in 0..1500 {
                    writeln!(
                        out,
                        "\x1b[3{}m[{:05}]\x1b[0m build step ADR-{:03} see SPEC-{:04} {}",
                        (i % 6) + 1,
                        i,
                        rng.next() % 999,
                        rng.next() % 9999,
                        WORDS[(rng.next() % 16) as usize]
                    )?;
                }
                out.flush()?;
                for pct in 0..=20 {
                    write!(out, "\r[{:<20}] {:3}%", "#".repeat(pct), pct * 5)?;
                    out.flush()?;
                    std::thread::sleep(Duration::from_millis(60));
                }
                out.write_all(b"\r\n")?;
                std::thread::sleep(Duration::from_millis(400));
            },
            _ => loop {
                n += 1;
                match kind {
                    "flood-sgr" | "resize" | "many-panes" => {
                        let mut line = String::with_capacity(200);
                        for j in 0..10 {
                            if j % 2 == 0 {
                                let fg = rng.next() % 256;
                                let bg = rng.next() % 256;
                                line.push_str(&format!("\x1b[38;5;{fg};48;5;{bg}m"));
                            } else {
                                line.push_str(&format!(
                                    "\x1b[38;2;{};{};{}m",
                                    rng.next() % 256,
                                    rng.next() % 256,
                                    rng.next() % 256
                                ));
                            }
                            line.push_str(&format!("{:06} {}", n, WORDS[(rng.next() % 16) as usize]));
                        }
                        writeln!(out, "{line}\x1b[0m")?;
                    }
                    "wide-text" => {
                        writeln!(
                            out,
                            "{:06} 日本語のテキスト 漢字かな交じり文 한국어 中文字符测试 e\u{301}a\u{308} 😀🚀 ｱｲｳ \x1b[31m赤\x1b[0m {}",
                            n,
                            WORDS[(rng.next() % 16) as usize]
                        )?;
                    }
                    "links" => {
                        writeln!(
                            out,
                            "see ADR-{:03} and SPEC-{:04}, docs/graph/plans/grill/inc-{:02}.md ok; skills/test-first/SKILL.md {}",
                            rng.next() % 999,
                            rng.next() % 9999,
                            rng.next() % 99,
                            WORDS[(rng.next() % 16) as usize]
                        )?;
                    }
                    // flood-ascii and scroll: plain numbered lines.
                    _ => {
                        let mut line = format!("{n:08}");
                        for _ in 0..(8 + rng.next() % 10) {
                            line.push(' ');
                            line.push_str(WORDS[(rng.next() % 16) as usize]);
                        }
                        writeln!(out, "{line}")?;
                    }
                }
            },
        }
    })();
    let _ = result;
    0
}

/// The driver for this run, or None outside `--bench`.
pub(crate) fn driver() -> Option<Driver> {
    OPTIONS.with(|options| options.borrow().clone()).map(Driver::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args<'a>(list: &'a [&'a str]) -> impl Iterator<Item = std::ffi::OsString> + 'a {
        list.iter().map(std::ffi::OsString::from)
    }

    #[test]
    fn options_are_validated() {
        let options = parse(args(&["flood-sgr", "--panes", "6", "--seconds", "5"])).unwrap();
        assert_eq!((options.scenario.as_str(), options.panes), ("flood-sgr", 6));
        assert!(parse(args(&["nonsense"])).is_err());
        assert!(parse(args(&["idle", "--panes", "3"])).is_err());
        assert!(parse(args(&["idle", "--seconds", "0"])).is_err());
        assert!(parse(args(&["idle", "--bogus"])).is_err());
    }

    #[test]
    fn every_pane_count_builds_its_grid() {
        for panes in PANE_COUNTS {
            let plan = plan(panes);
            assert_eq!(plan.len(), panes, "{panes} panes");
            assert!(plan[0].parent.is_none());
            for (index, slot) in plan.iter().enumerate().skip(1) {
                assert!(slot.parent.is_some_and(|parent| parent < index));
            }
            let (cols, rows) = grid_for(panes);
            assert_eq!(cols * rows, panes);
            let vertical = plan
                .iter()
                .filter(|s| matches!(s.axis, Axis::Vertical))
                .count();
            assert_eq!(vertical, cols);
        }
    }

    #[test]
    fn budgets_name_the_metric_and_the_bound() {
        let dir = std::env::temp_dir().join(format!("bench-budget-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("budgets.json");
        std::fs::write(
            &file,
            r#"{"t":{"idle":{"app_cpu_pct_max":1},"idle@4":{"app_cpu_pct_max":5,"paints_per_s_min":1}}}"#,
        )
        .unwrap();
        let mut options = parse(args(&["idle"])).unwrap();
        options.target = "t".into();
        options.budget = Some(file);
        let report = serde_json::json!({"app_cpu_pct": 3.0, "paints_per_s": 0.0});
        let one = Driver::new(options.clone());
        assert_eq!(one.budget_violations(&report).len(), 1);
        options.panes = 4;
        let four = Driver::new(options);
        assert_eq!(four.budget_violations(&report).len(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn percentiles_are_in_milliseconds() {
        let samples = [1000, 2000, 3000, 4000];
        assert_eq!(percentile(&samples, 0.5), 3.0);
        assert_eq!(percentile(&samples, 1.0), 4.0);
        assert_eq!(percentile(&[], 0.5), 0.0);
    }

    #[test]
    fn glyph_blend_matches_the_pixman_rounding() {
        assert_eq!(crate::render_fast::blend_for_test(200, 100, 0), 100);
        assert_eq!(crate::render_fast::blend_for_test(200, 100, 255), 200);
        assert_eq!(crate::render_fast::blend_for_test(255, 0, 128), 128);
    }
}
