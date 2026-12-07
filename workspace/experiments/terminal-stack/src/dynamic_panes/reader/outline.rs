/// Rows per page before the reader sizes the page from its height.
pub(super) const PAGE_SIZE: usize = 8;
pub(super) const FILTER_BYTES: usize = 192;

pub(super) fn bounded_filter(query: &str) -> &str {
    &query[..query.floor_char_boundary(FILTER_BYTES.min(query.len()))]
}

pub(super) use crate::authored_outline::{Entry, Kind};

#[derive(Clone, Copy, Default)]
pub(super) enum Scope {
    #[default]
    All,
    Headings,
    Tables,
}

impl Scope {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::All => "All entries",
            Self::Headings => "Headings",
            Self::Tables => "Tables",
        }
    }

    pub(super) fn next(self) -> Self {
        match self {
            Self::All => Self::Headings,
            Self::Headings => Self::Tables,
            Self::Tables => Self::All,
        }
    }

    fn accepts(self, kind: Kind) -> bool {
        matches!(
            (self, kind),
            (Self::All, _) | (Self::Headings, Kind::Heading) | (Self::Tables, Kind::Table)
        )
    }
}

pub(super) struct View {
    pub(super) entries: Vec<Entry>,
    pub(super) selected: usize,
    pub(super) incomplete: bool,
    pub(super) scope: Scope,
    /// Rows a page holds: the reader fits it to the panel's height.
    pub(super) page_size: usize,
    rows: Vec<usize>,
}

impl View {
    pub(super) fn new(entries: Vec<Entry>, incomplete: bool) -> Self {
        let rows = (0..entries.len()).collect();
        Self {
            entries,
            selected: 0,
            incomplete,
            scope: Scope::All,
            page_size: PAGE_SIZE,
            rows,
        }
    }

    pub(super) fn filter(&mut self, query: &str) {
        let query = bounded_filter(query).trim().to_lowercase();
        self.rows = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| {
                (self.scope.accepts(entry.kind)
                    && (query.is_empty()
                        || entry
                            .filter_text
                            .as_deref()
                            .unwrap_or(&entry.label)
                            .to_lowercase()
                            .contains(&query)))
                .then_some(index)
            })
            .collect();
        self.selected = 0;
    }

    pub(super) fn len(&self) -> usize {
        self.rows.len()
    }

    pub(super) fn entry(&self, row: usize) -> Option<&Entry> {
        self.entries.get(*self.rows.get(row)?)
    }

    pub(super) fn page(&self) -> usize {
        self.selected / self.page_size.max(1)
    }

    pub(super) fn range(&self) -> std::ops::Range<usize> {
        let size = self.page_size.max(1);
        let start = self.page() * size;
        start..(start + size).min(self.len())
    }

    pub(super) fn move_by(&mut self, amount: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(amount)
            .min(self.len().saturating_sub(1));
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn row_at(&self, byte: usize) -> Option<usize> {
        let text = self.text();
        let before = text.as_bytes().get(..byte)?;
        let row = self.range().start + before.iter().filter(|value| **value == b'\n').count();
        self.range().contains(&row).then_some(row)
    }

    /// The page's rows, one per line, indented by heading level. The selected
    /// row is marked by the display's selection fill (`selected_span`), not by a
    /// glyph.
    pub(super) fn text(&self) -> String {
        use std::fmt::Write as _;
        let mut text = String::new();
        for index in self.range() {
            let row = self.entry(index).expect("visible outline row");
            let indent = " ".repeat(usize::from(row.level.saturating_sub(1)) * 2);
            let _ = writeln!(text, "  {indent}{}", row.label);
        }
        text
    }

    /// The byte span of the selected row's line within `text()` (without its
    /// newline), when the selected row is on the page.
    pub(super) fn selected_span(&self) -> Option<(usize, usize)> {
        let range = self.range();
        if !range.contains(&self.selected) {
            return None;
        }
        let text = self.text();
        let mut start = 0;
        for (offset, line) in text.split_inclusive('\n').enumerate() {
            let length = line.trim_end_matches('\n').len();
            if range.start + offset == self.selected {
                return Some((start, start + length));
            }
            start += line.len();
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_selected_row_is_a_span_of_the_page_text_and_pages_follow_their_size() {
        let entry = |label: &str, byte| Entry {
            kind: Kind::Heading,
            label: label.into(),
            level: 1,
            byte,
            filter_text: None,
        };
        let mut view = View::new((0..7).map(|n| entry(&format!("Row {n}"), n)).collect(), false);
        view.page_size = 3;
        view.selected = 4;
        assert_eq!(view.range(), 3..6);
        let text = view.text();
        let (start, end) = view.selected_span().unwrap();
        assert_eq!(&text[start..end], "  Row 4");
        view.selected = 6;
        assert_eq!(view.range(), 6..7);
    }

    #[test]
    fn oversized_outline_query_trims_to_a_utf8_boundary() {
        let input = format!("{}🔍", "x".repeat(FILTER_BYTES - 1));
        assert_eq!(bounded_filter(&input), "x".repeat(FILTER_BYTES - 1));
    }

    #[test]
    fn filtered_rows_keep_their_source_offsets_and_empty_navigation_is_safe() {
        let mut view = View::new(
            vec![
                Entry {
                    kind: Kind::Heading,
                    label: "Verification".into(),
                    level: 2,
                    byte: 11,
                    filter_text: None,
                },
                Entry {
                    kind: Kind::Table,
                    label: "Table row · Increment 2".into(),
                    level: 3,
                    byte: 180,
                    filter_text: Some("Table row · Increment 2 · Additional evidence".into()),
                },
            ],
            true,
        );
        view.filter("additional EVIDENCE");
        assert_eq!(view.entry(0).unwrap().byte, 180);
        view.scope = Scope::Tables;
        view.filter("");
        assert_eq!(view.entry(0).unwrap().byte, 180);
        assert!(view.entry(1).is_none());
        view.scope = Scope::Headings;
        view.filter("increment");
        view.move_by(1);
        assert!(view.range().is_empty());
        assert!(view.entry(0).is_none());
    }
}
