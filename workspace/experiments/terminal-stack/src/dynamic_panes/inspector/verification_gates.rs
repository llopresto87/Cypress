//! Authored gate table navigation without interpreting or running gate commands.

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
use std::{collections::BTreeSet, io, sync::atomic::AtomicBool};

const SCAN_BYTES: usize = 256 * 1024;
const ROW_LIMIT: usize = 128;
const FIELD_BYTES: usize = 448;
const FIELDS: [&str; 4] = ["Gate", "Command", "Expected outcome", "Trusted since"];

fn field_value(value: &str) -> String {
    let value = value.trim();
    let end = value.floor_char_boundary(value.len().min(FIELD_BYTES - '…'.len_utf8()));
    let mut preview: String = value[..end]
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    if end < value.len() {
        preview.push('…');
    }
    preview
}

struct GateRow {
    offset: usize,
    fields: [String; FIELDS.len()],
}

fn is_gates_heading(raw: &str) -> bool {
    let line = raw.trim_end_matches(['\r', '\n']);
    if let Some(atx) = line.trim_start().strip_prefix("##") {
        let title = atx.trim();
        let without_hashes = title.trim_end_matches('#');
        let title = if without_hashes.ends_with([' ', '\t']) {
            without_hashes.trim_end()
        } else {
            title
        };
        return title.eq_ignore_ascii_case("Gates");
    }
    let Some((title, underline)) = line.split_once(['\r', '\n']) else {
        return false;
    };
    title.trim().eq_ignore_ascii_case("Gates") && underline.trim().bytes().all(|byte| byte == b'-')
}

fn gate_rows(text: &str, cancel: &AtomicBool) -> io::Result<(Vec<GateRow>, bool)> {
    source_prefix::active(cancel)?;
    let Some(body) = source_prefix::markdown_body(text) else {
        return Ok((Vec::new(), true));
    };
    let base = text.len() - body.len();
    let mut depth = 0;
    let mut gates: Option<std::ops::Range<usize>> = None;
    let mut in_gates = false;
    let mut table_offsets = BTreeSet::new();
    for (event, span) in Parser::new_ext(body, Options::ENABLE_TABLES).into_offset_iter() {
        source_prefix::active(cancel)?;
        match event {
            Event::Start(tag) => {
                match tag {
                    Tag::Heading { level, .. } if depth == 0 && level <= HeadingLevel::H2 => {
                        if in_gates {
                            if let Some(section) = &mut gates {
                                section.end = span.start;
                            }
                        }
                        in_gates =
                            level == HeadingLevel::H2 && is_gates_heading(&body[span.clone()]);
                        if in_gates && gates.replace(span.end..body.len()).is_some() {
                            return Ok((Vec::new(), true));
                        }
                    }
                    Tag::Table(_) if depth == 0 && in_gates => {
                        table_offsets.insert(span.start);
                    }
                    _ => {}
                }
                depth += 1;
            }
            Event::End(_) => depth -= 1,
            _ => {}
        }
    }

    let Some(section) = gates else {
        return Ok((Vec::new(), false));
    };
    let origin = section.start;
    let section_text = &body[section];
    let tables = markdown_tables::extract(section_text, cancel)?;
    if tables.incomplete {
        return Ok((Vec::new(), true));
    }
    let mut recognized = None;
    for table in tables.tables {
        source_prefix::active(cancel)?;
        if !table_offsets.contains(&(origin + table.source.start)) {
            continue;
        }
        let mut columns = [None; FIELDS.len()];
        for (index, span) in table.header.cells.iter().enumerate() {
            if let Some(field) = FIELDS.iter().position(|field| {
                section_text[span.clone()]
                    .trim()
                    .eq_ignore_ascii_case(field)
            }) {
                if columns[field].replace(index).is_some() {
                    return Ok((Vec::new(), true));
                }
            }
        }
        if let [Some(gate), Some(command), Some(outcome), Some(trusted)] = columns {
            if recognized
                .replace((table, [gate, command, outcome, trusted]))
                .is_some()
            {
                return Ok((Vec::new(), true));
            }
        }
    }
    let Some((table, columns)) = recognized else {
        return Ok((Vec::new(), false));
    };
    let incomplete = table.rows.len() > ROW_LIMIT;
    let mut rows = Vec::new();
    for row in table.rows.into_iter().take(ROW_LIMIT) {
        source_prefix::active(cancel)?;
        let fields = columns.map(|column| {
            row.cells
                .get(column)
                .map_or_else(String::new, |span| field_value(&section_text[span.clone()]))
        });
        rows.push(GateRow {
            offset: base + origin + row.source.start,
            fields,
        });
    }
    Ok((rows, incomplete))
}

pub(super) fn load(plant: &Plant, record: &Record, cancel: &AtomicBool) -> io::Result<CatalogView> {
    let (path, version) = record;
    let entry = CatalogEntry {
        path: path.clone(),
        version: *version,
    };
    plant.validate_single_link_document_version(path, *version)?;
    let (text, truncated) = source_prefix::read(plant, &entry, SCAN_BYTES, cancel)?;
    // A clipped runbook cannot establish that the authored gate table is unique.
    let (gates, incomplete) = if truncated {
        (Vec::new(), true)
    } else {
        gate_rows(&text, cancel)?
    };
    plant.validate_single_link_document_version(path, *version)?;
    source_prefix::active(cancel)?;
    let mut rows = vec![Row::graph(
        path.clone(),
        "Open verification runbook".into(),
        Some(*version),
    )];
    rows.extend(gates.into_iter().map(|gate| {
        let caption = format!("Byte {} · Gate · {}", gate.offset, gate.fields[0]);
        let mut row = Row::graph(path.clone(), caption, Some(*version));
        row.offset = Some(gate.offset as u64);
        row.record_metadata = Some(
            FIELDS
                .iter()
                .zip(gate.fields)
                .map(|(field, value)| format!("{field} · {value}"))
                .collect::<Vec<_>>()
                .join("\n"),
        );
        row
    }));
    Ok(CatalogView::ready(rows, incomplete))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    const TABLE: &str = concat!(
        "| Gate | Command | Condition | Expected outcome | Notes | Owner | Trusted since |\r\n",
        "| --- | --- | --- | --- | --- | --- | --- |\r\n",
        "| Révision | `fixture-tool aµ\\|b` | nightly | authored exit text | more | fixture | 2026-03-01 |\r\n",
    );

    #[test]
    fn gates_keeps_exact_source_and_named_fields_with_extra_columns() {
        let quoted = TABLE
            .lines()
            .map(|line| format!("> {line}\r\n"))
            .collect::<String>();
        let text = format!(
            "# Verification\r\n\r\n{TABLE}\r\n## Gates\r\n\r\n{quoted}\r\n{TABLE}\r\n## Other\r\n\r\n{TABLE}"
        );
        let cancel = AtomicBool::new(false);
        let (rows, incomplete) = gate_rows(&text, &cancel).unwrap();
        assert!(!incomplete);
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].fields,
            [
                "Révision",
                "`fixture-tool aµ\\|b`",
                "authored exit text",
                "2026-03-01",
            ]
        );
        assert_eq!(
            rows[0].offset,
            text.find("## Gates").unwrap()
                + text[text.find("## Gates").unwrap()..]
                    .find("\r\n| Révision")
                    .unwrap()
                + 2
        );
    }

    #[test]
    fn gates_preserves_literal_hashes_in_headings() {
        let cancel = AtomicBool::new(false);
        for heading in [
            "## Gates#",
            "## Gates###",
            "Gates#\n---",
            "Gates\nextra\n---",
        ] {
            let text = format!("{heading}\n\n{TABLE}");
            assert!(matches!(gate_rows(&text, &cancel), Ok((rows, false)) if rows.is_empty()));
        }
        for heading in ["## Gates ###", "## Gates\t#", "Gates\n---"] {
            let text = format!("{heading}\n\n{TABLE}");
            assert!(matches!(gate_rows(&text, &cancel), Ok((rows, false)) if rows.len() == 1));
        }
    }

    #[test]
    fn gates_rejects_duplicate_required_columns_even_with_a_clean_table() {
        let cancel = AtomicBool::new(false);
        let duplicate = concat!(
            "| Gate | Command | Expected outcome | COMMAND | Trusted since |\n",
            "| --- | --- | --- | --- | --- |\n",
            "| fixture | first | authored | second | — |\n",
        );
        for tables in [
            duplicate.to_owned(),
            format!("{duplicate}\n{TABLE}"),
            format!("{TABLE}\n{duplicate}"),
        ] {
            let text = format!("## Gates\n\n{tables}");
            assert!(matches!(gate_rows(&text, &cancel), Ok((rows, true)) if rows.is_empty()));
        }
    }

    #[test]
    fn gates_reports_ambiguity_and_caps_rows() {
        let cancel = AtomicBool::new(false);
        let multiple = format!("## Gates\r\n\r\n{TABLE}\r\n{TABLE}");
        assert!(matches!(gate_rows(&multiple, &cancel), Ok((rows, true)) if rows.is_empty()));
        let mut capped = String::from("## Gates\n\n| Gate | Command | Expected outcome | Trusted since |\n| --- | --- | --- | --- |\n");
        capped.push_str(&"| same | fixture | documented | — |\n".repeat(ROW_LIMIT + 1));
        assert!(matches!(gate_rows(&capped, &cancel), Ok((rows, true)) if rows.len() == ROW_LIMIT));
        assert!(
            matches!(gate_rows(&multiple, &AtomicBool::new(true)), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
    }

    #[test]
    fn gate_rows_bind_both_exact_offset_and_runbook_version() {
        let root =
            std::env::temp_dir().join(format!("cypress-verification-gates-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/runbooks/verification.md");
        fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
        let content = format!("# Verification\r\n\r\n## Gates\r\n\r\n{TABLE}");
        fs::write(root.join(path), &content).unwrap();
        let plant = Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        let version = plant.single_link_document_version(path).unwrap();
        let view = load(&plant, &(path.to_owned(), version), &cancel).unwrap();
        let row = &view.visible()[1];
        assert_eq!(row.version, Some(version));
        assert!(plant
            .read_segment(path, row.offset.unwrap(), None, row.version)
            .unwrap()
            .text
            .starts_with("| Révision"));
        assert!(row
            .record_metadata
            .as_deref()
            .unwrap()
            .contains("Expected outcome · authored exit text"));
        fs::hard_link(root.join(path), root.join("alias.md")).unwrap();
        assert!(load(&plant, &(path.to_owned(), version), &cancel).is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
