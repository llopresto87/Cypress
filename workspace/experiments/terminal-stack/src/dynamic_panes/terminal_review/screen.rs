//! Bounded, read-only snapshot of the terminal cells visible in one pane.

use accesskit::{Node, NodeId, Role, TextDirection, TextPosition, TextSelection};
use alacritty_terminal::{
    event::EventListener,
    grid::Dimensions,
    index::{Column, Point},
    term::{cell::Flags, point_to_viewport, viewport_to_point, Term},
    vte::ansi::CursorShape,
};

const MAX_ROWS: usize = 96;
const MAX_COLUMNS: usize = 256;
const MAX_BYTES: usize = 48 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Position {
    row: usize,
    index: usize,
    byte: usize,
}

#[derive(Default)]
struct Row {
    text: String,
    lengths: Vec<u8>,
}

impl Row {
    fn push(&mut self, text: &str) {
        self.lengths.push(text.len() as u8);
        self.text.push_str(text);
    }

    fn position(&self, row: usize) -> Position {
        Position {
            row,
            index: self.lengths.len(),
            byte: self.text.len(),
        }
    }

    fn node(&self) -> Node {
        let mut node = Node::new(Role::TextRun);
        node.set_value(self.text.as_str());
        node.set_text_direction(TextDirection::LeftToRight);
        node.set_character_lengths(self.lengths.clone());
        // TextDisplay scrolls independently of the source terminal. Omit
        // text-run location metadata until we can report its actual layout.
        // Keep word movement useful without interpreting shell syntax.
        let mut words = Vec::new();
        let mut bytes = 0;
        let mut count = 0;
        let mut previous_space = false;
        for &length in &self.lengths {
            let current = &self.text[bytes..bytes + usize::from(length)];
            let space = current.chars().all(char::is_whitespace);
            if previous_space && !space && count != 0 {
                words.push(count);
                count = 0;
            }
            bytes += usize::from(length);
            count += 1;
            // Word lengths use u8.
            if count == u8::MAX {
                words.push(count);
                count = 0;
            }
            previous_space = space;
        }
        if count != 0 {
            words.push(count);
        }
        node.set_word_lengths(words);
        node
    }
}

#[derive(Default)]
pub(super) struct Screen {
    rows: Vec<Row>,
    selection: Option<(Position, Position)>,
    pub(super) truncated: bool,
}

impl Screen {
    pub(super) fn capture<T: EventListener>(
        term: &Term<T>,
        visible_columns: usize,
        visible_rows: usize,
        expose_caret: bool,
    ) -> Self {
        let content = term.renderable_content();
        let palette = &crate::terminal_palette::current();
        let visible_rows = visible_rows.min(term.screen_lines());
        let visible_columns = visible_columns.min(term.columns());
        let rows = visible_rows.min(MAX_ROWS);
        let columns = visible_columns.min(MAX_COLUMNS);
        let mut screen = Self {
            truncated: rows < visible_rows || columns < visible_columns,
            ..Self::default()
        };
        let mut budget = MAX_BYTES;
        let mut selected: Option<(Position, Position)> = None;
        let mut glyph = String::new();
        let mut block_selected = false;
        let caret_point = (expose_caret && content.cursor.shape != CursorShape::Hidden)
            .then(|| point_to_viewport(content.display_offset, content.cursor.point))
            .flatten();
        let mut caret = None;
        for row_index in 0..rows {
            let line =
                viewport_to_point(content.display_offset, Point::new(row_index, Column(0))).line;
            let grid_row = &term.grid()[line];
            let mut row = Row::default();
            let mut column = 0;
            while column < columns {
                let cell = &grid_row[Column(column)];
                let span = if cell.flags.contains(Flags::WIDE_CHAR) {
                    2
                } else {
                    1
                };
                let point = Point::new(line, Column(column));
                let at_caret = caret_point
                    .is_some_and(|point| point.line == row_index && point.column.0 == column);
                let is_selected = content.selection.as_ref().is_some_and(|selection| {
                    selection.contains(point)
                        || (span == 2
                            && column + 1 < columns
                            && selection.contains(Point::new(line, Column(column + 1))))
                });

                if cell.flags.contains(Flags::WIDE_CHAR_SPACER) && column > 0 {
                    column += 1;
                    continue;
                }

                let mut encoded = [0; 4];
                let concealed = cell.c == ' '
                    || cell.flags.intersects(
                        Flags::HIDDEN | Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER,
                    )
                    || cell.c.is_control()
                    || column + span > columns;
                let concealed = concealed
                    || crate::render::foreground(cell, is_selected, content.colors, palette)
                        == crate::render::background(cell, is_selected, content.colors, palette);
                glyph.clear();
                if concealed {
                    glyph.push(' ');
                } else {
                    glyph.push(cell.c);
                    if let Some(extra) = cell.zerowidth() {
                        for &ch in extra.iter().filter(|ch| !ch.is_control()) {
                            if glyph.len() + ch.len_utf8() > usize::from(u8::MAX) {
                                screen.truncated = true;
                                break;
                            }
                            glyph.push_str(ch.encode_utf8(&mut encoded));
                        }
                    }
                }
                if glyph.len() + 1 > budget {
                    screen.truncated = true;
                    break;
                }
                budget -= glyph.len();
                let before = row.position(row_index);
                if at_caret {
                    caret = Some(before);
                }
                row.push(&glyph);
                if is_selected {
                    if content
                        .selection
                        .is_some_and(|selection| selection.is_block)
                    {
                        block_selected = true;
                    } else {
                        let after = row.position(row_index);
                        selected.get_or_insert((before, after)).1 = after;
                    }
                }
                column += span;
            }
            if row.lengths.is_empty() {
                break;
            }
            // This screen review presents physical rows as lines, including
            // visual wraps. It does not reconstruct the original byte stream.
            if row_index + 1 < rows && budget > 0 {
                row.push("\n");
                budget -= 1;
            }
            screen.rows.push(row);
            if column < columns || budget == 0 {
                break;
            }
        }
        if screen.rows.len() < rows {
            screen.truncated = true;
        }
        screen.selection = selected.or_else(|| {
            (!block_selected)
                .then(|| caret.map(|point| (point, point)))
                .flatten()
        });
        screen
    }

    pub(super) fn text(&self) -> String {
        self.rows.iter().map(|row| row.text.as_str()).collect()
    }

    pub(super) fn selected_bytes(&self) -> Option<(usize, usize)> {
        let (start, end) = self.selection?;
        let offset = |position: Position| {
            self.rows[..position.row]
                .iter()
                .map(|row| row.text.len())
                .sum::<usize>()
                + position.byte
        };
        Some((offset(start), offset(end)))
    }

    pub(super) fn clear_caret(&mut self) {
        if self.selection.is_some_and(|(start, end)| start == end) {
            self.selection = None;
        }
    }

    pub(super) fn append_text_runs(
        &self,
        root: &mut Node,
        parent: NodeId,
        nodes: &mut Vec<(NodeId, Node)>,
    ) {
        let row_node = |row: usize| NodeId(parent.0 + 1 + row as u64);
        root.set_children((0..self.rows.len()).map(row_node).collect::<Vec<_>>());
        if let Some((start, end)) = self.selection {
            let text_position = |pos: Position| TextPosition {
                node: row_node(pos.row),
                character_index: pos.index,
            };
            root.set_text_selection(TextSelection {
                anchor: text_position(start),
                focus: text_position(end),
            });
        }
        for (index, row) in self.rows.iter().enumerate() {
            nodes.push((row_node(index), row.node()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alacritty_terminal::{
        event::VoidListener,
        index::Side,
        selection::{Selection, SelectionType},
        term::{test::TermSize, Config},
        vte::ansi::Processor,
    };

    #[test]
    fn screen_redacts_hidden_cells_and_maps_wide_combining_selection() {
        let mut term = Term::new(Config::default(), &TermSize::new(12, 3), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, "e\u{301}界\x1b[8msecret\x1b[28m ok".as_bytes());
        let point = |col| Point::new(alacritty_terminal::index::Line(0), Column(col));
        let mut selected = Selection::new(SelectionType::Simple, point(0), Side::Left);
        selected.update(point(2), Side::Right);
        term.selection = Some(selected);

        let screen = Screen::capture(&term, 12, 3, true);
        let text = screen.text();
        assert!(text.starts_with("e\u{301}界       ok"));
        assert!(!text.contains("secret"));
        let (start, end) = screen.selected_bytes().unwrap();
        assert_eq!(&text[start..end], "e\u{301}界");

        let mut nodes = Vec::new();
        let mut root = Node::new(Role::Terminal);
        screen.append_text_runs(&mut root, NodeId(9), &mut nodes);
        assert_eq!(nodes[0].1.character_lengths()[..2], [3, 3]);
        assert!(nodes[0].1.character_widths().is_none());
        assert!(nodes[0].1.bounds().is_none());
        assert_eq!(root.text_selection().unwrap().focus.character_index, 2);
    }

    #[test]
    fn screen_uses_effective_render_colors_and_omits_blank_base_marks() {
        let mut term = Term::new(Config::default(), &TermSize::new(32, 3), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(
            &mut term,
            "\x1b[38;2;8;9;10m\x1b[48;2;8;9;10msecret\x1b[7mMASK\x1b[0m \u{301}visible".as_bytes(),
        );
        let screen = Screen::capture(&term, 32, 3, true);
        let text = screen.text();
        assert!(!text.contains("secret"));
        assert!(!text.contains("MASK"));
        assert!(!text.contains('\u{301}'));
        assert!(text.contains("visible"));

        // The renderer makes selected text visible with its selection palette.
        let point = |col| Point::new(alacritty_terminal::index::Line(0), Column(col));
        let mut selected = Selection::new(SelectionType::Simple, point(0), Side::Left);
        selected.update(point(5), Side::Right);
        term.selection = Some(selected);
        let mut screen = Screen::capture(&term, 32, 3, true);
        let (start, end) = screen.selected_bytes().unwrap();
        assert_eq!(&screen.text()[start..end], "secret");
        screen.clear_caret();
        assert_eq!(screen.selected_bytes(), Some((start, end)));
    }

    #[test]
    fn caret_is_collapsed_on_displayed_screen_and_hidden_caret_is_omitted() {
        let mut term = Term::new(Config::default(), &TermSize::new(12, 3), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"abc");
        let mut screen = Screen::capture(&term, 12, 3, true);
        assert_eq!(screen.selected_bytes(), Some((3, 3)));
        screen.clear_caret();
        assert_eq!(screen.selected_bytes(), None);
        assert!(screen.text().starts_with("abc"));
        parser.advance(&mut term, b"\x1b[?25l");
        assert_eq!(Screen::capture(&term, 12, 3, true).selected_bytes(), None);
    }

    #[test]
    fn screen_review_reads_displayed_history_without_live_caret() {
        let mut term = Term::new(Config::default(), &TermSize::new(12, 3), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(
            &mut term,
            b"old row\r\nolder row\r\nmid row\r\ncurrent\r\nlatest",
        );
        crate::terminal_selection::scroll(&mut term, alacritty_terminal::grid::Scroll::Delta(2));
        let snapshot = Screen::capture(&term, 12, 3, true);
        let text = snapshot.text();
        assert!(text.starts_with("old row"));
        assert!(!text.contains("latest"));
        assert_eq!(snapshot.selected_bytes(), None);
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn disposable_pty_snapshot_exposes_selected_visible_text_only() {
        use crate::Session;
        use portable_pty::CommandBuilder;
        use std::{
            thread,
            time::{Duration, Instant},
        };

        let mut command = CommandBuilder::new("/bin/sh");
        command.args(["-c", r#"printf 'test界 [8mmasked[28m ok'; read ignored"#]);
        let mut session = Session::open_command(command).unwrap();
        let limit = Instant::now() + Duration::from_secs(5);
        while !session.rows().join("").contains(" ok") {
            assert!(
                Instant::now() < limit,
                "disposable PTY did not produce the fixture row"
            );
            session.receive();
            thread::sleep(Duration::from_millis(5));
        }
        let point = |col| Point::new(alacritty_terminal::index::Line(0), Column(col));
        let mut selected = Selection::new(SelectionType::Simple, point(0), Side::Left);
        selected.update(point(5), Side::Right);
        session.term.selection = Some(selected);

        let snapshot = Screen::capture(&session.term, 80, 24, true);
        let (start, end) = snapshot.selected_bytes().unwrap();
        let text = snapshot.text();
        assert_eq!(&text[start..end], "test界");
        assert!(!text.contains("masked"));
    }

    #[test]
    fn oversized_visible_grid_is_bounded_and_never_exposes_unseen_cells() {
        let term = Term::new(Config::default(), &TermSize::new(500, 300), VoidListener);
        let screen = Screen::capture(&term, 500, 300, true);
        assert_eq!(screen.rows.len(), MAX_ROWS);
        assert!(screen.text().len() <= MAX_BYTES);
        assert!(screen.truncated);
        assert!(Screen::capture(&term, 0, 0, true).text().is_empty());
    }
}
