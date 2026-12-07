use crate::authored_outline::{Entry, Kind, Outline};
use pulldown_cmark::{Event, Tag, TagEnd};

const MAX_ENTRIES: usize = 2048;
const LABEL_BYTES: usize = 180;
const FILTER_TEXT_BYTES: usize = 1024;

#[derive(Default)]
pub(super) struct Builder {
    row: Option<Entry>,
    clipped_filter: bool,
    cell: bool,
}

impl Builder {
    pub(super) fn observe(&mut self, outline: &mut Outline, event: &Event<'_>, byte: usize) {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                self.start(outline, Kind::Heading, *level as u8, byte, "")
            }
            Event::Start(Tag::TableHead) => {
                self.start(outline, Kind::Table, 3, byte, "Table columns · ")
            }
            Event::Start(Tag::TableRow) => {
                self.start(outline, Kind::Table, 3, byte, "Table row · ")
            }
            Event::Start(Tag::TableCell) => {
                if self.cell {
                    self.append(" · ");
                }
                self.cell = true;
            }
            Event::Text(text) | Event::Code(text) => self.append(text),
            Event::SoftBreak | Event::HardBreak => self.append(" "),
            Event::End(TagEnd::Heading(_) | TagEnd::TableHead | TagEnd::TableRow) => {
                if let Some(mut row) = self.row.take() {
                    let end = row.label.trim_end().len();
                    row.label.truncate(end);
                    if !row.label.is_empty() {
                        if row.label.len() > LABEL_BYTES {
                            let end = row.label.floor_char_boundary(LABEL_BYTES - '…'.len_utf8());
                            let clipped = format!("{}…", row.label[..end].trim_end());
                            row.filter_text = Some(std::mem::replace(&mut row.label, clipped));
                        }
                        outline.incomplete |= self.clipped_filter;
                        outline.entries.push(row);
                    }
                }
            }
            _ => {}
        }
    }

    fn start(&mut self, outline: &mut Outline, kind: Kind, level: u8, byte: usize, prefix: &str) {
        if outline.entries.len() >= MAX_ENTRIES {
            outline.incomplete = true;
            outline.entries_clipped = true;
            return;
        }
        self.row = Some(Entry {
            kind,
            label: prefix.to_owned(),
            filter_text: None,
            level,
            byte,
        });
        self.clipped_filter = false;
        self.cell = false;
    }

    fn append(&mut self, text: &str) {
        let Some(row) = &mut self.row else { return };
        if self.clipped_filter {
            return;
        }
        for character in text.chars() {
            if row.label.len() + character.len_utf8() > FILTER_TEXT_BYTES {
                self.clipped_filter = true;
                break;
            }
            row.label.push(if character.is_control() {
                ' '
            } else {
                character
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FILTER_TEXT_BYTES, LABEL_BYTES};
    use crate::markdown;
    use std::{path::Path, sync::atomic::AtomicBool};

    #[test]
    fn clipped_labels_keep_a_larger_bounded_search_prefix() {
        let marker = "FINDABLE CONTRACT";
        let source = format!(
            "## {}{marker}{}BEYOND SEARCH LIMIT\n",
            "é".repeat(LABEL_BYTES),
            "x".repeat(FILTER_TEXT_BYTES)
        );
        let snapshot = markdown::render_native(
            &source,
            None,
            Some(Path::new("docs/graph/specs/SPEC-0001.md")),
            90,
            &AtomicBool::new(false),
        )
        .unwrap();
        let row = &snapshot.outline.entries[0];
        let search = row.filter_text.as_deref().unwrap();
        assert!(row.label.ends_with('…') && row.label.len() <= LABEL_BYTES);
        assert!(search.contains(marker) && !search.contains("BEYOND SEARCH LIMIT"));
        assert!(search.len() <= FILTER_TEXT_BYTES && snapshot.outline.incomplete);
    }

    #[test]
    fn outlines_authored_headings_and_table_rows_in_source_order() {
        let source = "# Same\n\n~~~md\n# Fenced example\n~~~\n\n## Same\n\n| Ref | Authored text |\n| --- | --- |\n| 23 | \x60waiting\x60 |\n";
        let snapshot = markdown::render_native(
            source,
            None,
            Some(Path::new("docs/graph/plans/sample.md")),
            90,
            &AtomicBool::new(false),
        )
        .unwrap();
        let rows = &snapshot.outline.entries;
        assert_eq!(
            rows.iter()
                .map(|row| row.label.as_str())
                .collect::<Vec<_>>(),
            [
                "Same",
                "Same",
                "Table columns · Ref · Authored text",
                "Table row · 23 · waiting"
            ]
        );
        assert_eq!(
            rows.iter()
                .map(|row| source[row.byte..].lines().next().unwrap())
                .collect::<Vec<_>>(),
            [
                "# Same",
                "## Same",
                "| Ref | Authored text |",
                "| 23 | \x60waiting\x60 |"
            ]
        );
    }
}
