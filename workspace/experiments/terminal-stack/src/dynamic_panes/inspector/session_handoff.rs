//! Bounded, read-only outline of a selected authored session record.

use super::{
    catalog::{CatalogView, Row},
    record_metadata::Record,
    source_prefix,
};
use crate::plant::{CatalogEntry, Plant};
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag};
use std::{io, sync::atomic::AtomicBool};

const SCAN_BYTES: usize = 256 * 1024;
const HEADING_LIMIT: usize = 128;
const LABEL_BYTES: usize = 320;

fn headings(text: &str, cancel: &AtomicBool) -> io::Result<(Vec<(usize, String)>, bool)> {
    source_prefix::active(cancel)?;
    let Some(body) = source_prefix::markdown_body(text) else {
        return Ok((Vec::new(), true));
    };
    let base = text.len() - body.len();
    let mut headings = Vec::new();
    let mut depth = 0;
    for (event, span) in Parser::new(body).into_offset_iter() {
        source_prefix::active(cancel)?;
        match event {
            Event::Start(tag) => {
                if depth == 0
                    && matches!(
                        tag,
                        Tag::Heading {
                            level: HeadingLevel::H2 | HeadingLevel::H3,
                            ..
                        }
                    )
                {
                    if headings.len() == HEADING_LIMIT {
                        return Ok((headings, true));
                    }
                    let offset = base + span.start;
                    let raw = body[span]
                        .split(['\r', '\n'])
                        .next()
                        .unwrap_or_default()
                        .trim();
                    let raw = raw
                        .strip_prefix("### ")
                        .or_else(|| raw.strip_prefix("## "))
                        .unwrap_or(raw);
                    let end =
                        raw.floor_char_boundary((LABEL_BYTES - '…'.len_utf8()).min(raw.len()));
                    let mut label = format!("Byte {offset} · ");
                    label.extend(
                        raw[..end]
                            .chars()
                            .map(|ch| if ch.is_control() { ' ' } else { ch }),
                    );
                    if end < raw.len() {
                        label.push('…');
                    }
                    headings.push((offset, label));
                }
                depth += 1;
            }
            Event::End(_) => depth -= 1,
            _ => {}
        }
    }
    Ok((headings, false))
}

pub(super) fn load(plant: &Plant, record: &Record, cancel: &AtomicBool) -> io::Result<CatalogView> {
    let (path, version) = record;
    let entry = CatalogEntry {
        path: path.clone(),
        version: *version,
    };
    plant.validate_single_link_document_version(path, *version)?;
    let (text, truncated) = source_prefix::read(plant, &entry, SCAN_BYTES, cancel)?;
    let (headings, limited) = headings(&text, cancel)?;
    plant.validate_single_link_document_version(path, *version)?;
    source_prefix::active(cancel)?;
    let mut rows = vec![Row::graph(
        path.clone(),
        "Open session source".into(),
        Some(*version),
    )];
    rows.extend(headings.into_iter().map(|(offset, label)| {
        let mut row = Row::graph(path.clone(), label, Some(*version));
        row.offset = Some(offset as u64);
        row
    }));
    Ok(CatalogView::ready(rows, limited || truncated))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    #[test]
    fn handoff_keeps_authored_headings_without_picking_a_current_state() {
        let text = concat!(
            "---\r\nnotes: |\r\n  ## Fake metadata heading\r\n---\r\n",
            "# Session record\r\n\r\n",
            "## Owner rules\r\n\r\n### 1. Rule\r\n\r\n",
            "## Resume here\r\n\r\n### As of 2026-03-01\r\n\r\n",
            "> ## Quoted\r\n\r\n```md\r\n## Fenced\r\n```\r\n\r\n",
            "### As of 2026-03-01\r\n\r\n#### Deep\r\n",
        );
        let cancel = AtomicBool::new(false);
        let (rows, incomplete) = headings(text, &cancel).unwrap();
        assert!(!incomplete);
        assert_eq!(rows.len(), 5);
        for ((offset, label), authored) in rows.iter().zip([
            "## Owner rules",
            "### 1. Rule",
            "## Resume here",
            "### As of 2026-03-01",
            "### As of 2026-03-01",
        ]) {
            assert!(text[*offset..].starts_with(authored));
            assert!(label.starts_with(&format!("Byte {offset}")));
        }
        assert_ne!(rows[3].0, rows[4].0);
        let capped = "## Section\n\n".repeat(HEADING_LIMIT + 1);
        let (rows, incomplete) = headings(&capped, &cancel).unwrap();
        assert_eq!(rows.len(), HEADING_LIMIT);
        assert!(incomplete);
    }

    #[test]
    fn handoff_opens_exact_versioned_source_and_fails_after_edit() {
        let root =
            std::env::temp_dir().join(format!("cypress-session-handoff-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/plans/sessions/2026-03-01-fixture.md");
        fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
        fs::write(
            root.join(path),
            "# Session\n\n## Résumé\n\nAuthored text.\n",
        )
        .unwrap();
        let plant = Plant::open(&root).unwrap();
        let version = plant.single_link_document_version(path).unwrap();
        let record = (path.to_owned(), version);
        let cancel = AtomicBool::new(false);
        let view = load(&plant, &record, &cancel).unwrap();
        let row = &view.visible()[1];
        let source = plant
            .read_segment(path, row.offset.unwrap(), None, row.version)
            .unwrap();
        assert!(source.text.starts_with("## Résumé\n"));
        assert_eq!(row.version, Some(version));
        assert!(
            matches!(load(&plant, &record, &AtomicBool::new(true)), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
        fs::write(root.join(path), "# Session changed\n").unwrap();
        assert!(load(&plant, &record, &cancel).is_err());
        assert!(plant
            .read_segment(path, row.offset.unwrap(), None, row.version)
            .is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
