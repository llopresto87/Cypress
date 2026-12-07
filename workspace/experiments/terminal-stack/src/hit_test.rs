//! Read-only terminal-cell hit testing for the candidate experiment.
//! A token is only a lookup candidate, not an asserted CYPRESS identifier.
use crate::terminal_selection::{CellPosition, Viewport};
use alacritty_terminal::{
    event::EventListener,
    grid::{Dimensions, Indexed},
    index::{Column, Line, Point},
    term::{
        cell::{Cell, Flags},
        RenderableContent, Term,
    },
    vte::ansi::CursorShape,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub text: String,
    pub start: usize,
    pub end: usize,
    /// The `/`-separated pieces of the token with their own columns, when it
    /// has a slash. The whole token is tried first; a piece is a reference
    /// only when the whole is not (`SPEC-0004/0008` marks `SPEC-0004`).
    pub parts: Vec<Candidate>,
}

impl Candidate {
    /// What `include` accepts at `column`: the whole token if it is accepted,
    /// else the slash-separated piece under the column that is. The one rule
    /// the marking, the hover and the click all share.
    pub fn accepted_at(&self, column: usize, include: impl Fn(&str) -> bool) -> Option<Candidate> {
        if include(&self.text) {
            return Some(Candidate {
                parts: Vec::new(),
                ..self.clone()
            });
        }
        if let Some(path) = self.without_position().filter(|path| include(&path.text)) {
            return (path.start <= column && column < path.end).then_some(path);
        }
        self.parts
            .iter()
            .find(|part| part.start <= column && column < part.end && include(&part.text))
            .cloned()
    }

    /// A path with a trailing source position (`docs/x.md:123`, `docs/x.md:12:3`)
    /// without it: the path part alone, with its own columns. Only a token that
    /// has a slash and a non-empty path before the position has one.
    fn without_position(&self) -> Option<Candidate> {
        if !self.text.contains('/') {
            return None;
        }
        let mut path = self.text.as_str();
        for _ in 0..2 {
            match path.rsplit_once(':') {
                Some((head, tail))
                    if !tail.is_empty() && tail.bytes().all(|byte| byte.is_ascii_digit()) =>
                {
                    path = head;
                }
                _ => break,
            }
        }
        (path.len() < self.text.len() && !path.is_empty()).then(|| Candidate {
            text: path.to_owned(),
            start: self.start,
            // The removed suffix is ASCII: one cell per byte.
            end: self.end - (self.text.len() - path.len()),
            parts: Vec::new(),
        })
    }

    /// Every piece `include` accepts: the whole token, or else each accepted
    /// slash-separated piece.
    fn accepted_pieces(&self, include: &impl Fn(&str) -> bool) -> Vec<(usize, usize)> {
        if include(&self.text) {
            vec![(self.start, self.end)]
        } else if let Some(path) = self.without_position().filter(|path| include(&path.text)) {
            vec![(path.start, path.end)]
        } else {
            self.parts
                .iter()
                .filter(|part| include(&part.text))
                .map(|part| (part.start, part.end))
                .collect()
        }
    }
}

#[derive(Default)]
pub struct LinkPress(Option<(i32, i32, String)>);
impl LinkPress {
    pub fn begin(&mut self, x: i32, y: i32, token: Option<String>) {
        self.0 = token.map(|token| (x, y, token));
    }
    pub fn cancel(&mut self) {
        self.0 = None;
    }
    pub fn release(&mut self, x: i32, y: i32, token: Option<&str>) -> bool {
        self.0.take().is_some_and(|(start_x, start_y, original)| {
            start_x.abs_diff(x) <= 3 && start_y.abs_diff(y) <= 3 && token == Some(original.as_str())
        })
    }
}

fn delimiter(c: char) -> bool {
    c.is_whitespace()
        || c.is_control()
        || matches!(
            c,
            '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>' | ',' | ';' | '"' | '\''
        )
        || decoration(c)
}

/// Characters a full-screen program draws around text rather than inside an
/// identifier: box drawing and block elements, geometric shapes, arrows,
/// markdown emphasis and code markers, table bars, dashes and bullets. They
/// separate words exactly as a space does, so a frame, a table or markdown
/// never hides a reference next to it.
fn decoration(c: char) -> bool {
    matches!(c, '\u{2500}'..='\u{259F}' | '\u{25A0}'..='\u{25FF}' | '\u{2190}'..='\u{21FF}')
        || matches!(
            c,
            '*' | '`' | '|' | '\u{2014}' | '\u{2013}' | '\u{2026}' | '\u{2022}' | '\u{00B7}'
        )
}

struct Glyph<'a> {
    start: usize,
    end: usize,
    cell: &'a Cell,
    visible: bool,
}

fn glyph<'a>(cell: &Indexed<&'a Cell>, columns: usize, visible: bool) -> Option<Glyph<'a>> {
    let start = cell.point.column.0;
    if start >= columns || cell.flags.contains(Flags::WIDE_CHAR_SPACER) {
        return None;
    }
    let end = (start
        + if cell.flags.contains(Flags::WIDE_CHAR) {
            2
        } else {
            1
        })
    .min(columns);
    Some(Glyph {
        start,
        end,
        cell: cell.cell,
        // This trailing cell stands for a glyph on the next row. Retain
        // the occupied boundary so a preceding token cannot look complete.
        visible: visible && !cell.flags.contains(Flags::LEADING_WIDE_CHAR_SPACER),
    })
}

fn row_candidates<'a>(
    glyphs: &'a [Glyph<'a>],
    columns: usize,
    hard_start: bool,
    hard_end: bool,
) -> impl Iterator<Item = Candidate> + 'a {
    // Concealed cells cannot establish whether the apparent word boundary
    // exists. Reject any adjoining run without inspecting their characters.
    let boundary = |glyph: &Glyph<'_>| glyph.visible && delimiter(glyph.cell.c);
    glyphs
        .chunk_by(move |previous, current| {
            previous.end == current.start && !boundary(previous) && !boundary(current)
        })
        .filter_map(move |mut run| {
            if run.iter().any(|glyph| !glyph.visible)
                || boundary(&run[0])
                || (run[0].start == 0 && !hard_start)
                || (run[run.len() - 1].end == columns && !hard_end)
            {
                return None;
            }
            // Sentence punctuation, an underscore emphasis marker, or a wide
            // glyph (CJK, emoji) stuck to the identifier is not part of it.
            let trim = |glyph: &Glyph<'_>| {
                matches!(glyph.cell.c, '.' | ':' | '!' | '?' | '_')
                    || glyph.cell.flags.contains(Flags::WIDE_CHAR)
            };
            while run.len() > 1 && trim(&run[0]) {
                run = &run[1..];
            }
            while run.len() > 1 && trim(&run[run.len() - 1]) {
                run = &run[..run.len() - 1];
            }
            let start = run[0].start;
            let end = run[run.len() - 1].end;
            let mut text = String::new();
            let mut parts = Vec::new();
            let mut piece = (start, String::new());
            let mut close = |piece: &mut (usize, String), end: usize, next: usize| {
                let text = std::mem::take(&mut piece.1);
                if !text.is_empty() {
                    parts.push(Candidate {
                        text,
                        start: piece.0,
                        end,
                        parts: Vec::new(),
                    });
                }
                piece.0 = next;
            };
            for glyph in run {
                if glyph.cell.c == '/' {
                    close(&mut piece, glyph.start, glyph.end);
                }
                for character in std::iter::once(glyph.cell.c)
                    .chain(glyph.cell.zerowidth().into_iter().flatten().copied())
                {
                    if text.len() + character.len_utf8() > 128 {
                        return None;
                    }
                    text.push(character);
                    if glyph.cell.c != '/' {
                        piece.1.push(character);
                    }
                }
            }
            close(&mut piece, end, end);
            if !text.contains('/') {
                parts.clear();
            }
            Some(Candidate {
                text,
                start,
                end,
                parts,
            })
        })
}

fn hard_edges<T: EventListener>(term: &Term<T>, row: Line) -> (bool, bool) {
    let grid = term.grid();
    let last = Column(term.columns() - 1);
    let wraps = |line| grid[Point::new(line, last)].flags.contains(Flags::WRAPLINE);
    // A soft wrap joins two rows, but when the cell on one side of the join is
    // a visible delimiter the word boundary is known: a token that starts or
    // ends at the join is complete.
    let separator = |line: Line, column: Column| {
        let cell = &grid[Point::new(line, column)];
        !cell.flags.contains(Flags::HIDDEN) && delimiter(cell.c)
    };
    let hard_start = row > term.topmost_line()
        && (!wraps(Line(row.0 - 1)) || separator(Line(row.0 - 1), last));
    // At the cursor row, the next printable character may still continue a
    // right-edge token; every other row is finished (a full-screen program
    // draws below its cursor). It must also lack the soft-wrap marker, or
    // continue after a delimiter.
    let hard_end = row != grid.cursor.point.line
        && (!wraps(row)
            || (row < term.bottommost_line() && separator(Line(row.0 + 1), Column(0))));
    (hard_start, hard_end)
}

/// Returns the complete visible token under a cell. A row edge is accepted
/// only when the grid establishes that it is not a soft wrap or a clip.
pub fn candidate_at<T: EventListener>(
    term: &Term<T>,
    row: i32,
    column: usize,
    columns: usize,
) -> Option<Candidate> {
    if column >= columns || columns > 500 || columns != term.columns() {
        return None;
    }
    let grid = term.grid();
    let first_displayed = -(grid.display_offset() as i32);
    if !(first_displayed..first_displayed + grid.screen_lines() as i32).contains(&row) {
        return None;
    }
    let content = term.renderable_content();
    let palette = &crate::terminal_palette::current();
    let glyphs: Vec<_> = (0..columns)
        .filter_map(|column| {
            let point = Point::new(Line(row), Column(column));
            let cell = Indexed {
                point,
                cell: &grid[point],
            };
            glyph(&cell, columns, visible_cell(&cell, &content, palette))
        })
        .collect();
    if glyphs.is_empty() {
        return None;
    }
    let (hard_start, hard_end) = hard_edges(term, Line(row));
    let hit = row_candidates(&glyphs, columns, hard_start, hard_end)
        .find(|token| token.start <= column && column < token.end);
    hit
}

#[derive(Clone, Debug, Default)]
pub struct VisibleReferences {
    pub tokens: Vec<String>,
    pub incomplete: bool,
}

fn any_visible_candidate<T: EventListener>(
    term: &Term<T>,
    mut visit: impl FnMut(Candidate) -> bool,
) -> bool {
    let columns = term.columns();
    if columns > 500 {
        return false;
    }
    let content = term.renderable_content();
    let palette = &crate::terminal_palette::current();
    let mut display = term.grid().display_iter().peekable();
    let mut glyphs = Vec::with_capacity(columns);
    while let Some(cell) = display.peek() {
        let row = cell.point.line;
        glyphs.clear();
        while let Some(cell) = display.next_if(|cell| cell.point.line == row) {
            if let Some(glyph) = glyph(&cell, columns, visible_cell(&cell, &content, palette)) {
                glyphs.push(glyph);
            }
        }
        let (hard_start, hard_end) = hard_edges(term, row);
        if row_candidates(&glyphs, columns, hard_start, hard_end).any(&mut visit) {
            return true;
        }
    }
    false
}

/// A recognized reference as it sits on the grid: the grid line (negative in
/// scrollback) and its half-open column range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkSpan {
    pub line: i32,
    pub start: usize,
    pub end: usize,
}

/// Upper bound on spans kept per scan: a screenful of references, never more.
pub const MAX_LINK_SPANS: usize = 512;

/// Every visible token that `include` accepts, with its position. This is the
/// click path's own row scan (`row_candidates`), so a span exists exactly where
/// a click would open something: concealed cells, soft-wrapped row edges and
/// wide-glyph boundaries are refused here as they are there. Rows are scanned
/// in display order; the result is cut at `MAX_LINK_SPANS`.
pub fn reference_spans<T: EventListener>(
    term: &Term<T>,
    include: impl Fn(&str) -> bool,
) -> Vec<LinkSpan> {
    let columns = term.columns();
    let mut spans = Vec::new();
    if columns > 500 || columns != term.columns() {
        return spans;
    }
    let content = term.renderable_content();
    let palette = &crate::terminal_palette::current();
    let mut display = term.grid().display_iter().peekable();
    let mut glyphs = Vec::with_capacity(columns);
    'rows: while let Some(cell) = display.peek() {
        let row = cell.point.line;
        glyphs.clear();
        while let Some(cell) = display.next_if(|cell| cell.point.line == row) {
            if let Some(glyph) = glyph(&cell, columns, visible_cell(&cell, &content, palette)) {
                glyphs.push(glyph);
            }
        }
        let (hard_start, hard_end) = hard_edges(term, row);
        for candidate in row_candidates(&glyphs, columns, hard_start, hard_end) {
            for (start, end) in candidate.accepted_pieces(&include) {
                if spans.len() == MAX_LINK_SPANS {
                    break 'rows;
                }
                spans.push(LinkSpan {
                    line: row.0,
                    start,
                    end,
                });
            }
        }
    }
    spans
}

fn visible_cell(
    cell: &Indexed<&Cell>,
    content: &RenderableContent<'_>,
    palette: &crate::terminal_palette::TerminalPalette,
) -> bool {
    if cell.flags.contains(Flags::HIDDEN) {
        return false;
    }
    // A blank cell cannot conceal a character, whatever its colours: a program
    // may pad with foreground equal to background.
    if matches!(cell.c, ' ' | '\0') {
        return true;
    }
    let selected = content.selection.as_ref().is_some_and(|selection| {
        selection.contains_cell(cell, content.cursor.point, CursorShape::Hidden)
    });
    crate::render::foreground(cell, selected, content.colors, palette)
        != crate::render::background(cell, selected, content.colors, palette)
}

pub fn visible_references<T: EventListener>(
    term: &Term<T>,
    include: impl Fn(&str) -> bool,
) -> VisibleReferences {
    const MAX_REFERENCES: usize = 32;
    let mut result = VisibleReferences::default();
    any_visible_candidate(term, |reference| {
        let token = reference.text;
        if !include(&token)
            || result.tokens.iter().any(|seen| {
                seen == &token || (!token.contains('/') && seen.eq_ignore_ascii_case(&token))
            })
        {
            return false;
        }
        if result.tokens.len() == MAX_REFERENCES {
            result.incomplete = true;
            return true;
        }
        result.tokens.push(token);
        false
    });
    result
}

pub fn contains_visible_reference<T: EventListener>(term: &Term<T>, token: &str) -> bool {
    // What a click opens is the whole token, its path without a trailing
    // `:line`, or a slash-separated piece: all three are on screen.
    any_visible_candidate(term, |candidate| {
        candidate.text == token
            || candidate
                .without_position()
                .is_some_and(|path| path.text == token)
            || candidate.parts.iter().any(|part| part.text == token)
    })
}

pub(crate) fn visible_references_in_viewport<T: EventListener>(
    term: &Term<T>,
    viewport: Viewport,
    include: impl Fn(&str) -> bool,
) -> VisibleReferences {
    if viewport.fits_grid(term) {
        visible_references(term, include)
    } else {
        VisibleReferences::default()
    }
}

pub(crate) fn viewport_link_candidate<T: EventListener>(
    term: &Term<T>,
    viewport: Viewport,
    position: CellPosition,
) -> Option<Candidate> {
    viewport_link_candidate_with(term, viewport, position, false)
}

/// `explicit` is the deliberate link-activation gesture (Shift+click): it is
/// honoured even while the program has mouse tracking on, where a plain click
/// belongs to the program. Everything else about the candidate is unchanged.
pub(crate) fn viewport_link_candidate_with<T: EventListener>(
    term: &Term<T>,
    viewport: Viewport,
    position: CellPosition,
    explicit: bool,
) -> Option<Candidate> {
    if !viewport.fits_grid(term) {
        return None;
    }
    if explicit {
        return candidate_at(
            term,
            position.point.line.0,
            position.point.column.0,
            term.columns(),
        );
    }
    link_candidate_at(
        term,
        position.point.line.0,
        position.point.column.0,
        term.columns(),
    )
}

pub fn link_candidate_at<T: EventListener>(
    term: &Term<T>,
    row: i32,
    column: usize,
    columns: usize,
) -> Option<Candidate> {
    if term
        .mode()
        .intersects(alacritty_terminal::term::TermMode::MOUSE_MODE)
    {
        None
    } else {
        candidate_at(term, row, column, columns)
    }
}

pub(crate) fn offscreen_pointer_fixture() {
    use fltk::{frame::Frame, prelude::*, window::Window};

    let window = Window::new(0, 0, 400, 180, "Terminal reference hit test");
    let frame = Frame::new(10, 10, 360, 68, "");
    let mut status = Frame::new(10, 96, 360, 28, "");
    window.end();
    let size = crate::TermSize::new(40, 4);
    let mut term = Term::new(
        alacritty_terminal::term::Config::default(),
        &size,
        crate::EventSink::default(),
    );
    let mut processor = crate::session_processor();
    processor.advance(&mut term, b" ADR-034 ");
    let view =
        crate::terminal_selection::Viewport::new(frame.x(), frame.y(), frame.w(), frame.h(), 9, 17);
    let position = view.position(&term, 38, 18).unwrap();
    let hit = viewport_link_candidate(&term, view, position).unwrap();
    status.set_label(&hit.text);
    assert_eq!(status.label(), "ADR-034");

    // The widget can shrink before a PTY resize applies. A visible prefix
    // still maps to a cell in the retained old grid but is not actionable.
    for (width, height) in [(frame.w() - 1, frame.h()), (frame.w(), frame.h() - 1)] {
        let cropped = Viewport::new(frame.x(), frame.y(), width, height, 9, 17);
        assert!(cropped.position(&term, 38, 18).is_some());
        assert!(viewport_link_candidate(&term, cropped, position).is_none());
        assert!(visible_references_in_viewport(&term, cropped, |_| true)
            .tokens
            .is_empty());
    }
    assert_eq!(
        visible_references_in_viewport(&term, view, |text| text.starts_with("ADR-")).tokens,
        ["ADR-034"]
    );

    processor.advance(&mut term, b"\r\nstep\r\nstep\r\nstep\r\nstep\r\nstep");
    assert!(!contains_visible_reference(&term, "ADR-034"));
    term.scroll_display(alacritty_terminal::grid::Scroll::Top);
    let position = view.position(&term, 38, 18).unwrap();
    assert!(position.point.line.0 < 0);
    assert_eq!(
        candidate_at(&term, position.point.line.0, position.point.column.0, 40)
            .unwrap()
            .text,
        "ADR-034"
    );
    assert!(candidate_at(&term, position.point.line.0 - 1, 3, 40).is_none());
    assert!(candidate_at(&term, position.point.line.0 + 4, 3, 40).is_none());
    assert!(candidate_at(&term, position.point.line.0, 3, 41).is_none());
    assert!(candidate_at(&term, position.point.line.0, 3, 39).is_none());

    let fresh = || {
        Term::new(
            alacritty_terminal::term::Config::default(),
            &size,
            crate::EventSink::default(),
        )
    };
    for (conceal, separator) in [
        ("\x1b[8m", "X"),
        ("\x1b[8m", ","),
        ("\x1b[38;2;1;2;3;48;2;1;2;3m", "X"),
        ("\x1b[38;2;1;2;3;48;2;1;2;3m", ","),
    ] {
        let mut term = fresh();
        let mut processor = crate::session_processor();
        let sequence = format!(
            " ADR-035{conceal}{separator}\x1b[0m\r\n {conceal}{separator}\x1b[0mADR-036 \r\n ADR-037 {conceal}{separator}\x1b[0m"
        );
        processor.advance(&mut term, sequence.as_bytes());
        assert!(candidate_at(&term, 0, 3, 40).is_none());
        assert!(candidate_at(&term, 1, 4, 40).is_none());
        assert_eq!(
            visible_references(&term, |text| text.starts_with("ADR-")).tokens,
            ["ADR-037"]
        );
    }

    let mut wrapped = fresh();
    let mut processor = crate::session_processor();
    let text = format!("{}.ADR-039 ", "x".repeat(40));
    processor.advance(&mut wrapped, text.as_bytes());
    assert!(candidate_at(&wrapped, 1, 3, 40).is_none());
    assert!(!contains_visible_reference(&wrapped, "ADR-039"));

    let size = crate::TermSize::new(20, 4);
    let mut wrapped_wide = Term::new(
        alacritty_terminal::term::Config::default(),
        &size,
        crate::EventSink::default(),
    );
    let mut processor = crate::session_processor();
    processor.advance(
        &mut wrapped_wide,
        "            ADR-040界\r\n ADR-041 界".as_bytes(),
    );
    assert!(wrapped_wide.grid()[Point::new(Line(0), Column(19))]
        .flags
        .contains(Flags::LEADING_WIDE_CHAR_SPACER));
    assert!(candidate_at(&wrapped_wide, 0, 15, 20).is_none());
    assert_eq!(
        visible_references(&wrapped_wide, |text| text.starts_with("ADR-")).tokens,
        ["ADR-041"]
    );
    assert_eq!(
        candidate_at(&wrapped_wide, 2, 4, 20).unwrap().text,
        "ADR-041"
    );
    assert!(!window.shown());
}

#[cfg(test)]
mod tests {
    use super::*;
    use alacritty_terminal::{
        event::VoidListener,
        term::{test::TermSize, Config},
        vte::ansi::Processor,
    };
    #[test]
    fn visible_cells_preserve_wide_combining_and_punctuation_boundaries() {
        let mut term = Term::new(Config::default(), &TermSize::new(40, 4), VoidListener);
        let mut processor: Processor = Processor::new();
        processor.advance(&mut term, " (ADR-034) 界e\u{301}_ID ".as_bytes());
        assert_eq!(candidate_at(&term, 0, 3, 40).unwrap().text, "ADR-034");
        // A wide glyph stuck to the edge of a token is not part of it (a CJK
        // or emoji neighbour must not hide an identifier); the combining mark
        // and the underscore inside the token stay.
        let word = candidate_at(&term, 0, 13, 40).unwrap();
        assert_eq!(word.text, "e\u{301}_ID");
        assert_eq!(candidate_at(&term, 0, 11, 40), None);
        assert_eq!(candidate_at(&term, 0, 1, 40), None);
    }
    #[test]
    fn refuses_clipped_and_overlong_tokens() {
        let mut term = Term::new(Config::default(), &TermSize::new(140, 2), VoidListener);
        let mut processor: Processor = Processor::new();
        processor.advance(&mut term, format!(" {} ", "A".repeat(130)).as_bytes());
        assert_eq!(candidate_at(&term, 0, 2, 140), None);
        assert_eq!(candidate_at(&term, 0, 2, 501), None);
    }
    #[test]
    fn a_path_with_a_source_position_is_accepted_without_it() {
        let mut term = Term::new(Config::default(), &TermSize::new(60, 2), VoidListener);
        let mut processor: Processor = Processor::new();
        processor.advance(&mut term, b" docs/x.md:12:3 ");
        let include = |text: &str| text == "docs/x.md";
        let hit = candidate_at(&term, 0, 3, 60).unwrap();
        assert_eq!(hit.text, "docs/x.md:12:3");
        let path = hit.accepted_at(3, include).unwrap();
        assert_eq!((path.text.as_str(), path.start, path.end), ("docs/x.md", 1, 10));
        // The position itself is not the reference.
        assert_eq!(hit.accepted_at(11, include), None);
        assert_eq!(
            reference_spans(&term, include),
            [LinkSpan { line: 0, start: 1, end: 10 }]
        );
        // The path is on screen for the click's visibility check.
        assert!(contains_visible_reference(&term, "docs/x.md"));
    }

    #[test]
    fn trims_sentence_punctuation_without_losing_internal_punctuation() {
        let mut term = Term::new(Config::default(), &TermSize::new(40, 2), VoidListener);
        let mut processor: Processor = Processor::new();
        processor.advance(&mut term, b" ADR-034. SPEC:FOO.2! ");
        assert_eq!(candidate_at(&term, 0, 3, 40).unwrap().text, "ADR-034");
        assert_eq!(candidate_at(&term, 0, 13, 40).unwrap().text, "SPEC:FOO.2");
        assert_eq!(candidate_at(&term, 0, 8, 40), None);
    }

    #[test]
    fn visible_references_skip_hidden_and_clipped_tokens_and_bound_unique_results() {
        let mut term = Term::new(Config::default(), &TermSize::new(40, 45), VoidListener);
        let mut processor: Processor = Processor::new();
        processor.advance(&mut term, b"ADR-000\r\n\x1b[8m ADR-999 \x1b[0m\r\n");
        processor.advance(&mut term, b" (ADR-012) adr-012. SPEC-0007\r\n");
        for reference in 20..60 {
            processor.advance(&mut term, format!(" ADR-{reference:03} \r\n").as_bytes());
        }
        let references = visible_references(&term, |token| {
            let token = token.to_ascii_lowercase();
            token.starts_with("adr-") || token.starts_with("spec-")
        });
        assert_eq!(&references.tokens[..2], ["ADR-012", "SPEC-0007"]);
        assert!(!references
            .tokens
            .iter()
            .any(|token| matches!(token.as_str(), "ADR-000" | "ADR-999")));
        assert_eq!(references.tokens.len(), 32);
        assert!(references.incomplete);
        assert!(contains_visible_reference(&term, "ADR-059"));
        assert!(contains_visible_reference(&term, "adr-012"));
        assert!(!contains_visible_reference(&term, "ADR-999"));
        processor.advance(&mut term, b"\x1b[2J");
        assert!(!contains_visible_reference(&term, "ADR-059"));
    }

    #[test]
    fn scoped_path_references_keep_distinct_filename_case() {
        let mut term = Term::new(Config::default(), &TermSize::new(72, 5), VoidListener);
        let mut processor: Processor = Processor::new();
        processor.advance(&mut term, b" plans/Foo.md plans/foo.md plans/Foo.md \r\n");
        let choices = visible_references(&term, |token| token.starts_with("plans/"));
        assert_eq!(choices.tokens, ["plans/Foo.md", "plans/foo.md"]);
    }

    #[test]
    fn wrapped_punctuation_cannot_create_a_visible_reference_at_row_edge() {
        let mut term = Term::new(Config::default(), &TermSize::new(20, 6), VoidListener);
        let mut processor: Processor = Processor::new();
        processor.advance(&mut term, b"abcdefghijklmnopqrst.ADR-034 \r\n");
        processor.advance(&mut term, b"            ADR-035.tail\r\n");
        assert!(!contains_visible_reference(&term, "ADR-034"));
        assert!(!contains_visible_reference(&term, "ADR-035"));
    }

    #[test]
    fn hard_breaks_admit_complete_tokens_at_either_row_edge() {
        let mut term = Term::new(Config::default(), &TermSize::new(20, 6), VoidListener);
        let mut processor: Processor = Processor::new();
        processor.advance(&mut term, b"$ echo ADR-034\r\nADR-034\r\n");
        processor.advance(&mut term, b"            ADR-035.");
        assert!(contains_visible_reference(&term, "ADR-034"));
        assert!(!contains_visible_reference(&term, "ADR-035"));
        processor.advance(&mut term, b"\r\n");
        assert!(contains_visible_reference(&term, "ADR-035"));
        assert_eq!(candidate_at(&term, 1, 0, 20).unwrap().text, "ADR-034");
    }

    #[test]
    fn matching_effective_colors_do_not_expose_a_token_or_its_visible_prefix() {
        let mut term = Term::new(Config::default(), &TermSize::new(45, 4), VoidListener);
        let mut processor: Processor = Processor::new();
        processor.advance(&mut term, b" \x1b[38;2;1;2;3;48;2;1;2;3mADR-036\x1b[0m\r\n");
        processor.advance(
            &mut term,
            b" ADR-037\x1b[38;2;1;2;3;48;2;1;2;3mX\x1b[0m\r\n",
        );
        processor.advance(&mut term, b" \x1b[7mADR-038\x1b[0m ");
        assert!(!contains_visible_reference(&term, "ADR-036"));
        assert!(!contains_visible_reference(&term, "ADR-037"));
        assert!(contains_visible_reference(&term, "ADR-038"));
    }
    #[test]
    fn link_requires_a_stable_click_and_same_token() {
        let mut press = LinkPress::default();
        press.begin(10, 10, Some("ADR-034".into()));
        assert!(press.release(12, 11, Some("ADR-034")));
        press.begin(10, 10, Some("ADR-034".into()));
        assert!(!press.release(15, 10, Some("ADR-034")));
        press.begin(10, 10, Some("ADR-034".into()));
        assert!(!press.release(10, 10, Some("ADR-035")));
        press.begin(10, 10, Some("ADR-034".into()));
        press.cancel();
        assert!(!press.release(10, 10, Some("ADR-034")));
    }
    #[test]
    fn terminal_mouse_reporting_disables_link_hit_testing() {
        let mut term = Term::new(Config::default(), &TermSize::new(40, 2), VoidListener);
        let mut processor: Processor = Processor::new();
        processor.advance(&mut term, b" ADR-034 ");
        assert!(link_candidate_at(&term, 0, 3, 40).is_some());
        processor.advance(&mut term, b"\x1b[?1000h");
        assert!(link_candidate_at(&term, 0, 3, 40).is_none());
        processor.advance(&mut term, b"\x1b[?1000l");
        assert!(link_candidate_at(&term, 0, 3, 40).is_some());
    }
}
