//! Read-only projection of the default plan's authored section 9.

use super::{
    catalog::{plan_id, CatalogView, PlanDependencyCell, Row},
    source_prefix,
};
use crate::plant::{Collection, Plant};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::{io, sync::atomic::AtomicBool};

const SCAN_BYTES: usize = 4 * 1024 * 1024;
const ROW_LIMIT: usize = 1024;
const COLUMN_LIMIT: usize = 20;
const LABEL_BYTES: usize = 448;
const STATUS_BYTES: usize = 512;

pub(super) fn load(plant: &Plant, cancel: &AtomicBool) -> io::Result<CatalogView> {
    let catalog = match plant.list_versioned_cancellable(Collection::DefaultPlan, cancel) {
        Ok(catalog) => catalog,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(CatalogView::Unavailable);
        }
        Err(error) => return Err(error),
    };
    let Some(entry) = catalog.records.into_iter().next() else {
        return Ok(CatalogView::ready(Vec::new(), catalog.incomplete));
    };
    plant.validate_single_link_document_version(&entry.path, entry.version)?;
    let (text, truncated) = source_prefix::read(plant, &entry, SCAN_BYTES, cancel)?;
    let (captions, incomplete, lookup_complete) = plan_rows(&text, cancel)?;
    let lookup_complete = lookup_complete && !truncated && !catalog.incomplete;
    plant.validate_single_link_document_version(&entry.path, entry.version)?;
    source_prefix::active(cancel)?;
    let rows = captions
        .into_iter()
        .map(|(offset, caption, dependency, status)| {
            let mut row = Row::graph(entry.path.clone(), caption, Some(entry.version));
            row.offset = Some(offset as u64);
            row.plan_status = status;
            row.plan_dependency = dependency.map(|mut cell| {
                cell.lookup_complete = lookup_complete;
                cell
            });
            row
        })
        .collect();
    Ok(CatalogView::ready(
        rows,
        catalog.incomplete || truncated || incomplete,
    ))
}

fn heading_text(heading: &str) -> &str {
    heading
        .split(['\r', '\n'])
        .next()
        .unwrap_or_default()
        .trim()
        .trim_start_matches('#')
        .trim_start()
}

fn starts_section_nine(heading: &str) -> bool {
    heading_text(heading)
        .strip_prefix("9.")
        .is_some_and(|tail| tail.starts_with(char::is_whitespace) || tail.is_empty())
}

type ProjectedRow = (usize, String, Option<PlanDependencyCell>, Option<String>);

#[derive(Default)]
struct ProjectedRows {
    rows: Vec<ProjectedRow>,
    incomplete: bool,
    omitted: bool,
    line_breaks: usize,
    last_offset: usize,
}

impl ProjectedRows {
    fn add(
        &mut self,
        text: &str,
        offset: usize,
        headers: &[&str],
        cells: &[&str],
        table: usize,
        status_column: Option<usize>,
    ) {
        if self.rows.len() == ROW_LIMIT {
            self.omitted = true;
            return;
        }
        let bytes = text.as_bytes();
        self.line_breaks += bytes[self.last_offset..offset]
            .iter()
            .enumerate()
            .filter(|&(relative, byte)| {
                *byte == b'\n'
                    || (*byte == b'\r'
                        && bytes.get(self.last_offset + relative + 1) != Some(&b'\n'))
            })
            .count();
        self.last_offset = offset;
        let (caption, shortened) = caption(self.line_breaks + 1, headers, cells);
        self.incomplete |= shortened;
        let status = status_column
            .and_then(|index| cells.get(index))
            .copied()
            .filter(|value| !value.is_empty())
            .and_then(|value| {
                if value.len() > STATUS_BYTES || value.chars().any(char::is_control) {
                    self.incomplete = true;
                    None
                } else {
                    Some(value.to_owned())
                }
            });
        self.rows.push((
            offset,
            caption,
            dependency_cell(headers, cells, table),
            status,
        ));
    }
}

fn plan_rows(text: &str, cancel: &AtomicBool) -> io::Result<(Vec<ProjectedRow>, bool, bool)> {
    source_prefix::active(cancel)?;
    let Some(body) = source_prefix::markdown_body(text) else {
        return Ok((Vec::new(), true, false));
    };
    let base = text.len() - body.len();
    let mut depth = 0;
    let mut in_section = false;
    let mut seen_section = false;
    let mut headers = None;
    let mut table = 0;
    let mut status_column = None;
    let mut full_header = false;
    let mut row = None;
    let mut projected = ProjectedRows::default();
    for (event, span) in Parser::new_ext(body, Options::ENABLE_TABLES).into_offset_iter() {
        source_prefix::active(cancel)?;
        let span = base + span.start..base + span.end;
        match event {
            Event::Start(tag) => {
                match (depth, tag) {
                    (0, Tag::Heading { level, .. }) if level <= HeadingLevel::H2 => {
                        in_section =
                            level == HeadingLevel::H2 && starts_section_nine(&text[span.clone()]);
                        if in_section && std::mem::replace(&mut seen_section, true) {
                            return Ok((Vec::new(), true, false));
                        }
                    }
                    (
                        0,
                        Tag::Heading {
                            level: HeadingLevel::H3,
                            ..
                        },
                    ) if in_section => {
                        let heading = heading_text(&text[span.clone()]);
                        if !heading.is_empty() {
                            projected.add(text, span.start, &[], &[heading], table, None);
                        }
                    }
                    (0, Tag::Table(columns)) if in_section => {
                        table = span.start;
                        full_header = columns.len() <= COLUMN_LIMIT;
                        status_column = None;
                        headers = Some(Vec::new());
                    }
                    (1, Tag::TableHead | Tag::TableRow) if headers.is_some() => {
                        row = Some((span.start, Vec::new()));
                    }
                    (2, Tag::TableCell) => {
                        if let Some((_, cells)) = &mut row {
                            if cells.len() < COLUMN_LIMIT {
                                cells.push(text[span].trim());
                            } else {
                                projected.omitted = true;
                            }
                        }
                    }
                    _ => {}
                }
                depth += 1;
            }
            Event::End(tag) => {
                depth -= 1;
                match (depth, tag) {
                    (1, TagEnd::TableHead) if headers.is_some() => {
                        headers = row.take().map(|(_, cells)| cells);
                        if full_header {
                            if let Some(headers) = &headers {
                                let mut matches = headers
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, header)| header.eq_ignore_ascii_case("Status"));
                                if let Some((index, _)) = matches.next() {
                                    if matches.next().is_none() {
                                        status_column = Some(index);
                                    }
                                }
                            }
                        }
                    }
                    (1, TagEnd::TableRow) if headers.is_some() => {
                        if let Some((offset, cells)) = row.take() {
                            projected.add(
                                text,
                                offset,
                                headers.as_deref().unwrap_or_default(),
                                &cells,
                                table,
                                status_column,
                            );
                        }
                    }
                    (0, TagEnd::Table) => {
                        headers = None;
                        row = None;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    Ok((
        projected.rows,
        projected.incomplete || projected.omitted,
        !projected.omitted,
    ))
}

fn dependency_cell(headers: &[&str], cells: &[&str], table: usize) -> Option<PlanDependencyCell> {
    let column = |name| {
        let mut matches = headers
            .iter()
            .enumerate()
            .filter(|(_, header)| **header == name);
        let (index, _) = matches.next()?;
        matches.next().is_none().then_some(index)
    };
    let raw_id = cells.get(column("#")?).copied().unwrap_or_default();
    let id = plan_id(raw_id).map(str::to_owned);
    let unsupported_id = !raw_id.is_empty() && id.is_none();
    let raw = cells
        .get(column("Depends on")?)
        .copied()
        .unwrap_or_default();
    let end = raw.floor_char_boundary((LABEL_BYTES - '…'.len_utf8()).min(raw.len()));
    let mut authored: String = raw[..end]
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    let shortened = end != raw.len() || raw.chars().any(char::is_control);
    if end != raw.len() {
        authored.push('…');
    }
    Some(PlanDependencyCell {
        table,
        id,
        unsupported_id,
        authored,
        shortened,
        lookup_complete: false,
    })
}

fn caption(line: usize, headers: &[&str], cells: &[&str]) -> (String, bool) {
    let mut label = format!("Line {line}");
    for (column, cell) in cells.iter().enumerate() {
        let header = headers.get(column).copied().unwrap_or_default();
        let gap = if header.is_empty() { "" } else { " " };
        for part in [" · ", header, gap, cell] {
            let remaining = LABEL_BYTES - '…'.len_utf8() - label.len();
            let end = part.floor_char_boundary(remaining.min(part.len()));
            label.extend(
                part[..end]
                    .chars()
                    .map(|ch| if ch.is_control() { ' ' } else { ch }),
            );
            if end != part.len() {
                label.push('…');
                return (label, true);
            }
        }
    }
    (label, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejected_nonempty_status_is_incomplete_and_keeps_source_row() {
        let source = concat!(
            "## 9. Implementation Plan\n\n",
            "| # | Status |\n| --- | --- |\n",
            "| 1 | held\tuntil review |\n",
        );
        let (rows, incomplete, lookup_complete) =
            plan_rows(source, &AtomicBool::new(false)).unwrap();
        assert!(incomplete);
        assert!(lookup_complete);
        assert_eq!(rows.len(), 1);
        assert!(rows[0].3.is_none());
        assert_eq!(&source[rows[0].0..], "| 1 | held\tuntil review |\n");

        let row = Row::graph("docs/graph/plans/grill.md".into(), rows[0].1.clone(), None);
        let mode = super::super::catalog::Filter::PlanStatus;
        let filtered = CatalogView::ready(vec![row], incomplete)
            .filter("held", mode)
            .unwrap();
        assert!(filtered.visible().is_empty());
        assert!(filtered.filter_status(mode).contains("Incomplete"));
    }

    #[test]
    fn exact_status_cell_has_no_heading_caption_or_ambiguous_column_matches() {
        let source = concat!(
            "---\r\nnotes: |\r\n  ## 9. Implementation Plan\r\n---\r\n",
            "## 9. Implementation Plan\r\n\r\n",
            "| # | Subject | sTaTuS |\r\n| --- | --- | --- |\r\n",
            "| 1 | Full authored status | held |\r\n",
            "| 2 | Edited future work | held until review |\r\n",
            "| 3 | Code span | `held` |\r\n",
            "| 4 | held mentioned in caption | |\r\n\r\n",
            "### held mentioned in heading\r\n\r\n",
            "| # | Status | status |\r\n| --- | --- | --- |\r\n",
            "| 5 | held | done |\r\n\r\n",
            "## 10. Verification Plan\r\n\r\n",
            "| # | Status |\r\n| --- | --- |\r\n| 6 | held |\r\n",
        );
        let cancel = AtomicBool::new(false);
        let (rows, incomplete, _) = plan_rows(source, &cancel).unwrap();
        assert!(!incomplete);
        assert_eq!(rows.len(), 6);
        assert_eq!(rows[0].0, source.find("| 1 |").unwrap());
        assert_eq!(rows[0].3.as_deref(), Some("held"));
        assert_eq!(rows[1].3.as_deref(), Some("held until review"));
        assert_eq!(rows[2].3.as_deref(), Some("`held`"));
        assert!(rows[3..].iter().all(|row| row.3.is_none()));

        let rows = rows
            .into_iter()
            .map(|(_, label, _, status)| {
                let mut row = Row::graph("docs/graph/plans/grill.md".into(), label, None);
                row.plan_status = status;
                row
            })
            .collect();
        let view = CatalogView::ready(rows, false);
        let filtered = view
            .filter("HELD", super::super::catalog::Filter::PlanStatus)
            .unwrap();
        assert_eq!(filtered.visible().len(), 1);
        assert_eq!(filtered.visible()[0].plan_status.as_deref(), Some("held"));
    }

    #[test]
    fn projects_only_top_level_section_nine_rows_and_keeps_raw_cell_text() {
        let table = "| # | Subject | Depends on | Status |\n|---|---|---|---|\n";
        let source = format!(
            "## 8. Other\n\n{table}| 1 | Ignore | — | done |\n\n\x60\x60\x60md\n## 9. Fake\n{table}| 2 | Ignore | — | done |\n\x60\x60\x60\n\n## 9. Implementation Plan\n\n{table}| 3 | [a \\| b](next.md) | 2, 1 | `held` |\n\n## 10. Verification\n\n{table}| 4 | Ignore | — | done |\n"
        );
        let (rows, incomplete, _) = plan_rows(&source, &AtomicBool::new(false)).unwrap();
        assert!(!incomplete);
        assert_eq!(rows.len(), 1);
        assert!(source[rows[0].0..].starts_with("| 3 |"));
        assert!(rows[0].1.contains("[a \\| b](next.md)"));
        assert!(rows[0].1.ends_with("Depends on 2, 1 · Status `held`"));
    }

    #[test]
    fn duplicate_sections_are_ambiguous_and_long_rows_are_marked_incomplete() {
        let source = "## 9. Implementation Plan\n\n| # |\n|---|\n| 1 |\n\n## 9. Another plan\n\n| # |\n|---|\n| 2 |\n";
        let (rows, incomplete, _) = plan_rows(source, &AtomicBool::new(false)).unwrap();
        assert!(incomplete);
        assert!(rows.is_empty());
        let (label, incomplete) = caption(1, &["Subject"], &[&"é".repeat(LABEL_BYTES)]);
        assert!(incomplete);
        assert!(label.len() <= LABEL_BYTES && label.ends_with('…'));
    }

    #[test]
    fn keeps_authored_headings_without_assigning_state_or_following_links() {
        let source = "### Increment 0: Outside\n\n## 9. Implementation Plan\n\n### Increment 31 — [Heading](elsewhere.md)\n\n- Depends on: 2\n\n> ### Quoted heading\n\n### Work notes without an identifier\n\n## 10. Verification\n\n### Increment 1: Outside\n";
        let (rows, incomplete, _) = plan_rows(source, &AtomicBool::new(false)).unwrap();
        assert!(!incomplete);
        assert_eq!(rows.len(), 2);
        assert!(source[rows[0].0..].starts_with("### Increment 31"));
        assert!(rows[0]
            .1
            .ends_with("Increment 31 — [Heading](elsewhere.md)"));
        assert!(!rows[0].1.contains("Depends on"));
        assert!(rows[1].1.ends_with("Work notes without an identifier"));
    }

    #[test]
    fn plan_filter_paging_reaches_late_rows_at_their_exact_versioned_offsets() {
        use std::{fmt::Write as _, fs, path::Path};

        let root = std::env::temp_dir().join(format!(
            "cypress-authored-plan-paging-{}",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/plans")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/plans/grill.md");
        let mut authored =
            String::from("## 9. Implementation Plan\r\n\r\n| Id | Subject |\r\n| --- | --- |\r\n");
        for row in 1..=667 {
            write!(authored, "| {row} | Échantillon {row} |\r\n").unwrap();
        }
        fs::write(root.join(path), &authored).unwrap();
        let plant = Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        let mut view = load(&plant, &cancel).unwrap();
        assert!(
            matches!(&view, CatalogView::Ready { paths, incomplete: false, .. } if paths.len() == 667)
        );
        view.turn(83);
        let last = view.visible().last().unwrap();
        let filtered = view
            .filter(
                "éCHANTILLON 667",
                super::super::catalog::Filter::PlanCaption,
            )
            .unwrap();
        assert_eq!(filtered.visible().len(), 1);
        assert!(filtered.visible()[0] == *last);
        let source = plant
            .read_segment(path, last.offset.unwrap(), None, last.version)
            .unwrap();
        assert_eq!(Some(source.start), last.offset);
        assert_eq!(source.text, "| 667 | Échantillon 667 |\r\n");

        for row in 668..=ROW_LIMIT + 1 {
            write!(authored, "| {row} | Échantillon {row} |\r\n").unwrap();
        }
        let (rows, incomplete, _) = plan_rows(&authored, &cancel).unwrap();
        assert_eq!(rows.len(), ROW_LIMIT);
        assert!(incomplete);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn reverse_dependencies_keep_exact_versioned_referrers_and_report_uncertainty() {
        use std::{fs, path::Path};

        let root = std::env::temp_dir().join(format!(
            "cypress-authored-plan-referrers-{}",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/plans")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/plans/grill.md");
        let text = concat!(
            "## 9. Implementation Plan\n\n",
            "| # | Slice | Depends on |\n| --- | --- | --- |\n",
            "| **1** | Selected | — |\n",
            "| 2 | Refers twice | 1, `1` |\n",
            "| 3 | Unsupported | see notes, 1 |\n",
            "| 4 | Unsupported inline | [other](zero,1,last) |\n",
            "| 5 | No reference | 11 |\n\n",
            "| # | Slice | Depends on |\n| --- | --- | --- |\n",
            "| 1 | Other table selected | — |\n",
            "| _1_ | Could render as same ID | — |\n",
            "| 6 | Other table referrer | 1 |\n\n",
            "| # | Slice | Depends on |\n| --- | --- | --- |\n",
            "| 1 | Duplicate ID | — |\n",
            "| 1 | Other occurrence | — |\n",
            "| 7 | Ambiguous referrer | 1 |\n",
        );
        fs::write(root.join(path), text).unwrap();
        let plant = Plant::open(&root).unwrap();
        let mut view = load(&plant, &AtomicBool::new(false)).unwrap();
        let selected = view.visible()[0].clone();
        let focused = view.focus_plan_referrers(&selected).unwrap();
        assert!(matches!(
            focused,
            CatalogView::Ready {
                incomplete: true,
                ..
            }
        ));
        let rows = focused.visible();
        assert_eq!(rows.len(), 3);
        assert!(rows[0] == selected);
        assert!(rows[2].detail_only);
        let referrer = &rows[1];
        assert_eq!(referrer.version, selected.version);
        let offset = referrer.offset.unwrap();
        assert_eq!(offset, text.find("| 2 |").unwrap() as u64);
        let opened = plant
            .read_segment(path, offset, None, referrer.version)
            .unwrap();
        assert!(opened.text.starts_with("| 2 | Refers twice | 1, `1` |"));

        let blocked = view.focus_plan_referrers(&view.visible()[5]).unwrap();
        assert_eq!(blocked.visible().len(), 2);
        let reason = blocked.visible()[1].graph_label.as_deref().unwrap();
        assert!(reason.contains("unsupported row IDs"));
        view.turn(1);
        let blocked = view.focus_plan_referrers(&view.visible()[0]).unwrap();
        assert_eq!(blocked.visible().len(), 2);
        let reason = blocked.visible()[1].graph_label.as_deref().unwrap();
        assert!(reason.contains("ambiguous"));

        let mut incomplete = selected.clone();
        incomplete.plan_dependency.as_mut().unwrap().lookup_complete = false;
        let blocked = view.focus_plan_referrers(&incomplete).unwrap();
        assert_eq!(blocked.visible().len(), 2);
        let reason = blocked.visible()[1].graph_label.as_deref().unwrap();
        assert!(reason.contains("incomplete scan"));

        fs::write(root.join(path), "# Replaced\n").unwrap();
        assert!(plant
            .read_segment(path, offset, None, referrer.version)
            .is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn direct_dependencies_keep_source_and_resolve_only_unique_ids_in_the_same_table() {
        use std::{fs, path::Path};

        let root = std::env::temp_dir().join(format!(
            "cypress-authored-plan-dependencies-{}",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/plans")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/plans/grill.md");
        let authored = concat!(
            "## 9. Implementation Plan\n\n",
            "| # | Slice | Depends on |\n| --- | --- | --- |\n",
            "| **1** | Numeric baseline | — |\n",
            "| S-0 | Named baseline | — |\n",
            "| 2 | Duplicate A | — |\n",
            "| 2 | Duplicate B | — |\n",
            "| 3 | Selected | 1, S-0, 2, 99 |\n",
            "| 4 | Unsupported | see notes, 1 |\n\n",
            "| # | Slice | Depends on |\n| --- | --- | --- |\n",
            "| 99 | Other table | — |\n",
            "| 1 | Other table | — |\n\n",
            "| # | Slice | Depends on |\n| --- | --- | --- |\n",
            "| 1 | Third table | — |\n",
            "| _1_ | Unsupported form may render as 1 | — |\n",
            "| 4 | Third table dependent | 1 |\n",
        );
        fs::write(root.join(path), authored).unwrap();
        let plant = Plant::open(&root).unwrap();
        let mut view = load(&plant, &AtomicBool::new(false)).unwrap();
        let selected = view.visible()[4].clone();
        let focused = view.focus_plan_dependencies(&selected).unwrap();
        let rows = focused.visible();
        assert!(rows[0] == selected);
        assert_eq!(
            rows[1].graph_label.as_deref(),
            Some("Depends on · 1, S-0, 2, 99")
        );
        for (row, expected) in [(&rows[2], "| **1**"), (&rows[3], "| S-0")] {
            let source = plant
                .read_segment(path, row.offset.unwrap(), None, row.version)
                .unwrap();
            assert!(source.text.starts_with(expected));
            assert_eq!(row.version, selected.version);
        }
        assert_eq!(
            rows[4].graph_label.as_deref(),
            Some("2 · Ambiguous in this table")
        );
        assert_eq!(
            rows[5].graph_label.as_deref(),
            Some("99 · No matching row in this table")
        );
        assert!(rows[4..].iter().all(|row| row.detail_only));

        let unsupported = view.focus_plan_dependencies(&view.visible()[5]).unwrap();
        assert_eq!(unsupported.visible().len(), 3);
        assert!(unsupported.visible()[1..].iter().all(|row| row.detail_only));
        if let CatalogView::Ready {
            paths, incomplete, ..
        } = &mut view
        {
            *incomplete = true;
            paths[4].plan_dependency.as_mut().unwrap().lookup_complete = false;
        }
        let incomplete = view.focus_plan_dependencies(&view.visible()[4]).unwrap();
        assert!(incomplete.visible()[1..].iter().all(|row| row.detail_only));

        view.turn(1);
        let selected = &view.visible()[2];
        let unsupported_ids = view.focus_plan_dependencies(selected).unwrap();
        assert!(unsupported_ids.visible()[0] == *selected);
        assert!(unsupported_ids.visible()[1..]
            .iter()
            .all(|row| row.detail_only));
        assert_eq!(
            unsupported_ids.visible()[2].graph_label.as_deref(),
            Some("1 · Lookup unavailable with unsupported row IDs")
        );

        fs::write(root.join(path), format!("{authored}\nChanged\n")).unwrap();
        assert!(plant
            .read_segment(path, rows[2].offset.unwrap(), None, rows[2].version)
            .is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn versioned_rows_open_exact_source_and_fail_after_a_hard_link() {
        use std::{fs, path::Path};

        let root =
            std::env::temp_dir().join(format!("cypress-authored-plan-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/plans")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/plans/grill.md");
        fs::write(
            root.join(path),
            format!(
                "{}\n\n## 9. Implementation Plan\n\n| # | Status |\n|---|---|\n| 1 | held |\n",
                "x".repeat(512 * 1024),
            ),
        )
        .unwrap();
        let plant = Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        let view = load(&plant, &cancel).unwrap();
        let [row] = view.visible() else {
            panic!("expected one authored plan row");
        };
        assert_eq!(row.path, path);
        let source = plant
            .read_segment(&row.path, row.offset.unwrap(), None, row.version)
            .unwrap();
        assert_eq!(Some(source.start), row.offset);
        assert_eq!(source.text, "| 1 | held |\n");
        fs::hard_link(root.join(path), root.join("alias.md")).unwrap();
        assert!(load(&plant, &cancel).is_err());
        assert!(plant
            .read_segment(&row.path, row.offset.unwrap(), None, row.version)
            .is_err());
        assert!(
            plant.read(path).is_ok(),
            "ordinary Markdown fallback is unchanged"
        );
        fs::remove_dir_all(&root).unwrap();
    }
}
