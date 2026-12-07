//! Literal relationship fields from a specification's authored metadata.

use super::{
    catalog::{CatalogView, GraphOrigin, Row},
    record_metadata::Record,
    source_prefix,
};
use crate::{
    document_links,
    plant::{CatalogEntry, Plant},
};
use pulldown_cmark::{Event, HeadingLevel, LinkType, Parser, Tag, TagEnd};
use std::{
    io,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

const SCAN_BYTES: usize = 4 * 1024 * 1024;
const ENTRY_LIMIT: usize = 128;
const LABEL_BYTES: usize = 320;
const FIELDS: [&str; 5] = [
    "Related grill section",
    "Related ADRs",
    "Related wiki pages",
    "Supersedes",
    "Superseded by",
];

struct Entry<'a> {
    offset: usize,
    raw: &'a str,
    name: &'static str,
    value: &'a str,
    target: Option<PathBuf>,
}

fn first_line(raw: &str) -> &str {
    raw.split(['\r', '\n']).next().unwrap_or_default()
}

fn field(raw: &str) -> Option<(&'static str, usize)> {
    let (label, _) = first_line(raw).split_once(':')?;
    let heading = label.strip_prefix("- **")?;
    let name = FIELDS
        .into_iter()
        .find(|field| heading.eq_ignore_ascii_case(field))?;
    let marker_end = label.len() + ':'.len_utf8();
    raw[marker_end..].strip_prefix("**")?;
    Some((name, marker_end + "**".len()))
}

fn label(raw: &str) -> String {
    let end = raw.floor_char_boundary((LABEL_BYTES - '…'.len_utf8()).min(raw.len()));
    let mut text: String = raw[..end]
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    if end < raw.len() {
        text.push('…');
    }
    text
}

fn add_links<'a>(
    path: &Path,
    raw: &'a str,
    offset: usize,
    entries: &mut Vec<Entry<'a>>,
    cancel: &AtomicBool,
) -> io::Result<bool> {
    let mut nested = 0;
    for (event, span) in Parser::new(raw).into_offset_iter() {
        source_prefix::active(cancel)?;
        match event {
            Event::Start(Tag::BlockQuote(_) | Tag::List(_) | Tag::Image { .. }) => nested += 1,
            Event::End(TagEnd::BlockQuote(_) | TagEnd::List(_) | TagEnd::Image) => nested -= 1,
            Event::Start(Tag::Link {
                link_type: LinkType::Inline,
                dest_url,
                ..
            }) if nested == 0 => {
                let Some(link) = document_links::resolve(path, &dest_url)
                    .ok()
                    .filter(|link| link.fragment.is_none())
                else {
                    continue;
                };
                if entries.len() == ENTRY_LIMIT {
                    return Ok(true);
                }
                let link_text = &raw[span.clone()];
                entries.push(Entry {
                    offset: offset + span.start,
                    raw: link_text,
                    name: "Explicit reference",
                    value: first_line(link_text),
                    target: Some(link.path),
                });
            }
            _ => {}
        }
    }
    Ok(false)
}

fn project<'a>(
    path: &Path,
    text: &'a str,
    cancel: &AtomicBool,
) -> io::Result<(Vec<Entry<'a>>, bool)> {
    source_prefix::active(cancel)?;
    let Some(body) = source_prefix::markdown_body(text) else {
        return Ok((Vec::new(), true));
    };
    let base = text.len() - body.len();
    let mut metadata = false;
    let mut depth = 0;
    let mut entries = Vec::new();
    for (event, span) in Parser::new(body).into_offset_iter() {
        source_prefix::active(cancel)?;
        match event {
            Event::Start(tag) => {
                match tag {
                    Tag::Heading { level, .. } if depth == 0 && level <= HeadingLevel::H2 => {
                        metadata = level == HeadingLevel::H2
                            && source_prefix::atx_heading(&body[span], "##")
                                .is_some_and(|title| title.eq_ignore_ascii_case("0. Metadata"));
                    }
                    Tag::Item if depth == 1 && metadata => {
                        let offset = base + span.start;
                        let raw = &body[span];
                        if let Some((name, start)) = field(raw) {
                            if entries.len() == ENTRY_LIMIT {
                                return Ok((entries, true));
                            }
                            let value = &raw[start..];
                            entries.push(Entry {
                                offset,
                                raw,
                                name,
                                value: first_line(value).trim(),
                                target: None,
                            });
                            if add_links(path, value, offset + start, &mut entries, cancel)? {
                                return Ok((entries, true));
                            }
                        }
                    }
                    _ => {}
                }
                depth += 1;
            }
            Event::End(_) => depth -= 1,
            _ => {}
        }
    }
    Ok((entries, false))
}

pub(super) fn load(plant: &Plant, record: &Record, cancel: &AtomicBool) -> io::Result<CatalogView> {
    let (path, version) = record;
    let entry = CatalogEntry {
        path: path.clone(),
        version: *version,
    };
    plant.validate_single_link_document_version(path, *version)?;
    let (text, truncated) = source_prefix::read(plant, &entry, SCAN_BYTES, cancel)?;
    let (entries, limited) = project(path, &text, cancel)?;
    let mut rows = vec![Row::graph(
        path.clone(),
        "Open specification source".into(),
        Some(*version),
    )];
    for (occurrence, item) in entries.into_iter().enumerate() {
        source_prefix::active(cancel)?;
        let candidate = item.target.is_some();
        let target = item.target.filter(|_| !truncated).and_then(|path| {
            let version = plant.single_link_document_version(&path).ok()?;
            Some((path, version))
        });
        let suffix = if candidate && target.is_none() {
            if truncated {
                " · Source only"
            } else {
                " · Linked file unavailable"
            }
        } else {
            ""
        };
        let caption = format!(
            "{} · {}{suffix} · Byte {}",
            item.name,
            label(item.value),
            item.offset
        );
        let mut row = Row::graph(path.clone(), caption, Some(*version));
        row.offset = Some(item.offset as u64);
        let line = first_line(item.raw);
        let shown = label(line);
        row.record_metadata = Some(if item.raw[line.len()..].trim().is_empty() {
            shown
        } else {
            format!("First line only · See source\n{shown}")
        });
        rows.push(row);
        if let Some((target, target_version)) = target {
            let caption = format!("Open linked file · {}", label(&target.to_string_lossy()));
            let mut row = Row::graph(target, caption, Some(target_version));
            row.graph_origin = Some(GraphOrigin {
                path: path.clone(),
                version: *version,
                occurrence,
            });
            rows.push(row);
        }
    }
    plant.validate_single_link_document_version(path, *version)?;
    source_prefix::active(cancel)?;
    Ok(CatalogView::ready(rows, limited || truncated))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    const SOURCE: &str = concat!(
        "---\r\nnotes: |\r\n  ## 0. Metadata\r\n  - **Related ADRs:** YAML fake\r\n---\r\n",
        "# SPEC-0001\r\n\r\n## 0. Metadata\r\n\r\n",
        "- **Owner:** [Unrelated](../decisions/adr-owner.md)\r\n",
        "- **Related ADRs:** ADR-0001 and [local](../decisions/adr.md)\r\n",
        "  continued wording with [external](https://example.com/doc.md)\r\n",
        "- **Related grill section:** `docs/graph/plans/grill.md` §9\r\n",
        "- **Related wiki pages:** [fragment](../guide.md#topic), [escape](../../../../secret.md)\r\n",
        "- **Supersedes:** none\r\n",
        "- **Superseded by:** —\r\n\r\n",
        "> - **Related ADRs:** [Quoted](../decisions/adr-quote.md)\r\n\r\n",
        "## 1. Summary\r\n\r\n- **Related ADRs:** [Outside](../decisions/adr-other.md)\r\n",
    );

    #[test]
    fn related_fields_keep_literal_metadata_and_only_explicit_local_links() {
        let path = Path::new("docs/graph/specs/SPEC-0001.md");
        let (entries, incomplete) = project(path, SOURCE, &AtomicBool::new(false)).unwrap();
        assert!(!incomplete);
        assert_eq!(entries.len(), 6);
        assert_eq!(entries[0].name, "Related ADRs");
        assert_eq!(
            entries[0].value,
            "ADR-0001 and [local](../decisions/adr.md)"
        );
        assert!(entries[0].raw.contains("continued wording"));
        assert!(SOURCE[entries[0].offset..].starts_with("- **Related ADRs:** ADR-0001"));
        assert_eq!(
            entries[1].target.as_deref(),
            Some(Path::new("docs/graph/decisions/adr.md"))
        );
        assert!(SOURCE[entries[1].offset..].starts_with("[local]"));
        assert!(entries[2..].iter().all(|entry| entry.target.is_none()));
        assert_eq!(entries[4].value, "none");
        assert_eq!(entries[5].value, "—");
    }

    #[test]
    fn related_fields_leave_context_dependent_reference_links_in_source() {
        let text = concat!(
            "[ref]: ../decisions/first.md\n\n",
            "## 0. Metadata\n\n",
            "- **Related ADRs:** [label][ref] and [inline](../decisions/exact.md)\n\n",
            "  [ref]: ../decisions/second.md\n",
        );
        let find_reference = |source: &str| {
            Parser::new(source).find_map(|event| match event {
                Event::Start(Tag::Link {
                    link_type: LinkType::Reference,
                    dest_url,
                    ..
                }) => Some(dest_url.into_string()),
                _ => None,
            })
        };
        assert_eq!(
            find_reference(text).as_deref(),
            Some("../decisions/first.md")
        );
        let field = &text[text.find(" [label]").unwrap()..];
        assert_eq!(
            find_reference(field).as_deref(),
            Some("../decisions/second.md")
        );

        let path = Path::new("docs/graph/specs/SPEC-0001.md");
        let (entries, incomplete) = project(path, text, &AtomicBool::new(false)).unwrap();
        assert!(!incomplete);
        assert_eq!(entries.len(), 2);
        assert!(entries[0].raw.contains("[label][ref]"));
        assert_eq!(
            entries[1].target.as_deref(),
            Some(Path::new("docs/graph/decisions/exact.md")),
        );
    }

    #[test]
    fn related_fields_cap_entries_and_check_cancellation() {
        let text = format!(
            "## 0. Metadata\n\n{}",
            "- **Related ADRs:** literal ID\n".repeat(ENTRY_LIMIT + 1)
        );
        let path = Path::new("SPEC-0001.md");
        assert!(
            matches!(project(path, &text, &AtomicBool::new(false)), Ok((entries, true)) if entries.len() == ENTRY_LIMIT)
        );
        assert!(
            matches!(project(path, &text, &AtomicBool::new(true)), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
    }

    #[test]
    fn related_fields_bind_source_and_target_independently_and_reject_symlinks() {
        let root =
            std::env::temp_dir().join(format!("cypress-spec-related-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/specs/SPEC-0001.md");
        let target = Path::new("docs/graph/decisions/adr.md");
        fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
        fs::create_dir_all(root.join(target.parent().unwrap())).unwrap();
        let source = "## 0. Metadata\n\n- **Related ADRs:** [local](../decisions/adr.md), [linked](../decisions/alias.md)\n";
        fs::write(root.join(path), source).unwrap();
        fs::write(root.join(target), "# Authored decision\n").unwrap();
        symlink(
            root.join(target),
            root.join("docs/graph/decisions/alias.md"),
        )
        .unwrap();
        let plant = Plant::open(&root).unwrap();
        let version = plant.single_link_document_version(path).unwrap();
        let cancel = AtomicBool::new(false);
        let record = (path.to_owned(), version);
        let view = load(&plant, &record, &cancel).unwrap();
        let rows = view.visible();
        assert_eq!(rows.len(), 5);
        assert_eq!(
            rows[1].offset,
            Some(source.find("- **Related").unwrap() as u64)
        );
        assert_eq!(rows[2].offset, Some(source.find("[local]").unwrap() as u64));
        assert_eq!(rows[3].path, target);
        assert_eq!(
            rows[3].version,
            Some(plant.single_link_document_version(target).unwrap())
        );
        let origin = rows[3].graph_origin.as_ref().unwrap();
        assert_eq!(origin.path, path);
        assert_eq!(origin.version, version);
        assert!(rows[4]
            .graph_label
            .as_deref()
            .unwrap()
            .contains("Linked file unavailable"));
        fs::write(root.join(path), "# Replaced\n").unwrap();
        assert!(plant
            .validate_document_version(&origin.path, origin.version)
            .is_err());
        assert!(load(&plant, &record, &cancel).is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
