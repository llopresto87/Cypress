//! Selection and scrollback for a terminal pane's visible grid.

use alacritty_terminal::{
    event::EventListener,
    grid::{Dimensions, Scroll},
    index::{Column, Line, Point, Side},
    selection::{Selection, SelectionType},
    term::{cell::Flags, viewport_to_point, Term},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellPosition {
    pub viewport: Point,
    pub point: Point,
    pub side: Side,
}

#[derive(Clone, Copy)]
pub struct Viewport {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    cell_width: i32,
    cell_height: i32,
}

impl Viewport {
    pub fn new(x: i32, y: i32, width: i32, height: i32, cell_width: i32, cell_height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            cell_width,
            cell_height,
        }
    }

    pub fn position<T>(&self, term: &Term<T>, x: i32, y: i32) -> Option<CellPosition> {
        self.locate(term, x, y, false)
    }

    pub(crate) fn fits_grid<T>(&self, term: &Term<T>) -> bool {
        self.cell_width > 0
            && self.cell_height > 0
            && self.width.max(0) as usize / self.cell_width as usize >= term.columns()
            && self.height.max(0) as usize / self.cell_height as usize >= term.screen_lines()
    }

    pub fn clamped_position<T>(&self, term: &Term<T>, x: i32, y: i32) -> Option<CellPosition> {
        self.locate(term, x, y, true)
    }

    /// Which edge of the grid a pointer row is past: -1 above the top, 1
    /// below the bottom, 0 on the grid's rows.
    pub(crate) fn past_edge<T>(&self, term: &Term<T>, y: i32) -> i32 {
        let height = self
            .height
            .min((term.screen_lines() as i32).saturating_mul(self.cell_height));
        let y = y.saturating_sub(self.y);
        if y < 0 {
            -1
        } else if y >= height {
            1
        } else {
            0
        }
    }

    fn locate<T>(&self, term: &Term<T>, x: i32, y: i32, clamp: bool) -> Option<CellPosition> {
        if self.cell_width <= 0 || self.cell_height <= 0 {
            return None;
        }
        let width = self
            .width
            .min((term.columns() as i32).saturating_mul(self.cell_width));
        let height = self
            .height
            .min((term.screen_lines() as i32).saturating_mul(self.cell_height));
        if width <= 0 || height <= 0 {
            return None;
        }
        let mut x = x.saturating_sub(self.x);
        let mut y = y.saturating_sub(self.y);
        if clamp {
            x = x.clamp(0, width - 1);
            y = y.clamp(0, height - 1);
        } else if x < 0 || y < 0 || x >= width || y >= height {
            return None;
        }
        let row = y / self.cell_height;
        let column = Column((x / self.cell_width) as usize);
        let side = if x % self.cell_width <= (self.cell_width - 1) / 2 {
            Side::Left
        } else {
            Side::Right
        };
        Some(CellPosition {
            viewport: Point::new(Line(row), column),
            point: viewport_to_point(
                term.grid().display_offset(),
                Point::new(row as usize, column),
            ),
            side,
        })
    }
}

pub fn begin<T>(term: &mut Term<T>, position: CellPosition) {
    term.selection = Some(Selection::new(
        SelectionType::Simple,
        position.point,
        position.side,
    ));
}

pub fn begin_word<T>(term: &mut Term<T>, position: CellPosition) {
    term.selection = Some(Selection::new(
        SelectionType::Semantic,
        position.point,
        position.side,
    ));
}

/// The whole line under the cell, its wrapped continuation included.
pub fn begin_line<T>(term: &mut Term<T>, position: CellPosition) {
    term.selection = Some(Selection::new(
        SelectionType::Lines,
        position.point,
        position.side,
    ));
}

pub fn update<T>(term: &mut Term<T>, position: CellPosition) {
    if let Some(selection) = &mut term.selection {
        selection.update(position.point, position.side);
    }
}

pub fn scroll<T: EventListener>(term: &mut Term<T>, scroll: Scroll) -> bool {
    let previous_offset = term.grid().display_offset();
    term.scroll_display(scroll);
    term.grid().display_offset() != previous_offset
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyError {
    /// One or more cells the engine could copy are marked hidden.
    HiddenText,
    /// The selection contains a NUL byte that FLTK would truncate.
    NullCharacter,
    /// The selection's estimated UTF-8 size exceeds [`MAX_COPY_BYTES`].
    TooLarge,
    /// The engine's wrapped-wide lookup would extend past retained scrollback.
    UnavailableText,
}

/// Copy accepts an estimated UTF-8 size of at most 1,048,576 bytes (1 MiB).
/// The estimate includes selected blanks, combining characters, wrapped wide
/// glyphs and one newline per selected row. The engine can trim some of these
/// bytes from the final text.
pub const MAX_COPY_BYTES: usize = 1024 * 1024;

/// Extracts copyable text after validating the selection, without touching the
/// clipboard. `Ok(None)` means there is no selection or it extracts to an empty
/// string. An error means the entire copy must be refused.
pub fn copy_text<T>(term: &Term<T>) -> Result<Option<String>, CopyError> {
    let Some(range) = term
        .selection
        .as_ref()
        .and_then(|selection| selection.to_range(term))
    else {
        return Ok(None);
    };
    let mut bytes = 0;
    for row in range.start.line.0..=range.end.line.0 {
        let line = Line(row);
        bytes += 1;
        let mut start = if range.is_block || line == range.start.line {
            range.start.column
        } else {
            Column(0)
        };
        let end = if range.is_block || line == range.end.line {
            range.end.column
        } else {
            term.last_column()
        };
        // Alacritty includes the wide glyph when selection starts on its trailing spacer.
        if start.0 > 0
            && term.grid()[Point::new(line, start)]
                .flags
                .contains(Flags::WIDE_CHAR_SPACER)
        {
            start -= 1;
        }
        for column in start.0..=end.0 {
            let cell = &term.grid()[Point::new(line, Column(column))];
            let flags = cell.flags;
            if flags.contains(Flags::HIDDEN) {
                return Err(CopyError::HiddenText);
            }
            bytes += cell.c.len_utf8();
            bytes += cell
                .zerowidth()
                .into_iter()
                .flatten()
                .map(|character| character.len_utf8())
                .sum::<usize>();
            // The engine can append a wrapped wide glyph from another row.
            if column == term.last_column().0
                && (line == range.end.line || (range.is_block && range.start.column.0 != 0))
                && flags.contains(Flags::LEADING_WIDE_CHAR_SPACER)
            {
                if line <= term.topmost_line() {
                    // This cell's wrapped glyph has left the retained grid.
                    return Err(CopyError::UnavailableText);
                }
                let wrapped = &term.grid()[Point::new(line - 1, Column(0))];
                if wrapped.flags.contains(Flags::HIDDEN) {
                    return Err(CopyError::HiddenText);
                }
                bytes += wrapped.c.len_utf8();
            }
            if bytes > MAX_COPY_BYTES {
                return Err(CopyError::TooLarge);
            }
        }
    }
    let text = term.selection_to_string().filter(|text| !text.is_empty());
    if text.as_ref().is_some_and(|text| text.contains('\0')) {
        return Err(CopyError::NullCharacter);
    }
    Ok(text)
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
    fn invalid_cell_geometry_cannot_map_pointer_positions() {
        let term = Term::new(Config::default(), &TermSize::new(12, 3), VoidListener);
        for (cell_width, cell_height) in [(0, 17), (-9, 17), (9, 0), (9, -17)] {
            let viewport = Viewport::new(0, 0, 130, 55, cell_width, cell_height);
            assert!(viewport.position(&term, 20, 20).is_none());
            assert!(viewport.clamped_position(&term, 20, 20).is_none());
        }
    }

    #[test]
    fn copy_bounds_combining_characters_before_extraction() {
        let mut term = Term::new(Config::default(), &TermSize::new(12, 3), VoidListener);
        let cell = &mut term.grid_mut()[Point::new(Line(0), Column(0))];
        cell.c = 'e';
        for _ in 0..MAX_COPY_BYTES / 2 {
            cell.push_zerowidth('\u{301}');
        }
        let viewport = Viewport::new(0, 0, 108, 51, 9, 17);
        let start = viewport.position(&term, 0, 0).unwrap();
        let end = viewport.position(&term, 8, 0).unwrap();
        begin(&mut term, start);
        update(&mut term, end);
        assert_eq!(copy_text(&term), Err(CopyError::TooLarge));
    }

    #[test]
    fn history_maps_to_negative_grid_rows_and_copies_visual_text() {
        let mut term = Term::new(Config::default(), &TermSize::new(12, 3), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(
            &mut term,
            "界e\u{301} old\r\nnew\r\nthird\r\nfourth".as_bytes(),
        );
        assert!(scroll(&mut term, Scroll::Delta(5)));
        assert!(!scroll(&mut term, Scroll::Delta(1)));
        let viewport = Viewport::new(20, 40, 130, 55, 9, 17);
        assert!(viewport.position(&term, 20, 39).is_none());
        assert!(viewport.position(&term, 128, 40).is_none());
        assert!(viewport.position(&term, 20, 91).is_none());
        let position = viewport.position(&term, 20, 40).unwrap();
        assert_eq!(position.viewport, Point::new(Line(0), Column(0)));
        assert_eq!(position.point, Point::new(Line(-1), Column(0)));
        begin(&mut term, position);
        assert_eq!(copy_text(&term), Ok(None));
        let end = viewport.position(&term, 45, 40).unwrap();
        update(&mut term, end);
        assert_eq!(copy_text(&term).unwrap().as_deref(), Some("界e\u{301}"));
        let outside = viewport.clamped_position(&term, 400, 400).unwrap();
        assert_eq!(outside.viewport, Point::new(Line(2), Column(11)));
        assert_eq!(outside.side, Side::Right);
        assert!(scroll(&mut term, Scroll::Bottom));
        assert_eq!(copy_text(&term).unwrap().as_deref(), Some("界e\u{301}"));
    }

    #[test]
    fn copy_rejects_hidden_text_including_wide_glyphs() {
        let mut term = Term::new(Config::default(), &TermSize::new(16, 3), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, "safe\x1b[8m界secret\x1b[28m".as_bytes());
        let viewport = Viewport::new(0, 0, 144, 51, 9, 17);
        let start = viewport.position(&term, 0, 0).unwrap();
        let end = viewport.position(&term, 34, 0).unwrap();
        begin(&mut term, start);
        update(&mut term, end);
        assert_eq!(copy_text(&term).unwrap().as_deref(), Some("safe"));
        let hidden_spacer_start = viewport.position(&term, 45, 0).unwrap();
        let hidden_spacer_end = viewport.position(&term, 53, 0).unwrap();
        begin(&mut term, hidden_spacer_start);
        update(&mut term, hidden_spacer_end);
        assert_eq!(term.selection_to_string().as_deref(), Some("界"));
        assert_eq!(copy_text(&term), Err(CopyError::HiddenText));
    }

    #[test]
    fn copy_preserves_soft_wraps_and_guards_the_oldest_wide_spacer() {
        let mut term = Term::new(Config::default(), &TermSize::new(5, 3), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, "abcd界e\u{301}".as_bytes());
        let viewport = Viewport::new(0, 0, 45, 51, 9, 17);
        let start = viewport.position(&term, 0, 0).unwrap();
        let end = viewport.position(&term, 26, 17).unwrap();
        begin(&mut term, start);
        update(&mut term, end);
        assert_eq!(copy_text(&term).unwrap().as_deref(), Some("abcd界e\u{301}"));
        let end_at_wrap = viewport.position(&term, 44, 0).unwrap();
        update(&mut term, end_at_wrap);
        assert_eq!(copy_text(&term), Err(CopyError::UnavailableText));
    }
}
