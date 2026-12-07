//! Bounded extraction of GFM pipe tables from UTF-8 source.
//!
//! The input starts at the beginning of a document. Output ranges address the
//! original bytes directly, so inline markup and escapes remain available.
//! GFM determines which rows and cells belong to each table. Missing body
//! cells have no authored text, and excess cells are available through the
//! full row source. The extractor reads no files and gives cell text no
//! application-specific meaning.

use pulldown_cmark::{Alignment, Event, Options, Parser, Tag, TagEnd};
use std::{
    io,
    ops::Range,
    sync::atomic::{AtomicBool, Ordering},
};

pub(crate) const MAX_SOURCE_BYTES: usize = 4 * 1024 * 1024;
const MAX_COLUMNS: usize = 64;
const MAX_OUTPUT_CELLS: usize = 65_536;

#[derive(Debug, PartialEq, Eq)]
pub struct Row {
    pub source: Range<usize>,
    /// Original parser-recognized cell ranges. For excess cells in a GFM body
    /// row, the full authored text remains available through the row range.
    pub cells: Vec<Range<usize>>,
}

#[derive(Debug, PartialEq)]
pub struct Table {
    pub source: Range<usize>,
    pub alignments: Vec<Alignment>,
    pub header: Row,
    pub rows: Vec<Row>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Tables {
    pub tables: Vec<Table>,
    /// A scan or output limit prevented extraction of all tables or rows.
    pub incomplete: bool,
}

/// Extract table structure and source ranges for presentation. The scan covers
/// up to 4 MiB ending at a complete line when clipped, skips tables wider than
/// 64 columns, and counts at most 65,536 cells including GFM's implicit
/// padding. Any such omission sets
/// [`Tables::incomplete`]. Cancellation is checked before constructing the
/// parser and between events. The parser's initial pass runs on the bounded
/// input without interruption.
pub fn extract(source: &str, cancelled: &AtomicBool) -> io::Result<Tables> {
    extract_source(source, false, cancelled)
}

/// Extract from a known UTF-8 prefix when bytes after the prefix are unavailable.
/// Only complete lines are scanned and the result is marked incomplete.
pub(crate) fn extract_prefix(source: &str, cancelled: &AtomicBool) -> io::Result<Tables> {
    extract_source(source, true, cancelled)
}

fn extract_source(source: &str, truncated: bool, cancelled: &AtomicBool) -> io::Result<Tables> {
    check_cancelled(cancelled)?;
    let mut result = Tables {
        incomplete: truncated || source.len() > MAX_SOURCE_BYTES,
        ..Tables::default()
    };
    let source = if result.incomplete {
        // Scan only complete lines. Newlines in the original UTF-8 are byte-safe
        // slice boundaries, even when the scan limit lands inside a character.
        let end = source.as_bytes()[..source.len().min(MAX_SOURCE_BYTES)]
            .iter()
            .rposition(|&byte| byte == b'\n')
            .map_or(0, |index| index + 1);
        &source[..end]
    } else {
        source
    };

    let mut events = Parser::new_ext(source, Options::ENABLE_TABLES).into_offset_iter();
    let mut active = None;
    let mut cell_budget = MAX_OUTPUT_CELLS;
    loop {
        check_cancelled(cancelled)?;
        let Some((event, range)) = events.next() else {
            break;
        };
        match event {
            Event::Start(Tag::Table(alignments)) => {
                if alignments.len() > MAX_COLUMNS {
                    result.incomplete = true;
                    continue;
                }
                if alignments.len() > cell_budget {
                    result.incomplete = true;
                    break;
                }
                cell_budget -= alignments.len();
                active = Some(Table {
                    source: range,
                    alignments,
                    header: Row {
                        source: 0..0,
                        cells: Vec::new(),
                    },
                    rows: Vec::new(),
                });
            }
            Event::End(TagEnd::Table) => {
                if let Some(table) = active.take() {
                    result.tables.push(table);
                }
            }
            event => {
                let Some(table) = &mut active else {
                    continue;
                };
                match event {
                    Event::Start(Tag::TableHead) => table.header.source = range,
                    Event::Start(Tag::TableRow) => {
                        if table.alignments.len() > cell_budget {
                            result.incomplete = true;
                            break;
                        }
                        // Charge implicit padding as well as authored cells.
                        // The parser limits padding internally and can stop a
                        // sparse table without emitting an error or warning.
                        cell_budget -= table.alignments.len();
                        table.rows.push(Row {
                            source: range,
                            cells: Vec::new(),
                        });
                    }
                    Event::Start(Tag::TableCell) => {
                        let row = table.rows.last_mut().unwrap_or(&mut table.header);
                        // GFM pads short rows with zero-length cells at the end
                        // of the row. Authored empty interior cells are earlier.
                        if range.start < row.source.end || !range.is_empty() {
                            row.cells.push(range);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    if let Some(table) = active {
        result.tables.push(table);
    }
    check_cancelled(cancelled)?;
    Ok(result)
}

fn check_cancelled(cancelled: &AtomicBool) -> io::Result<()> {
    if cancelled.load(Ordering::Acquire) {
        Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "Markdown table extraction cancelled",
        ))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_escaped_pipes_markup_and_utf8_in_source_ranges() {
        let source = "Préface\r\n\r\n| key | value |\r\n| :--- | ---: |\r\n| **café** | `left\\|right` |\r\n";
        let result = extract(source, &AtomicBool::new(false)).unwrap();
        assert!(!result.incomplete);
        let [table] = result.tables.as_slice() else {
            panic!("expected one table");
        };
        assert_eq!(table.alignments, [Alignment::Left, Alignment::Right]);
        assert_eq!(
            &source[table.source.clone()],
            &source[source.find('|').unwrap()..]
        );
        assert_eq!(&source[table.header.cells[0].clone()], " key ");
        assert_eq!(&source[table.rows[0].cells[0].clone()], " **café** ");
        assert_eq!(&source[table.rows[0].cells[1].clone()], " `left\\|right` ");
    }

    #[test]
    fn recognizes_fences_including_nested_fences_and_ignores_invalid_headers() {
        let source = "````md\n```\n| a | b |\n| --- | --- |\n````\n\n> ~~~\n> x | y\n> - | -\n> ~~~\n\n| a | b |\n| --- |\n\n> | shown |\n> | --- |\n";
        let result = extract(source, &AtomicBool::new(false)).unwrap();
        assert_eq!(result.tables.len(), 1);
        let table = &result.tables[0];
        assert_eq!(&source[table.header.cells[0].clone()], " shown ");
    }

    #[test]
    fn keeps_authored_empty_cells_and_omits_synthesized_cells() {
        let source = "| a | b | c |\n| - | - | - |\n| 1 ||\n| 1 | 2 | 3 | extra |\n";
        let result = extract(source, &AtomicBool::new(false)).unwrap();
        let rows = &result.tables[0].rows;
        assert_eq!(rows[0].cells.len(), 2);
        assert_eq!(&source[rows[0].cells[1].clone()], "");
        assert_eq!(rows[1].cells.len(), 3);
        assert!(source[rows[1].source.clone()].contains("extra"));
    }

    #[test]
    fn reports_incomplete_before_the_parser_can_discard_sparse_rows() {
        let source = format!(
            "|{}\n|{}\n{}",
            " name |".repeat(MAX_COLUMNS),
            " --- |".repeat(MAX_COLUMNS),
            "| sparse |\n".repeat(5000),
        );
        let result = extract(&source, &AtomicBool::new(false)).unwrap();
        assert!(result.incomplete);
        assert_eq!(
            result.tables[0].rows.len(),
            MAX_OUTPUT_CELLS / MAX_COLUMNS - 1
        );
        assert_eq!(result.tables[0].rows.last().unwrap().cells.len(), 1);
    }

    #[test]
    fn known_prefix_keeps_complete_lines_and_original_offsets() {
        let source = "préface\n\n| header |\n| --- |\n| kept |\n| cut";
        let result = extract_prefix(source, &AtomicBool::new(false)).unwrap();
        assert!(result.incomplete);
        let table = &result.tables[0];
        assert_eq!(table.rows.len(), 1);
        assert_eq!(&source[table.rows[0].cells[0].clone()], " kept ");
    }

    #[test]
    fn finds_a_large_table_late_in_the_document() {
        let heading = "| name | detail |\n| - | - |\n";
        let prefix = "ordinary text outside the table\n\n".repeat(80_000);
        let source = format!("{prefix}{heading}{}", "| item | détail |\n".repeat(565));
        assert!(source.len() > 2_500_000);
        let result = extract(&source, &AtomicBool::new(false)).unwrap();
        assert!(!result.incomplete);
        let [table] = result.tables.as_slice() else {
            panic!("expected one table");
        };
        assert_eq!(table.source.start, prefix.len());
        assert_eq!(table.rows.len(), 565);
        assert_eq!(&source[table.rows[564].cells[1].clone()], " détail ");
    }

    #[test]
    fn limits_scanned_bytes_columns_and_output() {
        let heading = "| a |\n| - |\n";
        let large = format!(
            "{heading}\n{}é| b |\n| - |\n",
            "x".repeat(MAX_SOURCE_BYTES - heading.len() - 2)
        );
        let result = extract(&large, &AtomicBool::new(false)).unwrap();
        assert!(result.incomplete);
        assert_eq!(result.tables.len(), 1);

        let wide = format!(
            "|{}\n|{}\n\n{heading}",
            " a |".repeat(MAX_COLUMNS + 1),
            " - |".repeat(MAX_COLUMNS + 1)
        );
        let result = extract(&wide, &AtomicBool::new(false)).unwrap();
        assert!(result.incomplete);
        assert_eq!(result.tables.len(), 1);

        let long = format!("{heading}{}", "| 1 |\n".repeat(MAX_OUTPUT_CELLS));
        let result = extract(&long, &AtomicBool::new(false)).unwrap();
        assert!(result.incomplete);
        assert_eq!(result.tables[0].rows.len(), MAX_OUTPUT_CELLS - 1);
    }

    #[test]
    fn honors_cancellation_for_empty_and_nonempty_documents() {
        let cancelled = AtomicBool::new(true);
        for source in ["", "| a |\n| - |\n"] {
            assert_eq!(
                extract(source, &cancelled).unwrap_err().kind(),
                io::ErrorKind::Interrupted
            );
        }
    }
}
