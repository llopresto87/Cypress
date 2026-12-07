//! Bounded navigation of physical evidence JSONL records.

use super::{
    catalog::{CatalogView, Row},
    record_metadata::Record,
    source_prefix,
};
use crate::{
    plant::{is_evidence_path, CatalogEntry, Plant},
    recorded_evidence,
};
use std::{io, sync::atomic::AtomicBool};

const SCAN_BYTES: usize = 1024 * 1024;
const ROW_LIMIT: usize = 2048;

pub(super) fn load(plant: &Plant, record: &Record, cancel: &AtomicBool) -> io::Result<CatalogView> {
    let (path, version) = record;
    if !is_evidence_path(path) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Not a direct plan unit evidence ledger",
        ));
    }
    let entry = CatalogEntry {
        path: path.clone(),
        version: *version,
    };
    plant.validate_single_link_document_version(path, *version)?;
    let (text, truncated) = source_prefix::read(plant, &entry, SCAN_BYTES, cancel)?;
    let text = if truncated {
        // JSONL uses LF (with optional CR), so a bare CR cannot close a record.
        &text[..text.rfind('\n').map_or(0, |end| end + 1)]
    } else {
        &text
    };
    let mut rows = vec![Row::graph(
        path.clone(),
        "Open evidence ledger".into(),
        Some(*version),
    )];
    let mut offset = 0;
    let mut incomplete = truncated;
    for (index, line) in text.split_inclusive('\n').enumerate() {
        source_prefix::active(cancel)?;
        if index == ROW_LIMIT {
            incomplete = true;
            break;
        }
        let (caption, tooltip) = recorded_evidence::row_preview(line);
        let mut row = Row::graph(
            path.clone(),
            format!("Line {} · {caption}", index + 1),
            Some(*version),
        );
        row.offset = Some(offset as u64);
        row.record_metadata = Some(tooltip);
        rows.push(row);
        offset += line.len();
    }
    plant.validate_single_link_document_version(path, *version)?;
    source_prefix::active(cancel)?;
    Ok(CatalogView::ready(rows, incomplete))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{document_search::DocumentHit, link_demo::LinkDemo};
    use std::{
        fs,
        path::{Path, PathBuf},
        time::{Duration, Instant},
    };

    const PATH: &str = "docs/graph/plans/unit-a/evidence.jsonl";
    const VALID: &str = r#"{"id":"fixture","command":"literal command","env":"local","inputs":["file"],"result":"authored result","by":"tester","fresh_for":900,"external":false,"at":"2026-03-01T10:00:00Z"}"#;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(case: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "cypress-evidence-index-{case}-{}",
                std::process::id()
            ));
            fs::create_dir(&path).unwrap();
            fs::create_dir_all(path.join(".cypress")).unwrap();
            fs::write(path.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
            fs::create_dir_all(path.join(Path::new(PATH).parent().unwrap())).unwrap();
            Self(path)
        }

        fn record(&self, plant: &Plant, content: &str) -> Record {
            fs::write(self.0.join(PATH), content).unwrap();
            (
                PATH.into(),
                plant.single_link_document_version(Path::new(PATH)).unwrap(),
            )
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn evidence_index_preserves_physical_order_and_source_only_records() {
        let scratch = Scratch::new("index");
        let plant = Plant::open(&scratch.0).unwrap();
        let body = format!("{VALID}\r\n{VALID}\n{{\"unknown\":true}}\nnot JSON\n{{\"id\":");
        let record = scratch.record(&plant, &body);
        let view = load(&plant, &record, &AtomicBool::new(false)).unwrap();
        let rows = view.visible();
        assert_eq!(rows.len(), 6);
        for (index, label) in [
            (1, "Line 1 · Evidence ID · fixture"),
            (2, "Line 2 · Evidence ID · fixture"),
            (3, "Line 3 · Unfamiliar record fields · See source"),
            (4, "Line 4 · Malformed JSON record · See source"),
            (5, "Line 5 · Truncated JSON record · See source"),
        ] {
            assert_eq!(rows[index].graph_label.as_deref(), Some(label));
        }
        let fields = rows[1].record_metadata.as_deref().unwrap();
        assert!(fields.contains("Command · literal command\nResult · authored result"));
        assert_ne!(rows[1].offset, rows[2].offset);
        assert!(rows[3..]
            .iter()
            .all(|row| row.offset.is_some() && row.version == Some(record.1)));
        assert_eq!(
            rows[3].record_metadata.as_deref(),
            Some("{\"unknown\":true}")
        );
    }

    #[test]
    fn evidence_index_caps_rows_and_excludes_clipped_lf_records() {
        let scratch = Scratch::new("limits");
        let plant = Plant::open(&scratch.0).unwrap();
        let cancel = AtomicBool::new(false);
        let many = format!("{VALID}\n").repeat(ROW_LIMIT + 1);
        let record = scratch.record(&plant, &many);
        assert!(
            matches!(load(&plant, &record, &cancel), Ok(CatalogView::Ready { paths, incomplete: true, .. }) if paths.len() == ROW_LIMIT + 1)
        );
        let clipped = format!("{VALID}\npartial\r{}", "x".repeat(SCAN_BYTES));
        let record = scratch.record(&plant, &clipped);
        assert!(
            matches!(load(&plant, &record, &cancel), Ok(CatalogView::Ready { paths, incomplete: true, .. }) if paths.len() == 2)
        );
        assert!(
            matches!(load(&plant, &record, &AtomicBool::new(true)), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
    }

    #[test]
    fn evidence_index_opens_exact_versioned_raw_source_and_can_show_records() {
        let scratch = Scratch::new("reader");
        let plant = Plant::open(&scratch.0).unwrap();
        let source = format!("{VALID}\n{VALID}\n");
        let record = scratch.record(&plant, &source);
        let view = load(&plant, &record, &AtomicBool::new(false)).unwrap();
        let row = &view.visible()[2];
        let offset = row.offset.unwrap();
        assert_eq!(offset, (VALID.len() + 1) as u64);
        let mut reader = LinkDemo::new([plant]);
        let hit = DocumentHit {
            path: row.path.clone(),
            offset,
            version: row.version.unwrap(),
        };
        let wait = |reader: &mut LinkDemo| {
            let deadline = Instant::now() + Duration::from_secs(2);
            loop {
                if let Some(update) = reader.poll() {
                    break update;
                }
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        reader.begin_source_position(0, hit.clone());
        let exact = wait(&mut reader);
        assert!(exact.source_mode && exact.source_available);
        assert_eq!(reader.source_window().unwrap().start, offset);
        assert_eq!(exact.text, source[offset as usize..]);
        assert!(reader
            .toggle_source()
            .unwrap()
            .text
            .contains("Result: \"authored result\""));
        fs::write(scratch.0.join(PATH), "{\"changed\":true}\n").unwrap();
        reader.begin_source_position(0, hit);
        let stale = wait(&mut reader);
        assert_eq!(stale.status, "INSPECTION FAILED");
        assert!(stale.text.contains("Document changed since it was opened"));
    }
}
