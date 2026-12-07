//! Navigation for authored acceptance items and test design, without evaluation.

use super::{
    catalog::{CatalogView, Row},
    record_metadata::Record,
    source_prefix,
};
use crate::plant::{CatalogEntry, Plant};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::{io, sync::atomic::AtomicBool};

const SCAN_BYTES: usize = 4 * 1024 * 1024;
const ENTRY_LIMIT: usize = 1024;
const PREVIEW_BYTES: usize = 480;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SpecSection {
    Acceptance,
    TestDesign,
}

pub(super) fn is_test_design_heading(title: &str) -> bool {
    ["10. Test design", "10. Test mapping"]
        .iter()
        .any(|expected| title.eq_ignore_ascii_case(expected))
}

impl SpecSection {
    fn from_heading(title: &str) -> Option<Self> {
        if title.eq_ignore_ascii_case("9. Acceptance criteria") {
            Some(Self::Acceptance)
        } else if is_test_design_heading(title) {
            Some(Self::TestDesign)
        } else {
            None
        }
    }
}

enum Item<'a> {
    Section(&'a str),
    Acceptance(&'a str),
    TableHeader,
    TableRow,
}

struct Entry<'a> {
    offset: usize,
    item: Item<'a>,
    raw: &'a str,
}

fn first_line(raw: &str) -> &str {
    raw.split(['\r', '\n']).next().unwrap_or_default()
}

fn acceptance_id(raw: &str) -> Option<&str> {
    let line = first_line(raw)
        .trim_start()
        .strip_prefix(['-', '+', '*'])?
        .trim_start();
    let item = ["[ ]", "[x]", "[X]"]
        .into_iter()
        .find_map(|marker| line.strip_prefix(marker))
        .unwrap_or(line)
        .trim_start();
    let digits = item.strip_prefix("AC-")?;
    let count = digits.bytes().take_while(u8::is_ascii_digit).count();
    ((1..=8).contains(&count)
        && (digits[count..].is_empty() || digits[count..].starts_with([':', ' ', '\t', '('])))
    .then_some(&item[..3 + count])
}

fn project<'a>(text: &'a str, cancel: &AtomicBool) -> io::Result<(Vec<Entry<'a>>, bool)> {
    source_prefix::active(cancel)?;
    let Some(body) = source_prefix::markdown_body(text) else {
        return Ok((Vec::new(), true));
    };
    let base = text.len() - body.len();
    let mut section = None;
    let mut in_top_level_table = false;
    let mut depth = 0;
    let mut entries = Vec::new();
    for (event, span) in Parser::new_ext(body, Options::ENABLE_TABLES).into_offset_iter() {
        source_prefix::active(cancel)?;
        let offset = base + span.start;
        let raw = &body[span];
        let item = match event {
            Event::Start(tag) => {
                let item = match tag {
                    Tag::Heading { level, .. } if depth == 0 && level <= HeadingLevel::H2 => {
                        let title = (level == HeadingLevel::H2)
                            .then(|| source_prefix::atx_heading(raw, "##"))
                            .flatten();
                        section = title.and_then(SpecSection::from_heading);
                        title.filter(|_| section.is_some()).map(Item::Section)
                    }
                    Tag::Heading {
                        level: HeadingLevel::H3,
                        ..
                    } if depth == 0 && section == Some(SpecSection::TestDesign) => {
                        source_prefix::atx_heading(raw, "###").map(Item::Section)
                    }
                    Tag::Item if depth == 1 && section == Some(SpecSection::Acceptance) => {
                        acceptance_id(raw).map(Item::Acceptance)
                    }
                    Tag::Table(_) if depth == 0 && section == Some(SpecSection::TestDesign) => {
                        in_top_level_table = true;
                        None
                    }
                    Tag::TableHead if depth == 1 && in_top_level_table => Some(Item::TableHeader),
                    Tag::TableRow if depth == 1 && in_top_level_table => Some(Item::TableRow),
                    _ => None,
                };
                depth += 1;
                item
            }
            Event::End(tag) => {
                depth -= 1;
                if depth == 0 && tag == TagEnd::Table {
                    in_top_level_table = false;
                }
                None
            }
            _ => None,
        };
        if let Some(item) = item {
            if entries.len() == ENTRY_LIMIT {
                return Ok((entries, true));
            }
            entries.push(Entry { offset, item, raw });
        }
    }
    Ok((entries, false))
}

fn preview(raw: &str) -> String {
    let raw = first_line(raw);
    let end = raw.floor_char_boundary((PREVIEW_BYTES - '…'.len_utf8()).min(raw.len()));
    let mut text: String = raw[..end]
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    if end < raw.len() {
        text.push('…');
    }
    text
}

pub(super) fn load(plant: &Plant, record: &Record, cancel: &AtomicBool) -> io::Result<CatalogView> {
    let (path, version) = record;
    let entry = CatalogEntry {
        path: path.clone(),
        version: *version,
    };
    plant.validate_single_link_document_version(path, *version)?;
    let (text, truncated) = source_prefix::read(plant, &entry, SCAN_BYTES, cancel)?;
    let (entries, limited) = project(&text, cancel)?;
    plant.validate_single_link_document_version(path, *version)?;
    source_prefix::active(cancel)?;
    let mut rows = vec![Row::graph(
        path.clone(),
        "Open specification source".into(),
        Some(*version),
    )];
    for entry in entries {
        source_prefix::active(cancel)?;
        let authored = preview(entry.raw);
        let (caption, tooltip) = match entry.item {
            Item::Section(title) => (preview(title), authored),
            Item::Acceptance(id) => (
                format!("Acceptance criterion · {id}"),
                format!("First line only · See source\n{authored}"),
            ),
            Item::TableHeader => ("Test design table header".into(), authored),
            Item::TableRow => (format!("Test design row · {authored}"), authored),
        };
        let mut row = Row::graph(
            path.clone(),
            format!("{caption} · Byte {}", entry.offset),
            Some(*version),
        );
        row.offset = Some(entry.offset as u64);
        row.record_metadata = Some(tooltip);
        rows.push(row);
    }
    Ok(CatalogView::ready(rows, limited || truncated))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    const TABLE: &str = concat!(
        "| Risk | Test | Covers | Status |\r\n",
        "| --- | --- | --- | --- |\r\n",
        "| Étendue | authored.test | FIXTURE | recorded text |\r\n",
    );

    #[test]
    fn criteria_list_only_authored_entries_in_supported_sections() {
        let quoted = TABLE
            .lines()
            .map(|line| format!("> {line}\r\n"))
            .collect::<String>();
        let text = format!(
            "---\r\nnotes: |\r\n  ## 9. Acceptance criteria\r\n  - [x] AC-9: fake\r\n---\r\n\
             # Specification\r\n\r\n- [ ] AC-20: outside\r\n\r\n## 9. Acceptance criteria\r\n\r\n\
             - [x] AC-1: first authored wording\r\n  second line remains in source\r\n\
             - [ ] AC-1 (scope): repeated authored criterion\r\n- [ ] AC-2suffix: skip\r\n\r\n\
             > - [x] AC-3: quoted\r\n\r\n## 10. Test mapping\r\n\r\n### Existing suite\r\n\r\n\
             {quoted}\r\n{TABLE}\r\n## 11. Other\r\n\r\n{TABLE}",
        );
        let cancel = AtomicBool::new(false);
        let (entries, incomplete) = project(&text, &cancel).unwrap();
        assert!(!incomplete);
        assert_eq!(entries.len(), 7);
        assert!(matches!(
            entries[0].item,
            Item::Section("9. Acceptance criteria")
        ));
        assert!(matches!(entries[1].item, Item::Acceptance("AC-1")));
        assert!(matches!(entries[2].item, Item::Acceptance("AC-1")));
        assert!(text[entries[1].offset..].starts_with("- [x] AC-1"));
        assert!(text[entries[2].offset..].starts_with("- [ ] AC-1"));
        assert!(matches!(entries[3].item, Item::Section("10. Test mapping")));
        assert!(matches!(entries[4].item, Item::Section("Existing suite")));
        assert!(matches!(entries[5].item, Item::TableHeader));
        assert!(matches!(entries[6].item, Item::TableRow));
        assert!(text[entries[6].offset..].starts_with("| Étendue"));
    }

    #[test]
    fn criteria_limits_entries_and_respects_cancellation() {
        let source = format!(
            "## 9. Acceptance criteria\n\n{}",
            "- [ ] AC-1: same wording\n".repeat(ENTRY_LIMIT + 1),
        );
        assert!(
            matches!(project(&source, &AtomicBool::new(false)), Ok((entries, true)) if entries.len() == ENTRY_LIMIT)
        );
        assert!(
            matches!(project(&source, &AtomicBool::new(true)), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
    }

    #[test]
    fn criteria_previews_preserve_authored_markers_and_exact_versioned_source() {
        let root =
            std::env::temp_dir().join(format!("cypress-spec-criteria-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/specs/SPEC-0001.md");
        fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
        let source = format!(
            "## 9. Acceptance criteria\r\n\r\n- [x] AC-7: Échantillon\r\n  continued wording\r\n\r\n## 10. Test design\r\n\r\n{TABLE}",
        );
        fs::write(root.join(path), &source).unwrap();
        let plant = Plant::open(&root).unwrap();
        let version = plant.single_link_document_version(path).unwrap();
        let record = (path.to_owned(), version);
        let cancel = AtomicBool::new(false);
        let view = load(&plant, &record, &cancel).unwrap();
        let rows = view.visible();
        assert_eq!(rows.len(), 6);
        let criterion = &rows[2];
        assert_eq!(criterion.offset, Some(source.find("- [x]").unwrap() as u64));
        assert_eq!(
            criterion.record_metadata.as_deref(),
            Some("First line only · See source\n- [x] AC-7: Échantillon"),
        );
        let opened = plant
            .read_segment(path, criterion.offset.unwrap(), None, criterion.version)
            .unwrap();
        assert!(opened
            .text
            .starts_with("- [x] AC-7: Échantillon\r\n  continued wording"));
        let test_design_row = &rows[5];
        assert_eq!(
            test_design_row.offset,
            Some(source.find("| Étendue").unwrap() as u64)
        );
        fs::write(root.join(path), "# Replaced\n").unwrap();
        assert!(load(&plant, &record, &cancel).is_err());
        assert!(plant
            .read_segment(
                path,
                test_design_row.offset.unwrap(),
                None,
                test_design_row.version
            )
            .is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
