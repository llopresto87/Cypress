//! Source navigation for authored API, architecture, data, and evaluation documents.

use super::{
    catalog::{CatalogView, Row},
    record_metadata::Record,
    source_prefix,
};
use crate::plant::{CatalogEntry, Collection, Plant};
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag};
use std::{
    io,
    path::{Component, Path},
    sync::atomic::AtomicBool,
};

const SCAN_BYTES: usize = 4 * 1024 * 1024;
const ENTRY_LIMIT: usize = 1024;
const PREVIEW_BYTES: usize = 480;

fn in_collection(path: &Path, collection: Collection) -> bool {
    let directory = match collection {
        Collection::Api => "docs/graph/api",
        Collection::Architecture => "docs/graph/architecture",
        Collection::Data => "docs/graph/data",
        Collection::Evaluations => "docs/graph/evaluations",
        _ => return false,
    };
    path.strip_prefix(directory).is_ok_and(|relative| {
        relative
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
            && relative
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
    })
}

struct Entry<'a> {
    offset: usize,
    kind: &'static str,
    raw: &'a str,
}

fn project<'a>(text: &'a str, cancel: &AtomicBool) -> io::Result<(Vec<Entry<'a>>, bool)> {
    source_prefix::active(cancel)?;
    let Some(body) = source_prefix::markdown_body(text) else {
        return Ok((Vec::new(), true));
    };
    let base = text.len() - body.len();
    let mut entries = Vec::new();
    let mut containers = Vec::new();
    for (event, span) in Parser::new_ext(body, Options::ENABLE_TABLES).into_offset_iter() {
        source_prefix::active(cancel)?;
        let kind = match event {
            Event::Start(tag) => {
                let kind = match (&tag, containers.as_slice()) {
                    (Tag::Heading { .. }, []) => Some("Heading"),
                    (Tag::CodeBlock(CodeBlockKind::Fenced(_)), []) => Some("Fenced example"),
                    (Tag::Item, [Tag::List(_)]) => Some("List item"),
                    (Tag::TableHead, [Tag::Table(_)]) => Some("Table headings"),
                    (Tag::TableRow, [Tag::Table(_)]) => Some("Table row"),
                    _ => None,
                };
                containers.push(tag);
                kind
            }
            Event::End(_) => {
                containers.pop();
                None
            }
            _ => None,
        };
        if let Some(kind) = kind {
            if entries.len() == ENTRY_LIMIT {
                return Ok((entries, true));
            }
            entries.push(Entry {
                offset: base + span.start,
                kind,
                raw: &body[span],
            });
        }
    }
    Ok((entries, false))
}

/// What an outline row says: a heading is its text indented by its level; any
/// other entry names its kind first. Where the entry sits in the file is the row's
/// tooltip, not part of the line.
fn outline_caption(kind: &str, shown: &str, section_level: usize) -> String {
    if kind != "Heading" {
        // A row under a heading sits one step in from it. A list marker is
        // dropped: the kind already says it is an item.
        let shown = if kind == "List item" { without_list_marker(shown) } else { shown };
        return format!("{}{kind} · {shown}", "  ".repeat(section_level.min(6)));
    }
    let marks = shown.chars().take_while(|ch| *ch == '#').count();
    let text = shown[marks..].trim();
    let text = if text.is_empty() { shown } else { text };
    // Two spaces per level below the first keep the nesting visible.
    format!("{}{}", "  ".repeat(marks.saturating_sub(1).min(5)), text)
}

/// `- item`, `* item`, `+ item` and `3. item` without the marker.
fn without_list_marker(line: &str) -> &str {
    let trimmed = line.trim_start();
    if let Some(rest) = ["- ", "* ", "+ "].iter().find_map(|marker| trimmed.strip_prefix(marker)) {
        return rest.trim_start();
    }
    let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 {
        if let Some(rest) = trimmed[digits..].strip_prefix(". ").or_else(|| trimmed[digits..].strip_prefix(") ")) {
            return rest.trim_start();
        }
    }
    line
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

pub(super) fn load(
    plant: &Plant,
    collection: Collection,
    record: &Record,
    cancel: &AtomicBool,
) -> io::Result<CatalogView> {
    let (path, version) = record;
    if !in_collection(path, collection) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Not an authored document within this collection",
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
        "Open document source".into(),
        Some(*version),
    )];
    let mut section_level = 0;
    for entry in entries {
        source_prefix::active(cancel)?;
        let line = entry.raw.split(['\r', '\n']).next().unwrap_or_default();
        let shown = preview(line);
        if entry.kind == "Heading" {
            section_level = shown.chars().take_while(|ch| *ch == '#').count();
        }
        let caption = outline_caption(entry.kind, &shown, section_level);
        let mut row = Row::graph(path.clone(), caption, Some(*version));
        row.offset = Some(entry.offset as u64);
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
        "---\r\nnotes: |\r\n  ## Metadata text\r\n---\r\n",
        "# Data contract\r\n\r\n",
        "## Fields\r\n\r\n",
        "| Name | Type |\r\n| --- | --- |\r\n| authored | literal |\r\n\r\n",
        "- Downstream: recorded consumer\r\n  Authored continuation\r\n\r\n",
        "> ## Quoted image\r\n\r\n",
        "```yaml\r\n## Fenced heading\r\n```\r\n",
    );

    #[test]
    fn document_structure_keeps_exact_authorial_source_anchors() {
        let (entries, limited) = project(SOURCE, &AtomicBool::new(false)).unwrap();
        assert!(!limited);
        let expected = [
            ("Heading", "# Data contract"),
            ("Heading", "## Fields"),
            ("Table headings", "| Name | Type |"),
            ("Table row", "| authored | literal |"),
            ("List item", "- Downstream: recorded consumer"),
            ("Fenced example", "```yaml"),
        ];
        assert_eq!(entries.len(), expected.len());
        for (entry, (kind, literal)) in entries.iter().zip(expected) {
            assert_eq!(entry.kind, kind);
            assert_eq!(entry.offset, SOURCE.find(literal).unwrap());
            assert!(entry.raw.starts_with(literal));
        }
    }

    #[test]
    fn outline_rows_show_the_heading_text_indented_by_level() {
        assert_eq!(outline_caption("Heading", "# Data contract", 0), "Data contract");
        assert_eq!(outline_caption("Heading", "## Fields", 0), "  Fields");
        assert_eq!(outline_caption("Heading", "#### Deep", 0), "      Deep");
        assert_eq!(outline_caption("Heading", "Setext title", 0), "Setext title");
        // A list item drops its marker and sits under its section.
        assert_eq!(
            outline_caption("List item", "- item one", 2),
            "    List item · item one"
        );
        assert_eq!(without_list_marker("3. third"), "third");
        assert_eq!(without_list_marker("plain"), "plain");
        assert_eq!(
            outline_caption("Table row", "| a | b |", 0),
            "Table row · | a | b |"
        );
        // The byte offset is not in the line.
        assert!(!outline_caption("Heading", "## Fields", 0).contains("Byte"));
    }

    #[test]
    fn document_structure_scope_limits_and_cancellation() {
        for (collection, directory, other_directory) in [
            (Collection::Api, "api", "architecture"),
            (Collection::Architecture, "architecture", "data"),
            (Collection::Data, "data", "api"),
            (Collection::Evaluations, "evaluations", "data"),
        ] {
            for path in [
                format!("docs/graph/{directory}"),
                format!("docs/graph/{directory}/../decisions/out.md"),
                format!("docs/graph/{directory}/notes.txt"),
                format!("docs/graph/{other_directory}/notes.md"),
            ] {
                assert!(!in_collection(Path::new(&path), collection), "{path}");
            }
            let valid = format!("docs/graph/{directory}/sub/notes.MD");
            assert!(in_collection(Path::new(&valid), collection), "{valid}");
        }
        let source = "# Fixture heading\n\n".repeat(ENTRY_LIMIT + 1);
        let (entries, limited) = project(&source, &AtomicBool::new(false)).unwrap();
        assert_eq!(entries.len(), ENTRY_LIMIT);
        assert!(limited);
        assert!(matches!(
            project(&source, &AtomicBool::new(true)),
            Err(error) if error.kind() == io::ErrorKind::Interrupted
        ));
    }

    #[test]
    fn document_structure_source_open_uses_exact_version() {
        let root =
            std::env::temp_dir().join(format!("cypress-data-structure-{}", std::process::id()));
        let path = Path::new("docs/graph/evaluations/results/fixture.md");
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
        fs::write(root.join(path), SOURCE).unwrap();
        let plant = Plant::open(&root).unwrap();
        let version = plant.single_link_document_version(path).unwrap();
        let record = (path.to_owned(), version);
        let cancel = AtomicBool::new(false);
        let view = load(&plant, Collection::Evaluations, &record, &cancel).unwrap();
        assert!(matches!(
            load(&plant, Collection::Data, &record, &cancel),
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied
        ));
        let row = &view.visible()[5];
        let offset = SOURCE.find("- Downstream: recorded consumer").unwrap() as u64;
        assert_eq!(row.offset, Some(offset));
        assert!(row
            .record_metadata
            .as_deref()
            .unwrap()
            .starts_with("First line only · See source"));
        let opened = plant.read_segment(path, offset, None, row.version).unwrap();
        assert!(opened.text.starts_with("- Downstream: recorded consumer"));
        fs::write(root.join(path), "# Replaced\n").unwrap();
        assert!(load(&plant, Collection::Evaluations, &record, &cancel).is_err());
        assert!(plant.read_segment(path, offset, None, row.version).is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
