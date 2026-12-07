//! Literal risks and questions in the default plan.

use super::{
    catalog::{CatalogView, Row},
    record_metadata::Record,
    source_prefix,
};
use crate::{
    markdown_tables,
    plant::{CatalogEntry, Plant},
};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag};
use std::{collections::BTreeSet, io, path::Path, sync::atomic::AtomicBool};

const PLAN_PATH: &str = "docs/graph/plans/grill.md";
const SCAN_BYTES: usize = 4 * 1024 * 1024;
const ENTRY_LIMIT: usize = 1024;
const FIELD_BYTES: usize = 384;
const TOOLTIP_BYTES: usize = 4096;

#[derive(Clone, Copy)]
enum Kind {
    Risk,
    Question,
}

impl Kind {
    fn from_heading(title: &str) -> Option<Self> {
        if title.eq_ignore_ascii_case("11. Risks and Mitigations") {
            Some(Self::Risk)
        } else if ["12. Open Questions", "12. Open Questions (owner)"]
            .iter()
            .any(|expected| title.eq_ignore_ascii_case(expected))
        {
            Some(Self::Question)
        } else {
            None
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Risk => "Risk",
            Self::Question => "Question",
        }
    }
}

struct Entry {
    offset: usize,
    caption: String,
    tooltip: Option<String>,
}

fn preview(raw: &str) -> String {
    let raw = raw.trim();
    let end = raw.floor_char_boundary((FIELD_BYTES - '…'.len_utf8()).min(raw.len()));
    let mut text: String = raw[..end]
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    if end < raw.len() {
        text.push('…');
    }
    text
}

fn table_source(entries: &mut Vec<Entry>, offset: usize, kind: Kind) {
    if entries.len() < ENTRY_LIMIT {
        entries.push(Entry {
            offset,
            caption: format!("{} table · See source", kind.key()),
            tooltip: None,
        });
    }
}

fn add_table(
    raw: &str,
    offset: usize,
    kind: Kind,
    entries: &mut Vec<Entry>,
    cancel: &AtomicBool,
) -> io::Result<bool> {
    let parsed = markdown_tables::extract(raw, cancel)?;
    let [table] = parsed.tables.as_slice() else {
        table_source(entries, offset, kind);
        return Ok(true);
    };
    if parsed.incomplete {
        table_source(entries, offset, kind);
        return Ok(true);
    }
    let headers: Vec<_> = table
        .header
        .cells
        .iter()
        .map(|span| raw[span.clone()].trim())
        .collect();
    let mut seen = BTreeSet::new();
    if headers
        .iter()
        .any(|header| header.is_empty() || !seen.insert(header.to_lowercase()))
    {
        table_source(entries, offset, kind);
        return Ok(true);
    }
    let Some(column) = headers
        .iter()
        .position(|header| header.eq_ignore_ascii_case(kind.key()))
    else {
        table_source(entries, offset, kind);
        return Ok(true);
    };
    let mut incomplete = false;
    for row in &table.rows {
        source_prefix::active(cancel)?;
        if entries.len() == ENTRY_LIMIT {
            return Ok(true);
        }
        let value = |index: usize| row.cells.get(index).map(|span| raw[span.clone()].trim());
        let Some(primary) = value(column).filter(|text| !text.is_empty()) else {
            incomplete = true;
            entries.push(Entry {
                offset: offset + row.source.start,
                caption: format!("{} row · Missing text · See source", kind.key()),
                tooltip: None,
            });
            continue;
        };
        let display = preview(primary);
        let mut tooltip = String::new();
        incomplete |= row.cells.len() < headers.len();
        for (index, header) in headers.iter().enumerate() {
            let shown = match value(index) {
                Some("") => "Empty authored cell".into(),
                Some(text) => preview(text),
                None => "Cell omitted · See source".into(),
            };
            let field = format!("{} · {shown}\n", preview(header));
            const MORE: &str = "Additional cells in source";
            if tooltip.len() + field.len() > TOOLTIP_BYTES - MORE.len() {
                tooltip.push_str(MORE);
                break;
            }
            tooltip.push_str(&field);
        }
        entries.push(Entry {
            offset: offset + row.source.start,
            caption: format!("{} · {display}", kind.key()),
            tooltip: Some(tooltip.trim_end().to_owned()),
        });
    }
    Ok(incomplete)
}

fn project(text: &str, cancel: &AtomicBool) -> io::Result<(Vec<Entry>, bool)> {
    source_prefix::active(cancel)?;
    let Some(body) = source_prefix::markdown_body(text) else {
        return Ok((Vec::new(), true));
    };
    let base = text.len() - body.len();
    let mut kind = None;
    let mut depth = 0;
    let mut entries = Vec::new();
    let mut incomplete = false;
    for (event, span) in Parser::new_ext(body, Options::ENABLE_TABLES).into_offset_iter() {
        source_prefix::active(cancel)?;
        match event {
            Event::Start(tag) => {
                match tag {
                    Tag::Heading { level, .. } if depth == 0 && level <= HeadingLevel::H2 => {
                        let raw = &body[span.clone()];
                        let title = (level == HeadingLevel::H2)
                            .then(|| source_prefix::atx_heading(raw, "##"))
                            .flatten();
                        kind = title.and_then(Kind::from_heading);
                        if let Some(title) = title.filter(|_| kind.is_some()) {
                            if entries.len() == ENTRY_LIMIT {
                                return Ok((entries, true));
                            }
                            entries.push(Entry {
                                offset: base + span.start,
                                caption: title.into(),
                                tooltip: None,
                            });
                        }
                    }
                    Tag::Table(_) if depth == 0 && kind.is_some() => {
                        let offset = base + span.start;
                        if let Some(kind) = kind {
                            incomplete |=
                                add_table(&body[span], offset, kind, &mut entries, cancel)?;
                        }
                    }
                    _ => {}
                }
                depth += 1;
            }
            Event::End(_) => depth -= 1,
            _ => {}
        }
    }
    Ok((entries, incomplete))
}

pub(super) fn load(plant: &Plant, record: &Record, cancel: &AtomicBool) -> io::Result<CatalogView> {
    let (path, version) = record;
    if path != Path::new(PLAN_PATH) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Not the default plan file",
        ));
    }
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
        "Open plan source".into(),
        Some(*version),
    )];
    for entry in entries {
        source_prefix::active(cancel)?;
        let caption = format!("{} · Byte {}", entry.caption, entry.offset);
        let mut row = Row::graph(path.clone(), caption, Some(*version));
        row.offset = Some(entry.offset as u64);
        row.record_metadata = entry.tooltip;
        rows.push(row);
    }
    Ok(CatalogView::ready(rows, limited || truncated))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const RISKS: &str = concat!(
        "| Risk | Probability | Impact | Mitigation | Verification |\r\n",
        "| --- | --- | --- | --- | --- |\r\n",
        "| Régression | medium | high | authored step | ./check recorded |\r\n",
    );
    const QUESTIONS: &str = concat!(
        "| Question | Why it matters | Current assumption | How to resolve | Owner |\r\n",
        "| --- | --- | --- | --- | --- |\r\n",
        "| ~~Fixture question~~ | authored consequence | provisional | written note | fixture |\r\n",
    );

    #[test]
    fn risks_and_questions_use_authored_named_sections_and_literal_cells() {
        let quoted = QUESTIONS
            .lines()
            .map(|line| format!("> {line}\r\n"))
            .collect::<String>();
        let text = format!(
            "---\r\nnotes: |\r\n  ## 11. Risks and Mitigations\r\n---\r\n# Plan\r\n\r\n## 10. Other\r\n\r\n{RISKS}\r\n## 11. Risks and Mitigations\r\n\r\n{RISKS}\r\n## 12. Open Questions (owner)\r\n\r\n{quoted}\r\n{QUESTIONS}\r\n## 13. Other\r\n\r\n{QUESTIONS}",
        );
        let (entries, incomplete) = project(&text, &AtomicBool::new(false)).unwrap();
        assert!(!incomplete);
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[0].caption, "11. Risks and Mitigations");
        assert_eq!(entries[1].caption, "Risk · Régression");
        let risk = entries[1].tooltip.as_deref().unwrap();
        assert!(risk.contains("Probability · medium\nImpact · high"));
        assert!(risk.contains("Verification · ./check recorded"));
        assert!(text[entries[1].offset..].starts_with("| Régression"));
        assert_eq!(entries[2].caption, "12. Open Questions (owner)");
        assert_eq!(entries[3].caption, "Question · ~~Fixture question~~");
        let question = entries[3].tooltip.as_deref().unwrap();
        assert!(question.contains("Current assumption · provisional"));
        assert!(text[entries[3].offset..].starts_with("| ~~Fixture question~~"));
    }

    #[test]
    fn risks_and_questions_preserve_unsupported_table_source_and_bound_rows() {
        let cancel = AtomicBool::new(false);
        let invalid =
            "## 11. Risks and Mitigations\n\n| Risk | risk |\n| --- | --- |\n| one | two |\n";
        let (entries, incomplete) = project(invalid, &cancel).unwrap();
        assert!(incomplete);
        assert_eq!(entries[1].caption, "Risk table · See source");
        assert_eq!(entries[1].offset, invalid.find("| Risk").unwrap());
        let many = format!(
            "## 12. Open Questions\n\n| Question | Owner |\n| --- | --- |\n{}",
            "| repeated | owner |\n".repeat(ENTRY_LIMIT + 1)
        );
        assert!(
            matches!(project(&many, &cancel), Ok((entries, true)) if entries.len() == ENTRY_LIMIT)
        );
        assert!(
            matches!(project(invalid, &AtomicBool::new(true)), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
    }

    #[test]
    fn risks_and_questions_reject_duplicate_headers_and_distinguish_omitted_cells() {
        let cancel = AtomicBool::new(false);
        let duplicate = concat!(
            "## 11. Risks and Mitigations\n\n",
            "| Risk | Owner | OWNER |\n| --- | --- | --- |\n| entry | one | two |\n",
        );
        let (entries, incomplete) = project(duplicate, &cancel).unwrap();
        assert!(incomplete);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1].caption, "Risk table · See source");
        assert_eq!(entries[1].offset, duplicate.find("| Risk").unwrap());

        let mixed = concat!(
            "## 12. Open Questions\n\n",
            "| Owner | Question | Pinned by |\n| --- | --- | --- |\n",
            "| empty primary |   | authored reference |\n",
            "| omitted primary |\n",
            "| named | Authored question |  |\n",
            "| named | Another authored question |\n",
        );
        let (entries, incomplete) = project(mixed, &cancel).unwrap();
        assert!(incomplete);
        for (row, prefix) in entries[1..3]
            .iter()
            .zip(["| empty primary", "| omitted primary"])
        {
            assert_eq!(row.caption, "Question row · Missing text · See source");
            assert!(row.tooltip.is_none());
            assert!(mixed[row.offset..].starts_with(prefix));
        }
        assert_eq!(entries[3].caption, "Question · Authored question");
        assert!(entries[3]
            .tooltip
            .as_deref()
            .unwrap()
            .contains("Pinned by · Empty authored cell"));
        assert!(entries[4]
            .tooltip
            .as_deref()
            .unwrap()
            .contains("Pinned by · Cell omitted · See source"));
    }

    #[test]
    fn risks_and_questions_open_exact_version_checked_source() {
        let root = std::env::temp_dir().join(format!("cypress-plan-issues-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new(PLAN_PATH);
        fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
        let source = format!("## 11. Risks and Mitigations\r\n\r\n{RISKS}\r\n## 12. Open Questions\r\n\r\n{QUESTIONS}");
        fs::write(root.join(path), &source).unwrap();
        let plant = Plant::open(&root).unwrap();
        let version = plant.single_link_document_version(path).unwrap();
        let record = (path.to_owned(), version);
        let cancel = AtomicBool::new(false);
        let view = load(&plant, &record, &cancel).unwrap();
        let row = &view.visible()[4];
        assert_eq!(row.offset, Some(source.find("| ~~Fixture").unwrap() as u64));
        let opened = plant
            .read_segment(path, row.offset.unwrap(), None, row.version)
            .unwrap();
        assert!(opened.text.starts_with("| ~~Fixture question~~"));
        fs::write(root.join(path), "# Replaced\n").unwrap();
        assert!(load(&plant, &record, &cancel).is_err());
        assert!(plant
            .read_segment(path, row.offset.unwrap(), None, row.version)
            .is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
