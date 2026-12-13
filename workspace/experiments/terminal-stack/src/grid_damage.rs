//! Partial repaint of a terminal pane by row.
//!
//! A pane used to repaint its header and every row of its grid for each
//! change, however small: a progress bar or a typed character cost a full
//! frame, and on Wayland a full-surface commit. Here each pane remembers what
//! every viewport row showed when it was last painted (a signature of its
//! cells, the selection on it and the cursor on it). A content change damages
//! only the rows whose signature moved (`request`), with FLTK's region damage
//! and the `User1` bit; the draw callback sees that bit alone and repaints just
//! those rows (`paint`), which on Wayland also commits just those rectangles.
//!
//! `Term::damage` cannot be the authority on its own: it does not see the
//! selection, a link mark that a change elsewhere on a wrapped line moves, or
//! the cursor's blink, and the alacritty documentation leaves those to the
//! renderer. It is used for what it says reliably: `Full` (every scroll, the
//! alternate screen, a palette change) skips the row signatures and repaints
//! everything. Rows a wrapped line joins are damaged together, so a reference
//! that spans them is restyled whole.
//!
//! Anything the request side cannot see is caught when painting: a changed
//! geometry or colour set, a changed header, or a link mark that moved on a row
//! not repainted makes the paint ask for one full repaint on the next turn. A
//! row is recorded as painted only when the clip shows it reached the surface
//! (Cairo's on Linux, the toolkit's elsewhere), so an expose of part of a pane
//! never leaves a stale row behind.
//! `CYPRESS_WORKSPACE_FULL_REPAINT=1` (or the legacy painter) turns all of this
//! off: every change repaints the whole pane, as before.

use crate::terminal_geometry::TextSize;
use crate::terminal_links::Overlay;
use alacritty_terminal::{
    event::EventListener,
    grid::Dimensions,
    index::{Column, Line},
    term::{cell::Flags, color::COUNT, Term, TermDamage, TermMode},
    vte::ansi::{Color as TerminalColor, CursorShape},
};
use fltk::{enums::Damage, prelude::WidgetExt};

/// The grid rectangle of a pane: x, y, width, height in window coordinates.
pub(crate) type GridRect = (i32, i32, i32, i32);

/// Whether panes repaint by row at all.
pub(crate) fn enabled() -> bool {
    use std::sync::OnceLock;
    static FULL: OnceLock<bool> = OnceLock::new();
    let full = *FULL.get_or_init(|| {
        std::env::var("CYPRESS_WORKSPACE_FULL_REPAINT").as_deref() == Ok("1")
    });
    !full && crate::render_fast::rows_available()
}

/// Everything that applies to every row at once; a change repaints the pane.
#[derive(Clone, Copy, PartialEq)]
struct Key {
    rect: GridRect,
    text: TextSize,
    size: (usize, usize),
    display_offset: usize,
    palette: crate::terminal_palette::TerminalPalette,
    colors: u64,
    /// A full-screen program colours links differently on every row.
    full_screen: bool,
}

impl Key {
    /// The same key as if the viewport were at the bottom: a scroll of the
    /// viewport through the history moves rows, not geometry or colours.
    fn without_offset(mut self) -> Self {
        self.display_offset = 0;
        self
    }

    fn of<T: EventListener>(term: &Term<T>, rect: GridRect, text: TextSize) -> Self {
        let colors = term.colors();
        let mut hash = Hash::new();
        for index in 0..COUNT {
            hash.add(colors[index].map_or(1 << 32, |rgb| {
                u64::from(rgb.r) << 16 | u64::from(rgb.g) << 8 | u64::from(rgb.b)
            }));
        }
        Self {
            rect,
            text,
            size: (term.columns(), term.screen_lines()),
            display_offset: term.grid().display_offset(),
            palette: crate::terminal_palette::current(),
            colors: hash.finish(),
            full_screen: term
                .mode()
                .intersects(TermMode::MOUSE_MODE | TermMode::ALT_SCREEN),
        }
    }
}

/// A 64-bit running hash for change detection (not for adversarial input).
struct Hash(u64);

impl Hash {
    fn new() -> Self {
        Self(0x243F_6A88_85A3_08D3)
    }

    #[inline]
    fn add(&mut self, value: u64) {
        self.0 = (self.0.rotate_left(5) ^ value).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }

    fn finish(&self) -> u64 {
        let mut x = self.0;
        x ^= x >> 33;
        x = x.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
        x ^= x >> 33;
        x = x.wrapping_mul(0xC4CE_B9FE_1A85_EC53);
        x ^ (x >> 33)
    }
}

fn color_code(color: TerminalColor) -> u64 {
    match color {
        TerminalColor::Named(named) => 1 << 24 | named as u64,
        TerminalColor::Spec(rgb) => 2 << 24 | u64::from(rgb.r) << 16 | u64::from(rgb.g) << 8 | u64::from(rgb.b),
        TerminalColor::Indexed(index) => 3 << 24 | u64::from(index),
    }
}

fn cursor_code(shape: CursorShape) -> u64 {
    match shape {
        CursorShape::Block => 1,
        CursorShape::Underline => 2,
        CursorShape::Beam => 3,
        CursorShape::HollowBlock => 4,
        CursorShape::Hidden => 5,
    }
}

/// One signature per viewport row: its cells (character, combining marks,
/// colours, attributes, underline colour), the part of the selection on it and
/// the cursor on it. Whatever else changes a row's pixels is in `Key`, is a
/// link mark (`link_signatures`), or is the cursor blink.
#[cfg(test)]
fn row_signatures<T: EventListener>(term: &Term<T>) -> Vec<u64> {
    let lines = term.screen_lines();
    (0..lines).map(row_signature(term)).map(|(signature, _)| signature).collect()
}

/// Whether a cell shows nothing but the default background.
fn blank(cell: &alacritty_terminal::term::cell::Cell) -> bool {
    cell.c == ' '
        && cell.flags.is_empty()
        && cell.bg == TerminalColor::Named(alacritty_terminal::vte::ansi::NamedColor::Background)
        && cell.zerowidth().is_none()
}

/// The signatures of some viewport rows (`row_signatures`), each with the
/// number of columns from the left that hold anything but the default
/// background (a cursor and a selection count): the pixels to the right of
/// them are the pane's background.
fn row_signature<T: EventListener>(term: &Term<T>) -> impl Fn(usize) -> (u64, u16) + '_ {
    let content = term.renderable_content();
    let offset = content.display_offset as i32;
    let selection = content.selection;
    let cursor = content.cursor;
    let columns = term.columns();
    let grid = term.grid();
    move |row| {
        let line = Line(row as i32 - offset);
        let cells = &grid[line];
        let mut hash = Hash::new();
        let mut used = 0;
        for column in 0..columns {
            let cell = &cells[Column(column)];
            if !blank(cell) {
                used = column + 1;
            }
            hash.add(u64::from(cell.c) | u64::from(cell.flags.bits()) << 32);
            hash.add(color_code(cell.fg) | color_code(cell.bg) << 32);
            if let Some(marks) = cell.zerowidth() {
                for mark in marks {
                    hash.add(u64::from(*mark) | 1 << 40);
                }
            }
            if let Some(underline) = cell.underline_color() {
                hash.add(color_code(underline) | 1 << 41);
            }
        }
        if let Some(range) = selection.filter(|range| range.start.line <= line && line <= range.end.line) {
            let first = if range.is_block || range.start.line == line {
                range.start.column.0
            } else {
                0
            };
            let last = if range.is_block || range.end.line == line {
                range.end.column.0
            } else {
                usize::MAX >> 1
            };
            hash.add(1 << 42 | first as u64);
            hash.add(last as u64 | u64::from(range.is_block) << 62);
            used = columns;
        }
        if cursor.shape != CursorShape::Hidden && cursor.point.line == line {
            hash.add(1 << 43 | cursor.point.column.0 as u64 | cursor_code(cursor.shape) << 32);
            used = used.max(cursor.point.column.0 + 2).min(columns);
        }
        (hash.finish(), used as u16)
    }
}

/// One signature per viewport row of the link marks and the hover on it.
fn link_signatures(lines: usize, display_offset: usize, links: &Overlay<'_>) -> Vec<u64> {
    let mut rows: Vec<Hash> = (0..lines).map(|_| Hash::new()).collect();
    let mut add = |line: i32, value: u64| {
        if let Ok(row) = usize::try_from(line + display_offset as i32) {
            if let Some(hash) = rows.get_mut(row) {
                hash.add(value);
            }
        }
    };
    for span in links.spans {
        add(span.line, span.start as u64 | (span.end as u64) << 32);
    }
    if let Some(hover) = links.hover {
        add(hover.line, 1 << 63 | hover.start as u64 | (hover.end as u64) << 32);
    }
    rows.iter().map(Hash::finish).collect()
}

/// Rows joined by a wrapped line share link marks: a row owed a repaint
/// brings the rows of its wrapped line with it.
fn spread_over_wrapped_lines<T: EventListener>(term: &Term<T>, owed: &mut [bool]) {
    let offset = term.grid().display_offset() as i32;
    let last = term.columns().saturating_sub(1);
    let wraps = |row: usize| {
        term.grid()[Line(row as i32 - offset)][Column(last)]
            .flags
            .contains(Flags::WRAPLINE)
    };
    for row in 1..owed.len() {
        if owed[row - 1] && wraps(row - 1) {
            owed[row] = true;
        }
    }
    for row in (0..owed.len().saturating_sub(1)).rev() {
        if owed[row + 1] && wraps(row) {
            owed[row] = true;
        }
    }
}

/// What one pane's grid showed when it was last painted.
#[derive(Default)]
pub(crate) struct GridMemo {
    key: Option<Key>,
    /// Header status as last painted.
    status: u64,
    /// The whole header view as last painted.
    header: u64,
    /// Per viewport row: the signature painted, None when unknown.
    rows: Vec<Option<u64>>,
    /// Per viewport row: the columns the painted row holds anything in
    /// (`row_signature`); `UNKNOWN_WIDTH` when it is not known.
    used: Vec<u16>,
    links: Vec<u64>,
    /// Rows damaged and not yet painted.
    owed: Vec<bool>,
    /// Painted rows to move on the surface before the owed rows are painted.
    shift: Option<Shift>,
}

/// Rows already on the surface that moved: for each run of viewport rows
/// `first..end`, the pixels of rows `first + by..end + by` are copied onto it
/// (output scrolled the terminal, or the viewport moved through the history).
/// The runs are in the order that never reads a row an earlier run wrote.
struct Shift {
    by: i32,
    runs: Vec<(usize, usize)>,
    /// Pixels from the left of the grid that hold anything on any row, before
    /// or after: the copy and the damage stop there, the rest is background
    /// on both sides.
    width: i32,
}

const UNKNOWN_WIDTH: u16 = u16::MAX;

/// The fewest rows a shift must save (and a quarter of the screen).
const MIN_MOVED_ROWS: usize = 2;

/// The shift of `new` rows against the rows `old` that are on the surface:
/// the `by` for which the most rows `i` show what row `i + by` showed and not
/// what row `i` showed (those are the rows a copy saves), with the runs of
/// such rows. None when nothing is saved. A row with the same signature is the
/// same pixels, so a copy of it is exact wherever it came from.
fn find_shift(old: &[Option<u64>], new: &[u64]) -> Option<Shift> {
    let lines = new.len().min(old.len());
    if lines < 2 * MIN_MOVED_ROWS {
        return None;
    }
    let same = |i: usize, j: usize| old[j].is_some_and(|signature| signature == new[i]);
    let mut best = None;
    let mut needed = MIN_MOVED_ROWS.max(lines / 4);
    for by in (1..lines as i32).flat_map(|d| [d, -d]) {
        // Distances only grow. Once the overlap cannot beat the first best
        // shift, no later candidate can either (including the opposite sign).
        let overlap = lines - by.unsigned_abs() as usize;
        if overlap < needed {
            break;
        }
        let first = (-by).max(0) as usize;
        let mut saved = 0;
        for i in first..first + overlap {
            if same(i, (i as i32 + by) as usize) && !same(i, i) {
                saved += 1;
            }
        }
        if saved >= needed {
            best = Some(by);
            needed = saved + 1;
        }
    }
    let by = best?;
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for i in 0..lines {
        let j = i as i32 + by;
        if j >= 0 && (j as usize) < lines && same(i, j as usize) && !same(i, i) {
            match runs.last_mut() {
                Some(run) if run.1 == i => run.1 = i + 1,
                _ => runs.push((i, i + 1)),
            }
        }
    }
    if by < 0 {
        runs.reverse();
    }
    Some(Shift { by, runs, width: 0 })
}

/// What the draw callback is to paint.
enum Plan {
    Full,
    Rows(Vec<bool>, Option<Shift>),
    /// A row damage arrived after something that needs a full repaint.
    Nothing,
}

/// What a change asks of the toolkit.
#[derive(Debug, PartialEq)]
pub(crate) enum Repaint {
    /// Header and grid, as `redraw()`.
    Full,
    /// These grid rectangles only (x, y, w, h); empty when nothing changed.
    Rows(Vec<GridRect>),
}

impl Repaint {
    pub(crate) fn apply(self, frame: &mut impl WidgetExt) {
        match self {
            Repaint::Full => frame.redraw(),
            Repaint::Rows(rects) => {
                for (x, y, w, h) in rects {
                    frame.set_damage_area(Damage::User1, x, y, w, h);
                }
            }
        }
    }
}

impl GridMemo {
    /// Terminal content (output, a selection change, a scroll) changed: the
    /// rows that differ from what was painted, or the whole pane when that
    /// cannot be told. `status` is `status_key` of the header status the pane
    /// would show now.
    pub(crate) fn request<T: EventListener>(
        &mut self,
        term: &mut Term<T>,
        rect: GridRect,
        text: TextSize,
        status: u64,
    ) -> Repaint {
        let scrolled = matches!(term.damage(), TermDamage::Full);
        term.reset_damage();
        let key = Key::of(term, rect, text);
        let moved = self.key.is_some_and(|painted| painted.display_offset != key.display_offset);
        if !enabled()
            || status != self.status
            || self.key.map(Key::without_offset) != Some(key.without_offset())
        {
            return Repaint::Full;
        }
        let lines = term.screen_lines();
        // Output that scrolls the terminal is mostly a flood that replaces the
        // whole screen between two paints: three rows (top, middle, bottom)
        // show at once whether any row of the screen is still on the surface
        // somewhere else, before every row is hashed.
        if (scrolled || moved) && self.shift.is_none() && lines >= 2 * MIN_MOVED_ROWS {
            let probes = [0, lines / 2, lines - 1];
            let mut new = probes.into_iter().map(row_signature(term));
            if !new.any(|(signature, _)| self.rows.contains(&Some(signature))) {
                return Repaint::Full;
            }
        }
        let (signatures, extents): (Vec<u64>, Vec<u16>) =
            (0..lines).map(row_signature(term)).unzip();
        let shifted = if (scrolled || moved || self.shift.is_some()) && crate::render_fast::MOVES_ROWS {
            // Output scrolled the terminal, or the viewport moved through the
            // history: the rows that moved are copied on the surface and only
            // the others are painted. Where rows cannot be moved, a viewport
            // move repaints the pane and output the rows that differ.
            find_shift(&self.rows, &signatures)
        } else {
            None
        };
        if moved && shifted.is_none() || self.shift.is_some() && shifted.is_none() {
            return Repaint::Full;
        }
        if let Some(mut shift) = shifted {
            let mut owed: Vec<bool> = signatures
                .iter()
                .enumerate()
                .map(|(row, signature)| self.rows.get(row).copied().flatten() != Some(*signature))
                .collect();
            for &(first, end) in &shift.runs {
                owed[first..end].fill(false);
            }
            // The cursor blinks without a signature of its own: its row is
            // painted again whatever moved.
            let cursor = term.renderable_content().cursor;
            if cursor.shape != CursorShape::Hidden {
                let row = cursor.point.line.0 + term.grid().display_offset() as i32;
                if let Some(slot) = usize::try_from(row).ok().and_then(|row| owed.get_mut(row)) {
                    *slot = true;
                }
            }
            spread_over_wrapped_lines(term, &mut owed);
            // Nothing but background beyond the widest row, before or after.
            let known = (0..lines).all(|row| {
                self.rows.get(row).copied().flatten().is_some()
                    && self.used.get(row).is_some_and(|used| *used != UNKNOWN_WIDTH)
            });
            let columns = if known {
                let before = self.used.iter().copied().max().unwrap_or(0);
                usize::from(before.max(extents.iter().copied().max().unwrap_or(0)))
            } else {
                usize::MAX
            };
            let (x, y, width, height) = rect;
            shift.width = (columns.min(1 << 20) as i32)
                .saturating_mul(text.cell_width())
                .clamp(0, width);
            let shift_width = shift.width;
            self.shift = Some(shift);
            self.key = Some(key);
            self.owed.resize(lines, false);
            for (mine, now) in self.owed.iter_mut().zip(&owed) {
                *mine |= *now;
            }
            // Any row may be repainted by the draw (a link mark that moved),
            // so the whole grid is damaged, as a copy of rows is.
            let bottom = (y + lines as i32 * text.cell_height()).min(y + height);
            return Repaint::Rows(vec![(x, y, shift_width, bottom - y)]);
        }
        let mut owed: Vec<bool> = signatures
            .iter()
            .enumerate()
            .map(|(row, signature)| self.rows.get(row).copied().flatten() != Some(*signature))
            .collect();
        spread_over_wrapped_lines(term, &mut owed);
        // A full damage that moved no rows (a program that clears the screen
        // and draws it again) still leaves the rows whose signature held as
        // they are, unless most rows changed, when the whole pane is simpler.
        if scrolled && owed.iter().filter(|owed| **owed).count() * 4 >= owed.len() * 3 {
            return Repaint::Full;
        }
        self.owe(rect, text, &owed)
    }

    /// `request`, except that a change of content alone that `request`
    /// repaints in full (a screen drawn all new, a scroll that leaves no row
    /// to move) repaints every row and not the header: the geometry, the
    /// colours and the header's status are the ones on the surface, so the
    /// header there is the one a full repaint would draw. A header that did
    /// change meanwhile is repainted by the draw's own follow-up (`plan`).
    pub(crate) fn request_content<T: EventListener>(
        &mut self,
        term: &mut Term<T>,
        rect: GridRect,
        text: TextSize,
        status: u64,
    ) -> Repaint {
        let painted = self.key.map(Key::without_offset);
        let painted_status = self.status;
        let repaint = self.request(term, rect, text, status);
        if repaint != Repaint::Full || !enabled() || painted_status != status {
            return repaint;
        }
        let key = Key::of(term, rect, text);
        if painted != Some(key.without_offset()) {
            return repaint;
        }
        self.key = Some(key);
        self.shift = None;
        self.owe(rect, text, &vec![true; term.screen_lines()])
    }

    /// The given viewport rows (a cursor blink, a hover moving between
    /// references), repainted whatever their signature says.
    pub(crate) fn request_rows<T: EventListener>(
        &mut self,
        term: &Term<T>,
        rect: GridRect,
        text: TextSize,
        rows: &[i32],
    ) -> Repaint {
        if !enabled() || self.key != Some(Key::of(term, rect, text)) {
            return Repaint::Full;
        }
        let mut owed = vec![false; term.screen_lines()];
        for row in rows {
            if let Some(slot) = usize::try_from(*row).ok().and_then(|row| owed.get_mut(row)) {
                *slot = true;
            }
        }
        spread_over_wrapped_lines(term, &mut owed);
        self.owe(rect, text, &owed)
    }

    /// The viewport row of a reference on the grid, for `request_rows`.
    pub(crate) fn viewport_row<T: EventListener>(term: &Term<T>, line: i32) -> i32 {
        line + term.grid().display_offset() as i32
    }

    /// Note the rows as owed and return their bands, contiguous rows merged.
    fn owe(&mut self, rect: GridRect, text: TextSize, owed: &[bool]) -> Repaint {
        let (x, y, width, height) = rect;
        let cell_height = text.cell_height();
        self.owed.resize(owed.len(), false);
        let mut rects = Vec::new();
        let mut row = 0;
        while row < owed.len() {
            if !owed[row] {
                row += 1;
                continue;
            }
            let first = row;
            while row < owed.len() && owed[row] {
                self.owed[row] = true;
                row += 1;
            }
            let top = y + first as i32 * cell_height;
            let bottom = (y + row as i32 * cell_height).min(y + height);
            if bottom > top {
                rects.push((x, top, width, bottom - top));
            }
        }
        Repaint::Rows(rects)
    }

    fn plan(&mut self, damage: Damage, key: &Key, header: u64) -> (Plan, bool) {
        if damage != Damage::User1 {
            self.shift = None;
            return (Plan::Full, false);
        }
        if self.key.as_ref() != Some(key) {
            // The geometry or colours moved after the damage was asked for:
            // the clip covers rows at old positions. Paint nothing now and
            // repaint the pane next turn.
            self.shift = None;
            return (Plan::Nothing, true);
        }
        (
            Plan::Rows(std::mem::take(&mut self.owed), self.shift.take()),
            header != self.header,
        )
    }
}

/// A hash of the header's status text, for `GridMemo::request`.
pub(crate) fn status_key(status: &str) -> u64 {
    let mut hash = Hash::new();
    for byte in status.bytes() {
        hash.add(u64::from(byte));
    }
    hash.finish()
}

/// A hash of everything the header shows, for `paint`.
pub(crate) fn header_key(parts: &[&str], flags: &[bool]) -> u64 {
    let mut hash = Hash::new();
    for part in parts {
        hash.add(u64::MAX);
        for byte in part.bytes() {
            hash.add(u64::from(byte));
        }
    }
    for flag in flags {
        hash.add(u64::from(*flag) | 2);
    }
    hash.finish()
}

/// Whether `clip` covers the rectangle completely. The rectangles of a Cairo
/// region do not overlap, so their intersections add up to the area covered.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn covers(clip: &[(i32, i32, i32, i32)], (x, y, w, h): (i32, i32, i32, i32)) -> bool {
    if w <= 0 || h <= 0 {
        return true;
    }
    let area: i64 = clip
        .iter()
        .map(|&(cx, cy, cw, ch)| {
            let left = cx.max(x);
            let right = (cx + cw).min(x + w);
            let top = cy.max(y);
            let bottom = (cy + ch).min(y + h);
            i64::from((right - left).max(0)) * i64::from((bottom - top).max(0))
        })
        .sum();
    area >= i64::from(w) * i64::from(h)
}

/// Whether the rectangle reached the surface: all of it inside the clip the
/// paint ran under. On Linux that is Cairo's clip as `clip_rectangles` listed
/// it (None when it could not say); elsewhere the toolkit is asked.
fn reached(clip: Option<&[GridRect]>, rect: GridRect) -> bool {
    #[cfg(target_os = "linux")]
    {
        clip.is_some_and(|clip| covers(clip, rect))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = clip;
        crate::render_fast::clip_covers(rect)
    }
}

/// The pane's draw: the header and the whole grid, or only the rows owed a
/// repaint when the widget's damage is exactly the `User1` row damage of
/// `GridMemo::request`. `frame_rect` is the whole widget; `status` and
/// `header` are `status_key` and `header_key` of what the header shows;
/// `draw_header` paints it; `repaint_later` asks for one full repaint on the
/// next turn.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint<T: EventListener>(
    memo: &std::cell::RefCell<GridMemo>,
    damage: Damage,
    frame_rect: GridRect,
    term: &Term<T>,
    rect: GridRect,
    text: TextSize,
    cursor_visible: bool,
    links: &Overlay<'_>,
    status: u64,
    header: u64,
    draw_header: impl FnOnce(),
    repaint_later: impl FnOnce(),
) {
    let fast = crate::render_fast::available();
    if !enabled() {
        draw_header();
        // The grid alone, as `--bench` has always timed it.
        let _paint = crate::bench::PaintTimer::start();
        let (x, y, w, h) = rect;
        crate::render::grid_rows(term, x, y, w, h, text, cursor_visible, links, fast, None);
        return;
    }
    let key = Key::of(term, rect, text);
    let mut memo = memo.borrow_mut();
    let (plan, mut follow_up) = memo.plan(damage, &key, header);
    let (mut owed, shift) = match plan {
        Plan::Full => (None, None),
        Plan::Rows(rows, shift) => (Some(rows), shift),
        Plan::Nothing => {
            memo.key = None;
            drop(memo);
            repaint_later();
            return;
        }
    };
    if owed.is_none() {
        draw_header();
    }
    let _paint = crate::bench::PaintTimer::start();
    let clip = crate::render_fast::clip_rectangles(frame_rect);
    let (x, y, w, h) = rect;
    let lines = term.screen_lines();
    let cell_height = text.cell_height();
    let marks = link_signatures(lines, term.grid().display_offset(), links);
    memo.rows.resize(lines, None);
    memo.used.resize(lines, UNKNOWN_WIDTH);
    memo.links.resize(lines, 0);
    // Rows are painted whole, but a pane that scrolled damages (and copies)
    // only the columns that hold anything.
    let painted_width = shift.as_ref().map_or(w, |shift| shift.width);
    let band_of = |first: usize, end: usize| {
        let top = y + first as i32 * cell_height;
        (x, top, painted_width, (y + h).min(y + end as i32 * cell_height) - top)
    };
    if let (Some(owed), Some(shift)) = (owed.as_mut(), shift) {
        // Rows that moved are copied on the surface first, with the painted
        // state they bring along; a copy that did not reach the surface is
        // painted instead.
        let (rows, links_before, used_before) = (memo.rows.clone(), memo.links.clone(), memo.used.clone());
        for (first, end) in shift.runs {
            let band = band_of(first, end);
            let from = band.1 + shift.by * cell_height;
            let reached = reached(clip.as_deref(), band)
                && crate::render_fast::copy_band(x, from, band.1, band.2, band.3);
            for row in first..end {
                if reached {
                    let source = (row as i32 + shift.by) as usize;
                    memo.rows[row] = rows[source];
                    memo.links[row] = links_before[source];
                    memo.used[row] = used_before[source];
                } else {
                    memo.rows[row] = None;
                    owed[row] = true;
                    follow_up = true;
                }
            }
        }
        // A link mark that moved on a row that stayed is painted now too.
        for row in 0..lines {
            if !owed[row] && memo.links[row] != marks[row] {
                owed[row] = true;
            }
        }
        spread_over_wrapped_lines(term, owed);
    }
    let rows = owed.as_deref();
    crate::render::grid_rows(term, x, y, w, h, text, cursor_visible, links, fast, rows);
    // Only the rows actually drawn need fresh signatures. Copied rows
    // inherited theirs above, and output can change between request and draw.
    let signature = row_signature(term);
    for row in 0..lines {
        let painted = rows.is_none_or(|rows| rows.get(row).copied().unwrap_or(false));
        if !painted {
            if memo.links[row] != marks[row] {
                // A link mark moved on a row the clip does not include.
                follow_up = true;
            }
            continue;
        }
        let band = band_of(row, row + 1);
        if reached(clip.as_deref(), band) {
            let (hash, used) = signature(row);
            memo.rows[row] = Some(hash);
            memo.used[row] = used;
        } else {
            memo.rows[row] = None;
            memo.used[row] = UNKNOWN_WIDTH;
        }
        memo.links[row] = marks[row];
    }
    if rows.is_none() {
        // A full paint is the memo's base only when it reached the whole pane.
        let whole = reached(clip.as_deref(), frame_rect);
        memo.key = whole.then_some(key);
        memo.status = status;
        memo.header = header;
        memo.owed.clear();
    }
    if follow_up {
        memo.key = None;
        drop(memo);
        repaint_later();
    }
}

/// Partial repaint must leave the very pixels a full repaint gives. Each case
/// paints a state in full into an offscreen surface, changes the terminal (or
/// the hover, or the blink) as the app does, asks `GridMemo` what to repaint,
/// repaints only that under a clip of exactly those rectangles (what FLTK's
/// region clip does to a window flush), and compares the surface byte for
/// byte with a full paint of the new state in a fresh surface. Cases that
/// must stay partial are checked to be partial, and those that must repaint
/// in full (a resize, a screen drawn all new) to be full. Cases that scroll
/// are partial where painted rows move on the surface (Linux, macOS);
/// elsewhere they may repaint in full, and must still give the same pixels. Off Linux the
/// clip is the rows' bounding box (see `render_fast::with_clip`), so each
/// partial repaint is also checked to change nothing outside its rows.
pub(crate) fn offscreen_partial_paint_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use crate::hit_test::LinkSpan;
    use alacritty_terminal::{
        index::{Point, Side},
        selection::{Selection, SelectionType},
    };
    use fltk::{draw, prelude::ImageExt};

    if !enabled() {
        println!("Offscreen partial repaint: skipped (row repaint is off here)");
        return Ok(());
    }
    let text = TextSize::DEFAULT;
    let (cw, ch) = (text.cell_width(), text.cell_height());
    let (columns, lines) = (60usize, 14usize);
    let (width, height) = (columns as i32 * cw + 7, lines as i32 * ch + 5);
    let rect: GridRect = (3, 2, width - 6, height - 4);
    let frame_rect: GridRect = (0, 0, width, height);
    let mut base = String::new();
    base.push_str("plain \x1b[1mbold\x1b[0m \x1b[3mitalic\x1b[0m \x1b[4munder\x1b[0m \x1b[7minverse\x1b[0m\r\n");
    base.push_str("\x1b[31mred\x1b[32m green \x1b[48;5;21m blue bg \x1b[0m \u{65e5}\u{672c} e\u{301}\r\n");
    base.push_str("see ADR-001 and SPEC-0012 here\r\n");
    base.push_str("\u{250c}\u{2500}\u{2510} box \u{2514}\u{2500}\u{2518}\r\n");
    base.push_str("wrapped: ");
    base.push_str(&"0123456789".repeat(5));
    base.push_str("ADR-0042 tail\r\n");
    for i in 0..5 {
        base.push_str(&format!("\x1b[38;5;{}mline {i} the quick brown fox\x1b[0m\r\n", 40 + i * 30));
    }
    base.push_str("[####      ] 40%");
    let spans = [
        LinkSpan { line: 2, start: 4, end: 11 },
        LinkSpan { line: 2, start: 16, end: 25 },
    ];
    let make = |extra: &str| {
        let size = crate::TermSize::new(columns, lines);
        let mut term = Term::new(
            alacritty_terminal::term::Config::default(),
            &size,
            crate::EventSink::default(),
        );
        crate::session_processor().advance(&mut term, base.as_bytes());
        crate::session_processor().advance(&mut term, extra.as_bytes());
        term
    };
    let selection = |to: (i32, usize)| {
        let mut selection = Selection::new(SelectionType::Simple, Point::new(Line(1), Column(3)), Side::Left);
        selection.update(Point::new(Line(to.0), Column(to.1)), Side::Right);
        selection
    };

    #[derive(Clone, Copy, PartialEq)]
    enum Expect {
        Partial,
        /// Partial by moving painted rows; either kind where rows cannot move.
        Moved,
        Full,
    }
    /// What changes between the two paints.
    enum Change {
        Output(&'static str),
        Select((i32, usize)),
        Hover(Option<LinkSpan>),
        Blink,
        Resize(usize, usize),
        ScrollView(i32),
        /// A full-screen program clears the screen and draws it again, one
        /// line different.
        Redraw,
    }
    struct Case {
        name: &'static str,
        start: &'static str,
        select: Option<(i32, usize)>,
        hover: Option<LinkSpan>,
        change: Change,
        expect: Expect,
    }
    let case = |name, start, change, expect| Case {
        name,
        start,
        select: None,
        hover: None,
        change,
        expect,
    };
    let hover = Some(spans[1]);
    let mut cases = vec![
        case("cursor move", "\x1b[3;7H", Change::Output("\x1b[6;12H"), Expect::Partial),
        case("single cell change", "", Change::Output("\x1b[2;5HZ\x1b[14;17H"), Expect::Partial),
        case("progress bar step", "", Change::Output("\r[########  ] 80%"), Expect::Partial),
        case("cursor blink", "\x1b[4;3H", Change::Blink, Expect::Partial),
        case("link hover on", "", Change::Hover(hover), Expect::Partial),
        case("change inside a wrapped reference", "", Change::Output("\x1b[6;10HX\x1b[14;17H"), Expect::Partial),
        case("output scrolls", "", Change::Output("\r\na\r\nb\r\nc ADR-9"), Expect::Moved),
        case("output scrolls on a narrow screen", "\x1b[2J\x1b[Hshort 0\r\nshort 1\r\nshort 2\r\nshort 3\r\nshort 4\r\nshort 5\r\nshort 6\r\nshort 7\r\nshort 8\r\nshort 9\r\nshort 10\r\nshort 11\r\nshort 12\r\nlast", Change::Output("\r\nnew"), Expect::Moved),
        case("output scrolls a long first row away", "\x1b[2J\x1b[Ha much longer line than any other row of this screen is\r\nshort 1\r\nshort 2\r\nshort 3\r\nshort 4\r\nshort 5\r\nshort 6\r\nshort 7\r\nshort 8\r\nshort 9\r\nshort 10\r\nshort 11\r\nshort 12\r\nlast", Change::Output("\r\nnew\r\nnew"), Expect::Moved),
        case("output scrolls a short row over a long one", "\x1b[2J\x1b[Hshort 0\r\nshort 1\r\nshort 2\r\nshort 3\r\nshort 4\r\nshort 5\r\na much longer line than any other row of this screen is\r\nshort 7\r\nshort 8\r\nshort 9\r\nshort 10\r\nshort 11\r\nshort 12\r\nlast", Change::Output("\r\nnew"), Expect::Moved),
        case("output scrolls with the cursor far right", "\x1b[2J\x1b[Hshort 0\r\nshort 1\r\nshort 2\r\nshort 3\r\nshort 4\r\nshort 5\r\nshort 6\r\nshort 7\r\nshort 8\r\nshort 9\r\nshort 10\r\nshort 11\r\nshort 12\r\nlast", Change::Output("\r\n\x1b[40Cnew\x1b[A"), Expect::Moved),
        case("redraw with one line different", "", Change::Redraw, Expect::Partial),
        case("output scrolls by one line", "", Change::Output("\r\nz"), Expect::Moved),
        case("output scrolls by five lines", "", Change::Output("\r\n\r\n\r\n\r\n\r\n"), Expect::Moved),
        case("reverse scroll", "\x1b[1;1H", Change::Output("\x1bM\x1bM"), Expect::Moved),
        case("scroll region with a fixed bottom line", "", Change::Output("\x1b[1;12r\x1b[12;1H\r\n\r\nq\x1b[r"), Expect::Moved),
        case("scroll with the cursor on a moved row", "\x1b[8;4H", Change::Output("\x1b[14;1H\r\n\x1b[7;4H"), Expect::Moved),
        case("screen cleared and drawn again", "", Change::Output("\x1b[2J\x1b[H\x1b[31mnew\x1b[0m\r\nscreen"), Expect::Full),
        case("resize", "", Change::Resize(50, 12), Expect::Full),
        case("viewport scroll", "\r\n\r\n\r\n\r\n", Change::ScrollView(2), Expect::Moved),
        case("viewport scroll through history", "\r\nh0\r\nh1\r\nh2\r\nh3\r\nh4\r\nh5\r\nh6\r\nh7\r\nh8\r\nh9\r\nh10\r\nh11\r\nh12\r\nh13\r\nh14\r\nh15\r\nh16\r\nh17\r\nh18\r\nh19\r\nh20\r\nh21\r\nh22\r\nh23\r\nh24\r\nh25\r\nh26\r\nh27\r\nh28\r\nh29\r\nh30\r\nh31\r\nh32\r\nh33\r\nh34\r\nh35\r\nh36\r\nh37\r\nh38\r\nh39", Change::ScrollView(7), Expect::Moved),
    ];
    cases.push(Case {
        hover,
        ..case("link hover off", "", Change::Hover(None), Expect::Partial)
    });
    cases.push(Case {
        select: Some((3, 8)),
        ..case("selection extend", "", Change::Select((5, 20)), Expect::Partial)
    });
    cases.push(Case {
        select: Some((5, 20)),
        ..case("selection shrink", "", Change::Select((2, 4)), Expect::Partial)
    });

    let paint_into = |surface: &mut draw::Offscreen,
                      memo: &std::cell::RefCell<GridMemo>,
                      damage: Damage,
                      term: &Term<crate::EventSink>,
                      rect: GridRect,
                      cursor: bool,
                      hover: Option<LinkSpan>,
                      clip: Option<&[GridRect]>,
                      clear: bool| {
        surface.begin();
        if clear {
            draw::set_draw_color(crate::theme::color(crate::terminal_palette::current().background));
            draw::draw_rectf(0, 0, width, height);
        }
        let overlay = Overlay { spans: &spans, hover };
        let run = || {
            paint(memo, damage, frame_rect, term, rect, text, cursor, &overlay, 0, 0, || {}, || {
                panic!("a fixture paint asked for a follow-up full repaint")
            })
        };
        match clip {
            Some(rects) => assert!(crate::render_fast::with_clip(rects, run)),
            None => run(),
        }
        surface.end();
    };
    let capture = |surface: &mut draw::Offscreen| -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        Ok(draw::capture_offscreen(surface, width, height)?.to_rgb_data())
    };
    let mut partial_rows = 0usize;
    for case in &cases {
        let mut term = make(case.start);
        term.selection = case.select.map(selection);
        // A new terminal reports full damage until its first request; the app
        // is past that by the time a pane changes.
        term.reset_damage();
        let memo = std::cell::RefCell::new(GridMemo::default());
        let mut surface = draw::Offscreen::new(width, height).ok_or("offscreen")?;
        let (mut cursor, mut hover_now, mut rect_now) = (true, case.hover, rect);
        paint_into(&mut surface, &memo, Damage::All, &term, rect_now, cursor, hover_now, None, true);
        let repaint = match &case.change {
            Change::Output(bytes) => {
                crate::session_processor().advance(&mut term, bytes.as_bytes());
                memo.borrow_mut().request(&mut term, rect_now, text, 0)
            }
            Change::Select(to) => {
                term.selection = Some(selection(*to));
                memo.borrow_mut().request(&mut term, rect_now, text, 0)
            }
            Change::Hover(next) => {
                let rows: Vec<i32> = [hover_now, *next]
                    .into_iter()
                    .flatten()
                    .map(|span| GridMemo::viewport_row(&term, span.line))
                    .collect();
                hover_now = *next;
                memo.borrow_mut().request_rows(&term, rect_now, text, &rows)
            }
            Change::Blink => {
                cursor = false;
                let row = term.grid().cursor.point.line.0;
                memo.borrow_mut().request_rows(&term, rect_now, text, &[row])
            }
            Change::Resize(cols, rows) => {
                term.resize(crate::TermSize::new(*cols, *rows));
                rect_now = (3, 2, *cols as i32 * cw, *rows as i32 * ch);
                memo.borrow_mut().request(&mut term, rect_now, text, 0)
            }
            Change::Redraw => {
                let again = format!("\x1b[2J\x1b[H{}", base.replace("line 2 the", "line X the"));
                crate::session_processor().advance(&mut term, again.as_bytes());
                memo.borrow_mut().request(&mut term, rect_now, text, 0)
            }
            Change::ScrollView(delta) => {
                term.scroll_display(alacritty_terminal::grid::Scroll::Delta(*delta));
                memo.borrow_mut().request(&mut term, rect_now, text, 0)
            }
        };
        let partial = matches!(repaint, Repaint::Rows(_));
        let expect = match case.expect {
            Expect::Moved if crate::render_fast::MOVES_ROWS => Expect::Partial,
            Expect::Moved => if partial { Expect::Partial } else { Expect::Full },
            expect => expect,
        };
        assert!(
            partial == (expect == Expect::Partial),
            "case {:?}: expected a {} repaint, got {:?}",
            case.name,
            if expect == Expect::Partial { "partial" } else { "full" },
            repaint
        );
        match repaint {
            Repaint::Full => {
                paint_into(&mut surface, &memo, Damage::All, &term, rect_now, cursor, hover_now, None, true)
            }
            Repaint::Rows(rects) => {
                assert!(!rects.is_empty(), "case {:?}: nothing to repaint", case.name);
                partial_rows += rects.iter().map(|r| (r.3 + ch - 1) / ch).sum::<i32>() as usize;
                let rows_before = memo.borrow().owed.iter().filter(|owed| **owed).count();
                assert!(rows_before < lines, "case {:?}: every row was owed", case.name);
                let before = cfg!(not(target_os = "linux")).then(|| capture(&mut surface)).transpose()?;
                paint_into(&mut surface, &memo, Damage::User1, &term, rect_now, cursor, hover_now, Some(&rects), false);
                if let Some(before) = before {
                    let after = capture(&mut surface)?;
                    let inside = |pixel: usize| {
                        let (px, py) = ((pixel as i32) % width, (pixel as i32) / width);
                        rects.iter().any(|&(x, y, w, h)| px >= x && px < x + w && py >= y && py < y + h)
                    };
                    if let Some(pixel) = (0..before.len() / 3).find(|&p| !inside(p) && before[p * 3..p * 3 + 3] != after[p * 3..p * 3 + 3]) {
                        panic!(
                            "case {:?}: the partial repaint changed pixel ({}, {}) outside its rows",
                            case.name,
                            pixel as i32 % width,
                            pixel as i32 / width
                        );
                    }
                }
            }
        }
        let candidate = capture(&mut surface)?;
        let fresh_memo = std::cell::RefCell::new(GridMemo::default());
        let mut fresh = draw::Offscreen::new(width, height).ok_or("offscreen")?;
        paint_into(&mut fresh, &fresh_memo, Damage::All, &term, rect_now, cursor, hover_now, None, true);
        let reference = capture(&mut fresh)?;
        if let Some(at) = reference.iter().zip(&candidate).position(|(a, b)| a != b) {
            let pixel = at / 3;
            panic!(
                "partial repaint differs from a full repaint in case {:?} at pixel ({}, {}): {:?} against {:?}",
                case.name,
                pixel as i32 % width,
                pixel as i32 / width,
                &reference[pixel * 3..pixel * 3 + 3],
                &candidate[pixel * 3..pixel * 3 + 3]
            );
        }
        // A second request with nothing changed owes nothing.
        if partial {
            let again = memo.borrow_mut().request(&mut term, rect_now, text, 0);
            assert_eq!(again, Repaint::Rows(Vec::new()), "case {:?}: rows owed after the repaint", case.name);
        }
    }
    use std::sync::atomic::Ordering::Relaxed;
    println!(
        "Offscreen partial repaint identical to a full repaint: {} cases, {} rows repainted partially, {} bands moved in memory and {} by Cairo",
        cases.len(),
        partial_rows,
        crate::render_fast::MOVED_IN_MEMORY.load(Relaxed),
        crate::render_fast::MOVED_BY_CAIRO.load(Relaxed)
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_coverage_adds_up_disjoint_rectangles() {
        let clip = [(0, 0, 100, 10), (0, 10, 40, 10), (40, 10, 60, 10)];
        assert!(covers(&clip, (10, 5, 80, 10)));
        assert!(!covers(&clip, (10, 5, 80, 20)));
        assert!(!covers(&[], (0, 0, 1, 1)));
        assert!(covers(&[], (0, 0, 0, 5)));
    }

    #[test]
    fn signatures_follow_cells_cursor_and_selection() {
        use alacritty_terminal::{
            index::{Point, Side},
            selection::{Selection, SelectionType},
        };
        let size = crate::TermSize::new(20, 4);
        let mut term = Term::new(
            alacritty_terminal::term::Config::default(),
            &size,
            crate::EventSink::default(),
        );
        crate::session_processor().advance(&mut term, b"one\r\ntwo\r\nthree");
        let before = row_signatures(&term);
        // A changed cell moves its row, and the cursor moving within row 3 moves
        // that row; nothing else moves.
        crate::session_processor().advance(&mut term, b"\x1b[1;2HX\x1b[3;2H");
        let after = row_signatures(&term);
        assert_ne!(before[0], after[0]);
        assert_eq!(before[1], after[1]);
        assert_ne!(before[2], after[2]);
        assert_eq!(before[3], after[3]);
        // A selection moves the rows it covers.
        let mut selection = Selection::new(SelectionType::Simple, Point::new(Line(1), Column(1)), Side::Left);
        selection.update(Point::new(Line(1), Column(2)), Side::Right);
        term.selection = Some(selection);
        let selected = row_signatures(&term);
        assert_eq!(after[0], selected[0]);
        assert_ne!(after[1], selected[1]);
        assert_eq!(after[3], selected[3]);
    }

    #[test]
    fn hidden_cursor_motion_does_not_damage_rows_but_showing_it_does() {
        let mut term = Term::new(
            alacritty_terminal::term::Config::default(),
            &crate::TermSize::new(20, 4),
            crate::EventSink::default(),
        );
        let mut parser = crate::session_processor();
        parser.advance(&mut term, b"one\x1b[?25l");
        let before = row_signatures(&term);
        parser.advance(&mut term, b"\x1b[3;9H");
        assert_eq!(row_signatures(&term), before);
        assert_eq!(row_signature(&term)(2).1, 0);
        parser.advance(&mut term, b"\x1b[?25h");
        let after = row_signatures(&term);
        assert_ne!(after[2], before[2]);
        assert_eq!(&after[..2], &before[..2]);
        assert_eq!(row_signature(&term)(2).1, 10);
    }

    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn a_screen_drawn_all_new_repaints_its_rows_and_not_the_header() {
        if !enabled() {
            return;
        }
        let text = TextSize::DEFAULT;
        let rect: GridRect = (3, 2, 40 * text.cell_width(), 8 * text.cell_height());
        let new_term = || {
            let size = crate::TermSize::new(40, 8);
            let mut term = Term::new(
                alacritty_terminal::term::Config::default(),
                &size,
                crate::EventSink::default(),
            );
            for i in 0..8 {
                crate::session_processor().advance(&mut term, format!("first {i}\r\n").as_bytes());
            }
            term.reset_damage();
            term
        };
        let painted = |term: &Term<crate::EventSink>, status: u64| {
            let (rows, used): (Vec<u64>, Vec<u16>) = (0..term.screen_lines()).map(row_signature(term)).unzip();
            GridMemo {
                key: Some(Key::of(term, rect, text)),
                status,
                rows: rows.into_iter().map(Some).collect(),
                used,
                ..GridMemo::default()
            }
        };
        let flood = (0..8).map(|i| format!("other {i}\r\n")).collect::<String>();
        // `request` repaints a screen replaced by output in full; the content
        // request owes every row instead, under the grid's row damage.
        let mut term = new_term();
        let mut memo = painted(&term, 7);
        crate::session_processor().advance(&mut term, flood.as_bytes());
        assert_eq!(memo.request(&mut term, rect, text, 7), Repaint::Full);
        let mut term = new_term();
        let mut memo = painted(&term, 7);
        crate::session_processor().advance(&mut term, flood.as_bytes());
        let Repaint::Rows(rects) = memo.request_content(&mut term, rect, text, 7) else {
            panic!("a change of content alone is a row repaint");
        };
        assert_eq!(rects, vec![(rect.0, rect.1, rect.2, 8 * text.cell_height())]);
        assert!(memo.owed.iter().all(|owed| *owed));
        assert!(memo.key == Some(Key::of(&term, rect, text)));
        // A new header status, or a geometry not painted, is still a full repaint.
        let mut term = new_term();
        let mut memo = painted(&term, 7);
        crate::session_processor().advance(&mut term, flood.as_bytes());
        assert_eq!(memo.request_content(&mut term, rect, text, 8), Repaint::Full);
        let mut term = new_term();
        let mut memo = painted(&term, 7);
        memo.key = None;
        crate::session_processor().advance(&mut term, flood.as_bytes());
        assert_eq!(memo.request_content(&mut term, rect, text, 7), Repaint::Full);
    }

    fn runs(old: &[u64], new: &[u64]) -> Option<(i32, Vec<(usize, usize)>)> {
        let old: Vec<Option<u64>> = old.iter().map(|signature| Some(*signature)).collect();
        find_shift(&old, new).map(|shift| (shift.by, shift.runs))
    }

    #[test]
    fn a_shift_is_found_in_either_direction_and_ignores_rows_that_stayed() {
        let old: Vec<u64> = (1..=12).collect();
        // Scrolled up by three: rows 0..9 show old rows 3..12, three are new.
        let mut up: Vec<u64> = (4..=12).collect();
        up.extend([100, 101, 102]);
        assert_eq!(runs(&old, &up), Some((3, vec![(0, 9)])));
        // Scrolled down by two.
        let mut down = vec![100, 101];
        down.extend(1..=10);
        assert_eq!(runs(&old, &down), Some((-2, vec![(2, 12)])));
        // Nothing moved, or too little to be worth a copy.
        assert_eq!(runs(&old, &old), None);
        let mut few: Vec<u64> = (50..62).collect();
        few[0] = 3;
        assert_eq!(runs(&old, &few), None);
        // A fixed bottom row stays where it is and is not copied.
        let mut region: Vec<u64> = (2..=11).collect();
        region.extend([100, 12]);
        assert_eq!(runs(&old, &region), Some((1, vec![(0, 10)])));
        // Rows unknown on the surface are never a source.
        let unknown = vec![None; 12];
        assert!(find_shift(&unknown, &up).is_none());
    }

    #[test]
    fn shift_search_keeps_the_first_tie_and_checks_the_last_viable_overlap() {
        let alternating = [1, 2, 1, 2, 1, 2];
        assert_eq!(runs(&alternating, &[2, 1, 2, 1, 2, 1]), Some((1, vec![(0, 5)])));
        let old = [1, 2, 3, 4, 5, 6, 7, 8];
        assert_eq!(runs(&old, &[0, 0, 0, 0, 0, 0, 1, 2]), Some((-6, vec![(6, 8)])));
    }

    #[test]
    fn a_row_reports_the_columns_that_hold_anything() {
        let size = crate::TermSize::new(20, 4);
        let mut term = Term::new(
            alacritty_terminal::term::Config::default(),
            &size,
            crate::EventSink::default(),
        );
        crate::session_processor().advance(&mut term, b"abc\r\n  \x1b[41m \x1b[0m\r\n\r\n\x1b[4;1H");
        let extents: Vec<u16> = (0..4).map(row_signature(&term)).map(|(_, used)| used).collect();
        // Text, a coloured blank, nothing, and the cursor with room for a wide cell.
        assert_eq!(extents, vec![3, 3, 0, 2]);
    }

    #[test]
    fn a_mark_changing_on_one_row_of_a_wrapped_reference_owes_both_rows() {
        // `ADR-0042` wraps from row 1 to row 2. The mark's piece on row 2
        // changes (the reference was cut short, or the hover moved onto it);
        // row 1's own signature is unchanged, yet it is owed too, because
        // the mark and the hover highlight run across the rows together.
        let size = crate::TermSize::new(10, 5);
        let mut term = Term::new(
            alacritty_terminal::term::Config::default(),
            &size,
            crate::EventSink::default(),
        );
        crate::session_processor().advance(&mut term, b"$\r\nabcdef ADR-0042 x\r\n$");
        let spans = crate::hit_test::reference_spans(&term, |text| text.starts_with("ADR-"));
        assert_eq!(spans.len(), 2, "{spans:?}");
        let before = link_signatures(5, 0, &Overlay { spans: &spans, hover: None });
        let cut = [spans[0], crate::hit_test::LinkSpan { end: 3, ..spans[1] }];
        let after = link_signatures(5, 0, &Overlay { spans: &cut, hover: None });
        let mut owed: Vec<bool> = before.iter().zip(&after).map(|(a, b)| a != b).collect();
        assert_eq!(owed, vec![false, false, true, false, false]);
        spread_over_wrapped_lines(&term, &mut owed);
        assert_eq!(owed, vec![false, true, true, false, false]);
    }

    #[test]
    fn a_wrapped_line_is_owed_whole() {
        let size = crate::TermSize::new(10, 5);
        let mut term = Term::new(
            alacritty_terminal::term::Config::default(),
            &size,
            crate::EventSink::default(),
        );
        crate::session_processor().advance(&mut term, b"a\r\n0123456789abcdefghij0123\r\nz");
        let mut owed = vec![false, false, true, false, false];
        spread_over_wrapped_lines(&term, &mut owed);
        assert_eq!(owed, vec![false, true, true, true, false]);
    }
}
