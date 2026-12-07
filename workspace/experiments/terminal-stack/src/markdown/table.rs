//! Align small GFM tables inside the native text reader.

use super::{Rendered, MAX_RENDER_BYTES};
use pulldown_cmark::Alignment;
use std::{
    ops::Range,
    sync::atomic::{AtomicBool, Ordering},
};
use unicode_width::UnicodeWidthStr;

const MAX_COLUMNS: usize = 12;
const MAX_ROWS: usize = 128;
const MAX_WIDTH: usize = 72;
const MAX_TABLE_BYTES: usize = 64 * 1024;
const SEPARATOR: &str = "  |  ";

pub(super) struct Table {
    start: usize,
    alignment: Vec<Alignment>,
    rows: Vec<Vec<Range<usize>>>,
    row: Vec<Range<usize>>,
    cell_start: Option<usize>,
}

impl Table {
    pub(super) fn new(start: usize, alignment: Vec<Alignment>) -> Option<Self> {
        (1..=MAX_COLUMNS)
            .contains(&alignment.len())
            .then_some(Self {
                start,
                alignment,
                rows: Vec::new(),
                row: Vec::new(),
                cell_start: None,
            })
    }

    pub(super) fn start_cell(&mut self, cell_start: usize) {
        self.cell_start = Some(cell_start);
    }

    pub(super) fn finish_cell(&mut self, end: usize) {
        if let Some(start) = self.cell_start.take() {
            if self.row.len() < self.alignment.len() {
                self.row.push(start..end);
            }
        }
    }

    pub(super) fn finish_row(&mut self) -> bool {
        if self.rows.len() == MAX_ROWS || self.row.len() != self.alignment.len() {
            return false;
        }
        self.rows.push(std::mem::take(&mut self.row));
        true
    }

    pub(super) fn align(
        self,
        out: &mut Rendered,
        native_columns: Option<usize>,
        cancel: &AtomicBool,
    ) -> Result<(), &'static str> {
        let width_limit = native_columns.map_or(MAX_WIDTH, |columns| columns.min(MAX_WIDTH));
        if width_limit == 0 || self.rows.is_empty() || out.text.len() - self.start > MAX_TABLE_BYTES
        {
            return Ok(());
        }
        let mut widths = vec![1; self.alignment.len()];
        for row in &self.rows {
            check_cancel(cancel)?;
            for (width, cell) in widths.iter_mut().zip(row) {
                let text = &out.text[cell.clone()];
                // Native Courier is fixed-pitch for ASCII. FLTK can choose a
                // different fallback font for other characters, whose advance
                // need not match Unicode display columns.
                if (native_columns.is_some() && !text.is_ascii())
                    || text.chars().any(char::is_control)
                {
                    return Ok(());
                }
                *width = (*width).max(text.width());
            }
        }
        let width = widths.iter().sum::<usize>() + SEPARATOR.len() * (widths.len() - 1);
        if width > width_limit {
            return Ok(());
        }

        let mut text = String::new();
        let mut styles = String::new();
        let mut cells = Vec::new();
        for (index, row) in self.rows.iter().enumerate() {
            check_cancel(cancel)?;
            for (column, cell) in row.iter().enumerate() {
                if column != 0 {
                    push(&mut text, &mut styles, SEPARATOR, 'H');
                }
                let body = &out.text[cell.clone()];
                let spare = widths[column] - body.width();
                let left = match self.alignment[column] {
                    Alignment::Right => spare,
                    Alignment::Center => spare / 2,
                    _ => 0,
                };
                push(&mut text, &mut styles, &" ".repeat(left), 'H');
                cells.push((cell.clone(), self.start + text.len()));
                text.push_str(body);
                styles.extend(out.styles[cell.clone()].chars().map(|style| match style {
                    'C' => 'C',
                    'G' => 'J',
                    'F' => 'K',
                    'E' => 'I',
                    _ if index == 0 => 'I',
                    _ => 'H',
                }));
                if column + 1 < self.alignment.len() {
                    push(&mut text, &mut styles, &" ".repeat(spare - left), 'H');
                }
            }
            push(&mut text, &mut styles, "\n", 'H');
            if index == 0 {
                for (column, width) in widths.iter().enumerate() {
                    if column != 0 {
                        push(&mut text, &mut styles, "--+--", 'H');
                    }
                    push(&mut text, &mut styles, &"-".repeat(*width), 'H');
                }
                push(&mut text, &mut styles, "\n", 'H');
            }
        }
        if self.start + text.len() > MAX_RENDER_BYTES {
            return Ok(());
        }

        let rebase = |offset: usize| {
            let index = cells.partition_point(|(range, _)| range.end < offset);
            let (range, start) = cells.get(index)?;
            (range.start <= offset).then(|| start + offset - range.start)
        };
        let first = out
            .links
            .partition_point(|link| link.range.start < self.start);
        let updates: Option<Vec<_>> = out.links[first..]
            .iter()
            .map(|link| Some(rebase(link.range.start)?..rebase(link.range.end)?))
            .collect();
        let Some(updates) = updates else {
            return Ok(());
        };
        if let Some(focus) = out.focus.filter(|focus| *focus as usize >= self.start) {
            let Some(rebased) = rebase(focus as usize) else {
                return Ok(());
            };
            out.focus = Some(rebased as i32);
        }
        for (link, range) in out.links[first..].iter_mut().zip(updates) {
            link.range = range;
        }
        out.text.truncate(self.start);
        out.text.push_str(&text);
        out.styles.truncate(self.start);
        out.styles.push_str(&styles);
        Ok(())
    }
}

fn push(text: &mut String, styles: &mut String, value: &str, style: char) {
    text.push_str(value);
    styles.extend(std::iter::repeat_n(style, value.len()));
}

fn check_cancel(cancel: &AtomicBool) -> Result<(), &'static str> {
    if cancel.load(Ordering::Acquire) {
        Err("Rendering cancelled")
    } else {
        Ok(())
    }
}
