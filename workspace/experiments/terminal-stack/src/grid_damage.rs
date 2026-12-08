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
//! row is recorded as painted only when Cairo's clip shows it reached the
//! surface, so an expose of part of a pane never leaves a stale row behind.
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
    !full && crate::render_fast::available()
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
fn row_signatures<T: EventListener>(term: &Term<T>) -> Vec<u64> {
    let content = term.renderable_content();
    let offset = content.display_offset as i32;
    let selection = content.selection;
    let cursor = content.cursor;
    let columns = term.columns();
    let grid = term.grid();
    (0..term.screen_lines() as i32)
        .map(|row| {
            let line = Line(row - offset);
            let cells = &grid[line];
            let mut hash = Hash::new();
            for column in 0..columns {
                let cell = &cells[Column(column)];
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
            }
            if cursor.point.line == line {
                hash.add(1 << 43 | cursor.point.column.0 as u64 | cursor_code(cursor.shape) << 32);
            }
            hash.finish()
        })
        .collect()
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
    links: Vec<u64>,
    /// Rows damaged and not yet painted.
    owed: Vec<bool>,
}

/// What the draw callback is to paint.
enum Plan {
    Full,
    Rows(Vec<bool>),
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
        if !enabled() || scrolled || status != self.status || self.key != Some(Key::of(term, rect, text)) {
            return Repaint::Full;
        }
        let signatures = row_signatures(term);
        let mut owed: Vec<bool> = signatures
            .iter()
            .enumerate()
            .map(|(row, signature)| self.rows.get(row).copied().flatten() != Some(*signature))
            .collect();
        spread_over_wrapped_lines(term, &mut owed);
        self.owe(rect, text, &owed)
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
            return (Plan::Full, false);
        }
        if self.key.as_ref() != Some(key) {
            // The geometry or colours moved after the damage was asked for:
            // the clip covers rows at old positions. Paint nothing now and
            // repaint the pane next turn.
            return (Plan::Nothing, true);
        }
        (Plan::Rows(std::mem::take(&mut self.owed)), header != self.header)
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
    let rows = match &plan {
        Plan::Full => None,
        Plan::Rows(rows) => Some(rows.as_slice()),
        Plan::Nothing => {
            memo.key = None;
            drop(memo);
            repaint_later();
            return;
        }
    };
    if rows.is_none() {
        draw_header();
    }
    let _paint = crate::bench::PaintTimer::start();
    let clip = crate::render_fast::clip_rectangles(frame_rect);
    let (x, y, w, h) = rect;
    crate::render::grid_rows(term, x, y, w, h, text, cursor_visible, links, fast, rows);
    let lines = term.screen_lines();
    let signatures = row_signatures(term);
    let marks = link_signatures(lines, term.grid().display_offset(), links);
    memo.rows.resize(lines, None);
    memo.links.resize(lines, 0);
    let cell_height = text.cell_height();
    for row in 0..lines {
        let painted = rows.is_none_or(|rows| rows.get(row).copied().unwrap_or(false));
        if !painted {
            if memo.links[row] != marks[row] {
                // A link mark moved on a row the clip does not include.
                follow_up = true;
            }
            continue;
        }
        let top = y + row as i32 * cell_height;
        let band = (x, top, w, (y + h).min(top + cell_height) - top);
        let reached = clip.as_deref().is_some_and(|clip| covers(clip, band));
        memo.rows[row] = reached.then_some(signatures[row]);
        memo.links[row] = marks[row];
    }
    if rows.is_none() {
        // A full paint is the memo's base only when it reached the whole pane.
        let whole = clip.as_deref().is_some_and(|clip| covers(clip, frame_rect));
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
/// in full (a scroll, a resize, a viewport scroll) to be full.
pub(crate) fn offscreen_partial_paint_fixture() -> Result<(), Box<dyn std::error::Error>> {
    use crate::hit_test::LinkSpan;
    use alacritty_terminal::{
        index::{Point, Side},
        selection::{Selection, SelectionType},
    };
    use fltk::{draw, prelude::ImageExt};

    if !enabled() {
        println!("Offscreen partial repaint: skipped (the row-buffer painter is off here)");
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
        case("output scrolls", "", Change::Output("\r\na\r\nb\r\nc ADR-9"), Expect::Full),
        case("resize", "", Change::Resize(50, 12), Expect::Full),
        case("viewport scroll", "\r\n\r\n\r\n\r\n", Change::ScrollView(2), Expect::Full),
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
            Change::ScrollView(delta) => {
                term.scroll_display(alacritty_terminal::grid::Scroll::Delta(*delta));
                memo.borrow_mut().request(&mut term, rect_now, text, 0)
            }
        };
        let partial = matches!(repaint, Repaint::Rows(_));
        assert!(
            partial == (case.expect == Expect::Partial),
            "case {:?}: expected a {} repaint, got {:?}",
            case.name,
            if case.expect == Expect::Partial { "partial" } else { "full" },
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
                paint_into(&mut surface, &memo, Damage::User1, &term, rect_now, cursor, hover_now, Some(&rects), false);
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
    println!(
        "Offscreen partial repaint identical to a full repaint: {} cases, {} rows repainted partially",
        cases.len(),
        partial_rows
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
