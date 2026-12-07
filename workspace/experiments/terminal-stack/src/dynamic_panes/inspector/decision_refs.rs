//! Bounded source projection of authored ADR sections, references, and amendments.

use super::{
    catalog::{CatalogView, GraphOrigin, Row},
    record_metadata::Record,
    source_prefix,
};
use crate::{
    document_links,
    plant::{CatalogEntry, Plant},
};
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use std::{
    io,
    path::{Component, Path, PathBuf},
    sync::atomic::AtomicBool,
};

const SCAN_BYTES: usize = 256 * 1024;
const ENTRY_LIMIT: usize = 48;
const LABEL_BYTES: usize = 320;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Outline {
    References,
    Record,
}

enum Entry<'a> {
    Heading(&'a str),
    Reference {
        raw: &'a str,
        target: Option<PathBuf>,
    },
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

fn root_code_path(code: &str) -> Option<PathBuf> {
    if code.len() > LABEL_BYTES
        || !code.starts_with("docs/")
        || !code.ends_with(".md")
        || code.split('/').any(|part| {
            matches!(part, "" | "." | "..")
                || !part.bytes().all(|byte| matches!(byte, b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.'))
        })
    {
        return None;
    }
    Some(PathBuf::from(code))
}

fn entry_heading(raw: &str, outline: Outline) -> Option<(&str, bool)> {
    let heading = source_prefix::atx_heading(raw, "##")?;
    if outline == Outline::Record {
        return ["Context", "Decision", "Consequences", "Status"]
            .iter()
            .any(|name| heading.eq_ignore_ascii_case(name))
            .then_some((heading, false));
    }
    let reference = ["References", "Related"]
        .iter()
        .any(|name| heading.eq_ignore_ascii_case(name));
    let amendment = heading
        .split(|ch: char| ch.is_whitespace() || matches!(ch, ',' | ':' | '—' | '–' | '('))
        .next()
        .is_some_and(|word| {
            ["Amendment", "Amendments"]
                .iter()
                .any(|name| word.eq_ignore_ascii_case(name))
        });
    (reference || amendment).then_some((heading, reference))
}

fn project<'a>(
    path: &Path,
    text: &'a str,
    outline: Outline,
    cancel: &AtomicBool,
) -> io::Result<(Vec<(usize, Entry<'a>)>, bool)> {
    source_prefix::active(cancel)?;
    let Some(body) = source_prefix::markdown_body(text) else {
        return Ok((Vec::new(), true));
    };
    let base = text.len() - body.len();
    let mut depth = 0;
    let mut inline_container = 0;
    let mut references = false;
    let mut entries = Vec::new();
    for (event, span) in Parser::new(body).into_offset_iter() {
        source_prefix::active(cancel)?;
        let offset = base + span.start;
        let raw = &body[span];
        let entry = match event {
            Event::Start(tag) => {
                let entry = match tag {
                    Tag::Heading { level, .. } if depth == 0 && level <= HeadingLevel::H2 => {
                        let heading = (level == HeadingLevel::H2)
                            .then(|| entry_heading(raw, outline))
                            .flatten();
                        references = heading.is_some_and(|(_, reference)| reference);
                        heading.map(|(heading, _)| Entry::Heading(heading))
                    }
                    Tag::Link { dest_url, .. } => {
                        inline_container += 1;
                        (references && inline_container == 1).then(|| Entry::Reference {
                            raw,
                            target: document_links::resolve(path, &dest_url)
                                .ok()
                                .filter(|link| link.fragment.is_none())
                                .map(|link| link.path),
                        })
                    }
                    Tag::Image { .. } => {
                        inline_container += 1;
                        None
                    }
                    _ => None,
                };
                depth += 1;
                entry
            }
            Event::End(tag) => {
                depth -= 1;
                if matches!(tag, TagEnd::Link | TagEnd::Image) {
                    inline_container -= 1;
                }
                None
            }
            Event::Code(code) if references && inline_container == 0 => {
                root_code_path(&code).map(|target| Entry::Reference {
                    raw,
                    target: Some(target),
                })
            }
            _ => None,
        };
        if let Some(entry) = entry {
            if entries.len() == ENTRY_LIMIT {
                return Ok((entries, true));
            }
            entries.push((offset, entry));
        }
    }
    Ok((entries, false))
}

pub(super) fn load(
    plant: &Plant,
    record: &Record,
    outline: Outline,
    cancel: &AtomicBool,
) -> io::Result<CatalogView> {
    let (path, version) = record;
    if outline == Outline::Record
        && !path
            .strip_prefix("docs/graph/decisions")
            .is_ok_and(|relative| {
                relative
                    .components()
                    .all(|part| matches!(part, Component::Normal(_)))
                    && relative
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
            })
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Not an authored decision document",
        ));
    }
    let entry = CatalogEntry {
        path: path.clone(),
        version: *version,
    };
    plant.validate_single_link_document_version(path, *version)?;
    let (text, truncated) = source_prefix::read(plant, &entry, SCAN_BYTES, cancel)?;
    let (entries, limited) = project(path, &text, outline, cancel)?;
    let mut rows = vec![Row::graph(
        path.clone(),
        "Open decision source".into(),
        Some(*version),
    )];
    for (occurrence, (offset, item)) in entries.into_iter().enumerate() {
        source_prefix::active(cancel)?;
        let mut source = |caption: String| {
            let mut row = Row::graph(path.clone(), caption, Some(*version));
            row.offset = Some(offset as u64);
            rows.push(row);
        };
        match item {
            Entry::Heading(heading) if outline == Outline::Record => {
                source(format!("{} · Byte {offset}", label(heading)));
            }
            Entry::Heading(heading) => source(label(heading)),
            Entry::Reference { raw, target } => {
                let has_local_target = target.is_some();
                let target = target.filter(|_| !truncated).and_then(|target| {
                    let version = plant.single_link_document_version(&target).ok()?;
                    Some((target, version))
                });
                let status = match (has_local_target, truncated, target.is_some()) {
                    (_, _, true) => "",
                    (true, false, false) => " · Linked file unavailable",
                    _ => " · Source only",
                };
                source(format!("Reference · {}{status}", label(raw)));
                if let Some((target, target_version)) = target {
                    let caption =
                        format!("Open linked file · {}", label(&target.to_string_lossy()));
                    let mut row = Row::graph(target, caption, Some(target_version));
                    row.graph_origin = Some(GraphOrigin {
                        path: path.clone(),
                        version: *version,
                        occurrence,
                    });
                    rows.push(row);
                }
            }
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

    #[test]
    fn decision_record_keeps_authored_heading_offsets_and_rechecks_source_version() {
        let root =
            std::env::temp_dir().join(format!("cypress-decision-record-{}", std::process::id()));
        let path = Path::new("docs/graph/decisions/adr-fixture.md");
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
        let text = concat!(
            "---\r\nstatus: recorded-frontmatter-value\r\nnotes: |\r\n  ## Context\r\n---\r\n",
            "# ADR fixture\r\n\r\n## Decision#\r\n\r\n",
            "## Context ##\r\n\r\n### Status\r\n\r\n",
            "> ## Status\r\n\r\n",
            "## Decision\r\n\r\n## Consequences\r\n\r\n",
            "## Status \r\n\r\nAuthored body text.\r\n\r\n",
            "## References\r\n\r\n[External](https://example.test/)\r\n",
        );
        fs::write(root.join(path), text).unwrap();
        let plant = Plant::open(&root).unwrap();
        let version = plant.single_link_document_version(path).unwrap();
        let record = (path.to_owned(), version);
        let cancel = AtomicBool::new(false);
        let view = load(&plant, &record, Outline::Record, &cancel).unwrap();
        let rows = view.visible();
        assert_eq!(rows.len(), 5);
        let literals = [
            "## Context ##",
            "## Decision\r",
            "## Consequences",
            "## Status \r",
        ];
        for (row, literal) in rows[1..].iter().zip(literals) {
            let offset = text.find(literal).unwrap() as u64;
            assert_eq!(row.offset, Some(offset));
            assert_eq!(row.version, Some(version));
            assert!(plant
                .read_segment(path, offset, None, row.version)
                .unwrap()
                .text
                .starts_with(literal.trim_end_matches('\r')));
        }
        let outside = ("docs/graph/specs/fixture.md".into(), version);
        assert!(matches!(
            load(&plant, &outside, Outline::Record, &cancel),
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied
        ));
        fs::write(root.join(path), "# Replaced\n").unwrap();
        assert!(load(&plant, &record, Outline::Record, &cancel).is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn projects_reference_sections_and_amendments_at_exact_authored_offsets() {
        let path = Path::new("docs/graph/decisions/adr.md");
        let text = concat!(
            "# Decision\r\n\r\n",
            "[Outside](outside.md)\r\n\r\n",
            "## References\r\n\r\n",
            "- [Local](../specs/spec.md), `docs/graph/plans/grill.md`.\r\n",
            "- [Fragment](../specs/spec.md#scope) and [External](https://example.com/note.md).\r\n",
            "- Bare ADR-0001 prose and `docs/../other.md`.\r\n\r\n",
            "```md\r\n[Fake](elsewhere.md)\r\n```\r\n\r\n",
            "## Amendment — date\r\n\r\n",
            "[Source only in amendment](note.md)\r\n\r\n",
            "## Related\r\n\r\n",
            "[Cross-root](../../../../secret.md)\r\n",
        );
        let (entries, incomplete) =
            project(path, text, Outline::References, &AtomicBool::new(false)).unwrap();
        assert!(!incomplete);
        assert_eq!(entries.len(), 8);
        for ((offset, entry), expected) in entries.into_iter().zip([
            "## References",
            "[Local]",
            "`docs/graph/plans/grill.md`",
            "[Fragment]",
            "[External]",
            "## Amendment",
            "## Related",
            "[Cross-root]",
        ]) {
            assert!(text[offset..].starts_with(expected));
            if let Entry::Reference { target, .. } = entry {
                let target = target.as_deref().and_then(Path::to_str);
                match expected {
                    "[Local]" => assert_eq!(target, Some("docs/graph/specs/spec.md")),
                    "`docs/graph/plans/grill.md`" => {
                        assert_eq!(target, Some("docs/graph/plans/grill.md"))
                    }
                    _ => assert_eq!(target, None),
                }
            }
        }
    }

    #[test]
    fn decision_links_open_only_safe_targets_with_independent_versions() {
        let root =
            std::env::temp_dir().join(format!("cypress-decision-refs-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        let folder = "docs/graph/decisions";
        fs::create_dir_all(root.join(folder)).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let source = Path::new(folder).join("adr.md");
        let target = Path::new(folder).join("local.md");
        fs::write(
            root.join(&source),
            concat!(
                "# Decision\n\n## References\n\n",
                "- [Good](local.md)\n- [Symlink](symlink.md)\n- [Hard link](hardlink.md)\n",
                "\n## Amendment — first\n\nText.\n",
            ),
        )
        .unwrap();
        fs::write(root.join(&target), "# Local\n").unwrap();
        fs::write(root.join("outside.md"), "# Outside\n").unwrap();
        symlink(
            root.join("outside.md"),
            root.join(folder).join("symlink.md"),
        )
        .unwrap();
        fs::hard_link(
            root.join("outside.md"),
            root.join(folder).join("hardlink.md"),
        )
        .unwrap();
        let plant = Plant::open(&root).unwrap();
        let version = plant.single_link_document_version(&source).unwrap();
        let record = (source.clone(), version);
        let cancel = AtomicBool::new(false);
        let view = load(&plant, &record, Outline::References, &cancel).unwrap();
        let rows = view.visible();
        assert_eq!(rows.len(), 7);
        let linked = &rows[3];
        assert_eq!(linked.path, target);
        assert_eq!(linked.graph_origin.as_ref().unwrap().version, version);
        for row in &rows[4..6] {
            assert_eq!(row.path, source);
            assert!(row
                .graph_label
                .as_deref()
                .unwrap()
                .ends_with("Linked file unavailable"));
        }
        let amendment = rows[6].offset.unwrap();
        assert!(plant
            .read_segment(&source, amendment, None, Some(version))
            .unwrap()
            .text
            .starts_with("## Amendment"));

        fs::write(root.join(&target), "# Local changed\n").unwrap();
        assert!(plant
            .read_segment(&target, 0, None, linked.version)
            .is_err());
        fs::write(root.join(&source), "# Decision changed\n").unwrap();
        assert!(load(&plant, &record, Outline::References, &cancel).is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn yaml_frontmatter_cannot_contribute_references_or_amendments() {
        let path = Path::new("docs/graph/decisions/adr.md");
        let body = "## Related\r\n\r\n[Body](body.md)\r\n";
        let cancel = AtomicBool::new(false);
        for newline in ["\n", "\r\n", "\r"] {
            let header = [
                "\u{feff}---",
                "notes: |",
                "  ## References",
                "  [False link](false.md)",
                "  ---",
                "  ## Amendment — false",
                "",
            ]
            .join(newline);
            let text = format!("{header}---{newline}{body}");
            let (entries, incomplete) = project(path, &text, Outline::References, &cancel).unwrap();
            assert!(!incomplete);
            assert_eq!(entries.len(), 2);
            assert_eq!(entries[0].0, text.find("## Related").unwrap());
            assert_eq!(entries[1].0, text.find("[Body]").unwrap());

            let unterminated = format!("{header}{body}");
            let (entries, incomplete) =
                project(path, &unterminated, Outline::References, &cancel).unwrap();
            assert!(entries.is_empty());
            assert!(incomplete);
        }
    }

    #[test]
    fn decision_references_preserve_literal_hashes_and_accept_atx_closers() {
        let path = Path::new("adr.md");
        let text = concat!(
            "## References#\n\n[False](false.md)\n\n",
            "## Related###\n\n[Also false](false.md)\n\n",
            "## Amendment#\n\n",
            "## References ###\n\n[Real](real.md)\n\n",
            "## Related\t##\n\n[Other](other.md)\n\n",
            "## Amendment — date###\n",
        );
        let (entries, incomplete) =
            project(path, text, Outline::References, &AtomicBool::new(false)).unwrap();
        assert!(!incomplete);
        assert_eq!(entries.len(), 5);
        assert!(matches!(entries[0].1, Entry::Heading("References")));
        assert!(matches!(
            entries[1].1,
            Entry::Reference {
                raw: "[Real](real.md)",
                ..
            }
        ));
        assert!(matches!(entries[2].1, Entry::Heading("Related")));
        assert!(matches!(
            entries[3].1,
            Entry::Reference {
                raw: "[Other](other.md)",
                ..
            }
        ));
        assert!(matches!(
            entries[4].1,
            Entry::Heading("Amendment — date###")
        ));
    }

    #[test]
    fn bounds_entries_and_stops_on_cancellation() {
        let path = Path::new("adr.md");
        let text = format!(
            "## References\n\n{}",
            "- [one](one.md)\n".repeat(ENTRY_LIMIT * 2)
        );
        let (entries, incomplete) =
            project(path, &text, Outline::References, &AtomicBool::new(false)).unwrap();
        assert_eq!(entries.len(), ENTRY_LIMIT);
        assert!(incomplete);
        assert!(
            matches!(project(path, &text, Outline::References, &AtomicBool::new(true)), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
    }
}
