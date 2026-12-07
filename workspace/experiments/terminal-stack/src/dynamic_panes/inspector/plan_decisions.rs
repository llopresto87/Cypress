//! Literal fields from the default plan's authored decision table.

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
use std::{io, path::Path, sync::atomic::AtomicBool};

const PLAN_PATH: &str = "docs/graph/plans/grill.md";
const SCAN_BYTES: usize = 4 * 1024 * 1024;
const ROW_LIMIT: usize = 1024;
const FIELD_BYTES: usize = 480;
const FIELDS: [&str; 7] = [
    "Decision",
    "Rationale",
    "Evidence",
    "Reversibility",
    "Refutation",
    "ADR",
    "Date",
];
const OPTIONAL_FIELD: &str = "Refutation";

struct DecisionSection<'a> {
    offset: usize,
    table: Option<(usize, &'a str)>,
    ambiguous: bool,
}

fn locate_section<'a>(
    text: &'a str,
    cancel: &AtomicBool,
) -> io::Result<(Option<DecisionSection<'a>>, bool)> {
    source_prefix::active(cancel)?;
    let Some(body) = source_prefix::markdown_body(text) else {
        return Ok((None, true));
    };
    let base = text.len() - body.len();
    let mut section: Option<DecisionSection<'a>> = None;
    let mut in_section = false;
    let mut depth = 0;
    for (event, span) in Parser::new_ext(body, Options::ENABLE_TABLES).into_offset_iter() {
        source_prefix::active(cancel)?;
        match event {
            Event::Start(tag) => {
                match tag {
                    Tag::Heading { level, .. } if depth == 0 && level <= HeadingLevel::H2 => {
                        in_section = level == HeadingLevel::H2
                            && source_prefix::atx_heading(&body[span.clone()], "##").is_some_and(
                                |title| title.eq_ignore_ascii_case("6. Decisions Made"),
                            );
                        if in_section {
                            if let Some(existing) = &mut section {
                                existing.ambiguous = true;
                                break;
                            }
                            section = Some(DecisionSection {
                                offset: base + span.start,
                                table: None,
                                ambiguous: false,
                            });
                        }
                    }
                    Tag::Table(_) if depth == 0 && in_section => {
                        let section = section.as_mut().expect("entered Decisions Made section");
                        if section.table.is_some() {
                            section.ambiguous = true;
                            break;
                        }
                        section.table = Some((base + span.start, &body[span]));
                    }
                    _ => {}
                }
                depth += 1;
            }
            Event::End(_) => depth -= 1,
            _ => {}
        }
    }
    Ok((section, false))
}

struct AuthoredRow {
    offset: usize,
    decision: String,
    tooltip: String,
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

fn table_rows(
    raw: &str,
    offset: usize,
    cancel: &AtomicBool,
) -> io::Result<(Vec<AuthoredRow>, bool)> {
    let tables = markdown_tables::extract(raw, cancel)?;
    let [table] = tables.tables.as_slice() else {
        return Ok((Vec::new(), true));
    };
    if tables.incomplete {
        return Ok((Vec::new(), true));
    }
    let mut columns = Vec::new();
    for field in FIELDS {
        let mut matches = table
            .header
            .cells
            .iter()
            .enumerate()
            .filter(|(_, span)| raw[(*span).clone()].trim().eq_ignore_ascii_case(field));
        if let Some((column, _)) = matches.next() {
            if matches.next().is_some() {
                return Ok((Vec::new(), true));
            }
            columns.push((field, column));
        } else if field != OPTIONAL_FIELD {
            return Ok((Vec::new(), true));
        }
    }
    let mut rows = Vec::new();
    for row in table.rows.iter().take(ROW_LIMIT) {
        source_prefix::active(cancel)?;
        let value = |column| {
            row.cells
                .get(column)
                .map_or_else(String::new, |span: &std::ops::Range<usize>| {
                    preview(&raw[span.clone()])
                })
        };
        let decision = value(columns[0].1);
        let tooltip = columns
            .iter()
            .map(|(field, column)| format!("{field} · {}", value(*column)))
            .collect::<Vec<_>>()
            .join("\n");
        rows.push(AuthoredRow {
            offset: offset + row.source.start,
            decision,
            tooltip,
        });
    }
    Ok((rows, table.rows.len() > ROW_LIMIT))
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
    let (section, malformed) = locate_section(&text, cancel)?;
    let mut incomplete = truncated || malformed;
    let mut rows = vec![Row::graph(
        path.clone(),
        "Open plan source".into(),
        Some(*version),
    )];
    if let Some(section) = section {
        incomplete |= section.ambiguous;
        let mut heading = Row::graph(
            path.clone(),
            "6. Decisions Made · See source".into(),
            Some(*version),
        );
        heading.offset = Some(section.offset as u64);
        rows.push(heading);
        if !incomplete {
            if let Some((offset, raw)) = section.table {
                let (authored, limited) = table_rows(raw, offset, cancel)?;
                incomplete |= limited;
                rows.extend(authored.into_iter().map(|record| {
                    let caption =
                        format!("Decision · {} · Byte {}", record.decision, record.offset);
                    let mut row = Row::graph(path.clone(), caption, Some(*version));
                    row.offset = Some(record.offset as u64);
                    row.record_metadata = Some(record.tooltip);
                    row
                }));
            }
        }
    }
    plant.validate_single_link_document_version(path, *version)?;
    source_prefix::active(cancel)?;
    Ok(CatalogView::ready(rows, incomplete))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const LEGACY: &str = concat!(
        "| Decision | Rationale | Evidence | Reversibility | ADR | Date |\r\n",
        "| --- | --- | --- | --- | --- | --- |\r\n",
        "| Échantillon | rationale text | raw proof | recorded | ADR-0001 | 2026-03-01 |\r\n",
    );
    const CURRENT: &str = concat!(
        "| Date | Decision | Rationale | Evidence | Reversibility | Refutation | ADR |\n",
        "| --- | --- | --- | --- | --- | --- | --- |\n",
        "| 2026-03-01 | Current | reason | recorded | literal | raw refutation | ADR-0002 |\n",
    );

    #[test]
    fn plan_decisions_map_authored_fields_for_both_header_shapes() {
        let cancel = AtomicBool::new(false);
        for (table, decision, refutation) in
            [(LEGACY, "Échantillon", false), (CURRENT, "Current", true)]
        {
            let quoted = table
                .lines()
                .map(|line| format!("> {line}\n"))
                .collect::<String>();
            let source = format!(
                "---\nnotes: |\n  ## 6. Decisions Made\n---\n\n## 6. Decisions Made#\n\n{table}\n\n## 6. Decisions Made\n\n{quoted}\n{table}\n\n## 7. Other\n\n{table}",
            );
            let (section, incomplete) = locate_section(&source, &cancel).unwrap();
            assert!(!incomplete);
            let section = section.unwrap();
            assert!(!section.ambiguous);
            let (offset, raw) = section.table.unwrap();
            let (rows, incomplete) = table_rows(raw, offset, &cancel).unwrap();
            assert!(!incomplete);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].decision, decision);
            assert_eq!(
                rows[0].tooltip.contains("Refutation · raw refutation"),
                refutation
            );
            assert!(rows[0].tooltip.contains("Date · 2026-03-01"));
            assert!(source[rows[0].offset..].starts_with(if refutation {
                "| 2026"
            } else {
                "| Échantillon"
            }));
        }
    }

    #[test]
    fn plan_decisions_keeps_ambiguous_or_malformed_tables_source_only() {
        let cancel = AtomicBool::new(false);
        for source in [
            format!("## 6. Decisions Made\n\n{LEGACY}\n{CURRENT}"),
            format!("## 6. Decisions Made\n\n{LEGACY}\n## 6. Decisions Made\n\n{CURRENT}"),
        ] {
            let (section, _) = locate_section(&source, &cancel).unwrap();
            assert!(section.unwrap().ambiguous);
        }
        let duplicate = CURRENT.replace("Refutation", "ADR");
        assert!(matches!(table_rows(&duplicate, 0, &cancel), Ok((rows, true)) if rows.is_empty()));
        let missing = LEGACY.replace("Rationale", "Alternate");
        assert!(matches!(table_rows(&missing, 0, &cancel), Ok((rows, true)) if rows.is_empty()));
        assert!(
            matches!(locate_section(LEGACY, &AtomicBool::new(true)), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
    }

    #[test]
    fn plan_decisions_rows_and_section_open_exact_versioned_source() {
        let root =
            std::env::temp_dir().join(format!("cypress-plan-decisions-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new(PLAN_PATH);
        fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
        let source = format!("# Plan\n\n## 6. Decisions Made\n\n{LEGACY}");
        fs::write(root.join(path), &source).unwrap();
        let plant = Plant::open(&root).unwrap();
        let version = plant.single_link_document_version(path).unwrap();
        let cancel = AtomicBool::new(false);
        let record = (path.to_owned(), version);
        let view = load(&plant, &record, &cancel).unwrap();
        let rows = view.visible();
        for (row, authored) in [
            (&rows[1], "## 6. Decisions Made"),
            (&rows[2], "| Échantillon"),
        ] {
            assert_eq!(row.offset, Some(source.find(authored).unwrap() as u64));
            let exact = plant
                .read_segment(path, row.offset.unwrap(), None, row.version)
                .unwrap();
            assert!(exact.text.starts_with(authored));
        }
        assert!(rows[2]
            .record_metadata
            .as_deref()
            .unwrap()
            .contains("ADR · ADR-0001"));
        assert!(rows[2].graph_origin.is_none());
        fs::write(root.join(path), "# Replaced\n").unwrap();
        assert!(load(&plant, &record, &cancel).is_err());
        assert!(plant
            .read_segment(path, rows[2].offset.unwrap(), None, rows[2].version)
            .is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
