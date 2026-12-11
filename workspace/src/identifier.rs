//! Bounded, read-only literal identifier lookup. Results are source occurrences,
//! not claims about the canonical meaning or ownership of an identifier.
use crate::plant::Plant;
use std::{
    io,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};

const MAX_TOTAL: u64 = 32 * 1024 * 1024;
const MAX_FILE: u64 = 4 * 1024 * 1024;
const MAX_LINE: usize = 32 * 1024;
const MAX_HITS: usize = 64;

#[derive(Debug, Clone)]
pub struct Hit {
    pub path: PathBuf,
    pub line: u64,
    pub offset: u64,
    pub heading: bool,
    pub version: crate::plant::FileVersion,
}
#[derive(Debug, Clone)]
pub struct Results {
    pub hits: Vec<Hit>,
    pub incomplete: bool,
}
#[derive(Debug, Clone)]
pub struct OwnerLookup {
    pub results: Results,
    /// Multiple matching filenames prevent automatic owner selection, even if
    /// a bounded or unreadable scan only found text in one of them.
    pub ambiguous: bool,
    /// The collection listing was bounded or partly unreadable, so a second
    /// matching filename may exist unseen. `results.incomplete` covers only
    /// reading the matching files, so a canonical filename hit found earlier is
    /// never downgraded by an unrelated part of the collection.
    pub listing_incomplete: bool,
}
pub fn filename_identifies(path: &std::path::Path, identifier: &str) -> bool {
    let needle = identifier.to_ascii_lowercase();
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            name.to_ascii_lowercase()
                .strip_prefix(&needle)
                .is_some_and(|suffix| {
                    suffix.starts_with(['-', '_']) || suffix == ".md" || suffix.is_empty()
                })
        })
}
/// Select a possible source from the observed records. Filename matches take
/// precedence; otherwise a unique heading-bearing file is only a candidate.
/// Callers must disclose that incomplete searches cannot prove uniqueness.
pub fn primary_source(results: &Results, identifier: &str) -> Option<usize> {
    let needle = identifier.to_ascii_lowercase();
    let required_collection = if needle.starts_with("adr-") {
        Some("docs/graph/decisions")
    } else if needle.starts_with("spec-") {
        Some("docs/graph/specs")
    } else {
        None
    };
    let mut filename_paths = std::collections::BTreeMap::new();
    for (index, hit) in results.hits.iter().enumerate() {
        if required_collection.is_some_and(|collection| !hit.path.starts_with(collection)) {
            continue;
        }
        if filename_identifies(&hit.path, identifier) {
            let entry = filename_paths.entry(hit.path.clone()).or_insert(index);
            if hit.heading && !results.hits[*entry].heading {
                *entry = index;
            }
        }
    }
    if filename_paths
        .keys()
        .any(|path| path.starts_with("docs/graph"))
    {
        filename_paths.retain(|path, _| path.starts_with("docs/graph"));
    }
    if filename_paths.len() == 1 {
        return filename_paths.into_values().next();
    }
    if !filename_paths.is_empty() {
        return None;
    }
    // A mention, even in a heading, is not the ADR or specification itself.
    if required_collection.is_some() {
        return None;
    }
    let mut headings = std::collections::BTreeMap::new();
    for (index, hit) in results
        .hits
        .iter()
        .enumerate()
        .filter(|(_, hit)| hit.heading)
    {
        headings.entry(hit.path.clone()).or_insert(index);
    }
    if headings.len() == 1 {
        headings.into_values().next()
    } else {
        None
    }
}
fn token_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-') || !b.is_ascii()
}
fn contains_identifier(line: &str, needle: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.match_indices(needle).any(|(start, _)| {
        let end = start + needle.len();
        let bytes = lower.as_bytes();
        let left_compound =
            start >= 2 && matches!(bytes[start - 1], b'.' | b':') && token_byte(bytes[start - 2]);
        let right_compound = end + 1 < bytes.len()
            && matches!(bytes[end], b'.' | b':')
            && token_byte(bytes[end + 1]);
        (start == 0 || (!token_byte(bytes[start - 1]) && !left_compound))
            && (end == lower.len() || (!token_byte(bytes[end]) && !right_compound))
    })
}

/// Find exact token occurrences on demand; limits and unreadable content make
/// the result explicitly incomplete. No source text is retained in results.
pub fn find(plant: &Plant, identifier: &str) -> io::Result<Results> {
    find_cancellable(plant, identifier, &AtomicBool::new(false))
}

pub fn find_cancellable(
    plant: &Plant,
    identifier: &str,
    cancel: &AtomicBool,
) -> io::Result<Results> {
    check_cancel(cancel)?;
    validate_identifier(identifier)?;
    let needle = identifier.to_ascii_lowercase();
    let catalog = plant.list_cancellable(9, cancel)?;
    let mut paths = catalog.paths;
    // Likely source files first, without treating filenames as authority.
    paths.sort_by_key(|p| {
        (
            !p.starts_with("docs/graph"),
            !p.file_name()
                .is_some_and(|n| n.to_string_lossy().to_ascii_lowercase().contains(&needle)),
        )
    });
    scan_paths(plant, &needle, paths, catalog.incomplete, cancel)
}

fn check_cancel(cancel: &AtomicBool) -> io::Result<()> {
    if cancel.load(Ordering::Acquire) {
        Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "Identifier search cancelled",
        ))
    } else {
        Ok(())
    }
}

fn validate_identifier(identifier: &str) -> io::Result<()> {
    if identifier.is_empty()
        || identifier.len() > 128
        || identifier
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '/' || c == '\\')
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid identifier",
        ));
    }
    Ok(())
}

/// Look for an ADR or specification in its established graph collection.
///
/// `None` means the identifier does not have a supported owner convention.
/// Occurrences are drawn only from matching candidate filenames. Callers must
/// check `ambiguous`, `listing_incomplete` and `results.incomplete` before claiming unique ownership;
/// bounded reads can prevent an occurrence from being found in a candidate.
/// An absent owner collection yields an empty result for a supported identifier.
/// This does not resolve other identifier kinds.
pub fn find_owner_cancellable(
    plant: &Plant,
    identifier: &str,
    cancel: &AtomicBool,
) -> io::Result<Option<OwnerLookup>> {
    check_cancel(cancel)?;
    validate_identifier(identifier)?;
    let needle = identifier.to_ascii_lowercase();
    let section = if needle.starts_with("adr-") {
        3
    } else if needle.starts_with("spec-") {
        1
    } else {
        return Ok(None);
    };
    let catalog = plant.list_optional_collection_cancellable(section, cancel)?;
    let paths: Vec<_> = catalog
        .paths
        .into_iter()
        .filter(|path| filename_identifies(path, identifier))
        .collect();
    let ambiguous = paths.len() > 1;
    let results = scan_paths(plant, &needle, paths, false, cancel)?;
    Ok(Some(OwnerLookup {
        results,
        ambiguous,
        listing_incomplete: catalog.incomplete,
    }))
}

fn scan_paths(
    plant: &Plant,
    needle: &str,
    paths: Vec<PathBuf>,
    incomplete: bool,
    cancel: &AtomicBool,
) -> io::Result<Results> {
    let mut result = Results {
        hits: Vec::new(),
        incomplete,
    };
    let mut consumed = 0u64;
    for path in paths {
        check_cancel(cancel)?;
        let mut segment = match plant.read(&path) {
            Ok(segment) => segment,
            Err(_) => {
                result.incomplete = true;
                continue;
            }
        };
        if segment.total > MAX_FILE {
            result.incomplete = true;
            continue;
        }
        let version = segment.version;
        let mut line_number = 1u64;
        let mut line_offset = 0u64;
        let mut pending = String::new();
        let mut skip_line = false;
        loop {
            check_cancel(cancel)?;
            if segment.lossy {
                result.incomplete = true;
                break;
            }
            consumed += segment.end - segment.start;
            if consumed > MAX_TOTAL {
                result.incomplete = true;
                return Ok(result);
            }
            let mut cursor = segment.start;
            for part in segment.text.split_inclusive('\n') {
                let size = part.len() as u64;
                if !skip_line && pending.len() + part.len() > MAX_LINE {
                    pending.clear();
                    skip_line = true;
                    result.incomplete = true;
                }
                if !skip_line {
                    pending.push_str(part);
                }
                cursor += size;
                if part.ends_with('\n') {
                    if !skip_line && contains_identifier(&pending, &needle) {
                        result.hits.push(Hit {
                            path: path.clone(),
                            line: line_number,
                            offset: line_offset,
                            heading: pending.trim_start().starts_with('#'),
                            version,
                        });
                        if result.hits.len() == MAX_HITS {
                            result.incomplete = true;
                            return Ok(result);
                        }
                    }
                    pending.clear();
                    skip_line = false;
                    line_number += 1;
                    line_offset = cursor;
                }
            }
            if segment.end == segment.total {
                if !skip_line && !pending.is_empty() && contains_identifier(&pending, &needle) {
                    result.hits.push(Hit {
                        path: path.clone(),
                        line: line_number,
                        offset: line_offset,
                        heading: pending.trim_start().starts_with('#'),
                        version,
                    });
                    if result.hits.len() == MAX_HITS {
                        result.incomplete = true;
                        return Ok(result);
                    }
                }
                break;
            }
            segment = match plant.read_segment(&path, segment.end, Some(false), Some(version)) {
                Ok(segment) => segment,
                Err(_) => {
                    result.incomplete = true;
                    break;
                }
            };
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};
    #[test]
    fn finds_exact_occurrences_and_offsets_across_segment_boundaries() {
        let root = std::env::temp_dir().join(format!("cypress-id-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/decisions")).unwrap();
        fs::write(
            root.join(".cypress/seed.json"),
            br#"{"seed":"cypress","version":"fixture"}"#,
        )
        .unwrap();
        let path = Path::new("docs/graph/decisions/adr-0034-test.md");
        let source = format!(
            "{}\n# ADR-0034: fixture\nADR-00340 is different\nReference ADR-0034.\n",
            "a".repeat(8188)
        );
        fs::write(root.join(path), &source).unwrap();
        fs::write(root.join("adr-0034-copy.md"), "# ADR-0034: other source\n").unwrap();
        fs::create_dir_all(root.join(".tmp")).unwrap();
        fs::write(root.join(".tmp/adr-0034.md"), "# ADR-0034: temporary\n").unwrap();
        let plant = Plant::open(&root).unwrap();
        let result = find(&plant, "adr-0034").unwrap();
        assert!(!result.incomplete);
        assert_eq!(result.hits.len(), 3);
        assert_eq!(result.hits[0].path, path);
        assert_eq!(result.hits[1].path, path);
        assert_eq!(result.hits[2].path, Path::new("adr-0034-copy.md"));
        assert_eq!(
            (
                result.hits[0].line,
                result.hits[0].offset,
                result.hits[0].heading
            ),
            (2, 8189, true)
        );
        assert_eq!(result.hits[1].line, 4);
        assert_eq!(primary_source(&result, "ADR-0034"), Some(0));
        let unique = Results {
            hits: result.hits[..2].to_vec(),
            incomplete: false,
        };
        assert_eq!(primary_source(&unique, "ADR-0034"), Some(0));
        let mut mention_only = unique.clone();
        for hit in &mut mention_only.hits {
            hit.path = "docs/graph/specs/SPEC-0001.md".into();
        }
        assert_eq!(primary_source(&mention_only, "ADR-0034"), None);
        assert!(find(&plant, "../escape").is_err());
        assert!(contains_identifier("ADR-0034: explanation", "adr-0034"));
        assert!(contains_identifier("ADR-0034.", "adr-0034"));
        assert!(!contains_identifier("SPEC-1.2", "spec-1"));
        assert!(!contains_identifier("namespace:CONTRACT", "contract"));
        assert!(!filename_identifies(
            Path::new("SPEC-0001.2-detail.md"),
            "SPEC-0001"
        ));
        assert!(filename_identifies(Path::new("SPEC-0001.md"), "SPEC-0001"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn scoped_owner_lookup_avoids_unrelated_mentions_and_preserves_ambiguity() {
        let root = std::env::temp_dir().join(format!("cypress-owner-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/decisions")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::write(
            root.join(".cypress/seed.json"),
            br#"{"seed":"cypress","version":"fixture"}"#,
        )
        .unwrap();
        let decision = Path::new("docs/graph/decisions/adr-0034-one.md");
        fs::write(root.join(decision), "# ADR-0034: fixture\nDecision.\n").unwrap();
        fs::write(
            root.join("docs/graph/specs/SPEC-0001.md"),
            "# SPEC-0001\nADR-0034\n".repeat(80),
        )
        .unwrap();
        let plant = Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        assert!(find(&plant, "ADR-0034").unwrap().incomplete);
        let owner = find_owner_cancellable(&plant, "ADR-0034", &cancel)
            .unwrap()
            .unwrap();
        assert!(!owner.ambiguous);
        assert!(!owner.results.incomplete);
        assert_eq!(owner.results.hits.len(), 1);
        assert_eq!(owner.results.hits[0].path, decision);
        assert_eq!(primary_source(&owner.results, "ADR-0034"), Some(0));
        assert!(find_owner_cancellable(&plant, "CONTRACT-1", &cancel)
            .unwrap()
            .is_none());
        fs::write(
            root.join("docs/graph/decisions/adr-0034-two.md"),
            "# ADR-0034: duplicate\n",
        )
        .unwrap();
        let ambiguous = find_owner_cancellable(&plant, "ADR-0034", &cancel)
            .unwrap()
            .unwrap();
        assert!(ambiguous.ambiguous);
        assert_eq!(ambiguous.results.hits.len(), 2);
        assert_eq!(primary_source(&ambiguous.results, "ADR-0034"), None);
        cancel.store(true, Ordering::Release);
        assert_eq!(
            find_owner_cancellable(&plant, "ADR-0034", &cancel)
                .unwrap_err()
                .kind(),
            io::ErrorKind::Interrupted
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn bounded_collection_listing_does_not_hide_the_canonical_filename() {
        let root = std::env::temp_dir().join(format!("cypress-owner-bound-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::write(
            root.join(".cypress/seed.json"),
            br#"{"seed":"cypress","version":"fixture"}"#,
        )
        .unwrap();
        let spec = Path::new("docs/graph/specs/SPEC-0008-example-spec.md");
        fs::write(root.join(spec), "# SPEC-0008: Example\n").unwrap();
        for n in 0..70 {
            fs::write(
                root.join(format!("docs/graph/specs/SPEC-01{n:02}-other.md")),
                "Mentions SPEC-0008.\n",
            )
            .unwrap();
        }
        // A symlink makes the listing incomplete, as an unreadable path would.
        std::os::unix::fs::symlink("elsewhere", root.join("docs/graph/specs/link.md")).unwrap();
        let plant = Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        assert!(find(&plant, "SPEC-0008").unwrap().incomplete);
        let owner = find_owner_cancellable(&plant, "SPEC-0008", &cancel)
            .unwrap()
            .unwrap();
        assert!(owner.listing_incomplete && !owner.ambiguous);
        assert!(!owner.results.incomplete);
        assert_eq!(owner.results.hits.len(), 1);
        assert_eq!(primary_source(&owner.results, "SPEC-0008"), Some(0));
        assert_eq!(owner.results.hits[0].path, spec);
        // Two files carrying the id stay ambiguous.
        fs::write(
            root.join("docs/graph/specs/SPEC-0008-second.md"),
            "# SPEC-0008: Second\n",
        )
        .unwrap();
        let owner = find_owner_cancellable(&plant, "SPEC-0008", &cancel)
            .unwrap()
            .unwrap();
        assert!(owner.ambiguous);
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn absent_owner_collection_allows_occurrence_lookup_but_replaced_graph_fails() {
        let root =
            std::env::temp_dir().join(format!("cypress-owner-missing-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::write(
            root.join(".cypress/seed.json"),
            br#"{"seed":"cypress","version":"fixture"}"#,
        )
        .unwrap();
        let mention = Path::new("docs/graph/specs/SPEC-0001.md");
        fs::write(root.join(mention), "# SPEC-0001\n\nSee ADR-0034.\n").unwrap();

        let plant = Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        assert_eq!(plant.list(3).unwrap_err().kind(), io::ErrorKind::NotFound);
        let owner = find_owner_cancellable(&plant, "ADR-0034", &cancel)
            .unwrap()
            .unwrap();
        assert!(!owner.ambiguous);
        assert!(!owner.results.incomplete);
        assert!(owner.results.hits.is_empty());
        let occurrences = find_cancellable(&plant, "ADR-0034", &cancel).unwrap();
        assert_eq!(occurrences.hits.len(), 1);
        assert_eq!(occurrences.hits[0].path, mention);
        assert_eq!(primary_source(&occurrences, "ADR-0034"), None);

        fs::rename(root.join("docs/graph"), root.join("docs/old-graph")).unwrap();
        fs::create_dir(root.join("docs/graph")).unwrap();
        let error = find_owner_cancellable(&plant, "ADR-0034", &cancel).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(error.to_string().contains("Plant graph changed"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[ignore = "requires explicitly supplied read-only plant paths"]
    fn scoped_lookup_against_explicit_plants() {
        for (variable, identifier) in [
            ("CYPRESS_READONLY_PLANT_CASA", "ADR-0036"),
            ("CYPRESS_READONLY_PLANT_QUICK", "SPEC-0007"),
        ] {
            let root = std::env::var_os(variable).expect("explicit plant path");
            let plant = Plant::open(Path::new(&root)).unwrap();
            let catalog = plant.list(9).unwrap();
            let general = find(&plant, identifier).unwrap();
            println!(
                "{variable} {identifier}: project catalog {} files incomplete={}, general matches {} incomplete={}",
                catalog.paths.len(), catalog.incomplete, general.hits.len(), general.incomplete
            );
            let owner = find_owner_cancellable(&plant, identifier, &AtomicBool::new(false))
                .unwrap()
                .unwrap();
            assert!(!owner.ambiguous, "{identifier}: ambiguous filename");
            assert!(
                !owner.results.incomplete,
                "{identifier}: scoped scan incomplete"
            );
            assert!(primary_source(&owner.results, identifier).is_some());
        }
    }
}
