//! Literal navigation of the default plan's handoff, design, and verification sections.

use super::{
    catalog::{CatalogView, Row},
    record_metadata::Record,
    source_prefix,
};
use crate::plant::{CatalogEntry, Plant};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::{io, path::Path, sync::atomic::AtomicBool};

const PLAN_PATH: &str = "docs/graph/plans/grill.md";
const SCAN_BYTES: usize = 4 * 1024 * 1024;
const ENTRY_LIMIT: usize = 1024;
const STRUCTURED_ENTRY_LIMIT: usize = 2048;
const PREVIEW_BYTES: usize = 480;

struct Entry<'a> {
    offset: usize,
    raw: &'a str,
    title: &'a str,
    section_start: bool,
}

fn first_line(raw: &str) -> &str {
    raw.split(['\r', '\n']).next().unwrap_or_default()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Outline {
    Handoff,
    Design,
    Checks,
}

impl Outline {
    fn heading_index(self, title: &str) -> Option<usize> {
        let sections = match self {
            Self::Handoff => ["14. Recommended Next Step", "15. Changelog"],
            Self::Design => ["7. Options Considered", "8. Architecture Plan"],
            Self::Checks => ["10. Verification Plan", "13. Done Criteria"],
        };
        sections
            .iter()
            .position(|expected| title.eq_ignore_ascii_case(expected))
    }
}

fn project<'a>(
    text: &'a str,
    outline: Outline,
    cancel: &AtomicBool,
) -> io::Result<(Vec<Entry<'a>>, bool)> {
    source_prefix::active(cancel)?;
    let Some(body) = source_prefix::markdown_body(text) else {
        return Ok((Vec::new(), true));
    };
    let base = text.len() - body.len();
    let mut in_section = false;
    let mut in_table = false;
    let mut depth = 0;
    let mut entries = Vec::new();
    let mut pinned_sections = [false; 2];
    let mut detail_count = 0;
    let mut incomplete = false;
    let structured = outline != Outline::Handoff;
    let (options, entry_limit) = if structured {
        (
            Options::ENABLE_TABLES,
            STRUCTURED_ENTRY_LIMIT - pinned_sections.len(),
        )
    } else {
        (Options::empty(), ENTRY_LIMIT)
    };
    for (event, span) in Parser::new_ext(body, options).into_offset_iter() {
        source_prefix::active(cancel)?;
        let offset = base + span.start;
        let raw = &body[span];
        let mut section_start = None;
        let title = match event {
            Event::Start(tag) => {
                let entry = match tag {
                    Tag::Heading { level, .. } if depth == 0 && level <= HeadingLevel::H2 => {
                        let title = (level == HeadingLevel::H2)
                            .then(|| source_prefix::atx_heading(raw, "##"))
                            .flatten()
                            .filter(|title| {
                                section_start = outline.heading_index(title);
                                section_start.is_some()
                            });
                        in_section = section_start.is_some();
                        title
                    }
                    Tag::Heading {
                        level: HeadingLevel::H3,
                        ..
                    } if depth == 0 && in_section => source_prefix::atx_heading(raw, "###"),
                    Tag::Heading { .. } | Tag::CodeBlock(CodeBlockKind::Fenced(_))
                        if structured && depth == 0 && in_section =>
                    {
                        Some(first_line(raw))
                    }
                    Tag::Table(_) if structured && depth == 0 && in_section => {
                        in_table = true;
                        None
                    }
                    Tag::TableHead | Tag::TableRow if depth == 1 && in_table => {
                        Some(first_line(raw))
                    }
                    Tag::Paragraph if depth == 0 && in_section => Some(first_line(raw)),
                    Tag::Item if depth == 1 && in_section => Some(first_line(raw)),
                    _ => None,
                };
                depth += 1;
                entry
            }
            Event::End(tag) => {
                depth -= 1;
                if depth == 0 && tag == TagEnd::Table {
                    in_table = false;
                }
                None
            }
            _ => None,
        };
        if let Some(title) = title {
            let pinned = structured
                && section_start
                    .is_some_and(|index| !std::mem::replace(&mut pinned_sections[index], true));
            if !pinned {
                if detail_count == entry_limit {
                    if !structured {
                        return Ok((entries, true));
                    }
                    // Continue through the bounded prefix for the other section.
                    incomplete = true;
                    continue;
                }
                detail_count += 1;
            }
            entries.push(Entry {
                offset,
                raw,
                title,
                section_start: pinned,
            });
        }
    }
    Ok((entries, incomplete))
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
    record: &Record,
    outline: Outline,
    cancel: &AtomicBool,
) -> io::Result<CatalogView> {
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
    let (mut entries, limited) = project(&text, outline, cancel)?;
    if outline != Outline::Handoff {
        // Keep both section links within reach even if details fill many pages.
        entries.sort_by_key(|entry| !entry.section_start);
    }
    plant.validate_single_link_document_version(path, *version)?;
    source_prefix::active(cancel)?;
    let mut rows = vec![Row::graph(
        path.clone(),
        "Open plan source".into(),
        Some(*version),
    )];
    for entry in entries {
        source_prefix::active(cancel)?;
        let line = first_line(entry.raw);
        let authored = preview(line);
        let caption = preview(entry.title);
        let mut row = Row::graph(
            path.clone(),
            format!("{caption} · Byte {}", entry.offset),
            Some(*version),
        );
        row.offset = Some(entry.offset as u64);
        row.record_metadata = Some(if entry.raw[line.len()..].trim().is_empty() {
            authored
        } else {
            format!("First line only · See source\n{authored}")
        });
        rows.push(row);
    }
    Ok(CatalogView::ready(rows, limited || truncated))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn handoff_uses_exact_authored_sections_and_document_order() {
        let text = concat!(
            "---\r\nnotes: |\r\n  ## 14. Recommended Next Step\r\n  Excluded YAML text.\r\n---\r\n",
            "# Plan\r\n\r\n## 13. Other\r\n\r\n- Excluded unrelated row\r\n\r\n",
            "## 14. Recommended Next Step ###\r\nAuthor's recommendation wraps\r\nonto two lines.\r\n\r\n",
            "> ## 15. Changelog\r\n> - Excluded quotation\r\n\r\n",
            "```md\r\n## 15. Changelog\r\n- Excluded code block\r\n```\r\n\r\n",
            "## 15. Changelog\r\n- 2026-03-02: Later date recorded first\r\n",
            "- 2026-03-01: Earlier date remains afterward\r\n  - nested detail stays in source\r\n\r\n",
            "### Authored details\r\nParagraph under the changelog.\r\n\r\n",
            "## 15. Other recorded section\r\n- Excluded unrelated row\r\n",
        );
        let cancel = AtomicBool::new(false);
        let (entries, incomplete) = project(text, Outline::Handoff, &cancel).unwrap();
        assert!(!incomplete);
        assert_eq!(entries.len(), 7);
        for (entry, expected) in entries.iter().zip([
            "## 14. Recommended Next Step ###",
            "Author's recommendation wraps",
            "## 15. Changelog",
            "- 2026-03-02",
            "- 2026-03-01",
            "### Authored details",
            "Paragraph under the changelog.",
        ]) {
            assert!(text[entry.offset..].starts_with(expected));
        }
    }

    #[test]
    fn design_uses_exact_sections_and_literal_anchors() {
        let text = concat!(
            "---\r\nnotes: |\r\n  ## 7. Options Considered\r\n---\r\n",
            "# Plan\r\n\r\n## 7. Options Considered#\r\n\r\nUnrelated.\r\n\r\n",
            "## 7. Options Considered ##\r\n\r\n",
            "| Outcome | Option | Other field |\r\n| --- | --- | --- |\r\n",
            "| Deferred pending review | An option | Authored text |\r\n\r\n",
            "> ## 8. Architecture Plan\r\n\r\n",
            "## 8. Architecture Plan\r\n\r\n",
            "#### Boundary\r\n\r\n- Authored interface\r\n  Continued detail\r\n\r\n",
            "```text\r\n## 9. Implementation Plan\r\n```\r\n\r\n",
            "Actual architecture prose.\r\n\r\n## 9. Implementation Plan\r\n\r\nOther prose.",
        );
        let cancel = AtomicBool::new(false);
        let (entries, incomplete) = project(text, Outline::Design, &cancel).unwrap();
        assert!(!incomplete);
        let expected = [
            "## 7. Options Considered ##",
            "| Outcome | Option | Other field |",
            "| Deferred pending review",
            "## 8. Architecture Plan",
            "#### Boundary",
            "- Authored interface",
            "```text",
            "Actual architecture prose.",
        ];
        assert_eq!(entries.len(), expected.len());
        for (entry, literal) in entries.iter().zip(expected) {
            assert!(text[entry.offset..].starts_with(literal));
            assert!(entry.raw.starts_with(literal));
        }
        assert_eq!(
            entries[3].offset,
            text.rfind("## 8. Architecture Plan").unwrap()
        );
        assert_eq!(
            entries[2].title,
            "| Deferred pending review | An option | Authored text |"
        );
        assert!(project(text, Outline::Handoff, &cancel)
            .unwrap()
            .0
            .is_empty());
    }

    #[test]
    fn checks_locate_authored_verification_and_done_criteria() {
        let text = concat!(
            "---\r\nnotes: |\r\n  ## 13. Done Criteria\r\n---\r\n",
            "## 10. Verification Plan ##\r\n\r\n",
            "### Authored requirements\r\n\r\n",
            "| Check | Note |\r\n| --- | --- |\r\n| Fixture | Owner review |\r\n\r\n",
            "```text\r\n## 13. Done Criteria\r\n```\r\n\r\n",
            "## 11. Risks and Mitigations\r\n\r\n- Excluded risk\r\n\r\n",
            "## 13. Done Criteria#\r\n\r\n- Excluded noncanonical title\r\n\r\n",
            "## 13. Done Criteria\r\n\r\n",
            "- [ ] Owner accepts recorded outcome\r\n",
            "- [x] Fixture evidence is attached\r\n",
            "  Authored partial qualification.\r\n\r\n",
            "## 14. Recommended Next Step\r\n\r\nExcluded recommendation.",
        );
        let cancel = AtomicBool::new(false);
        let (entries, incomplete) = project(text, Outline::Checks, &cancel).unwrap();
        assert!(!incomplete);
        let expected = [
            "## 10. Verification Plan ##",
            "### Authored requirements",
            "| Check | Note |",
            "| Fixture | Owner review |",
            "```text",
            "## 13. Done Criteria",
            "- [ ] Owner accepts recorded outcome",
            "- [x] Fixture evidence is attached",
        ];
        assert_eq!(entries.len(), expected.len());
        for (entry, literal) in entries.iter().zip(expected) {
            assert!(text[entry.offset..].starts_with(literal));
            assert!(entry.raw.starts_with(literal));
        }
        assert_eq!(
            entries[5].offset,
            text.rfind("## 13. Done Criteria").unwrap()
        );
        assert_eq!(entries[6].title, "- [ ] Owner accepts recorded outcome");
        assert!(entries[7].raw.contains("Authored partial qualification."));
        assert!(entries[0].section_start && entries[5].section_start);
        assert!(project(text, Outline::Design, &cancel)
            .unwrap()
            .0
            .is_empty());
    }

    #[test]
    fn design_cap_preserves_later_architecture_in_large_plan() {
        let text = format!(
            "## 7. Options Considered\n\n{}## 8. Architecture Plan\n\n- Authored boundary\n",
            "### Authored comparison\n\n".repeat(ENTRY_LIMIT + 1)
        );
        let (entries, incomplete) =
            project(&text, Outline::Design, &AtomicBool::new(false)).unwrap();
        assert!(!incomplete);
        assert!(entries
            .last()
            .unwrap()
            .raw
            .starts_with("- Authored boundary"));

        let beyond_limit = format!(
            "{text}\n{}",
            "### Component\n\n".repeat(STRUCTURED_ENTRY_LIMIT)
        );
        let (entries, incomplete) =
            project(&beyond_limit, Outline::Design, &AtomicBool::new(false)).unwrap();
        assert!(incomplete);
        assert_eq!(entries.len(), STRUCTURED_ENTRY_LIMIT);

        let long_options = format!(
            "## 7. Options Considered\n\n{}## 8. Architecture Plan\n\n- Authored boundary\n",
            "### Authored comparison\n\n".repeat(STRUCTURED_ENTRY_LIMIT + 1)
        );
        let (entries, incomplete) =
            project(&long_options, Outline::Design, &AtomicBool::new(false)).unwrap();
        assert!(incomplete);
        assert_eq!(entries.len(), STRUCTURED_ENTRY_LIMIT);
        let pinned = entries
            .iter()
            .filter(|entry| entry.section_start)
            .map(|entry| entry.title)
            .collect::<Vec<_>>();
        assert_eq!(pinned, ["7. Options Considered", "8. Architecture Plan"]);
        assert_eq!(
            entries.last().unwrap().offset,
            long_options.find("## 8. Architecture Plan").unwrap()
        );
    }

    #[test]
    fn design_pins_architecture_source_ahead_of_option_rows() {
        let root = std::env::temp_dir().join(format!("cypress-plan-design-{}", std::process::id()));
        let path = Path::new(PLAN_PATH);
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
        let source = format!(
            "## 7. Options Considered\r\n\r\n{}## 8. Architecture Plan\r\n\r\n- Boundary",
            "### Authored comparison\r\n\r\n".repeat(12)
        );
        fs::write(root.join(path), &source).unwrap();
        let plant = Plant::open(&root).unwrap();
        let version = plant.single_link_document_version(path).unwrap();
        let record = (path.to_owned(), version);
        let cancel = AtomicBool::new(false);
        let view = load(&plant, &record, Outline::Design, &cancel).unwrap();
        let rows = view.visible();
        assert_eq!(rows[1].offset, Some(0));
        let offset = source.find("## 8. Architecture Plan").unwrap() as u64;
        let row = &rows[2];
        assert_eq!(row.offset, Some(offset));
        assert_eq!(
            rows[3].offset,
            source
                .find("### Authored comparison")
                .map(|offset| offset as u64)
        );
        let opened = plant.read_segment(path, offset, None, row.version).unwrap();
        assert!(opened.text.starts_with("## 8. Architecture Plan"));
        fs::write(root.join(path), "# Replaced\n").unwrap();
        assert!(load(&plant, &record, Outline::Design, &cancel).is_err());
        assert!(plant.read_segment(path, offset, None, row.version).is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn handoff_caps_entries_and_checks_cancellation() {
        let text = format!(
            "## 15. Changelog\n{}",
            "- Repeated\n".repeat(ENTRY_LIMIT + 1)
        );
        assert!(
            matches!(project(&text, Outline::Handoff, &AtomicBool::new(false)), Ok((entries, true)) if entries.len() == ENTRY_LIMIT)
        );
        assert!(
            matches!(project(&text, Outline::Handoff, &AtomicBool::new(true)), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
    }

    #[test]
    fn handoff_previews_and_exact_source_are_bound_to_plan_version() {
        let root =
            std::env::temp_dir().join(format!("cypress-plan-handoff-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new(PLAN_PATH);
        fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
        let source = "# Plan\n\n## 14. Recommended Next Step\nCafé is the first line.\nContinued in source.\n\n## 15. Changelog\n- Authored date and details\n";
        fs::write(root.join(path), source).unwrap();
        let plant = Plant::open(&root).unwrap();
        let version = plant.single_link_document_version(path).unwrap();
        let record = (path.to_owned(), version);
        let cancel = AtomicBool::new(false);
        let view = load(&plant, &record, Outline::Handoff, &cancel).unwrap();
        let row = &view.visible()[2];
        assert_eq!(row.offset, Some(source.find("Café").unwrap() as u64));
        assert_eq!(
            row.record_metadata.as_deref(),
            Some("First line only · See source\nCafé is the first line.")
        );
        let opened = plant
            .read_segment(path, row.offset.unwrap(), None, row.version)
            .unwrap();
        assert!(opened
            .text
            .starts_with("Café is the first line.\nContinued in source."));
        fs::write(root.join(path), "# Replaced\n").unwrap();
        assert!(load(&plant, &record, Outline::Handoff, &cancel).is_err());
        assert!(plant
            .read_segment(path, row.offset.unwrap(), None, row.version)
            .is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
