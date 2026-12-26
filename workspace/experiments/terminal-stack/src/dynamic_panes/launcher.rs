//! The Projects launcher: an anchored panel under the Projects tab that opens an
//! independent console in a project folder.
//!
//! The model (rows, ordering, filtering, geometry) is plain data and functions,
//! so it is tested without a display. The view is one custom-drawn widget with
//! its own hit testing plus one real text input for the search field. Neither
//! the panel nor its widgets perform an action: a click or key sends an
//! [`Event`], and `run()` carries it out through the same ownership and launch
//! gates as every other control.
//!
//! Only workspace preferences are touched here: pin, harness and "remove from
//! history" never reach a project folder or a running process.
use super::overlay::{place_panel, Bounds, OutsidePress, Overlay};
use super::registration::{harness::HarnessKind, LauncherRecord};
use super::ssh_dialog::{Folder, Focus as PanelFocus};
use super::*;
use crate::icons::{self, Icon};
use crate::theme::tokens::tokens;
use fltk::{enums::Color, frame::Frame, input::Input, widget::Widget};
use std::path::{Path, PathBuf};

/// The panel's size at 1x, from mockup 05.
pub(super) const PANEL_W: i32 = 700;
pub(super) const PANEL_H: i32 = 765;
pub(super) const MARGIN: i32 = 12;
pub(super) const PAD: i32 = 20;
pub(super) const SEARCH_Y: i32 = 72;
pub(super) const SEARCH_H: i32 = 40;
pub(super) const PLACEMENT_Y: i32 = 124;
pub(super) const SEGMENT_H: i32 = 32;
pub(super) const LIST_TOP: i32 = 172;
pub(super) const ROW_H: i32 = 84;
pub(super) const GROUP_H: i32 = 28;
pub(super) const FOOTER_AREA: i32 = 92;
/// A banner of one line. A banner wraps rather than cut its message: each
/// further line adds `BANNER_LINE_H`.
pub(super) const BANNER_H: i32 = 34;
pub(super) const BANNER_LINE_H: i32 = 16;
pub(super) const BANNER_SIZE: i32 = 12;
/// What an empty list (its message) takes, and the shortest panel.
pub(super) const EMPTY_LIST_H: i32 = 96;
pub(super) const MIN_PANEL_H: i32 = 340;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Placement {
    Automatic,
    Right,
    Below,
}

impl Placement {
    pub(super) const ALL: [Placement; 3] = [Self::Automatic, Self::Right, Self::Below];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Right => "Split right",
            Self::Below => "Split below",
        }
    }

    pub(super) fn icon(self) -> Icon {
        match self {
            Self::Automatic => Icon::SplitRight,
            Self::Right => Icon::Split,
            Self::Below => Icon::SplitBelow,
        }
    }

    pub(super) fn width(self) -> i32 {
        match self {
            Self::Automatic => 128,
            Self::Right => 124,
            Self::Below => 130,
        }
    }
}

/// One project in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Row {
    pub(super) key: Folder,
    /// The session id when the folder is registered and still the same folder.
    pub(super) project: Option<usize>,
    pub(super) name: String,
    pub(super) path: String,
    pub(super) pinned: bool,
    pub(super) last_opened: u64,
    pub(super) harness: HarnessKind,
    /// Consoles currently open in this project. A shell counts: this is not a
    /// claim that an agent is working.
    pub(super) active: usize,
    pub(super) available: bool,
}

pub(super) fn append_ssh(rows: &mut Vec<Row>, saved: &[ssh::Row]) {
    for record in saved {
        let target = &record.target;
        if target.kind != ssh::Kind::Project {
            continue;
        }
        rows.push(Row {
            key: Folder::Ssh(target.clone()),
            name: record.name.clone(),
            path: format!("SSH {} · {}", target.destination, target.folder),
            pinned: record.pinned,
            last_opened: record.last_opened,
            available: true,
            project: None,
            active: 0,
            harness: HarnessKind::Shell,
        });
    }
}

/// What the launcher asks `run()` to do.
#[derive(Clone, Debug)]
pub(super) enum Event {
    Ssh(ssh_dialog::Event),
    Dismiss,
    Open {
        key: PathBuf,
        project: Option<usize>,
        harness: HarnessKind,
        placement: Placement,
    },
    SetHarness {
        key: PathBuf,
        harness: HarnessKind,
    },
    TogglePin {
        key: PathBuf,
    },
    Remove {
        key: PathBuf,
    },
    Relocate {
        key: PathBuf,
    },
    /// "Other executable...": the registration form with this project chosen.
    OtherExecutable {
        project: Option<usize>,
    },
    OpenDirectory,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Banner {
    None,
    Busy(String),
    Error(String),
}

// --- Model -----------------------------------------------------------------

/// A path with the user's home folder written `~`, as a shell prompt shows it.
pub(super) fn home_abbreviated(path: &str) -> String {
    let Some(home) = super::registration::harness::user_home() else {
        return path.to_owned();
    };
    let home = home.display().to_string();
    match path.strip_prefix(&home) {
        Some(rest) if !home.is_empty() && (rest.is_empty() || rest.starts_with(['/', '\\'])) => {
            format!("~{rest}")
        }
        _ => path.to_owned(),
    }
}

/// The folder's own name, or the whole path when it has none (a drive root).
pub(super) fn folder_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| path.display().to_string())
}

/// Merge the session's registered projects with the saved records into rows.
/// A registered project without a record gets a default one. A record whose
/// folder is not registered (it was missing or replaced at startup) stays in
/// the list as unavailable. Hidden records are dropped.
pub(super) fn build_rows(
    registered: &[(usize, PathBuf)],
    records: &[LauncherRecord],
    active: &dyn Fn(usize) -> usize,
) -> Vec<Row> {
    let mut rows = Vec::new();
    for (id, path) in registered {
        let record = records.iter().find(|record| &record.path == path);
        if record.is_some_and(|record| record.hidden) {
            continue;
        }
        rows.push(Row {
            key: Folder::Local(path.clone()),
            project: Some(*id),
            name: record
                .and_then(|record| record.name.clone())
                .unwrap_or_else(|| folder_name(path)),
            path: path.display().to_string(),
            pinned: record.is_some_and(|record| record.pinned),
            last_opened: record.and_then(|record| record.last_opened).unwrap_or(0),
            harness: record
                .and_then(|record| record.harness)
                .unwrap_or(HarnessKind::Shell),
            active: active(*id),
            available: true,
        });
    }
    for record in records {
        if record.hidden || registered.iter().any(|(_, path)| path == &record.path) {
            continue;
        }
        rows.push(Row {
            key: Folder::Local(record.path.clone()),
            project: None,
            name: record
                .name
                .clone()
                .unwrap_or_else(|| folder_name(&record.path)),
            path: record.path.display().to_string(),
            pinned: record.pinned,
            last_opened: record.last_opened.unwrap_or(0),
            harness: record.harness.unwrap_or(HarnessKind::Shell),
            active: 0,
            available: false,
        });
    }
    rows
}

/// Apply `edit` to the record for `path`, creating it first when there is none,
/// and return the result for saving. At the record limit the least recently
/// opened record that is not pinned makes room; if every record is pinned the
/// edit is returned without being kept, so the list never grows past the limit.
pub(super) fn update_record(
    records: &mut Vec<LauncherRecord>,
    path: &Path,
    edit: impl FnOnce(&mut LauncherRecord),
) -> LauncherRecord {
    if let Some(index) = records.iter().position(|record| record.path == path) {
        edit(&mut records[index]);
        return records[index].clone();
    }
    if records.len() >= LauncherRecord::MAX {
        let evict = records
            .iter()
            .enumerate()
            .filter(|(_, record)| !record.pinned)
            .min_by_key(|(_, record)| record.last_opened.unwrap_or(0))
            .map(|(index, _)| index);
        match evict {
            Some(index) => {
                records.remove(index);
            }
            None => {
                let mut record = LauncherRecord::new(path.to_path_buf());
                edit(&mut record);
                return record;
            }
        }
    }
    let mut record = LauncherRecord::new(path.to_path_buf());
    edit(&mut record);
    records.push(record.clone());
    record
}

/// Case-insensitive substring match on the name or the path. An empty query
/// matches everything.
pub(super) fn matches(row: &Row, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty()
        || row.name.to_lowercase().contains(&query)
        || row.path.to_lowercase().contains(&query)
}

/// The rows to show, as indices into `rows`: pinned projects first, then the
/// rest; within each group the most recently opened first, then by name.
pub(super) fn visible(rows: &[Row], query: &str) -> Vec<usize> {
    let mut shown: Vec<usize> = (0..rows.len())
        .filter(|&index| matches(&rows[index], query))
        .collect();
    shown.sort_by(|&a, &b| {
        let (a, b) = (&rows[a], &rows[b]);
        b.pinned
            .cmp(&a.pinned)
            .then(b.last_opened.cmp(&a.last_opened))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.path.cmp(&b.path))
    });
    shown
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Header(&'static str),
    Row(usize),
}

impl Item {
    pub(super) fn height(self) -> i32 {
        match self {
            Self::Header(_) => GROUP_H,
            Self::Row(_) => ROW_H,
        }
    }
}

/// The list as drawn: a PINNED header over the pinned rows, then a RECENT
/// header over the rest. A group with no rows has no header; with no pinned
/// projects the single group is still headed RECENT.
fn items(rows: &[Row], shown: &[usize]) -> Vec<Item> {
    let mut out = Vec::new();
    let pinned = shown.iter().filter(|&&index| rows[index].pinned).count();
    if pinned > 0 {
        out.push(Item::Header("PINNED"));
        out.extend(shown[..pinned].iter().map(|&index| Item::Row(index)));
    }
    if shown.len() > pinned {
        out.push(Item::Header("RECENT"));
        out.extend(shown[pinned..].iter().map(|&index| Item::Row(index)));
    }
    out
}

pub(super) fn content_height(items: &[Item]) -> i32 {
    items.iter().map(|item| item.height()).sum()
}

/// Move the selection by `delta` rows within the shown list, staying inside it.
pub(super) fn step_selection(selected: usize, delta: i32, shown: usize) -> usize {
    if shown == 0 {
        return 0;
    }
    (selected as i64 + i64::from(delta)).clamp(0, shown as i64 - 1) as usize
}

/// The scroll offset that brings the item spanning `top..top + height` into a
/// viewport of `viewport` pixels, changing it as little as possible.
pub(super) fn scroll_to_show(scroll: i32, top: i32, height: i32, viewport: i32) -> i32 {
    if top < scroll {
        top
    } else if top + height > scroll + viewport {
        top + height - viewport
    } else {
        scroll
    }
}

pub(super) fn clamp_scroll(scroll: i32, content: i32, viewport: i32) -> i32 {
    scroll.clamp(0, (content - viewport).max(0))
}

/// Where a console opens for `placement`, given the selected console. With no
/// console there is nothing to split, so every placement uses the whole
/// workspace. Whether the split fits is decided by the caller against the real
/// layout (`initial_console_size`), which then names the alternative with
/// [`infeasible_split`] instead of disturbing a running session.
pub(super) fn placement_target(placement: Placement, selected: Option<ConsoleId>) -> LaunchTarget {
    match (placement, selected) {
        // With no console there is nothing to split: use the whole workspace.
        (_, None) => LaunchTarget::First,
        (Placement::Automatic | Placement::Right, Some(console)) => LaunchTarget::Split {
            console,
            axis: Axis::Vertical,
        },
        (Placement::Below, Some(console)) => LaunchTarget::Split {
            console,
            axis: Axis::Horizontal,
        },
    }
}

impl Placement {
    /// The placement a pane's Split button asks for: a vertical divider puts
    /// the new console to the right, a horizontal one below.
    pub(super) fn from_axis(axis: Axis) -> Self {
        match axis {
            Axis::Vertical => Self::Right,
            Axis::Horizontal => Self::Below,
        }
    }
}

/// What the top bar's New console does.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum NewConsole {
    /// Open another console in the selected console's project, the way the
    /// launcher's Open does: the project's stored harness, Automatic placement.
    Open {
        key: PathBuf,
        project: Option<usize>,
        harness: HarnessKind,
        placement: Placement,
    },
    /// No project to continue from: show the Projects launcher.
    Projects,
}

/// Decide New console from the selected console's project (its registered id
/// and folder, `None` for a plain terminal or no console) and the saved records.
pub(super) fn new_console(
    selected: Option<(usize, PathBuf)>,
    records: &[LauncherRecord],
) -> NewConsole {
    let Some((project, key)) = selected else {
        return NewConsole::Projects;
    };
    let harness = records
        .iter()
        .find(|record| record.path == key)
        .and_then(|record| record.harness)
        .unwrap_or(HarnessKind::Shell);
    NewConsole::Open {
        key,
        project: Some(project),
        harness,
        placement: Placement::Automatic,
    }
}

/// The harness a folder opens with: its saved record's, a shell for a folder
/// the history has not seen.
pub(super) fn stored_harness(records: &[LauncherRecord], path: &Path) -> HarnessKind {
    records
        .iter()
        .find(|record| record.path == path)
        .and_then(|record| record.harness)
        .unwrap_or(HarnessKind::Shell)
}

/// What Start console on a restored stopped project pane runs: the registered
/// project's folder and its stored harness (a shell by default). A folder that
/// moved or is gone is the same "unavailable" message the launcher gives.
pub(super) fn stopped_project_start(
    registered: Option<PathBuf>,
    records: &[LauncherRecord],
) -> Result<(PathBuf, HarnessKind), String> {
    let folder = registered.unwrap_or_default();
    if folder.as_os_str().is_empty() || !folder.is_dir() {
        return Err(unavailable_message(&folder));
    }
    let harness = stored_harness(records, &folder);
    Ok((folder, harness))
}

/// Where a restored stopped plain terminal restarts its shell: the folder it
/// was saved with when that still exists, otherwise the home folder.
pub(super) fn plain_terminal_restart_folder(
    remembered: Option<&Path>,
    home: Option<PathBuf>,
) -> Result<PathBuf, &'static str> {
    match remembered.filter(|dir| dir.is_dir()) {
        Some(dir) => Ok(dir.to_path_buf()),
        None => home.ok_or("Your home folder could not be found. Set HOME and try again."),
    }
}

/// What a row says when its folder is gone.
pub(super) fn unavailable_message(path: &Path) -> String {
    unavailable_hint(&folder_name(path))
}

fn unavailable_hint(name: &str) -> String {
    format!(
        "{name} is unavailable: its folder is missing or was replaced. Use … (Shift+F10) › Relocate to find it."
    )
}

/// What the Projects banner says when Relocate is asked for a project whose
/// folder is still there: nothing changed (SPEC-0002 §4.6, the owner's answer
/// "Refuse with a notice"). It names the project, never the chosen folder.
pub(super) fn relocate_refused_message(name: &str) -> String {
    format!(
        "{name} is still in its folder, so Relocate changed nothing. Relocate finds a project whose folder is missing or was replaced."
    )
}

/// The wording when a requested split does not fit.
pub(super) fn infeasible_split(placement: Placement) -> String {
    match placement {
        Placement::Automatic => {
            "There is no room for another console here. Close one, or enlarge the window."
                .to_owned()
        }
        other => format!(
            "{} does not fit the selected console. Choose Automatic, or enlarge the window.",
            other.label()
        ),
    }
}

// --- Geometry --------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct R {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) w: i32,
    pub(super) h: i32,
}

impl R {
    pub(super) fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Frame_ {
    pub(super) compact: bool,
    pub(super) show_caption: bool,
    pub(super) close: R,
    pub(super) search: R,
    pub(super) segments: [R; 3],
    pub(super) list: R,
    pub(super) banner: Option<R>,
    pub(super) footer: R,
    pub(super) caption: R,
}

/// Panel-local geometry for a panel of `w` by `h` whose banner is `banner_h`
/// tall (0 for none). The banner takes its height from the list, never from
/// the footer.
pub(super) fn frame_with_banner(w: i32, h: i32, banner_h: i32) -> Frame_ {
    // Keep a full selected row even with a one-line error at the window
    // minimum. Share the search line and reuse the subtitle for SSH hover.
    let room = h - (FOOTER_AREA - 6) - 8 - LIST_TOP;
    let compact = room < ROW_H;
    let show_caption = room >= ROW_H + banner_h;
    let search_y = if compact { 68 } else { SEARCH_Y };
    let list_top = if compact { search_y + SEARCH_H + 8 } else { LIST_TOP };
    let mut x = if compact {
        w - PAD - Placement::ALL.map(Placement::width).iter().sum::<i32>() - 2 * 4
    } else {
        116
    };
    let segments = Placement::ALL.map(|placement| {
        let rect = R {
            x,
            y: if compact { search_y + (SEARCH_H - SEGMENT_H) / 2 } else { PLACEMENT_Y },
            w: placement.width(),
            h: SEGMENT_H,
        };
        x += placement.width() + 4;
        rect
    });
    let footer = R {
        x: PAD,
        y: if show_caption { h - FOOTER_AREA + 6 } else { h - 50 },
        w: w - 2 * PAD,
        h: 40,
    };
    let list_bottom = footer.y - 8 - banner_h;
    Frame_ {
        compact,
        show_caption,
        close: R {
            x: w - 44,
            y: 14,
            w: 30,
            h: 30,
        },
        search: R {
            x: PAD,
            y: search_y,
            w: if compact { segments[0].x - PAD - 10 } else { w - 2 * PAD },
            h: SEARCH_H,
        },
        segments,
        list: R {
            x: 0,
            y: list_top,
            w,
            h: (list_bottom - list_top).max(0),
        },
        banner: (banner_h > 0).then_some(R {
            x: PAD,
            y: list_bottom + 2,
            w: w - 2 * PAD,
            h: banner_h - 4,
        }),
        footer,
        caption: R {
            x: PAD,
            y: if show_caption { footer.y + footer.h + 6 } else { 42 },
            w: w - 2 * PAD,
            h: 22,
        },
    }
}

/// The width a banner's text has in a panel `w` wide: the banner less its
/// icon and padding.
pub(super) fn banner_room(w: i32) -> i32 {
    w - 2 * PAD - 40
}

/// The height of a banner showing `lines` lines; 0 for none.
pub(super) fn banner_height(lines: usize) -> i32 {
    match lines {
        0 => 0,
        n => BANNER_H + (n as i32 - 1) * BANNER_LINE_H,
    }
}

/// `message` in the lines a banner `room` px wide shows it in, whole (R77.5):
/// broken at word boundaries, and inside a word only where the word alone is
/// wider than the room (a project name has no length bound). Never shortened,
/// never an ellipsis.
pub(super) fn banner_lines(message: &str, room: i32, measure: &dyn Fn(&str) -> i32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in message.split('\n') {
        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_owned()
            } else {
                format!("{current} {word}")
            };
            if measure(&candidate) <= room {
                current = candidate;
                continue;
            }
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            for ch in word.chars() {
                current.push(ch);
                if current.chars().count() > 1 && measure(&current) > room {
                    current.pop();
                    lines.push(std::mem::replace(&mut current, ch.to_string()));
                }
            }
        }
        lines.push(current);
    }
    while lines.len() > 1 && lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RowFrame {
    pub(super) tile: R,
    pub(super) text_x: i32,
    pub(super) harness: R,
    pub(super) open: R,
    pub(super) pin: R,
    pub(super) more: R,
}

/// The controls of the row whose top edge is at `top` (panel-local), in a list
/// `w` wide. Controls sit at the right edge; the text takes the rest.
pub(super) fn row_frame(w: i32, top: i32) -> RowFrame {
    let right = w - 16 - 12;
    let more = R {
        x: right - 28,
        y: top + 25,
        w: 28,
        h: 34,
    };
    let pin = R {
        x: more.x - 32,
        y: more.y,
        w: 28,
        h: 34,
    };
    let open = R {
        x: pin.x - 10 - 104,
        y: top + 25,
        w: 104,
        h: 34,
    };
    // The harness chip shrinks before it would crowd the name: it leaves the
    // name 160 px, and never goes below an icon's width.
    let text_x = 78;
    let chip_w = (open.x - 8 - (text_x + 160)).clamp(44, 148);
    let harness = R {
        x: open.x - 8 - chip_w,
        y: top + 25,
        w: chip_w,
        h: 34,
    };
    RowFrame {
        tile: R {
            x: 28,
            y: top + 23,
            w: 38,
            h: 38,
        },
        text_x,
        harness,
        open,
        pin,
        more,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hit {
    Close,
    Placement(Placement),
    Row(usize),
    Harness(usize),
    Open(usize),
    Pin(usize),
    More(usize),
    Footer,
    AddSsh,
}

fn footer_focus(hit: Option<Hit>) -> PanelFocus {
    match hit {
        Some(Hit::Footer) => PanelFocus::Local,
        Some(Hit::AddSsh) => PanelFocus::Ssh,
        _ => PanelFocus::Search,
    }
}

// --- State -----------------------------------------------------------------

struct State {
    rows: Vec<Row>,
    focus: PanelFocus,
    renaming: Option<ssh::Target>,
    ssh_width: i32,
    query: String,
    placement: Placement,
    /// Index into the shown list.
    selected: usize,
    scroll: i32,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    banner: Banner,
}

impl State {
    /// The panel height its content wants: the list's rows (all of them, so
    /// typing in the search does not resize the panel), the banner at the
    /// panel's widest and the footer, never above `PANEL_H`.
    fn wanted_height(&self) -> i32 {
        let everything: Vec<usize> = (0..self.rows.len()).collect();
        let content = content_height(&items(&self.rows, &everything)).max(EMPTY_LIST_H);
        let banner = banner_height(self.banner_lines(PANEL_W).len());
        (LIST_TOP + content + 8 + FOOTER_AREA + banner).clamp(MIN_PANEL_H, PANEL_H)
    }

    /// The banner's message in the lines a panel `w` wide shows it in; none
    /// without a banner.
    fn banner_lines(&self, w: i32) -> Vec<String> {
        match &self.banner {
            Banner::None => Vec::new(),
            Banner::Busy(message) | Banner::Error(message) => {
                banner_lines(message, banner_room(w), &|text| measure(text, BANNER_SIZE, false))
            }
        }
    }

    fn new() -> Self {
        Self {
            rows: Vec::new(),
            focus: PanelFocus::Search,
            renaming: None,
            ssh_width: 120,
            query: String::new(),
            placement: Placement::Automatic,
            selected: 0,
            scroll: 0,
            hover: None,
            pressed: None,
            banner: Banner::None,
        }
    }

    fn shown(&self) -> Vec<usize> {
        visible(&self.rows, &self.query)
    }

    fn frame(&self, w: i32, h: i32) -> Frame_ {
        frame_with_banner(w, h, banner_height(self.banner_lines(w).len()))
    }

    /// The list item under panel-local `(x, y)`, with its top edge.
    fn item_at(&self, frame: &Frame_, x: i32, y: i32) -> Option<(Item, i32)> {
        if !frame.list.contains(x, y) {
            return None;
        }
        let shown = self.shown();
        let mut top = frame.list.y - self.scroll;
        for item in items(&self.rows, &shown) {
            let bottom = top + item.height();
            if y >= top && y < bottom {
                return Some((item, top));
            }
            top = bottom;
        }
        None
    }

    fn hit(&self, w: i32, h: i32, x: i32, y: i32) -> Option<Hit> {
        let frame = self.frame(w, h);
        if frame.close.contains(x, y) {
            return Some(Hit::Close);
        }
        for (placement, rect) in Placement::ALL.into_iter().zip(frame.segments) {
            if rect.contains(x, y) {
                return Some(Hit::Placement(placement));
            }
        }
        let [local, ssh] = ssh_dialog::footer(frame.footer, self.ssh_width);
        if ssh.contains(x, y) {
            return Some(Hit::AddSsh);
        }
        if local.contains(x, y) {
            return Some(Hit::Footer);
        }
        let (item, top) = self.item_at(&frame, x, y)?;
        let Item::Row(index) = item else {
            return None;
        };
        let parts = row_frame(w, top);
        Some(if parts.more.contains(x, y) {
            Hit::More(index)
        } else if parts.pin.contains(x, y) {
            Hit::Pin(index)
        } else if parts.open.contains(x, y) {
            Hit::Open(index)
        } else if parts.harness.contains(x, y) && self.rows[index].key.local().is_some() {
            Hit::Harness(index)
        } else {
            Hit::Row(index)
        })
    }

    /// Keep the selection inside the shown list and in view.
    fn settle(&mut self, w: i32, h: i32) {
        let shown = self.shown();
        self.selected = self.selected.min(shown.len().saturating_sub(1));
        let frame = self.frame(w, h);
        let list = items(&self.rows, &shown);
        let content = content_height(&list);
        if let Some(&index) = shown.get(self.selected) {
            let mut top = 0;
            for item in &list {
                if *item == Item::Row(index) {
                    self.scroll = scroll_to_show(self.scroll, top, item.height(), frame.list.h);
                    break;
                }
                top += item.height();
            }
        }
        self.scroll = clamp_scroll(self.scroll, content, frame.list.h);
    }
}

// --- View ------------------------------------------------------------------

pub(super) fn colour(rgb: theme::Rgb) -> Color {
    theme::color(rgb)
}

pub(super) fn measure(text: &str, size: i32, bold: bool) -> i32 {
    draw::set_font(
        if bold {
            theme::fonts::chrome_bold_font()
        } else {
            theme::fonts::chrome_font()
        },
        size,
    );
    draw::measure(text, false).0
}

/// Shorten `text` at its end so it fits `room` pixels.
pub(super) fn ellipsise_end(text: &str, size: i32, bold: bool, room: i32) -> String {
    if measure(text, size, bold) <= room {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    for keep in (1..chars.len()).rev() {
        let candidate: String = chars[..keep].iter().chain(std::iter::once(&'…')).collect();
        if measure(&candidate, size, bold) <= room {
            return candidate;
        }
    }
    "…".to_owned()
}

pub(super) fn text(
    label: &str,
    rect: R,
    ox: i32,
    oy: i32,
    size: i32,
    bold: bool,
    rgb: theme::Rgb,
    align: Align,
) {
    draw::set_draw_color(colour(rgb));
    draw::set_font(
        if bold {
            theme::fonts::chrome_bold_font()
        } else {
            theme::fonts::chrome_font()
        },
        size,
    );
    draw::draw_text2(label, ox + rect.x, oy + rect.y, rect.w, rect.h, align);
}

/// The search field's text area, panel-local: where the real input and its
/// placeholder sit. The canvas leaves it alone.
pub(super) fn search_field(frame: &Frame_) -> R {
    R {
        x: frame.search.x + 36,
        y: frame.search.y + 6,
        w: frame.search.w - 36 - 60,
        h: frame.search.h - 12,
    }
}

/// Run `paint` once for each of the four bands of `outer` that surround `hole`,
/// each clipped to its band, so nothing is painted inside `hole`.
pub(super) fn paint_around(ox: i32, oy: i32, outer: R, hole: R, paint: &dyn Fn()) {
    let bands = [
        R {
            x: outer.x,
            y: outer.y,
            w: outer.w,
            h: hole.y - outer.y,
        },
        R {
            x: outer.x,
            y: hole.y + hole.h,
            w: outer.w,
            h: outer.y + outer.h - (hole.y + hole.h),
        },
        R {
            x: outer.x,
            y: hole.y,
            w: hole.x - outer.x,
            h: hole.h,
        },
        R {
            x: hole.x + hole.w,
            y: hole.y,
            w: outer.x + outer.w - (hole.x + hole.w),
            h: hole.h,
        },
    ];
    for band in bands {
        if band.w > 0 && band.h > 0 {
            draw::push_clip(ox + band.x, oy + band.y, band.w, band.h);
            paint();
            draw::pop_clip();
        }
    }
}

pub(super) fn fill_round(rect: R, ox: i32, oy: i32, radius: i32, fill: theme::Rgb, line: Option<theme::Rgb>) {
    draw::set_draw_color(colour(fill));
    draw::draw_rounded_rectf(ox + rect.x, oy + rect.y, rect.w, rect.h, radius);
    if let Some(line) = line {
        draw::set_draw_color(colour(line));
        draw::draw_rounded_rect(ox + rect.x, oy + rect.y, rect.w, rect.h, radius);
    }
}

fn paint(widget: &Widget, state: &State, search_has_text: bool) {
    let t = tokens();
    let (ox, oy, w, h) = (widget.x(), widget.y(), widget.w(), widget.h());
    let frame = state.frame(w, h);
    let shown = state.shown();
    let list = items(&state.rows, &shown);

    // The canvas paints its whole surface, inside the panel's border, so a
    // redraw of the canvas alone (a popup menu closing, a hover) is complete.
    // The one exception is the search text area: the real input and its
    // placeholder sit there and are not redrawn with the canvas, so the canvas
    // never paints inside it.
    let field = search_field(&frame);
    paint_around(ox, oy, R { x: 0, y: 0, w, h }, field, &|| {
        draw::set_draw_color(colour(t.popover));
        draw::draw_rounded_rectf(ox + 1, oy + 1, w - 2, h - 2, 9);
    });

    // Header: title, subtitle, count, close.
    text(
        "Projects",
        R {
            x: 24,
            y: 14,
            w: w - 200,
            h: 28,
        },
        ox,
        oy,
        22,
        true,
        t.text_strong,
        Align::Left | Align::Inside,
    );
    text(
        if state.renaming.is_some() {
            "Type a project name. Enter saves, Esc cancels."
        } else {
            "Open an independent terminal in a project folder."
        },
        R {
            x: 24,
            y: 42,
            w: w - 200,
            h: 20,
        },
        ox,
        oy,
        13,
        false,
        t.muted,
        Align::Left | Align::Inside,
    );
    let count = format!("{} registered", state.rows.len());
    text(
        &count,
        R {
            x: w - 170,
            y: 18,
            w: 116,
            h: 20,
        },
        ox,
        oy,
        12,
        false,
        t.muted,
        Align::Right | Align::Inside,
    );
    if state.hover == Some(Hit::Close) {
        fill_round(frame.close, ox, oy, 6, t.accent_fill, None);
    }
    icons::draw_in(
        Icon::Close,
        ox + frame.close.x,
        oy + frame.close.y,
        frame.close.w,
        frame.close.h,
        16,
        t.muted,
    );

    // Search field chrome around the input, which paints its own text area.
    paint_around(ox, oy, frame.search, field, &|| {
        draw::set_draw_color(colour(t.input));
        draw::draw_rounded_rectf(
            ox + frame.search.x,
            oy + frame.search.y,
            frame.search.w,
            frame.search.h,
            8,
        );
    });
    draw::set_draw_color(colour(if state.focus == PanelFocus::Search { t.accent_border } else { t.border_input }));
    draw::draw_rounded_rect(
        ox + frame.search.x,
        oy + frame.search.y,
        frame.search.w,
        frame.search.h,
        8,
    );
    icons::draw_in(
        Icon::Search,
        ox + frame.search.x + 8,
        oy + frame.search.y,
        24,
        frame.search.h,
        16,
        t.muted,
    );
    let hint = R {
        x: frame.search.x + frame.search.w - 52,
        y: frame.search.y,
        w: 44,
        h: frame.search.h,
    };
    text(
        "Esc",
        hint,
        ox,
        oy,
        11,
        false,
        t.faint,
        Align::Right | Align::Inside,
    );
    let _ = search_has_text;

    // Placement.
    if !frame.compact {
        super::sidebar::spaced_label(
            "PLACEMENT",
            ox + PAD + 2,
            oy + PLACEMENT_Y,
            SEGMENT_H,
            colour(t.muted),
        );
    }
    for (placement, rect) in Placement::ALL.into_iter().zip(frame.segments) {
        let selected = state.placement == placement;
        let hovered = state.hover == Some(Hit::Placement(placement));
        let pressed = hovered && state.pressed == Some(Hit::Placement(placement));
        let (fill, line, ink) = if pressed {
            (t.accent_press, Some(t.accent_border), t.link)
        } else if selected {
            (t.accent_fill, Some(t.accent_border), t.link)
        } else if hovered {
            (t.highlight_fill, Some(t.border), t.text)
        } else {
            (t.input, Some(t.border), t.muted)
        };
        fill_round(rect, ox, oy, 6, fill, line);
        icons::draw_in(
            placement.icon(),
            ox + rect.x + 8,
            oy + rect.y,
            20,
            rect.h,
            15,
            ink,
        );
        text(
            placement.label(),
            R {
                x: rect.x + 30,
                y: rect.y,
                w: rect.w - 34,
                h: rect.h,
            },
            ox,
            oy,
            12,
            selected,
            ink,
            Align::Left | Align::Inside,
        );
    }
    draw::set_draw_color(colour(t.border));
    draw::draw_line(
        ox + PAD,
        oy + frame.list.y - 6,
        ox + w - PAD,
        oy + frame.list.y - 6,
    );

    // The list, clipped to its viewport.
    draw::push_clip(
        ox + frame.list.x,
        oy + frame.list.y,
        frame.list.w,
        frame.list.h,
    );
    let mut top = frame.list.y - state.scroll;
    let selected_index = shown.get(state.selected).copied();
    for item in &list {
        let bottom = top + item.height();
        if bottom > frame.list.y && top < frame.list.y + frame.list.h {
            match item {
                Item::Header(label) => {
                    draw::push_clip(ox + 24, oy + top + 6, 200, 18);
                    super::sidebar::spaced_label(label, ox + 24, oy + top + 6, 18, colour(t.muted));
                    draw::pop_clip();
                }
                Item::Row(index) => paint_row(
                    ox,
                    oy,
                    w,
                    top,
                    &state.rows[*index],
                    *index,
                    selected_index == Some(*index),
                    state.hover,
                    state.pressed,
                ),
            }
        }
        top = bottom;
    }
    if list.is_empty() {
        let message = if state.rows.is_empty() {
            "No projects yet. Choose Open project directory… to add one."
        } else {
            "No project matches this search."
        };
        text(
            message,
            R {
                x: PAD,
                y: frame.list.y + 24,
                w: w - 2 * PAD,
                h: 24,
            },
            ox,
            oy,
            13,
            false,
            t.muted,
            Align::Center | Align::Inside,
        );
    }
    // A thin scroll bar when the list is longer than its viewport.
    let content = content_height(&list);
    if content > frame.list.h && frame.list.h > 0 {
        let bar_h = (frame.list.h * frame.list.h / content).max(24);
        let travel = frame.list.h - bar_h;
        let max_scroll = (content - frame.list.h).max(1);
        let bar_y = frame.list.y + travel * state.scroll / max_scroll;
        draw::set_draw_color(colour(t.scrollbar));
        draw::draw_rounded_rectf(ox + w - 8, oy + bar_y, 4, bar_h, 2);
    }
    draw::pop_clip();

    // Banner: starting, or an actionable error.
    if let (Some(rect), banner) = (frame.banner, &state.banner) {
        let (message, ink, icon, fill) = match banner {
            Banner::Busy(message) => (message, t.text, Icon::Terminal, t.accent_fill),
            Banner::Error(message) => (message, t.danger, Icon::Warning, t.input),
            Banner::None => unreachable!("a banner rect exists only with a banner"),
        };
        let outline = if matches!(banner, Banner::Error(_)) { t.danger } else { t.border };
        fill_round(rect, ox, oy, 6, fill, Some(outline));
        // The icon beside the first line; the message whole, one line under
        // another, centred in the banner.
        icons::draw_in(icon, ox + rect.x + 6, oy + rect.y, 24, BANNER_H - 4, 16, ink);
        let lines = banner_lines(message, banner_room(w), &|text| measure(text, BANNER_SIZE, false));
        let top = rect.y + (rect.h - lines.len() as i32 * BANNER_LINE_H) / 2;
        for (index, line) in lines.iter().enumerate() {
            text(
                line,
                R {
                    x: rect.x + 34,
                    y: top + index as i32 * BANNER_LINE_H,
                    w: banner_room(w),
                    h: BANNER_LINE_H,
                },
                ox,
                oy,
                BANNER_SIZE,
                false,
                ink,
                Align::Left | Align::Inside,
            );
        }
    }

    ssh_dialog::paint_footer(
        (ox, oy), ssh_dialog::footer(frame.footer, state.ssh_width),
        "Open project directory…", state.focus, footer_focus(state.hover), footer_focus(state.pressed),
    );
    if frame.show_caption {
        text(
            "Opening a project creates a new console. Existing sessions keep running.",
            frame.caption,
            ox,
            oy,
            11,
            false,
            t.muted,
            Align::Left | Align::Inside,
        );
    }
    if let Some(Hit::Row(index) | Hit::Open(index)) = state.hover {
        if let Some(row) = state.rows.get(index) {
            ssh_dialog::hover_destination(&row.key, frame.caption, ox, oy);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_row(
    ox: i32,
    oy: i32,
    w: i32,
    top: i32,
    row: &Row,
    index: usize,
    selected: bool,
    hover: Option<Hit>,
    pressed: Option<Hit>,
) {
    let t = tokens();
    let parts = row_frame(w, top);
    let body = R {
        x: 16,
        y: top + 2,
        w: w - 32,
        h: ROW_H - 4,
    };
    let hovered_row = matches!(
        hover,
        Some(Hit::Row(i) | Hit::Harness(i) | Hit::Open(i) | Hit::Pin(i) | Hit::More(i)) if i == index
    );
    if selected {
        // Selection is a fill and an accent bar, not colour alone.
        fill_round(body, ox, oy, 8, t.highlight_fill, None);
        draw::set_draw_color(colour(t.accent_bright));
        draw::draw_rounded_rectf(ox + body.x, oy + body.y + 10, 3, body.h - 20, 1);
    } else if hovered_row {
        fill_round(body, ox, oy, 8, t.hover_fill, None);
    }
    draw::set_draw_color(colour(t.border));
    draw::draw_line(
        ox + 24,
        oy + top + ROW_H - 1,
        ox + w - 24,
        oy + top + ROW_H - 1,
    );

    let dim = !row.available;
    let ink = if dim { t.muted } else { t.text_strong };
    fill_round(parts.tile, ox, oy, 8, t.icon_tile, None);
    icons::draw_in(
        Icon::Folder,
        ox + parts.tile.x,
        oy + parts.tile.y,
        parts.tile.w,
        parts.tile.h,
        20,
        if dim { t.faint } else { t.link },
    );

    let room = (parts.harness.x - parts.text_x - 10).max(40);
    let name = ellipsise_end(&row.name, 15, true, room);
    text(
        &name,
        R {
            x: parts.text_x,
            y: top + 10,
            w: room,
            h: 20,
        },
        ox,
        oy,
        15,
        true,
        ink,
        Align::Left | Align::Inside,
    );
    let path = row.key.path_line(&row.path, room);
    text(
        &path,
        R {
            x: parts.text_x,
            y: top + 32,
            w: room,
            h: 18,
        },
        ox,
        oy,
        12,
        false,
        t.muted,
        Align::Left | Align::Inside,
    );
    // Status: a dot and words, so colour is never the only signal.
    let (dot, message, message_ink) = if !row.available {
        (
            t.warning,
            "Unavailable · folder missing or replaced".to_owned(),
            t.warning,
        )
    } else if matches!(row.key, Folder::Ssh(_)) && row.last_opened == 0 && row.active == 0 {
        (t.faint, "Not opened yet".to_owned(), t.muted)
    } else if row.active > 0 {
        (
            t.accent_bright,
            format!(
                "{} active console{}",
                row.active,
                if row.active == 1 { "" } else { "s" }
            ),
            t.muted,
        )
    } else {
        (t.faint, "Previously opened".to_owned(), t.muted)
    };
    draw::set_draw_color(colour(dot));
    draw::draw_pie(ox + parts.text_x, oy + top + 58, 8, 8, 0.0, 360.0);
    text(
        &message,
        R {
            x: parts.text_x + 14,
            y: top + 53,
            w: room - 14,
            h: 18,
        },
        ox,
        oy,
        12,
        false,
        message_ink,
        Align::Left | Align::Inside,
    );

    if let Folder::Ssh(target) = &row.key {
        text(target.program.label(), parts.harness, ox, oy, 13, false, t.text, Align::Center | Align::Inside);
    } else {
        // Harness chip.
        let chip_hover = hover == Some(Hit::Harness(index));
        fill_round(
            parts.harness,
            ox,
            oy,
            6,
            if chip_hover { t.highlight_fill } else { t.input },
            Some(if chip_hover {
                t.accent_border
            } else {
                t.border_input
            }),
        );
        // The harness is named by its label; the same terminal glyph on every
        // chip said nothing.
        let label = ellipsise_end(row.harness.label(), 13, false, parts.harness.w - 40);
        text(
            &label,
            R {
                x: parts.harness.x + 12,
                y: parts.harness.y,
                w: parts.harness.w - 38,
                h: parts.harness.h,
            },
            ox,
            oy,
            13,
            false,
            if chip_hover { t.text_strong } else { t.text },
            Align::Left | Align::Inside,
        );
        icons::draw_in(
            Icon::ChevronDown,
            ox + parts.harness.x + parts.harness.w - 26,
            oy + parts.harness.y,
            20,
            parts.harness.h,
            14,
            t.muted,
        );
    }

    // Open.
    let open_hover = hover == Some(Hit::Open(index));
    let enabled = row.available;
    fill_round(
        parts.open,
        ox,
        oy,
        6,
        if !enabled {
            t.input
        } else if open_hover && pressed == Some(Hit::Open(index)) {
            t.pressed_fill
        } else if open_hover {
            t.accent_press
        } else {
            t.accent_fill
        },
        Some(if enabled { t.accent_border } else { t.border }),
    );
    let open_ink = if enabled { t.link } else { t.faint };
    icons::draw_in(
        Icon::Terminal,
        ox + parts.open.x + 10,
        oy + parts.open.y,
        20,
        parts.open.h,
        15,
        open_ink,
    );
    text(
        "Open",
        R {
            x: parts.open.x + 34,
            y: parts.open.y,
            w: parts.open.w - 38,
            h: parts.open.h,
        },
        ox,
        oy,
        13,
        true,
        open_ink,
        Align::Left | Align::Inside,
    );

    // Pin and more.
    for (hit, rect, icon, active) in [
        (Hit::Pin(index), parts.pin, if row.pinned { Icon::PinFilled } else { Icon::Pin }, row.pinned),
        (Hit::More(index), parts.more, Icon::More, false),
    ] {
        // A pinned row's pin sits on a filled chip: the state does not rest on
        // the icon's colour alone, and there is no second mark beside it.
        if hover == Some(hit) || active {
            fill_round(rect, ox, oy, 6, t.accent_fill, if active { Some(t.accent_border) } else { None });
        }
        icons::draw_in(
            icon,
            ox + rect.x,
            oy + rect.y,
            rect.w,
            rect.h,
            16,
            if active { t.accent_bright } else { t.muted },
        );
    }
}

// --- Events ----------------------------------------------------------------

/// Resolve before list navigation so a remapped Home or Page key works in
/// the search field too. The active panel dismisses itself. Opening a sibling
/// leaves the switch and its focus checks to the main loop, and so does the
/// search chord, which asks for Search project as the top bar's field does.
pub(super) fn panel_shortcut(current: PaneCommand, key: Key, state: Shortcut) -> Option<Action> {
    use PaneCommand::{Bookmarks, Projects, Settings};
    if super::search_shortcut(key, state) {
        return Some(Action::SearchProject);
    }
    let command = shortcuts::resolve(key, state, shortcuts::Context::default())?;
    match command {
        Projects if current == Projects => Some(Action::Launcher(Event::Dismiss)),
        Bookmarks if current == Bookmarks => Some(Action::Bookmarks(bookmarks::Event::Dismiss)),
        Settings if current == Settings => Some(Action::Settings(settings::Event::Dismiss)),
        Projects => Some(Action::OpenLauncher),
        Bookmarks => Some(Action::OpenBookmarks),
        Settings => Some(Action::OpenSettings),
        _ => None,
    }
}

struct Shared {
    state: RefCell<State>,
    send: app::Sender<Action>,
    field: ssh_dialog::NameField,
}

impl Shared {
    fn emit(&self, event: Event) {
        self.send.send(Action::Launcher(event));
    }

    /// Carry out a completed click on `hit`.
    fn activate(&self, hit: Hit, canvas: &Widget, anchor: (i32, i32)) {
        let (w, _) = (canvas.w(), canvas.h());
        let row = |index: usize| self.state.borrow().rows.get(index).cloned();
        match hit {
            Hit::Close => self.emit(Event::Dismiss),
            Hit::Placement(placement) => {
                self.state.borrow_mut().placement = placement;
                canvas.clone().redraw();
            }
            Hit::Row(index) | Hit::Open(index) => {
                if let Some(row) = row(index) {
                    self.open_row(&row, canvas);
                }
            }
            Hit::Harness(index) => {
                let Some(row) = row(index) else { return };
                let Folder::Local(key) = row.key else { return };
                let labels = [
                    HarnessKind::ClaudeCode.label(),
                    HarnessKind::OpenCode.label(),
                    HarnessKind::Codex.label(),
                    HarnessKind::PrimeAgent.label(),
                    HarnessKind::Shell.label(),
                    "Other executable…",
                ];
                let entries: Vec<menu_popup::Entry> = labels
                    .iter()
                    .map(|label| menu_popup::Entry::new(label, true))
                    .collect();
                let at = (canvas.x() + anchor.0, canvas.y() + anchor.1);
                let limit = app::first_window().map(|window| window.w());
                let Some(label) = menu_popup::popup(&entries, at.0, at.1, 170, limit)
                    .map(|index| labels[index])
                else {
                    return;
                };
                if label == "Other executable…" {
                    self.emit(Event::OtherExecutable {
                        project: row.project,
                    });
                } else if let Some(kind) = HarnessKind::ALL
                    .into_iter()
                    .find(|kind| kind.label() == label)
                {
                    // Choosing a harness is not a launch.
                    self.emit(Event::SetHarness {
                        key,
                        harness: kind,
                    });
                }
            }
            Hit::Pin(index) => {
                if let Some(row) = row(index) {
                    self.emit(match row.key {
                        Folder::Local(key) => Event::TogglePin { key },
                        Folder::Ssh(target) => Event::Ssh(ssh_dialog::Event::TogglePin(target)),
                    });
                }
            }
            Hit::More(index) => {
                let Some(row) = row(index) else { return };
                let second = match row.key {
                    Folder::Local(_) => "Relocate…",
                    Folder::Ssh(_) => "Rename",
                };
                let entries = [
                    menu_popup::Entry::new("Remove from history", true),
                    menu_popup::Entry::new(second, true),
                ];
                let at = (canvas.x() + anchor.0, canvas.y() + anchor.1);
                let limit = app::first_window().map(|window| window.w());
                match (menu_popup::popup(&entries, at.0, at.1, 170, limit), row.key) {
                    (Some(0), Folder::Local(key)) => self.emit(Event::Remove { key }),
                    (Some(1), Folder::Local(key)) => self.emit(Event::Relocate { key }),
                    (Some(0), Folder::Ssh(target)) => self.emit(Event::Ssh(ssh_dialog::Event::Remove(target))),
                    (Some(1), Folder::Ssh(target)) => {
                        self.state.borrow_mut().renaming = Some(target);
                        self.field.begin(&row.name);
                        canvas.clone().redraw();
                    }
                    _ => {}
                }
            }
            Hit::AddSsh => self.emit(Event::Ssh(ssh_dialog::Event::Add)),
            Hit::Footer => self.emit(Event::OpenDirectory),
        }
        let _ = w;
    }

    fn open_row(&self, row: &Row, canvas: &Widget) {
        if !row.available {
            // An unavailable folder is never opened or replaced silently.
            self.state.borrow_mut().banner = Banner::Error(unavailable_hint(&row.name));
            canvas.clone().redraw();
            return;
        }
        let placement = self.state.borrow().placement;
        self.emit(match &row.key {
            Folder::Ssh(target) => Event::Ssh(ssh_dialog::Event::Open(target.clone(), placement)),
            Folder::Local(key) => Event::Open {
                key: key.clone(),
                project: row.project,
                harness: row.harness,
                placement,
            },
        });
    }

    /// Leave the name editor: the field is the (empty) filter again.
    fn end_rename(&self, canvas: &Widget) {
        {
            let mut state = self.state.borrow_mut();
            if state.renaming.take().is_none() {
                return;
            }
            state.query.clear();
        }
        self.field.end();
        canvas.clone().redraw();
    }

    /// Open the selected row (Enter in the search field).
    fn open_selected(&self, canvas: &Widget) {
        let row = {
            let state = self.state.borrow();
            state
                .shown()
                .get(state.selected)
                .and_then(|&index| state.rows.get(index).cloned())
        };
        if let Some(row) = row {
            self.open_row(&row, canvas);
        }
    }

    /// Shift+F10: the highlighted row's "..." menu, as a click on it opens it.
    fn selected_menu(&self, canvas: &Widget) {
        let selected = {
            let state = self.state.borrow();
            state.shown().get(state.selected).copied()
        };
        if let Some(index) = selected {
            let hit = Hit::More(index);
            let anchor = popup_anchor(&self.state.borrow(), canvas.w(), canvas.h(), hit);
            self.activate(hit, canvas, anchor);
        }
    }
}

fn handle_canvas(widget: &mut Widget, shared: &Rc<Shared>, event: fltk::enums::Event) -> bool {
    let at = |widget: &Widget| (app::event_x() - widget.x(), app::event_y() - widget.y());
    match event {
        fltk::enums::Event::Enter | fltk::enums::Event::Move | fltk::enums::Event::Drag => {
            let (x, y) = at(widget);
            let next = shared.state.borrow().hit(widget.w(), widget.h(), x, y);
            // FLTK can deliver another event while `redraw` or the tooltip run
            // (a window resize does), so no state borrow may be held across them.
            let changed = {
                let mut state = shared.state.borrow_mut();
                let changed = state.hover != next;
                if changed {
                    state.hover = next;
                }
                changed
            };
            if changed {
                widget.redraw();
                if let Some(tip) = next.and_then(tooltip) {
                    fltk::misc::Tooltip::enter_area(widget, 0, 0, widget.w(), widget.h(), tip);
                }
            }
            true
        }
        fltk::enums::Event::Leave => {
            let changed = shared.state.borrow_mut().hover.take().is_some();
            if changed {
                widget.redraw();
            }
            true
        }
        fltk::enums::Event::Push => {
            let (x, y) = at(widget);
            let hit = shared.state.borrow().hit(widget.w(), widget.h(), x, y);
            shared.state.borrow_mut().focus = PanelFocus::Search;
            shared.state.borrow_mut().pressed = hit;
            // A press in the list moves the selection to that row.
            if let Some(Hit::Row(index) | Hit::Harness(index) | Hit::Open(index)) = hit {
                let mut state = shared.state.borrow_mut();
                if let Some(position) = state.shown().iter().position(|&shown| shown == index) {
                    state.selected = position;
                }
            }
            widget.redraw();
            true
        }
        fltk::enums::Event::Released => {
            let (x, y) = at(widget);
            let released = shared.state.borrow().hit(widget.w(), widget.h(), x, y);
            let pressed = shared.state.borrow_mut().pressed.take();
            if let (Some(pressed), Some(released)) = (pressed, released) {
                if pressed == released {
                    // Anchor popups under the control that was clicked.
                    let anchor =
                        popup_anchor(&shared.state.borrow(), widget.w(), widget.h(), released);
                    shared.activate(released, widget, anchor);
                }
            }
            widget.redraw();
            true
        }
        fltk::enums::Event::MouseWheel => {
            let (w, h) = (widget.w(), widget.h());
            let dy = app::event_dy();
            let scrolled = {
                let mut state = shared.state.borrow_mut();
                let frame = state.frame(w, h);
                let list = items(&state.rows, &state.shown());
                let content = content_height(&list);
                let step = match dy {
                    fltk::app::MouseWheel::Down => 48,
                    fltk::app::MouseWheel::Up => -48,
                    _ => 0,
                };
                let next = clamp_scroll(state.scroll + step, content, frame.list.h);
                let scrolled = next != state.scroll;
                if scrolled {
                    state.scroll = next;
                }
                scrolled
            };
            if scrolled {
                widget.redraw();
            }
            true
        }
        _ => false,
    }
}

fn tooltip(hit: Hit) -> Option<&'static std::ffi::CStr> {
    Some(match hit {
        Hit::Close => c"Close (Esc)",
        Hit::Pin(_) => c"Pin to the top, or unpin",
        Hit::More(_) => c"More project actions",
        Hit::Harness(_) => c"Choose what to start in this project (does not open it)",
        Hit::Open(_) => c"Open a new console in this project",
        Hit::AddSsh => c"Save an SSH folder without connecting",
        Hit::Footer => c"Register another project folder and open it",
        _ => return None,
    })
}

/// Panel-local point just under the control a popup menu belongs to.
fn popup_anchor(state: &State, w: i32, h: i32, hit: Hit) -> (i32, i32) {
    let frame = state.frame(w, h);
    if let Hit::Harness(index) | Hit::More(index) = hit {
        let mut top = frame.list.y - state.scroll;
        for item in items(&state.rows, &state.shown()) {
            if item == Item::Row(index) {
                let parts = row_frame(w, top);
                let rect = if matches!(hit, Hit::Harness(_)) {
                    parts.harness
                } else {
                    parts.more
                };
                return (rect.x, rect.y + rect.h + 2);
            }
            top += item.height();
        }
    }
    (0, 0)
}

// --- The launcher ------------------------------------------------------------

pub(super) struct Launcher {
    overlay: Overlay,
    shared: Rc<Shared>,
    canvas: Widget,
    search: Input,
    placeholder: Frame,
    window: Cell<(i32, i32)>,
    /// The tokens the widgets were last styled with.
    styled: Cell<crate::theme::tokens::Tokens>,
}

impl Launcher {
    /// Create the launcher as the topmost child of `window`, hidden.
    pub(super) fn new(window: &mut fltk::window::Window, send: app::Sender<Action>) -> Self {
        let shared = Rc::new(Shared {
            state: RefCell::new(State::new()),
            send,
            field: Default::default(),
        });
        shared.state.borrow_mut().ssh_width = ssh_dialog::ssh_width();
        let dismiss: Rc<dyn Fn()> = Rc::new({
            let shared = shared.clone();
            move || shared.emit(Event::Dismiss)
        });
        let overlay = Overlay::new(window, dismiss, OutsidePress::PassesAdmitted);
        overlay.panel.begin();
        let mut canvas = Widget::new(0, 0, PANEL_W, PANEL_H, None);
        let mut search = Input::new(0, 0, 100, 24, None);
        let mut placeholder = Frame::new(0, 0, 100, 24, None);
        overlay.panel.end();
        shared.field.attach(&search, &placeholder);

        canvas.draw({
            let shared = shared.clone();
            let search = search.clone();
            move |widget| {
                let state = shared.state.borrow();
                paint(widget, &state, !search.value().is_empty());
            }
        });
        canvas.handle({
            let shared = shared.clone();
            move |widget, event| handle_canvas(widget, &shared, event)
        });

        search.set_frame(fltk::enums::FrameType::FlatBox);
        search.set_text_size(14);
        search.set_trigger(fltk::enums::CallbackTrigger::Changed);
        search.set_callback({
            let shared = shared.clone();
            let canvas = canvas.clone();
            let mut placeholder = placeholder.clone();
            move |input| {
                if shared.state.borrow().renaming.is_none() {
                    let mut state = shared.state.borrow_mut();
                    state.focus = PanelFocus::Search;
                    state.query = input.value();
                    state.selected = 0;
                    state.scroll = 0;
                    state.pressed = None;
                    let (w, h) = (canvas.w(), canvas.h());
                    state.settle(w, h);
                }
                if input.value().is_empty() {
                    placeholder.show();
                } else {
                    placeholder.hide();
                }
                canvas.clone().redraw();
            }
        });
        super::text_edit_menu::install(&mut search, {
            let shared = shared.clone();
            let canvas = canvas.clone();
            move |input, event| match event {
                fltk::enums::Event::Push => {
                    shared.state.borrow_mut().focus = PanelFocus::Search;
                    canvas.clone().redraw();
                    false
                }
                fltk::enums::Event::KeyDown => {
                    let key = app::event_key();
                    let renaming = shared.state.borrow().renaming.clone();
                    if let Some(target) = renaming {
                        return match key {
                            Key::Escape => {
                                shared.end_rename(&canvas);
                                true
                            }
                            Key::Enter | Key::KPEnter => {
                                shared.emit(Event::Ssh(ssh_dialog::rename(target, input)));
                                true
                            }
                            Key::Tab => true,
                            _ => false,
                        };
                    }
                    if let Some(action) =
                        panel_shortcut(PaneCommand::Projects, key, app::event_state())
                    {
                        shared.send.send(action);
                        return true;
                    }
                    let (w, h) = (canvas.w(), canvas.h());
                    let step = |delta: i32| {
                        let mut state = shared.state.borrow_mut();
                        state.focus = PanelFocus::Search;
                        let shown = state.shown().len();
                        state.selected = step_selection(state.selected, delta, shown);
                        state.settle(w, h);
                        drop(state);
                        canvas.clone().redraw();
                        true
                    };
                    match key {
                        Key::Escape => {
                            shared.emit(Event::Dismiss);
                            true
                        }
                        Key::Up => step(-1),
                        Key::Down => step(1),
                        Key::PageUp => step(-5),
                        Key::PageDown => step(5),
                        Key::Enter | Key::KPEnter => {
                            let focus = shared.state.borrow().focus;
                            shared.state.borrow_mut().focus = PanelFocus::Search;
                            match focus {
                                PanelFocus::Search => shared.open_selected(&canvas),
                                PanelFocus::Local => shared.emit(Event::OpenDirectory),
                                PanelFocus::Ssh => shared.emit(Event::Ssh(ssh_dialog::Event::Add)),
                            }
                            canvas.clone().redraw();
                            true
                        }
                        Key::F10
                            if app::event_state()
                                & (Shortcut::Shift | Shortcut::Ctrl | Shortcut::Alt | Shortcut::Meta)
                                == Shortcut::Shift =>
                        {
                            shared.selected_menu(&canvas);
                            true
                        }
                        Key::Tab => {
                            shared.state.borrow_mut().focus.step();
                            canvas.clone().redraw();
                            true
                        }
                        _ => false,
                    }
                }
                _ => false,
            }
        });

        placeholder.set_frame(fltk::enums::FrameType::NoBox);
        placeholder.set_label_size(14);
        placeholder.set_align(Align::Left | Align::Inside);

        let mut launcher = Self {
            overlay,
            shared,
            canvas,
            search,
            placeholder,
            window: Cell::new((0, 0)),
            styled: Cell::new(tokens()),
        };
        launcher.restyle();
        launcher
    }

    /// Restyle the real widgets when the interface theme or its colours changed.
    pub(super) fn sync_theme(&mut self) {
        if self.styled.get() != tokens() {
            self.restyle();
        }
    }

    /// Re-read the interface tokens (a theme change).
    pub(super) fn restyle(&mut self) {
        let t = tokens();
        self.styled.set(t);
        self.search.set_color(colour(t.input));
        self.search.set_text_color(colour(t.text_strong));
        self.search.set_cursor_color(colour(t.accent_bright));
        self.search.set_selection_color(colour(t.accent_border));
        self.search.set_text_font(theme::fonts::chrome_font());
        self.placeholder.set_label_color(colour(t.muted));
        self.placeholder.set_label_font(theme::fonts::chrome_font());
        self.canvas.redraw();
    }

    pub(super) fn repaint_over(&mut self, damaged: &[(i32, i32, i32, i32)]) {
        self.overlay.repaint_over(damaged)
    }

    pub(super) fn is_open(&self) -> bool {
        self.overlay.is_open()
    }

    /// The launcher's targets in window logical px, from its own `frame` and
    /// `row_frame` (the rectangles `hit` tests), for the geometry dump
    /// (SPEC-0002 §6.11); none while it is closed. A row is named by its key;
    /// one scrolled out of the list is listed as not visible.
    #[cfg(feature = "geometry-dump")]
    pub(super) fn dump_controls(&self) -> (Widget, Vec<super::geometry_dump::Placed>) {
        use super::geometry_dump::Placed;
        if !self.is_open() {
            return (self.canvas.clone(), Vec::new());
        }
        let (ox, oy, w, h) = (self.canvas.x(), self.canvas.y(), self.canvas.w(), self.canvas.h());
        let placed = |id: String, r: R, visible: bool| Placed {
            id,
            rect: [ox + r.x, oy + r.y, r.w, r.h],
            visible,
            active: true,
        };
        let state = self.shared.state.borrow();
        let frame = state.frame(w, h);
        let mut controls = vec![placed("launcher::Hit::Close".into(), frame.close, true)];
        controls.extend(Placement::ALL.into_iter().zip(frame.segments).map(|(placement, rect)| {
            placed(format!("launcher::Hit::Placement({placement:?})"), rect, true)
        }));
        let [local, ssh] = ssh_dialog::footer(frame.footer, state.ssh_width);
        controls.push(placed("launcher::Hit::Footer".into(), local, true));
        controls.push(placed("launcher::Hit::AddSsh".into(), ssh, true));
        let list = frame.list;
        let mut top = list.y - state.scroll;
        for item in items(&state.rows, &state.shown()) {
            let shown = top + item.height() > list.y && top < list.y + list.h;
            if let Item::Row(index) = item {
                let key = &state.rows[index].path;
                let parts = row_frame(w, top);
                controls.push(placed(
                    format!("launcher::Hit::Row({key})"),
                    R { x: list.x, y: top, w: list.w, h: item.height() },
                    shown,
                ));
                for (part, rect) in [
                    ("Harness", parts.harness),
                    ("Open", parts.open),
                    ("Pin", parts.pin),
                    ("More", parts.more),
                ] {
                    if part != "Harness" || state.rows[index].key.local().is_some() {
                        controls.push(placed(format!("launcher::Hit::{part}({key})"), rect, shown));
                    }
                }
            }
            top += item.height();
        }
        (self.canvas.clone(), controls)
    }

    /// The placement segment currently selected in the footer.
    pub(super) fn placement(&self) -> Placement {
        self.shared.state.borrow().placement
    }

    /// Window-coordinate bounds of the panel and of the area it covers.
    fn bounds(window: (i32, i32), top: i32, anchor_x: i32, want_h: i32) -> (Bounds, Bounds) {
        // The panel ends above the status bar, which it must not cover.
        let above_status = (window.0, window.1 - super::status_bar::STATUS_BAR_HEIGHT);
        let panel = place_panel(above_status, anchor_x, top + 4, (PANEL_W, want_h), MARGIN);
        let area = Bounds {
            x: 0,
            y: top,
            w: window.0,
            h: (window.1 - top).max(1),
        };
        (area, panel)
    }

    fn layout_children(&mut self, panel: Bounds) {
        let frame = self.shared.state.borrow().frame(panel.w, panel.h);
        self.canvas.resize(panel.x, panel.y, panel.w, panel.h);
        let field = search_field(&frame);
        self.search
            .resize(panel.x + field.x, panel.y + field.y, field.w, field.h);
        self.placeholder.set_label(if frame.compact {
            "Find by name or path…"
        } else {
            "Find a project by name or path…"
        });
        self.placeholder
            .resize(panel.x + field.x, panel.y + field.y, field.w, field.h);
        if self.search.value().is_empty() {
            self.placeholder.redraw();
        }
    }

    /// Show the panel with `rows`, its search empty and focused.
    pub(super) fn open(&mut self, window: (i32, i32), top: i32, anchor_x: i32, rows: Vec<Row>) {
        {
            let mut state = self.shared.state.borrow_mut();
            state.rows = rows;
            state.renaming = None;
            state.focus = PanelFocus::Search;
            state.query.clear();
            state.selected = 0;
            state.scroll = 0;
            state.hover = None;
            state.pressed = None;
            state.banner = Banner::None;
        }
        self.search.set_value("");
        self.placeholder.show();
        self.window.set(window);
        let want_h = self.shared.state.borrow().wanted_height();
        let (area, panel) = Self::bounds(window, top, anchor_x, want_h);
        self.overlay.show(area, panel);
        self.layout_children(panel);
        let (w, h) = (panel.w, panel.h);
        self.shared.state.borrow_mut().settle(w, h);
        self.restyle();
        let _ = self.search.take_focus();
        self.canvas.redraw();
    }

    pub(super) fn select_ssh(&mut self, target: &ssh::Target) {
        self.end_rename();
        self.shared.state.borrow_mut().query.clear();
        self.search.set_value("");
        self.placeholder.show();
        self.select(|key| matches!(key, Folder::Ssh(saved) if saved.same_folder(target)));
    }

    /// Select (and scroll to) the row of the folder saved under `key`, if shown.
    pub(super) fn select_key(&mut self, key: &std::path::Path) {
        self.select(|folder| folder == &key);
    }

    fn select(&mut self, matches: impl Fn(&Folder) -> bool) {
        if !self.is_open() {
            return;
        }
        {
            let mut state = self.shared.state.borrow_mut();
            let Some(position) = state
                .shown()
                .iter()
                .position(|&index| matches(&state.rows[index].key))
            else {
                return;
            };
            state.selected = position;
            let bounds = self.overlay.bounds();
            state.settle(bounds.w, bounds.h);
        }
        self.canvas.redraw();
    }

    /// Follow a window resize while open.
    pub(super) fn relayout(&mut self, window: (i32, i32), top: i32, anchor_x: i32) {
        if !self.is_open() || self.window.get() == window {
            return;
        }
        self.window.set(window);
        let want_h = self.shared.state.borrow().wanted_height();
        let (area, panel) = Self::bounds(window, top, anchor_x, want_h);
        self.overlay.place(area, panel);
        self.layout_children(panel);
        let (w, h) = (panel.w, panel.h);
        self.shared.state.borrow_mut().settle(w, h);
    }

    /// Replace the rows (a pin, harness or history change, or a console
    /// opening or closing) keeping the search and the selection where they were.
    pub(super) fn set_rows(&mut self, rows: Vec<Row>) {
        if self.shared.state.borrow().rows == rows {
            return;
        }
        {
            let mut state = self.shared.state.borrow_mut();
            let selected_key = state
                .shown()
                .get(state.selected)
                .and_then(|&index| state.rows.get(index))
                .map(|row| row.key.clone());
            state.rows = rows;
            if let Some(key) = selected_key {
                if let Some(position) = state
                    .shown()
                    .iter()
                    .position(|&index| state.rows[index].key == key)
                {
                    state.selected = position;
                }
            }
        }
        self.refit();
        {
            let bounds = self.overlay.bounds();
            self.shared.state.borrow_mut().settle(bounds.w, bounds.h);
        }
        self.canvas.redraw();
    }

    /// Fits the open panel's height to its content again (rows or banner
    /// changed), keeping its top left where it is.
    fn refit(&mut self) {
        if !self.is_open() {
            return;
        }
        let current = self.overlay.bounds();
        let want_h = self.shared.state.borrow().wanted_height();
        let (area, panel) = Self::bounds(self.window.get(), current.y - 4, current.x, want_h);
        if panel.h != current.h {
            self.overlay.place(area, panel);
            self.layout_children(panel);
        }
    }

    pub(super) fn set_banner(&mut self, banner: Banner) {
        if self.shared.state.borrow().banner == banner {
            return;
        }
        self.shared.state.borrow_mut().banner = banner;
        self.refit();
        let bounds = self.overlay.bounds();
        self.layout_children(bounds);
        self.shared.state.borrow_mut().settle(bounds.w, bounds.h);
        self.canvas.redraw();
    }

    pub(super) fn end_rename(&mut self) {
        self.shared.end_rename(&self.canvas);
    }

    /// Give the keyboard back to the search field (after a modal dialog that was
    /// opened from the panel closes and the panel stays open).
    pub(super) fn focus_search(&mut self) {
        if self.is_open() {
            let _ = self.search.take_focus();
            // The canvas was repainted over the hint while a dialog was up.
            if self.search.value().is_empty() {
                self.placeholder.show();
                self.placeholder.redraw();
            }
        }
    }

    /// Hide the panel. The caller gives the keyboard back to the console.
    pub(super) fn close(&mut self) {
        self.shared.state.borrow_mut().banner = Banner::None;
        self.overlay.hide();
    }

    #[cfg(test)]
    pub(super) fn query(&self) -> String {
        self.shared.state.borrow().query.clone()
    }

    #[cfg(test)]
    pub(super) fn search_widget(&self) -> Input {
        self.search.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_shortcuts_follow_live_remaps_and_only_exact_modifiers() {
        // The live table and recorder belong to this thread alone.
        std::thread::spawn(|| {
            use PaneCommand::{Bookmarks, Projects, Settings};
            let chord = Shortcut::Ctrl | Shortcut::Shift;
            let defaults = [(Projects, 'p'), (Bookmarks, 'b'), (Settings, 's')];
            for (panel, letter) in defaults {
                let key = Key::from_char(letter);
                assert!(panel_shortcut(panel, key, chord).is_some());
                for extra in [Shortcut::Alt, Shortcut::Meta] {
                    assert!(panel_shortcut(panel, key, chord | extra).is_none());
                }
            }

            let ignored = shortcuts::install(&[
                ("panel.projects".into(), "Ctrl+Shift+Y".into()),
                ("panel.bookmarks".into(), "Ctrl+F3".into()),
                ("panel.settings".into(), "Ctrl+Shift+Home".into()),
            ]);
            assert!(ignored.is_empty(), "{ignored:?}");
            for (panel, letter) in defaults {
                assert!(panel_shortcut(panel, Key::from_char(letter), chord).is_none());
            }
            assert!(matches!(
                panel_shortcut(Projects, Key::from_char('Y'), chord),
                Some(Action::Launcher(Event::Dismiss))
            ));
            assert!(matches!(
                panel_shortcut(Bookmarks, Key::F3, Shortcut::Ctrl),
                Some(Action::Bookmarks(bookmarks::Event::Dismiss))
            ));
            assert!(matches!(
                panel_shortcut(Settings, Key::Home, chord),
                Some(Action::Settings(settings::Event::Dismiss))
            ));
            assert!(matches!(
                panel_shortcut(Projects, Key::F3, Shortcut::Ctrl),
                Some(Action::OpenBookmarks)
            ));
            assert!(matches!(
                panel_shortcut(Bookmarks, Key::Home, chord),
                Some(Action::OpenSettings)
            ));
            assert!(matches!(
                panel_shortcut(Settings, Key::from_char('y'), chord),
                Some(Action::OpenLauncher)
            ));
            // A console command must never be dispatched by a panel.
            assert!(panel_shortcut(Projects, Key::from_char('w'), chord).is_none());
            shortcuts::apply(shortcuts::Edit::Clear("panel.bookmarks")).unwrap();
            assert!(panel_shortcut(Projects, Key::F3, Shortcut::Ctrl).is_none());
            assert!(panel_shortcut(Bookmarks, Key::from_char('b'), chord).is_none());
            shortcuts::set_recording(true);
            assert!(panel_shortcut(Settings, Key::Home, chord).is_none());
        })
        .join()
        .unwrap();
    }

    #[test]
    fn new_console_continues_in_the_selected_project_with_its_stored_harness() {
        let folder = PathBuf::from("/work/alpha");
        let mut stored = record("/work/alpha");
        stored.harness = Some(HarnessKind::ClaudeCode);
        let other = record("/work/beta");
        // The selected console's project and its stored harness; Automatic placement.
        assert_eq!(
            new_console(Some((3, folder.clone())), &[other.clone(), stored]),
            NewConsole::Open {
                key: folder.clone(),
                project: Some(3),
                harness: HarnessKind::ClaudeCode,
                placement: Placement::Automatic,
            }
        );
        // A project with no stored harness starts the shell, like a fresh row.
        assert_eq!(
            new_console(Some((3, folder.clone())), &[other]),
            NewConsole::Open {
                key: folder,
                project: Some(3),
                harness: HarnessKind::Shell,
                placement: Placement::Automatic,
            }
        );
        // No selected project (nothing selected, or a plain terminal): Projects.
        assert_eq!(new_console(None, &[record("/work/alpha")]), NewConsole::Projects);
    }

    #[test]
    fn a_panes_split_axis_maps_to_the_matching_placement() {
        assert_eq!(Placement::from_axis(Axis::Vertical), Placement::Right);
        assert_eq!(Placement::from_axis(Axis::Horizontal), Placement::Below);
        // The placement turns back into the same axis for a selected console.
        let mut layout = crate::pane_layout::Layout::default();
        let console = layout.open_first().expect("a first console");
        for axis in [Axis::Vertical, Axis::Horizontal] {
            assert!(matches!(
                placement_target(Placement::from_axis(axis), Some(console)),
                LaunchTarget::Split { axis: got, .. } if got == axis
            ));
        }
    }

    fn record(path: &str) -> LauncherRecord {
        LauncherRecord::new(PathBuf::from(path))
    }

    #[test]
    fn a_restored_stopped_project_starts_in_its_folder_with_its_stored_harness() {
        let scratch = std::env::temp_dir().join(format!("cy-stopped-{}", std::process::id()));
        std::fs::create_dir_all(&scratch).unwrap();
        let mut stored = record(scratch.to_str().unwrap());
        stored.harness = Some(HarnessKind::OpenCode);
        assert_eq!(
            stopped_project_start(Some(scratch.clone()), &[stored]),
            Ok((scratch.clone(), HarnessKind::OpenCode))
        );
        // A folder the history has not seen opens a shell.
        assert_eq!(
            stopped_project_start(Some(scratch.clone()), &[]),
            Ok((scratch.clone(), HarnessKind::Shell))
        );
        // A moved or gone folder, or a project no longer registered, is the
        // unavailable message (the pane then offers Locate folder).
        let gone = scratch.join("moved-away");
        let message = stopped_project_start(Some(gone.clone()), &[]).unwrap_err();
        assert_eq!(message, unavailable_message(&gone));
        assert!(message.contains("unavailable"));
        assert!(stopped_project_start(None, &[]).is_err());
        std::fs::remove_dir_all(&scratch).unwrap();
    }

    #[test]
    fn a_restored_plain_terminal_restarts_in_its_saved_folder_or_home() {
        let scratch = std::env::temp_dir().join(format!("cy-plain-{}", std::process::id()));
        std::fs::create_dir_all(&scratch).unwrap();
        let home = PathBuf::from("/home/someone");
        assert_eq!(
            plain_terminal_restart_folder(Some(&scratch), Some(home.clone())),
            Ok(scratch.clone())
        );
        assert_eq!(
            plain_terminal_restart_folder(None, Some(home.clone())),
            Ok(home.clone())
        );
        assert_eq!(
            plain_terminal_restart_folder(Some(&scratch.join("gone")), Some(home.clone())),
            Ok(home)
        );
        assert!(plain_terminal_restart_folder(None, None).is_err());
        std::fs::remove_dir_all(&scratch).unwrap();
    }

    #[test]
    fn a_picked_folder_opens_with_its_stored_harness_or_a_shell() {
        let mut known = record("/p/known");
        known.harness = Some(HarnessKind::ClaudeCode);
        let records = [known, record("/p/plain")];
        assert_eq!(
            stored_harness(&records, Path::new("/p/known")),
            HarnessKind::ClaudeCode
        );
        assert_eq!(stored_harness(&records, Path::new("/p/plain")), HarnessKind::Shell);
        assert_eq!(stored_harness(&records, Path::new("/p/new")), HarnessKind::Shell);
    }

    #[test]
    fn a_missing_folder_is_named_with_the_relocate_hint_not_an_os_error() {
        let message = unavailable_message(Path::new("/p/gone"));
        assert!(message.starts_with("gone is unavailable"), "{message}");
        assert!(message.contains("Relocate"), "{message}");
        assert!(!message.contains("os error"), "{message}");
    }

    fn row(name: &str, pinned: bool, last_opened: u64) -> Row {
        Row {
            key: Folder::Local(PathBuf::from(format!("/p/{name}"))),
            project: Some(0),
            name: name.to_owned(),
            path: format!("/p/{name}"),
            pinned,
            last_opened,
            harness: HarnessKind::Shell,
            active: 0,
            available: true,
        }
    }

    fn names(rows: &[Row], shown: &[usize]) -> Vec<String> {
        shown
            .iter()
            .map(|&index| rows[index].name.clone())
            .collect()
    }

    #[test]
    fn pinned_projects_come_first_then_the_most_recent() {
        let rows = vec![
            row("old", false, 10),
            row("new", false, 90),
            row("pin-old", true, 5),
            row("pin-new", true, 50),
            row("never", false, 0),
        ];
        let shown = visible(&rows, "");
        assert_eq!(
            names(&rows, &shown),
            ["pin-new", "pin-old", "new", "old", "never"]
        );
    }

    #[test]
    fn equal_recency_falls_back_to_the_name() {
        let rows = vec![
            row("beta", false, 7),
            row("Alpha", false, 7),
            row("gamma", false, 7),
        ];
        let shown = visible(&rows, "");
        assert_eq!(names(&rows, &shown), ["Alpha", "beta", "gamma"]);
    }

    #[test]
    fn search_matches_name_or_path_ignoring_case() {
        let mut rows = vec![row("Application", false, 1), row("api-service", false, 2)];
        rows[1].path = "/work/services/billing".to_owned();
        assert_eq!(names(&rows, &visible(&rows, "APP")), ["Application"]);
        assert_eq!(names(&rows, &visible(&rows, "billing")), ["api-service"]);
        assert_eq!(names(&rows, &visible(&rows, "  api ")), ["api-service"]);
        assert!(visible(&rows, "zzz").is_empty());
        assert_eq!(visible(&rows, "").len(), 2);
    }

    #[test]
    fn items_group_under_pinned_and_recent_headers() {
        let rows = vec![row("a", true, 1), row("b", false, 2), row("c", false, 3)];
        let shown = visible(&rows, "");
        let list = items(&rows, &shown);
        assert_eq!(
            list,
            [
                Item::Header("PINNED"),
                Item::Row(0),
                Item::Header("RECENT"),
                Item::Row(2),
                Item::Row(1)
            ]
        );
        assert_eq!(content_height(&list), 2 * GROUP_H + 3 * ROW_H);
        // No pinned projects: only the RECENT group.
        let unpinned = vec![row("x", false, 1)];
        let list = items(&unpinned, &visible(&unpinned, ""));
        assert_eq!(list, [Item::Header("RECENT"), Item::Row(0)]);
        // No rows: no headers at all.
        assert!(items(&[], &[]).is_empty());
    }

    #[test]
    fn rows_merge_registered_projects_with_saved_records() {
        let registered = vec![
            (0, PathBuf::from("/p/alpha")),
            (1, PathBuf::from("/p/beta")),
            (2, PathBuf::from("/p/hidden")),
        ];
        let mut alpha = record("/p/alpha");
        alpha.pinned = true;
        alpha.harness = Some(HarnessKind::ClaudeCode);
        alpha.last_opened = Some(100);
        alpha.name = Some("Alpha app".into());
        let mut hidden = record("/p/hidden");
        hidden.hidden = true;
        let mut gone = record("/p/gone");
        gone.last_opened = Some(50);
        let mut gone_hidden = record("/p/gone-hidden");
        gone_hidden.hidden = true;
        let records = vec![alpha, hidden, gone, gone_hidden];
        let rows = build_rows(&registered, &records, &|id| if id == 1 { 2 } else { 0 });
        let by = |name: &str| rows.iter().find(|row| row.name == name).expect(name);
        assert_eq!(rows.len(), 3, "hidden records are dropped: {rows:?}");
        let alpha = by("Alpha app");
        assert!(alpha.pinned && alpha.available);
        assert_eq!(alpha.harness, HarnessKind::ClaudeCode);
        assert_eq!(alpha.project, Some(0));
        // A registered project with no record gets defaults.
        let beta = by("beta");
        assert_eq!(
            (beta.harness, beta.pinned, beta.last_opened),
            (HarnessKind::Shell, false, 0)
        );
        assert_eq!(beta.active, 2);
        // A record with no registered folder is listed as unavailable.
        let gone = by("gone");
        assert!(!gone.available);
        assert_eq!(gone.project, None);
        assert_eq!(gone.last_opened, 50);
    }

    #[test]
    fn a_hidden_record_keeps_a_registered_project_out_of_the_list_only() {
        // History removal changes the list, not the registration: the project is
        // still registered (an open console keeps its identity), just not shown.
        let registered = vec![(5, PathBuf::from("/p/open"))];
        let mut hidden = record("/p/open");
        hidden.hidden = true;
        assert!(build_rows(&registered, &[hidden.clone()], &|_| 1).is_empty());
        hidden.hidden = false;
        assert_eq!(build_rows(&registered, &[hidden], &|_| 1).len(), 1);
    }

    #[test]
    fn selection_moves_within_the_shown_list() {
        assert_eq!(step_selection(0, -1, 5), 0);
        assert_eq!(step_selection(0, 1, 5), 1);
        assert_eq!(step_selection(4, 1, 5), 4);
        assert_eq!(step_selection(2, 5, 5), 4);
        assert_eq!(step_selection(3, -9, 5), 0);
        assert_eq!(step_selection(0, 1, 0), 0);
    }

    #[test]
    fn scrolling_brings_a_row_into_view_with_the_least_movement() {
        assert_eq!(scroll_to_show(0, 28, 84, 400), 0);
        assert_eq!(scroll_to_show(200, 28, 84, 400), 28);
        assert_eq!(scroll_to_show(0, 600, 84, 400), 284);
        assert_eq!(clamp_scroll(900, 500, 400), 100);
        assert_eq!(clamp_scroll(-5, 500, 400), 0);
        assert_eq!(clamp_scroll(50, 300, 400), 0);
    }

    #[test]
    fn updating_a_record_creates_it_and_keeps_the_rest() {
        let mut records = vec![record("/p/a")];
        let saved = update_record(&mut records, Path::new("/p/a"), |record| {
            record.pinned = true
        });
        assert!(saved.pinned && records[0].pinned);
        let saved = update_record(&mut records, Path::new("/p/b"), |record| {
            record.harness = Some(HarnessKind::OpenCode);
        });
        assert_eq!(records.len(), 2);
        assert_eq!(saved.harness, Some(HarnessKind::OpenCode));
        assert_eq!(saved.path, PathBuf::from("/p/b"));
        assert!(records[0].pinned, "the other record is untouched");
    }

    #[test]
    fn the_record_limit_evicts_the_oldest_unpinned_and_never_a_pinned_one() {
        let mut records: Vec<LauncherRecord> = (0..LauncherRecord::MAX)
            .map(|index| {
                let mut record = record(&format!("/p/{index}"));
                record.last_opened = Some(100 + index as u64);
                record.pinned = index == 0;
                record
            })
            .collect();
        update_record(&mut records, Path::new("/p/new"), |_| {});
        assert_eq!(records.len(), LauncherRecord::MAX);
        assert!(records
            .iter()
            .any(|record| record.path == Path::new("/p/0")));
        assert!(
            !records
                .iter()
                .any(|record| record.path == Path::new("/p/1")),
            "the oldest unpinned record made room"
        );
        assert!(records
            .iter()
            .any(|record| record.path == Path::new("/p/new")));
        // Every record pinned: the edit comes back but nothing is kept.
        for record in &mut records {
            record.pinned = true;
        }
        let kept = update_record(&mut records, Path::new("/p/extra"), |record| {
            record.pinned = true
        });
        assert_eq!(kept.path, PathBuf::from("/p/extra"));
        assert_eq!(records.len(), LauncherRecord::MAX);
        assert!(!records
            .iter()
            .any(|record| record.path == Path::new("/p/extra")));
    }

    #[test]
    fn placement_targets_follow_the_selected_console() {
        let mut layout = crate::pane_layout::Layout::default();
        let selected = layout.open_first();
        assert!(selected.is_some());
        assert!(matches!(
            placement_target(Placement::Automatic, selected),
            LaunchTarget::Split {
                axis: Axis::Vertical,
                ..
            }
        ));
        assert!(matches!(
            placement_target(Placement::Right, selected),
            LaunchTarget::Split {
                axis: Axis::Vertical,
                ..
            }
        ));
        assert!(matches!(
            placement_target(Placement::Below, selected),
            LaunchTarget::Split {
                axis: Axis::Horizontal,
                ..
            }
        ));
        // With no console every placement uses the whole workspace.
        for placement in Placement::ALL {
            assert!(matches!(
                placement_target(placement, None),
                LaunchTarget::First
            ));
        }
    }

    #[test]
    fn an_infeasible_split_names_the_alternative() {
        assert!(infeasible_split(Placement::Right).contains("Automatic"));
        assert!(infeasible_split(Placement::Below).contains("Split below"));
        assert!(infeasible_split(Placement::Automatic).contains("room"));
    }

    #[test]
    fn nothing_in_a_row_overlaps_from_the_narrowest_panel_up() {
        for w in [360, 420, 500, 600, 700] {
            let parts = row_frame(w, 100);
            let controls = [parts.harness, parts.open, parts.pin, parts.more];
            for pair in controls.windows(2) {
                assert!(pair[0].x + pair[0].w <= pair[1].x, "w={w}: {pair:?}");
            }
            assert!(parts.more.x + parts.more.w <= w - 16, "w={w}");
            assert!(parts.text_x < parts.harness.x, "w={w}");
        }
    }

    #[test]
    fn hit_testing_finds_each_control() {
        let mut state = State::new();
        state.rows = vec![row("a", false, 1), row("b", false, 2)];
        let (w, h) = (PANEL_W, PANEL_H);
        let frame = state.frame(w, h);
        // The list is RECENT header, then b, then a.
        let first_row_top = frame.list.y + GROUP_H;
        let parts = row_frame(w, first_row_top);
        let hit = |x: i32, y: i32| state.hit(w, h, x, y);
        assert_eq!(hit(frame.close.x + 2, frame.close.y + 2), Some(Hit::Close));
        assert_eq!(
            hit(frame.segments[1].x + 4, frame.segments[1].y + 4),
            Some(Hit::Placement(Placement::Right))
        );
        assert_eq!(
            hit(frame.footer.x + 10, frame.footer.y + 10),
            Some(Hit::Footer)
        );
        let y = first_row_top + 40;
        assert_eq!(hit(parts.open.x + 5, y), Some(Hit::Open(1)));
        assert_eq!(hit(parts.pin.x + 5, y), Some(Hit::Pin(1)));
        assert_eq!(hit(parts.more.x + 5, y), Some(Hit::More(1)));
        assert_eq!(hit(parts.harness.x + 5, y), Some(Hit::Harness(1)));
        assert_eq!(hit(parts.text_x + 5, y), Some(Hit::Row(1)));
        // The group header is not a target, nor is blank space.
        assert_eq!(hit(60, frame.list.y + 5), None);
        assert_eq!(hit(60, 5), None);
    }

    /// Runs the named display test in a child copy of this test executable and
    /// returns `true` in the parent. FLTK is not safe to initialise from several
    /// display tests in one process, so each display test runs alone. In the
    /// child it returns `false` and the test body goes on.
    fn run_in_child(test: &str, marker: &str) -> bool {
        const CHILD: &str = "CYPRESS_LAUNCHER_DISPLAY_CHILD";
        if std::env::var_os(CHILD).is_some() {
            return false;
        }
        let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
            .args([
                "--ignored",
                "--exact",
                test,
                "--nocapture",
                "--test-threads=1",
            ])
            .env(CHILD, "1")
            .output()
            .expect("run the display child");
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "child failed:\n{log}");
        assert!(log.contains(marker), "child did not finish:\n{log}");
        true
    }

    /// A launcher in a window that also holds a terminal stand-in: an input
    /// that has the keyboard and counts the presses that reach it.
    fn fixture() -> (
        fltk::window::Window,
        Launcher,
        fltk::input::Input,
        Rc<Cell<u32>>,
        app::Receiver<Action>,
    ) {
        use fltk::{input::Input, prelude::*, window::Window};
        let _app = app::App::default();
        let (send, receive) = app::channel::<Action>();
        let mut window = Window::new(0, 0, 1800, 1000, "Launcher focus");
        // Near the origin, where a synthetic event is delivered (FLTK takes its
        // position from the pointer, so the stand-in covers a generous corner).
        let mut terminal = Input::new(0, 0, 500, 60, None);
        window.end();
        let presses = Rc::new(Cell::new(0_u32));
        let counter = presses.clone();
        terminal.handle(move |_, event| {
            if event == fltk::enums::Event::Push {
                counter.set(counter.get() + 1);
            }
            false
        });
        let launcher = Launcher::new(&mut window, send);
        window.show();
        for _ in 0..10 {
            let _ = app::wait_for(0.02);
        }
        let _ = terminal.take_focus();
        (window, launcher, terminal, presses, receive)
    }

    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn opening_and_closing_never_move_ownership_or_leak_focus_to_a_terminal() {
        let test = "dynamic_panes::launcher::tests::opening_and_closing_never_move_ownership_or_leak_focus_to_a_terminal";
        if run_in_child(test, "launcher-focus-ok") {
            return;
        }
        let (window, mut launcher, terminal, _presses, _receive) = fixture();
        let focus = Rc::new(Focus::default());
        focus.attach_window(&window);
        // A launch is in flight: terminal input is gated and the owner epoch
        // is what the launch was started under.
        focus.launch.set(Some(LaunchTarget::First));
        let epoch = focus.ownership.epoch();
        assert!(focus.observe_window());
        assert_eq!(
            app::focus().map(|w| w.as_widget_ptr()),
            Some(terminal.as_widget_ptr())
        );

        launcher.open((1800, 1000), 52, 1000, vec![row("a", false, 1)]);
        assert!(launcher.is_open());
        // The keyboard moved to the panel's own search field, never elsewhere.
        assert_eq!(
            app::focus().map(|w| w.as_widget_ptr()),
            Some(launcher.search_widget().as_widget_ptr())
        );
        assert_ne!(
            app::focus().map(|w| w.as_widget_ptr()),
            Some(terminal.as_widget_ptr())
        );
        // The window never looked inactive, so a launch in flight is not cancelled.
        assert!(focus.observe_window());
        assert_eq!(focus.ownership.epoch(), epoch);

        launcher.close();
        assert!(!launcher.is_open());
        assert!(focus.observe_window());
        assert_eq!(focus.ownership.epoch(), epoch);
        focus.launch.set(None);
        eprintln!("launcher-focus-ok");
    }

    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn an_outside_press_dismisses_and_never_reaches_the_widgets_below() {
        let test = "dynamic_panes::launcher::tests::an_outside_press_dismisses_and_never_reaches_the_widgets_below";
        if run_in_child(test, "launcher-outside-ok") {
            return;
        }
        let (window, mut launcher, _terminal, presses, receive) = fixture();
        // The overlay covers the whole window and the panel sits at x = 1000,
        // so the press lands over the stand-in, inside the overlay, outside the panel.
        launcher.open((1800, 1000), 0, 1000, vec![row("a", false, 1)]);
        let _ = app::handle(fltk::enums::Event::Push, &window);
        match receive.recv() {
            Some(Action::Launcher(Event::Dismiss)) => {}
            other => panic!("expected a dismissal, got {}", other.is_some()),
        }
        assert_eq!(presses.get(), 0, "the press never reached the widget below");
        // Searching while open narrows the list and typing stays in the field.
        launcher.set_rows(vec![row("alpha", false, 2), row("beta", false, 1)]);
        let input = launcher.search_widget();
        input.clone().set_value("alp");
        assert_eq!(input.value(), "alp");
        eprintln!("launcher-outside-ok");
    }

    #[test]
    fn folder_name_falls_back_to_the_whole_path() {
        assert_eq!(folder_name(Path::new("/work/app")), "app");
        assert_eq!(folder_name(Path::new("/")), "/");
    }

    #[test]
    fn ssh_regression_short_panel_shows_the_whole_selected_row() {
        // A 730 by 400 window leaves this much space for either list.
        let heights = [0, banner_height(1)].map(|banner| {
            let frame = frame_with_banner(700, 292, banner);
            let bottom = frame.banner.unwrap_or(frame.footer).y;
            assert!(frame.list.y + frame.list.h <= bottom);
            frame.list.h
        });
        assert!(
            heights.iter().all(|&h| h >= Item::Row(0).height()),
            "list heights without and with an error banner: {heights:?}"
        );
    }

    #[test]
    fn the_banner_shrinks_the_list_not_the_footer() {
        let plain = frame_with_banner(PANEL_W, PANEL_H, 0);
        let with = frame_with_banner(PANEL_W, PANEL_H, BANNER_H);
        assert_eq!(plain.footer, with.footer);
        assert_eq!(plain.list.h - with.list.h, BANNER_H);
        assert!(with.banner.is_some() && plain.banner.is_none());
    }
}
