//! Literal navigation of declared values and specification data shapes.

use super::{
    catalog::{CatalogView, Row},
    record_metadata::Record,
    source_prefix,
};
use crate::{
    markdown_tables,
    plant::{CatalogEntry, Plant},
};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::{io, sync::atomic::AtomicBool};

const SCAN_BYTES: usize = 4 * 1024 * 1024;
const ENTRY_LIMIT: usize = 2048;
const FIELD_BYTES: usize = 480;
const VALUE_FIELDS: [&str; 3] = ["Value", "Kind", "Where"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Contracts,
    DeclaredValues,
    DataShapes,
}

struct Entry {
    offset: usize,
    caption: String,
    tooltip: String,
}

fn first_line(raw: &str) -> &str {
    raw.split(['\r', '\n']).next().unwrap_or_default()
}

fn preview(raw: &str) -> String {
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

fn source_entry(offset: usize, caption: String, raw: &str) -> Entry {
    let line = first_line(raw);
    let shown = preview(line);
    let tooltip = if raw[line.len()..].trim().is_empty() {
        shown
    } else {
        format!("First line only · See source\n{shown}")
    };
    Entry {
        offset,
        caption,
        tooltip,
    }
}

fn add_unprojected_table(raw: &str, offset: usize, entries: &mut Vec<Entry>) {
    if entries.len() < ENTRY_LIMIT {
        entries.push(source_entry(
            offset,
            "Declared values table · See source".into(),
            raw,
        ));
    }
}

fn add_declared_table(
    raw: &str,
    offset: usize,
    entries: &mut Vec<Entry>,
    cancel: &AtomicBool,
) -> io::Result<bool> {
    let parsed = markdown_tables::extract(raw, cancel)?;
    if parsed.incomplete || parsed.tables.is_empty() {
        add_unprojected_table(raw, offset, entries);
        return Ok(true);
    }
    let mut incomplete = false;
    for table in parsed.tables {
        let columns =
            VALUE_FIELDS.map(|field| {
                let mut matching =
                    table.header.cells.iter().enumerate().filter(|(_, span)| {
                        raw[(*span).clone()].trim().eq_ignore_ascii_case(field)
                    });
                let (index, _) = matching.next()?;
                matching.next().is_none().then_some(index)
            });
        let [Some(value), Some(kind), Some(location)] = columns else {
            let start = table.source.start;
            add_unprojected_table(&raw[table.source], offset + start, entries);
            incomplete = true;
            continue;
        };
        for row in table.rows {
            source_prefix::active(cancel)?;
            if entries.len() == ENTRY_LIMIT {
                incomplete = true;
                break;
            }
            let [value, kind, location] = [value, kind, location].map(|column| {
                row.cells
                    .get(column)
                    .map_or_else(String::new, |span| preview(raw[span.clone()].trim()))
            });
            entries.push(Entry {
                offset: offset + row.source.start,
                caption: format!("Declared value · {value}"),
                tooltip: format!("Value · {value}\nKind · {kind}\nWhere · {location}"),
            });
        }
    }
    Ok(incomplete)
}

fn project(text: &str, cancel: &AtomicBool) -> io::Result<(Vec<Entry>, bool)> {
    source_prefix::active(cancel)?;
    let Some(body) = source_prefix::markdown_body(text) else {
        return Ok((Vec::new(), true));
    };
    let base = text.len() - body.len();
    let mut scope = None;
    let mut in_shapes_table = false;
    let mut depth = 0;
    let mut entries = Vec::new();
    let mut incomplete = false;
    for (event, span) in Parser::new_ext(body, Options::ENABLE_TABLES).into_offset_iter() {
        source_prefix::active(cancel)?;
        let offset = base + span.start;
        let raw = &body[span];
        let caption = match event {
            Event::Start(tag) => {
                let caption = match tag {
                    Tag::Heading { level, .. } if depth == 0 && level <= HeadingLevel::H2 => {
                        let title = (level == HeadingLevel::H2)
                            .then(|| source_prefix::atx_heading(raw, "##"))
                            .flatten();
                        scope = if title.is_some_and(|title| {
                            title.eq_ignore_ascii_case("4. Functional contracts")
                        }) {
                            Some(Scope::Contracts)
                        } else if title
                            .is_some_and(|title| title.eq_ignore_ascii_case("6. Data shapes"))
                        {
                            Some(Scope::DataShapes)
                        } else {
                            None
                        };
                        title
                            .filter(|_| scope == Some(Scope::DataShapes))
                            .map(preview)
                    }
                    Tag::Heading {
                        level: HeadingLevel::H3,
                        ..
                    } if depth == 0
                        && matches!(scope, Some(Scope::Contracts | Scope::DeclaredValues)) =>
                    {
                        let title = source_prefix::atx_heading(raw, "###")
                            .filter(|title| title.eq_ignore_ascii_case("Declared values"));
                        scope = if title.is_some() {
                            Some(Scope::DeclaredValues)
                        } else {
                            Some(Scope::Contracts)
                        };
                        title.map(preview)
                    }
                    Tag::Heading {
                        level: HeadingLevel::H3 | HeadingLevel::H4,
                        ..
                    } if depth == 0 && scope == Some(Scope::DataShapes) => {
                        Some(preview(first_line(raw)))
                    }
                    Tag::Table(_) if depth == 0 && scope == Some(Scope::DeclaredValues) => {
                        incomplete |= add_declared_table(raw, offset, &mut entries, cancel)?;
                        None
                    }
                    Tag::Item if depth == 1 && scope == Some(Scope::DeclaredValues) => {
                        first_line(raw)
                            .trim_start()
                            .strip_prefix(['-', '+', '*'])
                            .map(str::trim_start)
                            .filter(|text| {
                                text.starts_with("**Check:**") || text.starts_with("Check:")
                            })
                            .map(|_| preview(first_line(raw)))
                    }
                    Tag::Table(_) if depth == 0 && scope == Some(Scope::DataShapes) => {
                        in_shapes_table = true;
                        None
                    }
                    Tag::TableHead if depth == 1 && in_shapes_table => {
                        Some("Data shapes table header".into())
                    }
                    Tag::TableRow if depth == 1 && in_shapes_table => {
                        Some(format!("Data shapes row · {}", preview(first_line(raw))))
                    }
                    Tag::CodeBlock(CodeBlockKind::Fenced(info))
                        if depth == 0 && scope == Some(Scope::DataShapes) =>
                    {
                        Some(if info.is_empty() {
                            "Fenced source".into()
                        } else {
                            format!("Fenced source · {}", preview(&info))
                        })
                    }
                    Tag::Paragraph if depth == 0 && scope == Some(Scope::DataShapes) => {
                        Some(preview(first_line(raw)))
                    }
                    _ => None,
                };
                depth += 1;
                caption
            }
            Event::End(tag) => {
                depth -= 1;
                if depth == 0 && tag == TagEnd::Table {
                    in_shapes_table = false;
                }
                None
            }
            _ => None,
        };
        if let Some(caption) = caption {
            if entries.len() == ENTRY_LIMIT {
                return Ok((entries, true));
            }
            entries.push(source_entry(offset, caption, raw));
        }
    }
    Ok((entries, incomplete))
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
        let caption = format!("{} · Byte {}", entry.caption, entry.offset);
        let mut row = Row::graph(path.clone(), caption, Some(*version));
        row.offset = Some(entry.offset as u64);
        row.record_metadata = Some(entry.tooltip);
        rows.push(row);
    }
    Ok(CatalogView::ready(rows, limited || truncated))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    const DECLARED: &str = concat!(
        "| Where | Value | Kind |\r\n",
        "| --- | --- | --- |\r\n",
        "| docs/example.md | Étiquette | label |\r\n",
    );
    const DATA: &str = concat!(
        "| Field | Shape |\r\n| --- | --- |\r\n| count | authored number |\r\n",
        "\r\n```yaml\r\n## Ignored heading inside fence\r\ncount: 1\r\n```\r\n",
    );

    #[test]
    fn values_navigation_keeps_canonical_sections_fields_and_literal_source() {
        let quoted = DATA
            .lines()
            .map(|line| format!("> {line}\r\n"))
            .collect::<String>();
        let text = format!(
            "---\r\nnotes: |\r\n  ## 6. Data shapes\r\n---\r\n# Specification\r\n\r\n\
             ## 4. Functional contracts\r\n\r\n### Declared values\r\n\r\n{DECLARED}\r\n\
             - **Check:** authored command reference\r\n\r\n### Contract: ELSEWHERE\r\n\r\n{DECLARED}\r\n\
             ## 6. Data shapes\r\n\r\n### Readable shape\r\n\r\n{quoted}\r\n{DATA}\r\n\
             ## 6. Other shape section\r\n\r\n{DATA}",
        );
        let cancel = AtomicBool::new(false);
        let (entries, incomplete) = project(&text, &cancel).unwrap();
        assert!(!incomplete);
        assert_eq!(entries.len(), 8);
        assert_eq!(entries[0].caption, "Declared values");
        assert_eq!(entries[1].caption, "Declared value · Étiquette");
        assert_eq!(
            entries[1].tooltip,
            "Value · Étiquette\nKind · label\nWhere · docs/example.md"
        );
        assert!(text[entries[1].offset..].starts_with("| docs/example.md"));
        assert!(entries[2].caption.ends_with("authored command reference"));
        assert_eq!(entries[3].caption, "6. Data shapes");
        assert_eq!(entries[5].caption, "Data shapes table header");
        assert!(entries[6].caption.contains("| count | authored number |"));
        assert_eq!(entries[7].caption, "Fenced source · yaml");
        assert!(entries[7]
            .tooltip
            .starts_with("First line only · See source"));
        assert!(text[entries[7].offset..].starts_with("```yaml\r\n## Ignored heading"));
    }

    #[test]
    fn values_reports_unprojected_tables_and_preserves_exact_source_anchors() {
        let missing = "| Value | Kind |\n| --- | --- |\n| missing | label |\n";
        let duplicate = concat!(
            "| Value | VALUE | Kind | Where |\n",
            "| --- | --- | --- | --- |\n",
            "| first | second | label | fixture |\n",
        );
        let cancel = AtomicBool::new(false);
        for (tables, expected_rows) in [
            (missing.to_owned(), 2),
            (format!("{duplicate}\n{DECLARED}"), 3),
        ] {
            let text = format!("## 4. Functional contracts\n\n### Declared values\n\n{tables}");
            let (entries, incomplete) = project(&text, &cancel).unwrap();
            assert!(incomplete);
            assert_eq!(entries.len(), expected_rows);
            let fallback = &entries[1];
            assert_eq!(fallback.caption, "Declared values table · See source");
            assert_eq!(fallback.offset, text.find("| Value").unwrap());
            assert!(fallback.tooltip.contains("| Value |"));
        }
    }

    #[test]
    fn values_caps_entries_and_checks_cancellation() {
        let text = format!(
            "## 6. Data shapes\n\n{}",
            "### Authored subsection\n\n".repeat(ENTRY_LIMIT + 1)
        );
        assert!(
            matches!(project(&text, &AtomicBool::new(false)), Ok((entries, true)) if entries.len() == ENTRY_LIMIT)
        );
        assert!(
            matches!(project(&text, &AtomicBool::new(true)), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
    }

    #[test]
    fn values_open_exact_versioned_table_and_fence_source() {
        let root = std::env::temp_dir().join(format!("cypress-spec-values-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/specs/SPEC-0001.md");
        fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
        let source = format!(
            "## 4. Functional contracts\r\n\r\n### Declared values\r\n\r\n{DECLARED}\r\n## 6. Data shapes\r\n\r\n{DATA}",
        );
        fs::write(root.join(path), &source).unwrap();
        let plant = Plant::open(&root).unwrap();
        let version = plant.single_link_document_version(path).unwrap();
        let record = (path.to_owned(), version);
        let cancel = AtomicBool::new(false);
        let view = load(&plant, &record, &cancel).unwrap();
        let rows = view.visible();
        for (row, authored) in [
            (&rows[2], "| docs/example.md"),
            (rows.last().unwrap(), "```yaml"),
        ] {
            assert_eq!(row.offset, Some(source.find(authored).unwrap() as u64));
            let exact = plant
                .read_segment(path, row.offset.unwrap(), None, row.version)
                .unwrap();
            assert!(exact.text.starts_with(authored));
        }
        fs::write(root.join(path), "# Replaced\n").unwrap();
        assert!(load(&plant, &record, &cancel).is_err());
        assert!(plant
            .read_segment(path, rows[2].offset.unwrap(), None, rows[2].version)
            .is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
