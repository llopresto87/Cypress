//! The Bookmarks panel opens local folders and saved SSH targets. It is the Projects launcher's sibling and is built from the
//! same pieces (the overlay shell, the panel geometry, the row geometry, the
//! drawing helpers, the placement segments), so the two read and behave alike.
//!
//! The model (rows, filtering, ordering, wording) is plain data and functions,
//! tested without a display. The view is one custom-drawn widget with its own
//! hit testing plus one real text input, the search field, which doubles as the
//! name editor while a bookmark is being renamed. Neither performs an action: a
//! click or key sends an [`Event`], and `run()` carries it out through the
//! same gates as New terminal.
//!
//! Nothing is polled. The panel exists only while open; its rows are computed
//! when it opens and when it changes, and a folder is looked at (one `stat`)
//! only then.
use super::launcher::{
    self, clamp_scroll, colour, content_height, ellipsise_end, fill_round, measure, paint_around,
    scroll_to_show, search_field, step_selection, text, Banner, Item, Placement, R, BANNER_H,
    EMPTY_LIST_H, LIST_TOP, MARGIN, MIN_PANEL_H, PAD, PANEL_H, PANEL_W, PLACEMENT_Y, ROW_H,
    SEGMENT_H, FOOTER_AREA,
};
use super::overlay::{place_panel, Bounds, OutsidePress, Overlay};
use super::registration::{self, BookmarkRecord};
use super::ssh_dialog::{Folder, Focus as PanelFocus};
use super::*;
use crate::icons::{self, Icon};
use crate::theme::tokens::tokens;
use fltk::{frame::Frame, input::Input, widget::Widget};
use std::path::{Path, PathBuf};

/// One bookmark in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Row {
    pub(super) key: Folder,
    pub(super) name: String,
    pub(super) path: String,
    pub(super) pinned: bool,
    pub(super) last_opened: u64,
    /// The folder exists (and is a folder) right now.
    pub(super) available: bool,
}

pub(super) fn append_ssh(rows: &mut Vec<Row>, saved: &[ssh::Row]) {
    for record in saved {
        let target = &record.target;
        if target.kind != ssh::Kind::Bookmark {
            continue;
        }
        if saved.iter().any(|other| {
            other.target.kind == ssh::Kind::Project && target.same_folder(&other.target)
        }) {
            continue;
        }
        rows.push(Row {
            key: Folder::Ssh(target.clone()),
            name: record.name.clone(),
            path: format!("SSH {} · {}", target.destination, target.folder),
            pinned: record.pinned,
            last_opened: record.last_opened,
            available: true,
        });
    }
}

/// What the panel asks `run()` to do.
#[derive(Clone, Debug)]
pub(super) enum Event {
    Ssh(ssh_dialog::Event),
    Dismiss,
    Open {
        key: PathBuf,
        name: String,
        placement: Placement,
    },
    TogglePin {
        key: PathBuf,
    },
    Remove {
        key: PathBuf,
    },
    /// The name editor was confirmed with this text (possibly empty: the
    /// folder's own name comes back).
    Rename {
        key: PathBuf,
        name: String,
    },
    /// "Add folder…": the folder chooser.
    AddFolder,
}

// --- Model -----------------------------------------------------------------

/// Whether `path` is the folder of a registered project (one with a plant):
/// those belong to Projects and are not bookmarks.
pub(super) fn is_project_folder(path: &Path, registered: &[PathBuf]) -> bool {
    registered.iter().any(|project| project == path)
}

/// The rows for the saved records: plain folders only (a folder that has since
/// become a registered project is left out, not deleted), each marked available
/// or not by `exists`.
pub(super) fn build_rows(
    records: &[BookmarkRecord],
    registered: &[PathBuf],
    exists: &dyn Fn(&Path) -> bool,
) -> Vec<Row> {
    records
        .iter()
        .filter(|record| !is_project_folder(&record.path, registered))
        .map(|record| Row {
            key: Folder::Local(record.path.clone()),
            name: record.name.clone(),
            path: record.path.display().to_string(),
            pinned: record.pinned,
            last_opened: record.last_opened,
            available: exists(&record.path),
        })
        .collect()
}

/// A folder that can be used: it exists and is a directory.
pub(super) fn folder_exists(path: &Path) -> bool {
    path.is_dir()
}

/// Case-insensitive substring match on the name or the path.
pub(super) fn matches(row: &Row, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty()
        || row.name.to_lowercase().contains(&query)
        || row.path.to_lowercase().contains(&query)
}

/// The rows to show, as indices into `rows`: pinned first; within each group the
/// most recently opened first, then by name, then by path.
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

/// The list as drawn: PINNED over the pinned rows, RECENT over the rest.
pub(super) fn items(rows: &[Row], shown: &[usize]) -> Vec<Item> {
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

/// "Last opened 3 days ago", from whole seconds. Time before `then` (a clock
/// that moved back) reads as just now.
pub(super) fn opened_text(now: u64, then: u64) -> String {
    if then == 0 {
        return "Not opened yet".to_owned();
    }
    let seconds = now.saturating_sub(then);
    let (count, unit) = match seconds {
        0..=59 => return "Last opened just now".to_owned(),
        60..=3599 => (seconds / 60, "minute"),
        3600..=86_399 => (seconds / 3600, "hour"),
        86_400..=604_799 => (seconds / 86_400, "day"),
        604_800..=2_591_999 => (seconds / 604_800, "week"),
        2_592_000..=31_535_999 => (seconds / 2_592_000, "month"),
        _ => (seconds / 31_536_000, "year"),
    };
    format!(
        "Last opened {count} {unit}{} ago",
        if count == 1 { "" } else { "s" }
    )
}

/// What a row says when its folder is gone: never opened, never replaced by home.
pub(super) fn unavailable_message(name: &str) -> String {
    format!("{name} is unavailable: its folder is missing. Use … › Remove bookmark to forget it.")
}

/// Why a folder cannot be added, or `None` when it can. `path` is canonical.
pub(super) fn refusal(
    path: &Path,
    registered: &[PathBuf],
    is_directory: bool,
) -> Option<String> {
    if !is_directory {
        return Some("That is not a folder. Choose a folder to bookmark.".to_owned());
    }
    if is_project_folder(path, registered) {
        return Some(format!(
            "{} is a registered project: open it from Projects.",
            launcher::folder_name(path)
        ));
    }
    if !super::registration::storable(path) {
        return Some(
            "That folder's path is too long or not valid text to be saved as a bookmark."
                .to_owned(),
        );
    }
    None
}

/// What adding a folder came to.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Added {
    /// A new bookmark, to be saved.
    New(registration::BookmarkEdit),
    /// The folder was already bookmarked; nothing changes (the key to select).
    Existing(PathBuf),
    /// Why it was refused.
    Refused(String),
}

/// Add the folder the chooser named: canonical, deduplicated by that path,
/// refused when it is not a folder or is a registered project, and bounded (a
/// full list of pinned folders refuses rather than dropping one). `records`
/// is updated in step with the edit returned.
pub(super) fn add_folder(
    records: &mut Vec<BookmarkRecord>,
    picked: &Path,
    registered: &[PathBuf],
    now: u64,
) -> Added {
    let Ok(canonical) = std::fs::canonicalize(picked) else {
        return Added::Refused("That folder could not be found. Choose another folder.".to_owned());
    };
    if let Some(message) = refusal(&canonical, registered, canonical.is_dir()) {
        return Added::Refused(message);
    }
    if records.iter().any(|record| record.path == canonical) {
        return Added::Existing(canonical);
    }
    let record = BookmarkRecord::new(canonical, now);
    match registration::upsert_bookmark(records, record.clone()) {
        registration::Stored::Full => Added::Refused(
            "The bookmark list is full of pinned folders. Unpin or remove one first.".to_owned(),
        ),
        _ => Added::New(registration::BookmarkEdit::Upsert(record)),
    }
}

/// The recent bookmark for a plain terminal's last known folder, or `None` when
/// it does not belong in the list: the home folder, a registered project's
/// folder, a folder that is gone or cannot be saved. A folder already listed
/// keeps its name and pin and takes the new time. `records` is updated in step.
pub(super) fn recent_edit(
    records: &mut Vec<BookmarkRecord>,
    folder: &Path,
    home: Option<&Path>,
    registered: &[PathBuf],
    now: u64,
) -> Option<registration::BookmarkEdit> {
    if !folder.is_dir() || !registration::storable(folder) {
        return None;
    }
    let same = |other: &Path| {
        other == folder
            || matches!(
                (std::fs::canonicalize(other), std::fs::canonicalize(folder)),
                (Ok(a), Ok(b)) if a == b
            )
    };
    if home.is_some_and(same) || registered.iter().any(|project| same(project)) {
        return None;
    }
    let mut record = records
        .iter()
        .find(|record| record.path == folder)
        .cloned()
        .unwrap_or_else(|| BookmarkRecord::new(folder.to_path_buf(), now));
    record.last_opened = now;
    match registration::upsert_bookmark(records, record.clone()) {
        registration::Stored::Full => None,
        _ => Some(registration::BookmarkEdit::Upsert(record)),
    }
}

// --- Geometry --------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hit {
    Close,
    Placement(Placement),
    Row(usize),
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

struct State {
    rows: Vec<Row>,
    focus: PanelFocus,
    ssh_width: i32,
    query: String,
    placement: Placement,
    /// Index into the shown list.
    selected: usize,
    scroll: i32,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    banner: Banner,
    /// The bookmark whose name the search field is editing.
    renaming: Option<Folder>,
}

impl State {
    fn new() -> Self {
        Self {
            rows: Vec::new(),
            focus: PanelFocus::Search,
            ssh_width: 120,
            query: String::new(),
            placement: Placement::Automatic,
            selected: 0,
            scroll: 0,
            hover: None,
            pressed: None,
            banner: Banner::None,
            renaming: None,
        }
    }

    /// The panel height its content wants: every row (so typing in the search
    /// does not resize the panel), the banner and the footer, never above the
    /// Projects panel's height.
    fn wanted_height(&self) -> i32 {
        let everything: Vec<usize> = (0..self.rows.len()).collect();
        let content = content_height(&items(&self.rows, &everything)).max(EMPTY_LIST_H);
        let banner = launcher::banner_height(self.banner_lines(PANEL_W).len());
        (LIST_TOP + content + 8 + FOOTER_AREA + banner).clamp(MIN_PANEL_H, PANEL_H)
    }

    fn shown(&self) -> Vec<usize> {
        visible(&self.rows, &self.query)
    }

    /// The banner's message in the lines a panel `w` wide shows it in,
    /// wrapped whole by launcher's banner wrap; none without a banner.
    fn banner_lines(&self, w: i32) -> Vec<String> {
        match &self.banner {
            Banner::None => Vec::new(),
            Banner::Busy(message) | Banner::Error(message) => launcher::banner_lines(
                message,
                launcher::banner_room(w),
                &|text| measure(text, launcher::BANNER_SIZE, false),
            ),
        }
    }

    fn frame(&self, w: i32, h: i32) -> launcher::Frame_ {
        launcher::frame_with_banner(w, h, launcher::banner_height(self.banner_lines(w).len()))
    }

    fn item_at(&self, frame: &launcher::Frame_, x: i32, y: i32) -> Option<(Item, i32)> {
        if !frame.list.contains(x, y) {
            return None;
        }
        let mut top = frame.list.y - self.scroll;
        for item in items(&self.rows, &self.shown()) {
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
        let (Item::Row(index), top) = self.item_at(&frame, x, y)? else {
            return None;
        };
        let parts = row_parts(w, top);
        Some(if parts.more.contains(x, y) {
            Hit::More(index)
        } else if parts.pin.contains(x, y) {
            Hit::Pin(index)
        } else if parts.open.contains(x, y) {
            Hit::Open(index)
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

/// The projects row's controls without the harness chip, which a bookmark has
/// none of: the text takes its room.
pub(super) struct RowParts {
    pub(super) tile: R,
    pub(super) text_x: i32,
    pub(super) open: R,
    pub(super) pin: R,
    pub(super) more: R,
}

pub(super) fn row_parts(w: i32, top: i32) -> RowParts {
    let parts = launcher::row_frame(w, top);
    RowParts {
        tile: parts.tile,
        text_x: parts.text_x,
        open: parts.open,
        pin: parts.pin,
        more: parts.more,
    }
}

// --- View ------------------------------------------------------------------

fn paint(widget: &Widget, state: &State, now: u64) {
    let t = tokens();
    let (ox, oy, w, h) = (widget.x(), widget.y(), widget.w(), widget.h());
    let frame = state.frame(w, h);
    let shown = state.shown();
    let list = items(&state.rows, &shown);

    // The canvas paints its whole surface inside the panel's border, except the
    // search text area, which the real input paints.
    let field = search_field(&frame);
    paint_around(ox, oy, R { x: 0, y: 0, w, h }, field, &|| {
        draw::set_draw_color(colour(t.popover));
        draw::draw_rounded_rectf(ox + 1, oy + 1, w - 2, h - 2, 9);
    });

    // Header.
    let heading = |label: &str, y: i32, size: i32, bold: bool, ink| {
        text(
            label,
            R { x: 24, y, w: w - 200, h: if size > 20 { 28 } else { 20 } },
            ox,
            oy,
            size,
            bold,
            ink,
            Align::Left | Align::Inside,
        );
    };
    heading("Bookmarks", 14, 22, true, t.text_strong);
    let subtitle = match &state.renaming {
        Some(_) => "Type a bookmark name. Enter saves, Esc cancels.".to_owned(),
        None => "Open a local or SSH folder in a new terminal.".to_owned(),
    };
    heading(&subtitle, 42, 13, false, t.muted);
    text(
        &format!("{} saved", state.rows.len()),
        R { x: w - 170, y: 18, w: 116, h: 20 },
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

    // Search field chrome around the input.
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
    draw::set_draw_color(colour(if state.focus == PanelFocus::Search {
        t.accent_border
    } else {
        t.border_input
    }));
    draw::draw_rounded_rect(
        ox + frame.search.x,
        oy + frame.search.y,
        frame.search.w,
        frame.search.h,
        8,
    );
    icons::draw_in(
        if state.renaming.is_some() { Icon::Bookmark } else { Icon::Search },
        ox + frame.search.x + 8,
        oy + frame.search.y,
        24,
        frame.search.h,
        16,
        t.muted,
    );
    text(
        "Esc",
        R {
            x: frame.search.x + frame.search.w - 52,
            y: frame.search.y,
            w: 44,
            h: frame.search.h,
        },
        ox,
        oy,
        11,
        false,
        t.faint,
        Align::Right | Align::Inside,
    );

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
        icons::draw_in(placement.icon(), ox + rect.x + 8, oy + rect.y, 20, rect.h, 15, ink);
        text(
            placement.label(),
            R { x: rect.x + 30, y: rect.y, w: rect.w - 34, h: rect.h },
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
    draw::push_clip(ox + frame.list.x, oy + frame.list.y, frame.list.w, frame.list.h);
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
                    state.renaming.as_ref() == Some(&state.rows[*index].key),
                    state.hover,
                    state.pressed,
                    now,
                ),
            }
        }
        top = bottom;
    }
    if list.is_empty() {
        let message = if state.rows.is_empty() {
            "No bookmarks yet. Choose Add folder…, or Bookmark this folder in a terminal's menu."
        } else {
            "No bookmark matches this search."
        };
        text(
            message,
            R { x: PAD, y: frame.list.y + 24, w: w - 2 * PAD, h: 24 },
            ox,
            oy,
            13,
            false,
            t.muted,
            Align::Center | Align::Inside,
        );
    }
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

    // Banner: an actionable message.
    if let (Some(rect), banner) = (frame.banner, &state.banner) {
        let (ink, icon, fill) = match banner {
            Banner::Busy(_) => (t.text, Icon::Bookmark, t.accent_fill),
            Banner::Error(_) => (t.danger, Icon::Warning, t.input),
            Banner::None => unreachable!("a banner rect exists only with a banner"),
        };
        let outline = if matches!(banner, Banner::Error(_)) { t.danger } else { t.border };
        fill_round(rect, ox, oy, 6, fill, Some(outline));
        // The icon beside the first line; the message whole, one line under
        // another, centred in the banner.
        icons::draw_in(icon, ox + rect.x + 6, oy + rect.y, 24, BANNER_H - 4, 16, ink);
        let lines = state.banner_lines(w);
        let top = rect.y + (rect.h - lines.len() as i32 * launcher::BANNER_LINE_H) / 2;
        for (index, line) in lines.iter().enumerate() {
            text(
                line,
                R {
                    x: rect.x + 34,
                    y: top + index as i32 * launcher::BANNER_LINE_H,
                    w: launcher::banner_room(w),
                    h: launcher::BANNER_LINE_H,
                },
                ox,
                oy,
                launcher::BANNER_SIZE,
                false,
                ink,
                Align::Left | Align::Inside,
            );
        }
    }

    ssh_dialog::paint_footer(
        (ox, oy), ssh_dialog::footer(frame.footer, state.ssh_width),
        "Add folder…", state.focus, footer_focus(state.hover), footer_focus(state.pressed),
    );
    if frame.show_caption {
        text(
            "Opening a bookmark starts a new terminal there. Existing sessions keep running.",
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
    renaming: bool,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    now: u64,
) {
    let t = tokens();
    let parts = row_parts(w, top);
    let body = R { x: 16, y: top + 2, w: w - 32, h: ROW_H - 4 };
    let hovered_row = matches!(
        hover,
        Some(Hit::Row(i) | Hit::Open(i) | Hit::Pin(i) | Hit::More(i)) if i == index
    );
    if selected || renaming {
        // Selection is a fill and an accent bar, not colour alone.
        fill_round(body, ox, oy, 8, t.highlight_fill, None);
        draw::set_draw_color(colour(t.accent_bright));
        draw::draw_rounded_rectf(ox + body.x, oy + body.y + 10, 3, body.h - 20, 1);
    } else if hovered_row {
        fill_round(body, ox, oy, 8, t.hover_fill, None);
    }
    draw::set_draw_color(colour(t.border));
    draw::draw_line(ox + 24, oy + top + ROW_H - 1, ox + w - 24, oy + top + ROW_H - 1);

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

    let room = (parts.open.x - parts.text_x - 14).max(40);
    text(
        &ellipsise_end(&row.name, 15, true, room),
        R { x: parts.text_x, y: top + 10, w: room, h: 20 },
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
        R { x: parts.text_x, y: top + 32, w: room, h: 18 },
        ox,
        oy,
        12,
        false,
        t.muted,
        Align::Left | Align::Inside,
    );
    // Status: a dot and words, so colour is never the only signal.
    let (dot, message, message_ink) = if !row.available {
        (t.warning, "Unavailable · folder missing".to_owned(), t.warning)
    } else {
        (t.faint, opened_text(now, row.last_opened), t.muted)
    };
    draw::set_draw_color(colour(dot));
    draw::draw_pie(ox + parts.text_x, oy + top + 58, 8, 8, 0.0, 360.0);
    text(
        &ellipsise_end(&message, 12, false, room - 14),
        R { x: parts.text_x + 14, y: top + 53, w: room - 14, h: 18 },
        ox,
        oy,
        12,
        false,
        message_ink,
        Align::Left | Align::Inside,
    );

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
        R { x: parts.open.x + 34, y: parts.open.y, w: parts.open.w - 38, h: parts.open.h },
        ox,
        oy,
        13,
        true,
        open_ink,
        Align::Left | Align::Inside,
    );

    // Pin and more.
    for (hit, rect, icon, active) in [
        (
            Hit::Pin(index),
            parts.pin,
            if row.pinned { Icon::PinFilled } else { Icon::Pin },
            row.pinned,
        ),
        (Hit::More(index), parts.more, Icon::More, false),
    ] {
        if hover == Some(hit) || active {
            fill_round(
                rect,
                ox,
                oy,
                6,
                t.accent_fill,
                if active { Some(t.accent_border) } else { None },
            );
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

struct Shared {
    state: RefCell<State>,
    send: app::Sender<Action>,
    /// The search field and its hint, which the name editor borrows. Set once
    /// the widgets exist.
    field: ssh_dialog::NameField,
}

/// The entries of a row's "…" menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MoreChoice {
    Rename,
    OpenRight,
    OpenBelow,
    Remove,
}

/// The "…" menu of a row: only Remove for a folder that is gone.
pub(super) fn more_entries(available: bool) -> Vec<(MoreChoice, &'static str)> {
    if available {
        vec![
            (MoreChoice::Rename, "Rename"),
            (MoreChoice::OpenRight, "Open in Split right"),
            (MoreChoice::OpenBelow, "Open in Split below"),
            (MoreChoice::Remove, "Remove bookmark"),
        ]
    } else {
        vec![(MoreChoice::Remove, "Remove bookmark")]
    }
}

impl Shared {
    fn emit(&self, event: Event) {
        self.send.send(Action::Bookmarks(event));
    }

    fn activate(&self, hit: Hit, canvas: &Widget, anchor: (i32, i32)) {
        let row = |index: usize| self.state.borrow().rows.get(index).cloned();
        match hit {
            Hit::Close => self.emit(Event::Dismiss),
            Hit::Placement(placement) => {
                self.state.borrow_mut().placement = placement;
                canvas.clone().redraw();
            }
            Hit::Row(index) | Hit::Open(index) => {
                if let Some(row) = row(index) {
                    self.open_row(&row, None, canvas);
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
                let choices = more_entries(row.available);
                let entries: Vec<menu_popup::Entry> = choices
                    .iter()
                    .map(|(_, label)| menu_popup::Entry::new(label, true))
                    .collect();
                let at = (canvas.x() + anchor.0, canvas.y() + anchor.1);
                let limit = app::first_window().map(|window| window.w());
                let Some(picked) = menu_popup::popup(&entries, at.0, at.1, 190, limit)
                    .and_then(|index| choices.get(index).map(|(choice, _)| *choice))
                else {
                    return;
                };
                match picked {
                    MoreChoice::Rename => self.begin_rename(&row, canvas),
                    MoreChoice::OpenRight => self.open_row(&row, Some(Placement::Right), canvas),
                    MoreChoice::OpenBelow => self.open_row(&row, Some(Placement::Below), canvas),
                    MoreChoice::Remove => self.emit(match row.key {
                        Folder::Local(key) => Event::Remove { key },
                        Folder::Ssh(target) => Event::Ssh(ssh_dialog::Event::Remove(target)),
                    }),
                }
            }
            Hit::AddSsh => self.emit(Event::Ssh(ssh_dialog::Event::Add)),
            Hit::Footer => self.emit(Event::AddFolder),
        }
    }

    fn open_row(&self, row: &Row, placement: Option<Placement>, canvas: &Widget) {
        if !row.available {
            // A folder that is gone is never opened, and never replaced by home.
            self.state.borrow_mut().banner = Banner::Error(unavailable_message(&row.name));
            canvas.clone().redraw();
            return;
        }
        let placement = placement.unwrap_or_else(|| self.state.borrow().placement);
        self.emit(match &row.key {
            Folder::Ssh(target) => Event::Ssh(ssh_dialog::Event::Open(target.clone(), placement)),
            Folder::Local(key) => Event::Open {
                key: key.clone(),
                name: row.name.clone(),
                placement,
            },
        });
    }

    /// The search field becomes the name editor for `row`.
    fn begin_rename(&self, row: &Row, canvas: &Widget) {
        self.state.borrow_mut().renaming = Some(row.key.clone());
        self.field.begin(&row.name);
        canvas.clone().redraw();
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

    fn open_selected(&self, canvas: &Widget) {
        let row = {
            let state = self.state.borrow();
            state
                .shown()
                .get(state.selected)
                .and_then(|&index| state.rows.get(index).cloned())
        };
        if let Some(row) = row {
            self.open_row(&row, None, canvas);
        }
    }
}

fn handle_canvas(widget: &mut Widget, shared: &Rc<Shared>, event: fltk::enums::Event) -> bool {
    let at = |widget: &Widget| (app::event_x() - widget.x(), app::event_y() - widget.y());
    match event {
        fltk::enums::Event::Enter | fltk::enums::Event::Move | fltk::enums::Event::Drag => {
            let (x, y) = at(widget);
            let next = shared.state.borrow().hit(widget.w(), widget.h(), x, y);
            // No state borrow is held across `redraw` or the tooltip.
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
            if let Some(Hit::Row(index) | Hit::Open(index)) = hit {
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
                let content = content_height(&items(&state.rows, &state.shown()));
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
        Hit::More(_) => c"Rename, open in a split, or remove this bookmark",
        Hit::Open(_) => c"Open a new terminal in this folder",
        Hit::AddSsh => c"Save an SSH folder without connecting",
        Hit::Footer => c"Choose a folder to bookmark",
        _ => return None,
    })
}

/// Panel-local point just under the control a popup menu belongs to.
fn popup_anchor(state: &State, w: i32, h: i32, hit: Hit) -> (i32, i32) {
    let frame = state.frame(w, h);
    if let Hit::More(index) = hit {
        let mut top = frame.list.y - state.scroll;
        for item in items(&state.rows, &state.shown()) {
            if item == Item::Row(index) {
                let rect = row_parts(w, top).more;
                return (rect.x, rect.y + rect.h + 2);
            }
            top += item.height();
        }
    }
    (0, 0)
}

// --- The panel ---------------------------------------------------------------

pub(super) struct Bookmarks {
    overlay: Overlay,
    shared: Rc<Shared>,
    canvas: Widget,
    search: Input,
    placeholder: Frame,
    window: Cell<(i32, i32)>,
    styled: Cell<crate::theme::tokens::Tokens>,
}

impl Bookmarks {
    /// Create the panel as the topmost child of `window`, hidden.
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
            move |widget| {
                let state = shared.state.borrow();
                paint(widget, &state, super::unix_now());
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
                // While a name is edited the field is not a filter.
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
                    // A name in progress keeps its editing keys and cannot be
                    // discarded by a panel shortcut.
                    let renaming = shared.state.borrow().renaming.clone();
                    if let Some(row_key) = renaming {
                        return match key {
                            Key::Escape => {
                                shared.end_rename(&canvas);
                                true
                            }
                            Key::Enter | Key::KPEnter => {
                                shared.emit(match row_key {
                                    Folder::Local(key) => Event::Rename { key, name: input.value() },
                                    Folder::Ssh(target) => Event::Ssh(ssh_dialog::rename(target, input)),
                                });
                                true
                            }
                            Key::Tab => true,
                            _ => false,
                        };
                    }
                    if let Some(action) =
                        launcher::panel_shortcut(PaneCommand::Bookmarks, key, app::event_state())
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
                                PanelFocus::Local => shared.emit(Event::AddFolder),
                                PanelFocus::Ssh => shared.emit(Event::Ssh(ssh_dialog::Event::Add)),
                            }
                            canvas.clone().redraw();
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

        let mut panel = Self {
            overlay,
            shared,
            canvas,
            search,
            placeholder,
            window: Cell::new((0, 0)),
            styled: Cell::new(tokens()),
        };
        panel.restyle();
        panel
    }

    pub(super) fn sync_theme(&mut self) {
        if self.styled.get() != tokens() {
            self.restyle();
        }
    }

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
            "Find a folder by name or path…"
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
            state.focus = PanelFocus::Search;
            state.query.clear();
            state.selected = 0;
            state.scroll = 0;
            state.hover = None;
            state.pressed = None;
            state.banner = Banner::None;
            state.renaming = None;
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
    pub(super) fn select_key(&mut self, key: &Path) {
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

    /// Replace the rows (a pin, a rename, an add or a remove), keeping the
    /// search and the selection where they were.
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
        let bounds = self.overlay.bounds();
        self.shared.state.borrow_mut().settle(bounds.w, bounds.h);
        self.canvas.redraw();
    }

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

    /// Leave the name editor after its name was saved.
    pub(super) fn end_rename(&mut self) {
        self.shared.end_rename(&self.canvas);
    }

    /// Give the keyboard back to the search field (after a modal dialog).
    pub(super) fn focus_search(&mut self) {
        if self.is_open() {
            let _ = self.search.take_focus();
            if self.search.value().is_empty() {
                self.placeholder.show();
                self.placeholder.redraw();
            }
        }
    }

    /// Hide the panel. The caller gives the keyboard back to the console.
    pub(super) fn close(&mut self) {
        {
            let mut state = self.shared.state.borrow_mut();
            state.banner = Banner::None;
            state.renaming = None;
        }
        self.overlay.hide();
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(path: &str, pinned: bool, last_opened: u64) -> BookmarkRecord {
        let mut record = BookmarkRecord::new(PathBuf::from(path), last_opened);
        record.pinned = pinned;
        record
    }

    fn rows(records: &[BookmarkRecord]) -> Vec<Row> {
        build_rows(records, &[], &|_| true)
    }

    fn names(rows: &[Row], shown: &[usize]) -> Vec<String> {
        shown.iter().map(|&index| rows[index].name.clone()).collect()
    }

    #[test]
    fn a_name_comes_from_the_path_and_a_registered_project_is_left_out() {
        let records = [
            record("/work/notes-site", false, 5),
            record("/work/alpha-plant", false, 9),
        ];
        let all = rows(&records);
        assert_eq!(all[0].name, "notes-site");
        let registered = [PathBuf::from("/work/alpha-plant")];
        let filtered = build_rows(&records, &registered, &|_| true);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].key, Path::new("/work/notes-site"));
        // Leaving the list is a display rule: the saved records are untouched.
        assert_eq!(records.len(), 2);
    }

    #[test]
    fn a_missing_folder_is_unavailable_and_says_so_without_naming_home() {
        let records = [record("/gone/dir", false, 1), record("/here/dir", false, 2)];
        let built = build_rows(&records, &[], &|path| path == Path::new("/here/dir"));
        assert!(!built[0].available && built[1].available);
        let message = unavailable_message("dir");
        assert!(message.contains("unavailable") && message.contains("Remove bookmark"));
        assert!(!message.to_lowercase().contains("home"));
    }

    #[test]
    fn pinned_first_then_most_recent_then_name() {
        let all = rows(&[
            record("/w/old", false, 1),
            record("/w/new", false, 9),
            record("/w/pin-old", true, 2),
            record("/w/Pin-new", true, 8),
            record("/w/b-tie", false, 5),
            record("/w/A-tie", false, 5),
        ]);
        let shown = visible(&all, "");
        assert_eq!(
            names(&all, &shown),
            ["Pin-new", "pin-old", "new", "A-tie", "b-tie", "old"]
        );
    }

    #[test]
    fn search_matches_name_or_path_ignoring_case() {
        let all = rows(&[record("/w/Notes-Site", false, 1), record("/srv/Other", false, 2)]);
        assert_eq!(names(&all, &visible(&all, "notes")), ["Notes-Site"]);
        assert_eq!(names(&all, &visible(&all, " SRV/oth ")), ["Other"]);
        assert_eq!(visible(&all, "").len(), 2);
        assert!(visible(&all, "zzz").is_empty());
    }

    #[test]
    fn items_group_under_pinned_and_recent_headers() {
        let all = rows(&[record("/w/a", true, 1), record("/w/b", false, 2)]);
        let shown = visible(&all, "");
        let list = items(&all, &shown);
        assert_eq!(list.len(), 4);
        assert_eq!(list[0], Item::Header("PINNED"));
        assert_eq!(list[2], Item::Header("RECENT"));
        let only_recent = rows(&[record("/w/b", false, 2)]);
        assert_eq!(items(&only_recent, &[0])[0], Item::Header("RECENT"));
        assert!(items(&only_recent, &[]).is_empty());
    }

    #[test]
    fn the_last_opened_wording_is_plain_and_never_negative() {
        let now = 10_000_000;
        assert_eq!(opened_text(now, 0), "Not opened yet");
        assert_eq!(opened_text(now, now), "Last opened just now");
        assert_eq!(opened_text(now, now + 500), "Last opened just now");
        assert_eq!(opened_text(now, now - 60), "Last opened 1 minute ago");
        assert_eq!(opened_text(now, now - 7200), "Last opened 2 hours ago");
        assert_eq!(opened_text(now, now - 86_400 * 3), "Last opened 3 days ago");
        assert_eq!(opened_text(now, now - 86_400 * 14), "Last opened 2 weeks ago");
        assert_eq!(opened_text(now, 1), "Last opened 3 months ago");
    }

    #[test]
    fn adding_refuses_a_project_folder_a_file_and_an_unsaveable_path() {
        let abs = registration::absolute_for_test;
        let registered = [PathBuf::from(abs("/work/alpha-plant"))];
        let refused = refusal(Path::new(&abs("/work/alpha-plant")), &registered, true).unwrap();
        assert!(refused.contains("registered project") && refused.contains("Projects"));
        assert!(refusal(Path::new(&abs("/work/file.txt")), &registered, false)
            .unwrap()
            .contains("not a folder"));
        let long = abs(&format!("/{}", "d".repeat(2000)));
        assert!(refusal(Path::new(&long), &registered, true).unwrap().contains("too long"));
        assert_eq!(refusal(Path::new(&abs("/work/plain")), &registered, true), None);
    }

    #[test]
    fn the_more_menu_offers_only_remove_for_a_missing_folder() {
        let present: Vec<_> = more_entries(true).iter().map(|(choice, _)| *choice).collect();
        assert_eq!(
            present,
            [
                MoreChoice::Rename,
                MoreChoice::OpenRight,
                MoreChoice::OpenBelow,
                MoreChoice::Remove
            ]
        );
        let labels: Vec<_> = more_entries(true).iter().map(|(_, label)| *label).collect();
        assert_eq!(
            labels,
            ["Rename", "Open in Split right", "Open in Split below", "Remove bookmark"]
        );
        let gone: Vec<_> = more_entries(false).iter().map(|(choice, _)| *choice).collect();
        assert_eq!(gone, [MoreChoice::Remove]);
    }

    #[test]
    fn nothing_in_a_row_overlaps_from_the_narrowest_panel_up() {
        for w in 330..=PANEL_W {
            let parts = row_parts(w, 0);
            assert!(parts.pin.x >= parts.open.x + parts.open.w, "{w}");
            assert!(parts.more.x >= parts.pin.x + parts.pin.w, "{w}");
            assert!(parts.text_x >= parts.tile.x + parts.tile.w, "{w}");
        }
        // The text keeps room at the width of the window minimum (730).
        let narrow = row_parts(PANEL_W.min(730 - 2 * MARGIN), 0);
        assert!(narrow.open.x - narrow.text_x > 160);
    }

    #[test]
    fn hit_testing_finds_each_control() {
        let mut state = State::new();
        state.rows = rows(&[record("/w/a", false, 1)]);
        let (w, h) = (PANEL_W, 500);
        let frame = state.frame(w, h);
        let at = |rect: R| (rect.x + rect.w / 2, rect.y + rect.h / 2);
        assert_eq!(state.hit(w, h, at(frame.close).0, at(frame.close).1), Some(Hit::Close));
        assert_eq!(state.hit(w, h, at(frame.footer).0, at(frame.footer).1), Some(Hit::Footer));
        let top = frame.list.y + launcher::GROUP_H;
        let parts = row_parts(w, top);
        for (rect, hit) in [
            (parts.open, Hit::Open(0)),
            (parts.pin, Hit::Pin(0)),
            (parts.more, Hit::More(0)),
        ] {
            assert_eq!(state.hit(w, h, at(rect).0, at(rect).1), Some(hit));
        }
        assert_eq!(state.hit(w, h, parts.text_x + 4, top + 20), Some(Hit::Row(0)));
        for (placement, rect) in Placement::ALL.into_iter().zip(frame.segments) {
            assert_eq!(state.hit(w, h, at(rect).0, at(rect).1), Some(Hit::Placement(placement)));
        }
    }

    #[test]
    fn the_panel_height_fits_its_rows_and_never_exceeds_the_projects_panel() {
        let mut state = State::new();
        assert_eq!(state.wanted_height(), MIN_PANEL_H.max(LIST_TOP + EMPTY_LIST_H + 8 + FOOTER_AREA));
        state.rows = (0..64).map(|i| rows(&[record(&format!("/w/{i}"), false, 1)]).remove(0)).collect();
        assert_eq!(state.wanted_height(), PANEL_H);
    }

    #[test]
    fn placement_targets_are_the_ones_new_terminal_uses() {
        // With no console to split every placement uses the whole workspace;
        // with one, Automatic and Right split to the right and Below underneath.
        let none = |placement| launcher::placement_target(placement, None);
        assert!(matches!(none(Placement::Automatic), LaunchTarget::First));
        assert!(matches!(none(Placement::Below), LaunchTarget::First));
        let console = crate::pane_layout::Layout::default().open_first().unwrap();
        let some = |placement| launcher::placement_target(placement, Some(console));
        assert!(matches!(
            some(Placement::Automatic),
            LaunchTarget::Split { axis: Axis::Vertical, .. }
        ));
        assert!(matches!(
            some(Placement::Right),
            LaunchTarget::Split { axis: Axis::Vertical, .. }
        ));
        assert!(matches!(
            some(Placement::Below),
            LaunchTarget::Split { axis: Axis::Horizontal, .. }
        ));
    }

    fn scratch() -> (SyntheticProjects, PathBuf, PathBuf) {
        let folders = SyntheticProjects::create_in(&std::env::temp_dir()).unwrap();
        let plain = folders.working_directory(false).unwrap().canonicalize().unwrap();
        let project = folders.working_directory(true).unwrap().canonicalize().unwrap();
        (folders, plain, project)
    }

    #[test]
    fn adding_a_folder_is_canonical_deduplicated_and_refuses_projects_and_files() {
        let (_folders, plain, project) = scratch();
        let registered = [project.clone()];
        let mut records = Vec::new();
        // A path spelled with a dot segment lands on the canonical folder once.
        let spelled = plain.join(".");
        let Added::New(registration::BookmarkEdit::Upsert(added)) =
            add_folder(&mut records, &spelled, &registered, 50)
        else {
            panic!("a plain folder is added");
        };
        assert_eq!(added.path, plain);
        assert_eq!(added.last_opened, 50);
        assert_eq!(records, vec![added]);
        assert_eq!(add_folder(&mut records, &plain, &registered, 60), Added::Existing(plain.clone()));
        assert_eq!(records.len(), 1);
        // A registered project's folder is refused with a message naming Projects.
        let Added::Refused(message) = add_folder(&mut records, &project, &registered, 70) else {
            panic!("a project folder is refused");
        };
        assert!(message.contains("Projects"), "{message}");
        // A file, and a folder that is not there, are refused.
        let file = plain.join("note.txt");
        std::fs::write(&file, b"x").unwrap();
        assert!(matches!(add_folder(&mut records, &file, &registered, 80), Added::Refused(_)));
        assert!(matches!(
            add_folder(&mut records, &plain.join("missing"), &registered, 80),
            Added::Refused(_)
        ));
        assert_eq!(records.len(), 1);
    }

    #[test]
    fn a_full_list_of_pins_refuses_a_new_folder_and_an_unpinned_one_makes_room() {
        let (_folders, plain, _project) = scratch();
        let mut records: Vec<BookmarkRecord> = (0..BookmarkRecord::MAX)
            .map(|index| {
                let mut record = record(&format!("/w/{index}"), true, 10 + index as u64);
                record.pinned = true;
                record
            })
            .collect();
        assert!(matches!(add_folder(&mut records, &plain, &[], 99), Added::Refused(_)));
        assert_eq!(records.len(), BookmarkRecord::MAX);
        records[3].pinned = false;
        assert!(matches!(add_folder(&mut records, &plain, &[], 99), Added::New(_)));
        assert_eq!(records.len(), BookmarkRecord::MAX);
        assert!(!records.iter().any(|record| record.path == Path::new("/w/3")));
    }

    #[test]
    fn a_recent_skips_home_a_project_a_missing_folder_and_keeps_names_and_pins() {
        let (_folders, plain, project) = scratch();
        let home = plain.parent().unwrap().to_path_buf();
        let registered = [project.clone()];
        let mut records = Vec::new();
        assert_eq!(recent_edit(&mut records, &home, Some(&home), &registered, 5), None);
        assert_eq!(recent_edit(&mut records, &project, Some(&home), &registered, 5), None);
        assert_eq!(
            recent_edit(&mut records, &plain.join("gone"), Some(&home), &registered, 5),
            None
        );
        assert!(records.is_empty());
        let Some(registration::BookmarkEdit::Upsert(first)) =
            recent_edit(&mut records, &plain, Some(&home), &registered, 7)
        else {
            panic!("a plain folder is kept");
        };
        assert!(!first.pinned);
        assert_eq!(first.last_opened, 7);
        // A later close in the same folder updates the time and keeps the rest.
        records[0].pinned = true;
        records[0].name = "My scratch".into();
        let Some(registration::BookmarkEdit::Upsert(second)) =
            recent_edit(&mut records, &plain, Some(&home), &registered, 99)
        else {
            panic!("an existing folder is updated");
        };
        assert_eq!((second.pinned, second.name.as_str(), second.last_opened), (true, "My scratch", 99));
        assert_eq!(records.len(), 1);
    }

    #[test]
    fn recents_are_bounded_like_the_rest_of_the_list() {
        let (_folders, plain, _project) = scratch();
        let mut records: Vec<BookmarkRecord> = (0..BookmarkRecord::MAX)
            .map(|index| record(&format!("/w/{index}"), false, 10 + index as u64))
            .collect();
        assert!(recent_edit(&mut records, &plain, None, &[], 1000).is_some());
        assert_eq!(records.len(), BookmarkRecord::MAX);
        assert!(!records.iter().any(|record| record.path == Path::new("/w/0")), "the oldest went");
        for record in &mut records {
            record.pinned = true;
        }
        let other = plain.join("deeper");
        std::fs::create_dir(&other).unwrap();
        assert_eq!(recent_edit(&mut records, &other, None, &[], 2000), None, "a pin is never evicted");
    }
}
