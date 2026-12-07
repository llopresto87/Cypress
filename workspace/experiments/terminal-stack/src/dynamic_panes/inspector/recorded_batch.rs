//! Bounded view of the literal rows in an authored batch record.

use super::{
    catalog::{CatalogView, Row},
    record_metadata::Record,
    source_prefix,
};
use crate::plant::{is_batch_record_path, CatalogEntry, Plant};
use std::{io, sync::atomic::AtomicBool};

const SCAN_BYTES: usize = 1024 * 1024;
const ROW_LIMIT: usize = 2048;
const LABEL_BYTES: usize = 640;

struct BatchLine<'a> {
    offset: usize,
    number: usize,
    raw: &'a str,
}

fn lines<'a>(text: &'a str, cancel: &AtomicBool) -> io::Result<(Vec<BatchLine<'a>>, bool)> {
    source_prefix::active(cancel)?;
    let mut remaining = text;
    let mut rows = Vec::new();
    let mut number = 0;
    while !remaining.is_empty() {
        source_prefix::active(cancel)?;
        let offset = text.len() - remaining.len();
        let end = remaining.find(['\r', '\n']).unwrap_or(remaining.len());
        let raw = &remaining[..end];
        let tail = &remaining[end..];
        let line_ending = if tail.starts_with("\r\n") {
            2
        } else {
            usize::from(!tail.is_empty())
        };
        remaining = &tail[line_ending..];
        number += 1;
        if raw.trim().is_empty() {
            continue;
        }
        if rows.len() == ROW_LIMIT {
            return Ok((rows, true));
        }
        rows.push(BatchLine {
            offset,
            number,
            raw,
        });
    }
    Ok((rows, false))
}

fn label(raw: &str) -> String {
    let end = raw.floor_char_boundary((LABEL_BYTES - '…'.len_utf8()).min(raw.len()));
    let mut preview: String = raw[..end]
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    if end < raw.len() {
        preview.push('…');
    }
    preview
}

fn recognized_kind(token: &str) -> bool {
    matches!(
        token,
        "red"
            | "test"
            | "wrong"
            | "ruled"
            | "expected-red"
            | "not-run"
            | "fail"
            | "design"
            | "challenge"
            | "resolution"
            | "resolved"
            | "review"
    )
}

pub(super) fn load(plant: &Plant, record: &Record, cancel: &AtomicBool) -> io::Result<CatalogView> {
    let (path, version) = record;
    if !is_batch_record_path(path) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Not a direct plan unit batch record",
        ));
    }
    let entry = CatalogEntry {
        path: path.clone(),
        version: *version,
    };
    plant.validate_single_link_document_version(path, *version)?;
    let (text, truncated) = source_prefix::read(plant, &entry, SCAN_BYTES, cancel)?;
    let (lines, limited) = lines(&text, cancel)?;
    plant.validate_single_link_document_version(path, *version)?;
    source_prefix::active(cancel)?;
    let mut rows = vec![Row::graph(
        path.clone(),
        "Open batch record source".into(),
        Some(*version),
    )];
    for line in lines {
        source_prefix::active(cancel)?;
        let first = line.raw.split_whitespace().next().unwrap_or_default();
        let marker = if line.raw.trim_start().starts_with('#') || recognized_kind(first) {
            ""
        } else {
            "Unrecognized kind · "
        };
        let raw = label(line.raw);
        let caption = format!("Line {} · {marker}{raw}", line.number);
        let mut row = Row::graph(path.clone(), caption, Some(*version));
        row.offset = Some(line.offset as u64);
        row.record_metadata = Some(raw);
        rows.push(row);
    }
    Ok(CatalogView::ready(rows, limited || truncated))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::{
        document_search::DocumentHit, link_demo::LinkDemo, plant::Collection, source_pages::Move,
    };
    use std::{
        fs,
        os::unix::fs::symlink,
        path::{Path, PathBuf},
        time::{Duration, Instant},
    };

    const PATH: &str = "docs/graph/plans/unit-a/batch-record.txt";

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(case: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "cypress-recorded-batch-{case}-{}",
                std::process::id()
            ));
            fs::create_dir(&path).unwrap();
            fs::create_dir_all(path.join(".cypress")).unwrap();
            fs::write(path.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
            fs::create_dir_all(path.join(Path::new(PATH).parent().unwrap())).unwrap();
            Self(path)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn batch_discovery_and_source_allow_only_exact_owned_single_link_files() {
        let scratch = Scratch::new("paths");
        let plant = Plant::open(&scratch.0).unwrap();
        let cancel = AtomicBool::new(false);
        let collection = Collection::RecordedBatchRows;
        let empty = plant
            .list_versioned_cancellable(collection, &cancel)
            .unwrap();
        assert!(empty.records.is_empty() && !empty.incomplete);
        let source = "test 1 authored\n";
        fs::write(scratch.0.join(PATH), source).unwrap();
        for relative in [
            "docs/graph/plans/batch-record.txt",
            "docs/graph/plans/unit-a/other.txt",
            "docs/graph/plans/unit-a/sub/batch-record.txt",
        ] {
            let path = Path::new(relative);
            fs::create_dir_all(scratch.0.join(path.parent().unwrap())).unwrap();
            fs::write(scratch.0.join(path), source).unwrap();
            assert!(plant.read(path).is_err());
        }
        let other = scratch.0.join("docs/graph/plans/unit-a/other.txt");
        for (alias, link) in [("unit-b", true), ("unit-c", false)] {
            let folder = scratch.0.join("docs/graph/plans").join(alias);
            fs::create_dir(&folder).unwrap();
            let path = folder.join("batch-record.txt");
            if link {
                symlink(&other, path).unwrap();
            } else {
                fs::hard_link(&other, path).unwrap();
            }
            assert!(plant
                .read(
                    &Path::new("docs/graph/plans")
                        .join(alias)
                        .join("batch-record.txt")
                )
                .is_err());
        }
        let found = plant
            .list_versioned_cancellable(collection, &cancel)
            .unwrap();
        assert!(found.incomplete);
        let [record] = found.records.as_slice() else {
            panic!("expected only one owned unit record")
        };
        assert_eq!(record.path, Path::new(PATH));
        let documents = plant
            .list_versioned_cancellable(Collection::Documents, &cancel)
            .unwrap();
        assert!(documents
            .records
            .iter()
            .all(|record| record.path != Path::new(PATH)));
    }

    #[test]
    fn batch_rows_preserve_duplicates_unknown_kinds_and_exact_line_boundaries() {
        let scratch = Scratch::new("projection");
        let source =
            "# authored\r\n\r\ntest  1 café\rtest  1 café\nfuture  evidence stays literal\n";
        fs::write(scratch.0.join(PATH), source).unwrap();
        let plant = Plant::open(&scratch.0).unwrap();
        let version = plant.single_link_document_version(Path::new(PATH)).unwrap();
        let cancel = AtomicBool::new(false);
        let record = (PathBuf::from(PATH), version);
        let view = load(&plant, &record, &cancel).unwrap();
        let rows = view.visible();
        assert_eq!(rows.len(), 5);
        assert!(rows[2]
            .graph_label
            .as_deref()
            .unwrap()
            .starts_with("Line 3 · test  1"));
        assert!(rows[3]
            .graph_label
            .as_deref()
            .unwrap()
            .starts_with("Line 4 · test  1"));
        assert_eq!(rows[2].record_metadata, rows[3].record_metadata);
        assert_ne!(rows[2].offset, rows[3].offset);
        assert!(rows[4]
            .graph_label
            .as_deref()
            .unwrap()
            .contains("Unrecognized kind"));
        let preview = plant
            .read_segment(
                Path::new(PATH),
                rows[4].offset.unwrap(),
                None,
                rows[4].version,
            )
            .unwrap();
        assert_eq!(preview.text, "future  evidence stays literal\n");

        let many = "test 1 authored\n".repeat(ROW_LIMIT + 1);
        assert!(matches!(lines(&many, &cancel), Ok((rows, true)) if rows.len() == ROW_LIMIT));
        assert!(
            matches!(load(&plant, &record, &AtomicBool::new(true)), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
    }

    #[test]
    fn batch_reader_opens_raw_at_exact_position_and_keeps_version_on_paging() {
        let scratch = Scratch::new("reader");
        let source = format!(
            "review [a link-looking payload](next.md)\n\n| Payload | Field |\n| --- | --- |\n| A | B |\n{}",
            "test 1 authored\n".repeat(600),
        );
        fs::write(scratch.0.join(PATH), &source).unwrap();
        let plant = Plant::open(&scratch.0).unwrap();
        let version = plant.single_link_document_version(Path::new(PATH)).unwrap();
        let markdown = PathBuf::from("docs/graph/plans/unit-a/example.md");
        fs::write(
            scratch.0.join(&markdown),
            "| A | B |\n| - | - |\n| x | y |\n",
        )
        .unwrap();
        let markdown_version = plant.single_link_document_version(&markdown).unwrap();
        let mut reader = LinkDemo::new([plant]);
        let wait = |reader: &mut LinkDemo| {
            let deadline = Instant::now() + Duration::from_secs(2);
            loop {
                if let Some(result) = reader.poll() {
                    break result;
                }
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        reader.begin_catalog_record(0, PATH.into(), version, None);
        let full = wait(&mut reader);
        assert!(full.source_mode && !full.source_available);
        assert!(full
            .text
            .starts_with("review [a link-looking payload](next.md)"));
        assert!(reader.authored_outline().is_none());
        assert!(!reader.tables_available());
        assert!(!reader.begin_tables());

        let offset = source.find('\n').unwrap() as u64 + 1;
        reader.begin_source_position(
            0,
            DocumentHit {
                path: PATH.into(),
                offset,
                version,
            },
        );
        let at_row = wait(&mut reader);
        let window = reader.source_window().unwrap();
        assert!(at_row.source_mode && !at_row.source_available);
        assert_eq!(window.start, offset);
        assert!(at_row.text.contains("| Payload | Field |"));
        assert!(!reader.tables_available());
        assert!(!reader.begin_tables());
        assert_eq!(
            at_row.text,
            source[window.start as usize..window.end as usize]
        );
        fs::write(scratch.0.join(PATH), "changed\n").unwrap();
        assert!(reader.request_source_page(Move::Next, window));
        assert!(wait(&mut reader).preserve_view);

        reader.begin_source_position(
            0,
            DocumentHit {
                path: markdown,
                offset: 0,
                version: markdown_version,
            },
        );
        assert!(wait(&mut reader).source_mode);
        assert!(reader.tables_available());
        assert!(reader.begin_tables());
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            reader.poll();
            if let Some(result) = reader.take_tables() {
                result.unwrap();
                break;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
