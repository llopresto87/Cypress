//! Literal navigation of the verification runbook's authored per-increment records.

use super::{
    catalog::{CatalogView, Row},
    record_metadata::Record,
    source_prefix,
};
use crate::plant::{CatalogEntry, Plant};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::{io, path::Path, sync::atomic::AtomicBool};

const RUNBOOK: &str = "docs/graph/runbooks/verification.md";
const SCAN_BYTES: usize = 4 * 1024 * 1024;
const ENTRY_LIMIT: usize = 2048;
const PREVIEW_BYTES: usize = 480;

struct Entry<'a> {
    offset: usize,
    title: &'a str,
    raw: &'a str,
}

fn first_line(raw: &str) -> &str {
    raw.split(['\r', '\n']).next().unwrap_or_default()
}

fn preview(line: &str) -> String {
    let end = line.floor_char_boundary((PREVIEW_BYTES - '…'.len_utf8()).min(line.len()));
    let mut text: String = line[..end]
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    if end < line.len() {
        text.push('…');
    }
    text
}

fn project<'a>(text: &'a str, cancel: &AtomicBool) -> io::Result<(Vec<Entry<'a>>, bool)> {
    source_prefix::active(cancel)?;
    let Some(body) = source_prefix::markdown_body(text) else {
        return Ok((Vec::new(), true));
    };
    let base = text.len() - body.len();
    let mut in_records = false;
    let mut in_table = false;
    let mut depth = 0;
    let mut entries = Vec::new();
    for (event, span) in Parser::new_ext(body, Options::ENABLE_TABLES).into_offset_iter() {
        source_prefix::active(cancel)?;
        let offset = base + span.start;
        let raw = &body[span];
        let title = match event {
            Event::Start(tag) => {
                let title = match tag {
                    Tag::Heading { level, .. } if depth == 0 && level <= HeadingLevel::H2 => {
                        let title = (level == HeadingLevel::H2)
                            .then(|| source_prefix::atx_heading(raw, "##"))
                            .flatten()
                            .filter(|heading| {
                                heading.eq_ignore_ascii_case("Per-increment records")
                            });
                        in_records = title.is_some();
                        title
                    }
                    Tag::Heading { .. } | Tag::Paragraph | Tag::CodeBlock(_)
                        if depth == 0 && in_records =>
                    {
                        Some(first_line(raw))
                    }
                    Tag::Item if depth == 1 && in_records => Some(first_line(raw)),
                    Tag::Table(_) if depth == 0 && in_records => {
                        in_table = true;
                        None
                    }
                    Tag::TableHead | Tag::TableRow if depth == 1 && in_table => {
                        Some(first_line(raw))
                    }
                    _ => None,
                };
                depth += 1;
                title
            }
            Event::End(tag) => {
                depth -= 1;
                if depth == 0 && tag == TagEnd::Table {
                    in_table = false;
                }
                None
            }
            _ => None,
        };
        if let Some(title) = title {
            if entries.len() == ENTRY_LIMIT {
                return Ok((entries, true));
            }
            entries.push(Entry { offset, title, raw });
        }
    }
    Ok((entries, false))
}

pub(super) fn load(plant: &Plant, record: &Record, cancel: &AtomicBool) -> io::Result<CatalogView> {
    let (path, version) = record;
    if path != Path::new(RUNBOOK) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Not the authored verification runbook",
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
        "Open verification runbook".into(),
        Some(*version),
    )];
    for entry in entries {
        source_prefix::active(cancel)?;
        let caption = format!("{} · Byte {}", preview(entry.title), entry.offset);
        let mut row = Row::graph(path.clone(), caption, Some(*version));
        row.offset = Some(entry.offset as u64);
        let line = first_line(entry.raw);
        let shown = preview(line);
        row.record_metadata = Some(if entry.raw[line.len()..].trim().is_empty() {
            shown
        } else {
            format!("First line only · See source\n{shown}")
        });
        rows.push(row);
    }
    Ok(CatalogView::ready(rows, limited || truncated))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const SOURCE: &str = concat!(
        "---\r\nnotes: |\r\n  ## Per-increment records\r\n---\r\n",
        "## Gates\r\n\r\nOutside\r\n\r\n",
        "## Per-increment records ###\r\n\r\n",
        "### Authored increment\r\n\r\n",
        "- Outcome: pending review\r\n  Authored continuation\r\n\r\n",
        "> ### Quoted example\r\n\r\n",
        "```text\r\n## Other\r\n```\r\n\r\n",
        "| Input | Recorded |\r\n| --- | --- |\r\n| A | B |\r\n\r\n",
        "## Other\r\n\r\n- Outside\r\n",
    );

    #[test]
    fn exact_scope_and_offsets() {
        let (entries, limited) = project(SOURCE, &AtomicBool::new(false)).unwrap();
        assert!(!limited);
        let expected = [
            "## Per-increment records ###",
            "### Authored increment",
            "- Outcome: pending review",
            "```text",
            "| Input | Recorded |",
            "| A | B |",
        ];
        assert_eq!(entries.len(), expected.len());
        for (entry, literal) in entries.iter().zip(expected) {
            assert_eq!(entry.offset, SOURCE.find(literal).unwrap());
            assert!(entry.raw.starts_with(literal));
        }
        let no_section = "## Per-increment records#\n\n- Outside\n";
        assert!(project(no_section, &AtomicBool::new(false))
            .unwrap()
            .0
            .is_empty());
    }

    #[test]
    fn bounded_and_cancelled_projection() {
        let source = format!(
            "## Per-increment records\n\n{}",
            "### Increment fixture\n\n".repeat(ENTRY_LIMIT)
        );
        let (entries, limited) = project(&source, &AtomicBool::new(false)).unwrap();
        assert!(limited);
        assert_eq!(entries.len(), ENTRY_LIMIT);
        assert!(matches!(
            project(&source, &AtomicBool::new(true)),
            Err(error) if error.kind() == io::ErrorKind::Interrupted
        ));
    }

    #[test]
    fn source_open_revalidates_exact_version() {
        let root = std::env::temp_dir().join(format!(
            "cypress-verification-records-{}",
            std::process::id()
        ));
        let path = Path::new(RUNBOOK);
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
        fs::write(root.join(path), SOURCE).unwrap();
        let plant = Plant::open(&root).unwrap();
        let version = plant.single_link_document_version(path).unwrap();
        let record = (path.to_owned(), version);
        let cancel = AtomicBool::new(false);
        let view = load(&plant, &record, &cancel).unwrap();
        let row = &view.visible()[3];
        let offset = SOURCE.find("- Outcome: pending review").unwrap() as u64;
        assert_eq!(row.offset, Some(offset));
        assert!(row
            .record_metadata
            .as_deref()
            .unwrap()
            .starts_with("First line only · See source"));
        let opened = plant.read_segment(path, offset, None, row.version).unwrap();
        assert!(opened.text.starts_with("- Outcome: pending review"));
        fs::write(root.join(path), "# Replaced\n").unwrap();
        assert!(load(&plant, &record, &cancel).is_err());
        assert!(plant.read_segment(path, offset, None, row.version).is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
