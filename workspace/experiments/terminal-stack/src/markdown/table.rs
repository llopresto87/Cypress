//! Align small GFM tables inside the native text reader.

use super::{Rendered, MAX_RENDER_BYTES};
use pulldown_cmark::Alignment;
use std::{
    ops::Range,
    sync::atomic::{AtomicBool, Ordering},
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

const MAX_COLUMNS: usize = 12;
const MAX_ROWS: usize = 128;
const MAX_WIDTH: usize = 72;
const MAX_TABLE_BYTES: usize = 64 * 1024;
const SEPARATOR: &str = "  |  ";
/// The pixel gap between table columns.
const GAP: f32 = 28.0;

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
        metrics: Option<&Metrics>,
        cancel: &AtomicBool,
    ) -> Result<(), &'static str> {
        if let (Some(columns), Some(metrics)) = (native_columns, metrics) {
            return self.align_proportional(out, columns, metrics, cancel);
        }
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
        self.replace(out, text, styles, cells)
    }

    /// Replace the rendered rows with `text`, carrying links and the focus over
    /// to the moved cells; a table that cannot be carried over stays as it was.
    fn replace(
        self,
        out: &mut Rendered,
        text: String,
        styles: String,
        cells: Vec<(Range<usize>, usize)>,
    ) -> Result<(), &'static str> {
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

    /// The reader's own table look: columns aligned in pixels by the body font's
    /// metrics (spaces approximate the pixel gap), a bold muted header row, and
    /// no ASCII rules; the reader paints thin row separators under the lines
    /// styled `Q` (header) and `R` (body).
    fn align_proportional(
        self,
        out: &mut Rendered,
        columns: usize,
        metrics: &Metrics,
        cancel: &AtomicBool,
    ) -> Result<(), &'static str> {
        let limit = columns as f32 * metrics.mono;
        if columns == 0 || self.rows.is_empty() || out.text.len() - self.start > MAX_TABLE_BYTES {
            return Ok(());
        }
        let mut widths = vec![0.0_f32; self.alignment.len()];
        let mut cell_widths = Vec::with_capacity(self.rows.len());
        for (index, row) in self.rows.iter().enumerate() {
            check_cancel(cancel)?;
            let mut line = Vec::with_capacity(row.len());
            for (width, cell) in widths.iter_mut().zip(row) {
                let text = &out.text[cell.clone()];
                if text.chars().any(char::is_control) {
                    return Ok(());
                }
                let px = metrics.measure(text, &out.styles[cell.clone()], index == 0);
                *width = width.max(px);
                line.push(px);
            }
            cell_widths.push(line);
        }
        let total = widths.iter().sum::<f32>() + GAP * (widths.len() - 1) as f32;
        if total > limit {
            return Ok(());
        }

        let mut text = String::new();
        let mut styles = String::new();
        let mut cells = Vec::new();
        for (index, row) in self.rows.iter().enumerate() {
            check_cancel(cancel)?;
            let base = if index == 0 { 'Q' } else { 'R' };
            let space = metrics.space(index == 0);
            let mut x = 0.0_f32;
            let mut column_start = 0.0_f32;
            for (column, cell) in row.iter().enumerate() {
                let spare = widths[column] - cell_widths[index][column];
                let offset = match self.alignment[column] {
                    Alignment::Right => spare,
                    Alignment::Center => spare / 2.0,
                    _ => 0.0,
                };
                let wanted = column_start + offset;
                let minimum = if column == 0 { 0.0 } else { 1.0 };
                let pad = ((wanted - x) / space).round().max(minimum) as usize;
                push(&mut text, &mut styles, &" ".repeat(pad), base);
                x += pad as f32 * space;
                let body = &out.text[cell.clone()];
                cells.push((cell.clone(), self.start + text.len()));
                text.push_str(body);
                styles.extend(out.styles[cell.clone()].chars().map(|style| match style {
                    'C' => 'C',
                    'G' | 'J' => 'G',
                    'F' => 'F',
                    'E' if index != 0 => 'E',
                    _ => base,
                }));
                x += cell_widths[index][column];
                column_start += widths[column] + GAP;
            }
            push(&mut text, &mut styles, "\n", base);
        }
        self.replace(out, text, styles, cells)
    }
}

/// Pixel widths of the printable ASCII characters in the reader's faces,
/// measured once on the interface thread: rendering runs elsewhere, where FLTK
/// cannot be asked.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Metrics {
    /// Body, bold body and header faces.
    faces: [[f32; 95]; 3],
    /// One glyph of the monospace face (code in a cell).
    pub(crate) mono: f32,
}

impl Metrics {
    pub(crate) fn new(faces: [[f32; 95]; 3], mono: f32) -> Option<Self> {
        let sound = |width: f32| width.is_finite() && width > 0.0;
        (sound(mono) && faces.iter().flatten().all(|width| sound(*width)))
            .then_some(Self { faces, mono })
    }

    fn space(&self, header: bool) -> f32 {
        self.faces[if header { 2 } else { 0 }][0]
    }

    fn measure(&self, text: &str, styles: &str, header: bool) -> f32 {
        let styles = styles.as_bytes();
        text.char_indices()
            .map(|(index, ch)| {
                let style = styles.get(index).copied().unwrap_or(b'A');
                let wide = ch.width().unwrap_or(0) as f32;
                if matches!(style, b'C' | b'H' | b'I' | b'J' | b'K') {
                    return self.mono * wide;
                }
                let face = match (header, style) {
                    (true, _) => 2,
                    (false, b'E') => 1,
                    _ => 0,
                };
                match ch {
                    ' '..='~' => self.faces[face][ch as usize - 32],
                    // Another script falls back to some other font: estimate
                    // from the face's own average advance.
                    _ => self.faces[face]['n' as usize - 32] * wide * 1.1,
                }
            })
            .sum()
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
