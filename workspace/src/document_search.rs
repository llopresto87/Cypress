//! Bounded literal source search. This is a derived, read-only projection.
use crate::plant::{Collection, FileVersion, Plant, Preview};
use std::{
    io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

const MAX_SCAN: u64 = 32 * 1024 * 1024;
const MAX_PROJECT_FILE: u64 = 16 * 1024 * 1024;
const MAX_HITS: usize = 64;
pub const MAX_QUERY_BYTES: usize = 512;

#[derive(Debug, Clone)]
pub struct Matches {
    pub offsets: Vec<u64>,
    pub incomplete: bool,
}

#[derive(Debug, Clone)]
pub struct DocumentHit {
    pub path: PathBuf,
    pub offset: u64,
    pub version: FileVersion,
}

#[derive(Debug, Clone)]
pub struct ProjectMatches {
    pub hits: Vec<DocumentHit>,
    pub incomplete: bool,
}

struct Budget {
    bytes: u64,
    hits: usize,
}

/// Search exact, case-sensitive UTF-8 bytes without retaining source contents.
/// Limits are reported explicitly and stale files fail rather than mixing versions.
pub fn find(
    plant: &Plant,
    path: &Path,
    version: FileVersion,
    query: &str,
    cancelled: &AtomicBool,
) -> io::Result<Matches> {
    validate_query(query)?;
    let mut budget = Budget {
        bytes: MAX_SCAN,
        hits: MAX_HITS,
    };
    scan_document(
        plant,
        path,
        Some(version),
        query,
        MAX_SCAN,
        &mut budget,
        cancelled,
    )
    .map(|(_, matches)| matches)
}

/// Search eligible Markdown in one plant. Every hit has a version that the
/// caller must check when opening its source location.
pub fn find_project(
    plant: &Plant,
    query: &str,
    cancelled: &AtomicBool,
) -> io::Result<ProjectMatches> {
    validate_query(query)?;
    let catalog = plant.list_cancellable(9, cancelled)?;
    search_documents(
        plant,
        query,
        catalog.paths.into_iter().map(|path| (path, None)),
        catalog.incomplete,
        cancelled,
    )
}

/// Search one authored collection, preserving the versions found during listing.
pub(crate) fn find_collection(
    plant: &Plant,
    collection: Collection,
    query: &str,
    cancelled: &AtomicBool,
) -> io::Result<ProjectMatches> {
    validate_query(query)?;
    let catalog = plant.list_versioned_cancellable(collection, cancelled)?;
    search_documents(
        plant,
        query,
        catalog
            .records
            .into_iter()
            .map(|record| (record.path, Some(record.version))),
        catalog.incomplete,
        cancelled,
    )
}

fn search_documents(
    plant: &Plant,
    query: &str,
    documents: impl IntoIterator<Item = (PathBuf, Option<FileVersion>)>,
    incomplete: bool,
    cancelled: &AtomicBool,
) -> io::Result<ProjectMatches> {
    let mut result = ProjectMatches {
        hits: Vec::new(),
        incomplete,
    };
    let mut budget = Budget {
        bytes: MAX_SCAN,
        hits: MAX_HITS,
    };
    for (path, version) in documents {
        check_cancel(cancelled)?;
        if budget.bytes == 0 || budget.hits == 0 {
            result.incomplete = true;
            break;
        }
        match scan_document(
            plant,
            &path,
            version,
            query,
            MAX_PROJECT_FILE,
            &mut budget,
            cancelled,
        ) {
            Ok((version, matches)) => {
                budget.hits -= matches.offsets.len();
                result.incomplete |= matches.incomplete;
                result
                    .hits
                    .extend(matches.offsets.into_iter().map(|offset| DocumentHit {
                        path: path.clone(),
                        offset,
                        version,
                    }));
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => return Err(error),
            Err(_) => result.incomplete = true,
        }
    }
    check_cancel(cancelled)?;
    Ok(result)
}

pub fn validate_query(query: &str) -> io::Result<()> {
    if query.is_empty() || query.len() > MAX_QUERY_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Search text must be 1–512 UTF-8 bytes",
        ));
    }
    Ok(())
}

/// Open the exact match from a search result and check that its bytes still
/// equal the submitted query.
pub fn read_match(
    plant: &Plant,
    path: &Path,
    offset: u64,
    version: FileVersion,
    query: &str,
) -> io::Result<Preview> {
    validate_query(query)?;
    let preview = plant.read_segment(path, offset, None, Some(version))?;
    if preview.start != offset
        || preview.valid_prefix_bytes < query.len()
        || !preview.text.starts_with(query)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "The source no longer matches this result. Search again to refresh it.",
        ));
    }
    Ok(preview)
}

fn check_cancel(cancelled: &AtomicBool) -> io::Result<()> {
    if cancelled.load(Ordering::Acquire) {
        return Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "Search cancelled",
        ));
    }
    Ok(())
}

fn scan_document(
    plant: &Plant,
    path: &Path,
    mut version: Option<FileVersion>,
    query: &str,
    file_limit: u64,
    budget: &mut Budget,
    cancelled: &AtomicBool,
) -> io::Result<(FileVersion, Matches)> {
    let mut result = Matches {
        offsets: Vec::new(),
        incomplete: false,
    };
    let mut position = 0u64;
    let mut next_allowed = 0u64;
    let mut carry = String::new();
    let scan_end = budget.bytes.min(file_limit);
    loop {
        check_cancel(cancelled)?;
        let segment = plant.read_segment(path, position, Some(false), version)?;
        version = Some(segment.version);
        budget.bytes = budget.bytes.saturating_sub(segment.end - segment.start);
        if segment.lossy {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Search cannot locate matches in invalid UTF-8; source preview remains available",
            ));
        }
        let base = segment.start - carry.len() as u64;
        let mut length = (scan_end.saturating_sub(segment.start) as usize).min(segment.text.len());
        while !segment.text.is_char_boundary(length) {
            length -= 1;
        }
        carry.push_str(&segment.text[..length]);
        let start = next_allowed.saturating_sub(base) as usize;
        for (index, _) in carry[start..].match_indices(query) {
            let offset = base + (start + index) as u64;
            if result.offsets.len() == budget.hits {
                result.incomplete = true;
                return Ok((segment.version, result));
            }
            result.offsets.push(offset);
            next_allowed = offset + query.len() as u64;
        }
        if length < segment.text.len() || (segment.end >= scan_end && segment.end < segment.total) {
            result.incomplete = true;
            return Ok((segment.version, result));
        }
        if segment.end == segment.total {
            return Ok((segment.version, result));
        }
        if segment.end <= position {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Source scan did not advance",
            ));
        }
        position = segment.end;
        let mut cut = carry.len().saturating_sub(query.len().saturating_sub(1));
        while !carry.is_char_boundary(cut) {
            cut += 1;
        }
        carry.drain(..cut);
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};

    #[test]
    fn match_checks_lossless_prefix_and_retains_lossy_surroundings() {
        let root =
            std::env::temp_dir().join(format!("cypress-match-prefix-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/source.md");
        let prefix = "literal café �";
        let mut bytes = prefix.as_bytes().to_vec();
        bytes.extend_from_slice(b"\xffsuffix");
        fs::write(root.join(path), bytes).unwrap();

        let plant = Plant::open(&root).unwrap();
        let version = plant.read(path).unwrap().version;
        let preview = read_match(&plant, path, 0, version, prefix).unwrap();
        assert!(preview.lossy);
        assert_eq!(preview.text, "literal café ��suffix");
        assert!(read_match(&plant, path, prefix.len() as u64 - 3, version, "�").is_ok());
        assert!(read_match(&plant, path, prefix.len() as u64, version, "�").is_err());
        assert!(read_match(&plant, path, 0, version, "literal café ��").is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn project_search_preserves_version_and_bounds_results_across_markdown_files() {
        let root =
            std::env::temp_dir().join(format!("cypress-project-search-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = "docs/graph/a.md";
        fs::write(
            root.join(path),
            format!("{}café record\n", "a".repeat(8190)),
        )
        .unwrap();
        fs::write(root.join("docs/graph/b.md"), b"another record\n").unwrap();
        fs::write(root.join("docs/graph/c.md"), b"bad UTF-8 \xff").unwrap();
        fs::write(root.join(".git/ignored.md"), b"record\n").unwrap();
        fs::create_dir_all(root.join("docs/nested/.cypress")).unwrap();
        fs::write(root.join("docs/nested/.cypress/seed.json"), b"{}").unwrap();
        fs::write(root.join("docs/nested/ignored.md"), b"record\n").unwrap();
        fs::write(root.join("ignored.txt"), b"record\n").unwrap();

        let plant = Plant::open(&root).unwrap();
        let cancelled = AtomicBool::new(false);
        let matches = find_project(&plant, "record", &cancelled).unwrap();
        assert!(matches.incomplete);
        assert_eq!(matches.hits.len(), 2);
        let hit = matches
            .hits
            .iter()
            .find(|hit| hit.path == Path::new(path))
            .unwrap();
        assert_eq!(hit.offset, 8196);
        let preview = read_match(&plant, &hit.path, hit.offset, hit.version, "record").unwrap();
        assert_eq!(preview.text, "record\n");
        assert!(read_match(&plant, &hit.path, hit.offset + 1, hit.version, "record").is_err());
        let file = fs::File::options()
            .write(true)
            .open(root.join(path))
            .unwrap();
        let original_modified = file.metadata().unwrap().modified().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(10));
        fs::write(
            root.join(path),
            format!("{}café former\n", "a".repeat(8190)),
        )
        .unwrap();
        file.set_modified(original_modified).unwrap();
        let changed = plant.read(&hit.path).unwrap().version;
        assert_eq!(changed.inode, hit.version.inode);
        assert_eq!(changed.size, hit.version.size);
        assert_eq!(changed.modified, hit.version.modified);
        assert_ne!(changed.change_time, hit.version.change_time);
        assert!(read_match(&plant, &hit.path, hit.offset, hit.version, "record").is_err());
        fs::write(root.join(path), b"changed").unwrap();
        assert!(plant
            .read_segment(&hit.path, hit.offset, None, Some(hit.version))
            .is_err());

        fs::write(root.join(path), "record ".repeat(MAX_HITS)).unwrap();
        let limited = find_project(&plant, "record", &cancelled).unwrap();
        assert_eq!(limited.hits.len(), MAX_HITS);
        assert!(limited.incomplete);
        cancelled.store(true, Ordering::Release);
        assert_eq!(
            find_project(&plant, "record", &cancelled)
                .unwrap_err()
                .kind(),
            io::ErrorKind::Interrupted
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn scoped_search_pins_hits_to_the_selected_collection_and_version() {
        let root =
            std::env::temp_dir().join(format!("cypress-scoped-search-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let spec = Path::new("docs/graph/specs/SPEC-0001.md");
        let adr = Path::new("docs/graph/decisions/ADR-0001.md");
        let session = Path::new("docs/graph/plans/sessions/2026-01-02-fixture.md");
        let template = Path::new("docs/graph/plans/sessions/_session-record.template.md");
        for path in [spec, adr, session, template] {
            let file = root.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, "évidence · marker\n").unwrap();
        }
        let plant = Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        for (collection, expected) in [
            (Collection::Specifications, spec),
            (Collection::Decisions, adr),
            (Collection::Sessions, session),
        ] {
            let result = find_collection(&plant, collection, "marker", &cancel).unwrap();
            assert!(!result.incomplete);
            let [hit] = result.hits.as_slice() else {
                panic!("expected one scoped hit");
            };
            assert_eq!(hit.path, expected);
            assert_eq!(hit.offset, "évidence · ".len() as u64);
            assert_eq!(
                read_match(&plant, &hit.path, hit.offset, hit.version, "marker")
                    .unwrap()
                    .text,
                "marker\n"
            );
            if expected == spec {
                fs::write(root.join(expected), "replacement\n").unwrap();
                assert!(read_match(&plant, &hit.path, hit.offset, hit.version, "marker").is_err());
            }
        }
        let empty = find_collection(&plant, Collection::Specifications, "marker", &cancel).unwrap();
        assert!(empty.hits.is_empty() && !empty.incomplete);
        assert_eq!(
            find_collection(&plant, Collection::Architecture, "marker", &cancel)
                .unwrap_err()
                .kind(),
            io::ErrorKind::NotFound
        );
        cancel.store(true, Ordering::Release);
        assert_eq!(
            find_collection(&plant, Collection::Sessions, "marker", &cancel)
                .unwrap_err()
                .kind(),
            io::ErrorKind::Interrupted
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn finds_matches_across_segments_and_rejects_stale_and_cancelled_scans() {
        let root =
            std::env::temp_dir().join(format!("cypress-document-find-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::write(
            root.join(".cypress/seed.json"),
            br#"{"seed":"cypress","version":"fixture"}"#,
        )
        .unwrap();
        let path = PathBuf::from("docs/graph/specs/source.md");
        let source = format!("{}éneedle{}needle", "x".repeat(8188), "y".repeat(100));
        fs::write(root.join(&path), &source).unwrap();
        let plant = Plant::open(&root).unwrap();
        let preview = plant.read(&path).unwrap();
        let cancel = AtomicBool::new(false);
        let found = find(&plant, &path, preview.version, "éneedle", &cancel).unwrap();
        assert_eq!(found.offsets, vec![8188]);
        assert!(!found.incomplete);
        let found = find(&plant, &path, preview.version, "needle", &cancel).unwrap();
        assert_eq!(
            found.offsets,
            source
                .match_indices("needle")
                .map(|(i, _)| i as u64)
                .collect::<Vec<_>>()
        );
        cancel.store(true, Ordering::Release);
        assert_eq!(
            find(&plant, &path, preview.version, "needle", &cancel)
                .unwrap_err()
                .kind(),
            io::ErrorKind::Interrupted
        );
        cancel.store(false, Ordering::Release);
        fs::write(root.join(&path), "changed").unwrap();
        assert!(find(&plant, &path, preview.version, "needle", &cancel).is_err());
        fs::write(root.join(&path), "needle ".repeat(65)).unwrap();
        let current = plant.read(&path).unwrap();
        let limited = find(&plant, &path, current.version, "needle", &cancel).unwrap();
        assert_eq!(limited.offsets.len(), 64);
        assert!(limited.incomplete);
        let overlap = format!("{}aaaaa", "x".repeat(8190));
        fs::write(root.join(&path), &overlap).unwrap();
        let current = plant.read(&path).unwrap();
        let found = find(&plant, &path, current.version, "aa", &cancel).unwrap();
        assert_eq!(found.offsets, vec![8190, 8192]);
        fs::remove_dir_all(root).unwrap();
    }
}
