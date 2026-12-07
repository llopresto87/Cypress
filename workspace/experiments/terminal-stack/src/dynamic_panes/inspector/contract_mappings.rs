//! Literal local test-design rows whose authored Covers cell names a selected contract.

use super::{
    catalog::{CatalogView, Row},
    record_metadata::Record,
    source_prefix, spec_contracts, spec_criteria,
};
use crate::{
    markdown_tables,
    plant::{CatalogEntry, Plant},
};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag};
use std::{io, ops::Range, sync::atomic::AtomicBool};

const SCAN_BYTES: usize = 4 * 1024 * 1024;
const ROW_LIMIT: usize = 1024;
const PREVIEW_BYTES: usize = 640;

fn authored_covers(cell: &str, slug: &str) -> Option<bool> {
    if cell.trim().is_empty() {
        return Some(false);
    }
    let mut matched = false;
    for value in cell.split(',') {
        let value = value.trim();
        let name = value
            .strip_prefix('`')
            .and_then(|quoted| quoted.strip_suffix('`'))
            .map_or(value, str::trim);
        if !spec_contracts::is_contract_slug(name) {
            // Validate the entire cell before reporting a match. Commas
            // inside a link or code span do not separate authored slugs.
            return None;
        }
        matched |= name == slug;
    }
    Some(matched)
}

fn preview(raw: &str) -> String {
    let raw = raw.trim_end_matches(['\r', '\n']);
    let end = raw.floor_char_boundary((PREVIEW_BYTES - '…'.len_utf8()).min(raw.len()));
    let mut text: String = raw[..end]
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    if end < raw.len() {
        text.push('…');
    }
    text
}

struct Mappings<'a> {
    heading: Option<usize>,
    rows: Vec<(usize, &'a str)>,
    incomplete: bool,
}

fn table_rows<'a>(
    text: &'a str,
    offset: usize,
    slug: &str,
    cancel: &AtomicBool,
    rows: &mut Vec<(usize, &'a str)>,
) -> io::Result<(bool, bool)> {
    let extracted = markdown_tables::extract(text, cancel)?;
    let [table] = extracted.tables.as_slice() else {
        return Ok((false, true));
    };
    if extracted.incomplete {
        return Ok((false, true));
    }
    let mut columns = table.header.cells.iter().enumerate().filter(|(_, header)| {
        text[(*header).clone()]
            .trim()
            .eq_ignore_ascii_case("Covers")
    });
    let Some((covers, _)) = columns.next() else {
        return Ok((false, false));
    };
    if columns.next().is_some() {
        return Ok((false, true));
    }
    let mut incomplete = false;
    for row in &table.rows {
        source_prefix::active(cancel)?;
        match row
            .cells
            .get(covers)
            .and_then(|cell| authored_covers(&text[cell.clone()], slug))
        {
            Some(true) => {
                if rows.len() == ROW_LIMIT {
                    return Ok((true, true));
                }
                rows.push((offset + row.source.start, &text[row.source.clone()]));
            }
            Some(false) => {}
            None => incomplete = true,
        }
    }
    Ok((true, incomplete))
}

fn project<'a>(text: &'a str, slug: &str, cancel: &AtomicBool) -> io::Result<Mappings<'a>> {
    source_prefix::active(cancel)?;
    let mut mappings = Mappings {
        heading: None,
        rows: Vec::new(),
        incomplete: false,
    };
    let Some(body) = source_prefix::markdown_body(text) else {
        mappings.incomplete = true;
        return Ok(mappings);
    };
    let base = text.len() - body.len();
    let mut in_section = false;
    let mut table_spans: Vec<Range<usize>> = Vec::new();
    let mut depth = 0;
    for (event, span) in Parser::new_ext(body, Options::ENABLE_TABLES).into_offset_iter() {
        source_prefix::active(cancel)?;
        match event {
            Event::Start(tag) => {
                match tag {
                    Tag::Heading { level, .. } if depth == 0 && level <= HeadingLevel::H2 => {
                        in_section = level == HeadingLevel::H2
                            && source_prefix::atx_heading(&body[span.clone()], "##")
                                .is_some_and(spec_criteria::is_test_design_heading);
                        if in_section && mappings.heading.replace(base + span.start).is_some() {
                            mappings.incomplete = true;
                            return Ok(mappings);
                        }
                    }
                    Tag::Table(_) if depth == 0 && in_section => table_spans.push(span),
                    _ => {}
                }
                depth += 1;
            }
            Event::End(_) => depth -= 1,
            _ => {}
        }
    }

    let mut found_covers = false;
    for span in table_spans {
        source_prefix::active(cancel)?;
        let offset = base + span.start;
        let (supported, incomplete) =
            table_rows(&body[span], offset, slug, cancel, &mut mappings.rows)?;
        found_covers |= supported;
        mappings.incomplete |= incomplete;
    }
    // A legacy or missing mapping table cannot answer an explicit Covers lookup.
    mappings.incomplete |= !found_covers;
    Ok(mappings)
}

pub(super) fn load(
    plant: &Plant,
    record: &Record,
    slug: &str,
    contract_offset: u64,
    cancel: &AtomicBool,
) -> io::Result<CatalogView> {
    let (path, version) = record;
    let entry = CatalogEntry {
        path: path.clone(),
        version: *version,
    };
    plant.validate_single_link_document_version(path, *version)?;
    let (text, truncated) = source_prefix::read(plant, &entry, SCAN_BYTES, cancel)?;
    let mut rows = vec![Row::graph(
        path.clone(),
        "Open specification source".into(),
        Some(*version),
    )];
    let mut incomplete = true;
    if !truncated && spec_contracts::owns_unique_contract(&text, slug, contract_offset, cancel)? {
        let mappings = project(&text, slug, cancel)?;
        incomplete = mappings.incomplete;
        if let Some(offset) = mappings.heading.filter(|_| incomplete) {
            let mut row = Row::graph(
                path.clone(),
                "Open test-design source".into(),
                Some(*version),
            );
            row.offset = Some(offset as u64);
            rows.push(row);
        }
        for (offset, raw) in mappings.rows {
            let label = preview(raw);
            let mut row = Row::graph(
                path.clone(),
                format!("Byte {offset} · {label}"),
                Some(*version),
            );
            row.offset = Some(offset as u64);
            row.record_metadata = Some(label);
            rows.push(row);
        }
    }
    plant.validate_single_link_document_version(path, *version)?;
    source_prefix::active(cancel)?;
    Ok(CatalogView::ready(rows, incomplete))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    const SOURCE: &str = concat!(
        "---\r\nnotes: |\r\n  ## 10. Test design\r\n---\r\n# Specification\r\n\r\n",
        "## 4. Functional contracts\r\n\r\n### Contract: EXACT_CONTRACT\r\n\r\nSource body.\r\n\r\n",
        "## 10. Test mapping\r\n\r\n",
        "| Risk | Test | Covers | Status |\r\n| --- | --- | --- | --- |\r\n",
        "| same file | probe | `EXACT_CONTRACT`, OTHER | dropped: authored |\r\n",
        "| longer | probe | EXACT_CONTRACT_SUFFIX | green |\r\n",
        "| prose | probe | describes EXACT_CONTRACT | green |\r\n\r\n",
        "> | Scope | Covers |\r\n> | --- | --- |\r\n> | Quoted | EXACT_CONTRACT |\r\n\r\n",
        "| Scope | Covers |\r\n| --- | --- |\r\n| Variant header | EXACT_CONTRACT |\r\n",
        "| mixed punctuation | EXACT_CONTRACT; OTHER |\r\n\r\n",
        "## 11. Other\r\n\r\n| Scope | Covers |\r\n| --- | --- |\r\n| Out of scope | EXACT_CONTRACT |\r\n",
    );

    #[test]
    fn contract_mapping_keeps_only_exact_authored_covers_cells_in_test_design() {
        let cancel = AtomicBool::new(false);
        let mapping = project(SOURCE, "EXACT_CONTRACT", &cancel).unwrap();
        assert!(mapping.incomplete);
        assert_eq!(mapping.rows.len(), 2);
        for ((offset, raw), prefix) in mapping.rows.iter().zip(["| same file", "| Variant header"])
        {
            assert!(raw.starts_with(prefix));
            assert!(SOURCE[*offset..].starts_with(prefix));
        }
        assert!(mapping.rows[0].1.contains("dropped: authored"));
        assert_eq!(authored_covers("`EXACT_CONTRACT", "EXACT_CONTRACT"), None);
        assert_eq!(
            authored_covers("SPEC-0001/EXACT_CONTRACT", "EXACT_CONTRACT"),
            None,
        );
    }

    #[test]
    fn contract_mapping_requires_the_entire_covers_cell_to_be_a_slug_list() {
        let source = concat!(
            "## 10. Test design

",
            "| Note | Covers |
| --- | --- |
",
            "| Link | [ref](doc,EXACT_CONTRACT,tail.md) |
",
            "| Code span | `prefix,EXACT_CONTRACT,suffix` |
",
            "| Unsupported after a match | EXACT_CONTRACT, prose value |
",
            "| Supported | OTHER, `EXACT_CONTRACT` |
",
        );
        let rows = project(source, "EXACT_CONTRACT", &AtomicBool::new(false)).unwrap();
        assert!(rows.incomplete);
        assert_eq!(rows.rows.len(), 1);
        assert!(rows.rows[0].1.starts_with("| Supported"));
        assert_eq!(rows.heading, Some(0));
    }

    #[test]
    fn contract_mapping_marks_ambiguous_headers_or_legacy_tables_incomplete() {
        let cancel = AtomicBool::new(false);
        for table in [
            "| Risk | Covers | COVERS |\n| --- | --- | --- |\n| ambiguous | EXACT | EXACT |\n",
            "| Contract / Failure | Test name |\n| --- | --- |\n| EXACT | legacy test |\n",
        ] {
            let text = format!("## 10. Test design\n\n{table}");
            let mappings = project(&text, "EXACT", &cancel).unwrap();
            assert!(mappings.incomplete);
            assert_eq!(mappings.heading, Some(0));
            assert!(mappings.rows.is_empty());
        }
        assert!(
            matches!(project(SOURCE, "EXACT_CONTRACT", &AtomicBool::new(true)), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
    }

    #[test]
    fn contract_mapping_requires_the_unique_versioned_source_contract() {
        let root =
            std::env::temp_dir().join(format!("cypress-contract-mappings-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/specs/SPEC-0001.md");
        fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
        fs::write(root.join(path), SOURCE).unwrap();
        let plant = Plant::open(&root).unwrap();
        let version = plant.single_link_document_version(path).unwrap();
        let cancel = AtomicBool::new(false);
        let record = (path.to_owned(), version);
        let contract = SOURCE.find("### Contract: EXACT_CONTRACT").unwrap() as u64;
        let view = load(&plant, &record, "EXACT_CONTRACT", contract, &cancel).unwrap();
        let row = view
            .visible()
            .iter()
            .find(|row| row.record_metadata.is_some())
            .unwrap();
        assert_eq!(row.offset, Some(SOURCE.find("| same file").unwrap() as u64));
        let opened = plant
            .read_segment(path, row.offset.unwrap(), None, row.version)
            .unwrap();
        assert!(opened.text.starts_with("| same file"));

        let duplicate = SOURCE.replace(
            "Source body.",
            "Source body.\r\n\r\n### Contract: EXACT_CONTRACT\r\n\r\nSecond body.",
        );
        fs::write(root.join(path), duplicate).unwrap();
        assert!(load(&plant, &record, "EXACT_CONTRACT", contract, &cancel).is_err());
        let current = (
            path.to_owned(),
            plant.single_link_document_version(path).unwrap(),
        );
        assert!(matches!(
            load(&plant, &current, "EXACT_CONTRACT", contract, &cancel),
            Ok(CatalogView::Ready { paths, incomplete: true, .. }) if paths.len() == 1
        ));
        fs::remove_dir_all(&root).unwrap();
    }
}
