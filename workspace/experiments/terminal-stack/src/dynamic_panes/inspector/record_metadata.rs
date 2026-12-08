//! Present authored spec and decision metadata from one visible catalog page.

use super::{
    catalog::MAX_PAGE_SIZE,
    knowledge_graph::{display_atom, field},
    Section,
};
use crate::plant::{FileVersion, Plant};
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use std::{
    io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

pub(super) type Record = (PathBuf, FileVersion);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Specification,
    Decision,
}

impl Kind {
    fn prefix(self) -> &'static str {
        match self {
            Self::Specification => "SPEC-",
            Self::Decision => "ADR-",
        }
    }
}

fn base_identifier(value: &str, kind: Kind) -> Option<&str> {
    let n = kind.prefix().len();
    if !value.get(..n)?.eq_ignore_ascii_case(kind.prefix()) {
        return None;
    }
    let rest = value.get(n..)?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if !(1..=8).contains(&digits) {
        return None;
    }
    let suffix = &rest[digits..];
    if !suffix.is_empty()
        && !suffix.strip_prefix('-').is_some_and(|slug| {
            !slug.is_empty()
                && slug
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        })
    {
        return None;
    }
    value.get(..n + digits)
}

fn heading_identifier(heading: &str, kind: Kind) -> Option<(&str, &str)> {
    [":", " — ", " – ", " - "]
        .into_iter()
        .find_map(|separator| {
            let (id, title) = heading.split_once(separator)?;
            let (id, title) = (id.trim(), title.trim());
            base_identifier(id, kind)?;
            (!title.is_empty()).then_some((id, title))
        })
}

fn recorded_status(header: &str) -> Option<&str> {
    let mut status = None;
    let mut block_list = false;
    for line in header.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if line.contains('\t') {
            return None;
        }
        if line.starts_with(' ') {
            if !block_list || !line.starts_with("  - ") {
                return None;
            }
            continue;
        }
        let (key, value) = field(line)?;
        if key == "status" {
            if status.is_some() {
                return None;
            }
            status = Some(display_atom(value)?);
        }
        block_list = value.is_empty();
    }
    status
}

fn separate_header(text: &str) -> Option<(Option<&str>, &str)> {
    let Some((line, remaining)) = text.split_once('\n') else {
        return (text != "---").then_some((None, text));
    };
    if line.trim_end_matches('\r') != "---" {
        return Some((None, text));
    }
    let mut start = 0;
    for line in remaining.split_inclusive('\n') {
        if line.strip_suffix('\n')?.trim_end_matches('\r') == "---" {
            return Some((
                recorded_status(&remaining[..start]),
                &remaining[start + line.len()..],
            ));
        }
        start += line.len();
    }
    None
}

fn authored_heading(body: &str, kind: Kind, complete: bool) -> Option<(String, Option<String>)> {
    let mut depth = 0;
    let mut text = String::new();
    let mut heading = None;
    let mut primary = None;
    let mut spec_metadata = false;
    let mut declared = None;
    for (event, range) in Parser::new(body).into_offset_iter() {
        match event {
            Event::Start(Tag::BlockQuote(_) | Tag::List(_)) => depth += 1,
            Event::End(TagEnd::BlockQuote(_) | TagEnd::List(_)) => depth -= 1,
            Event::Start(Tag::Heading { level, .. }) if depth == 0 => {
                text.clear();
                heading = Some(level);
            }
            Event::Text(content) | Event::Code(content) if heading.is_some() => {
                text.push_str(&content);
            }
            Event::SoftBreak | Event::HardBreak if heading.is_some() => text.push(' '),
            Event::End(TagEnd::Heading(level)) if heading.take() == Some(level) => {
                if kind == Kind::Specification
                    && spec_metadata
                    && matches!(level, HeadingLevel::H1 | HeadingLevel::H2)
                {
                    spec_metadata = false;
                    break;
                }
                if level == HeadingLevel::H1 && primary.is_none() {
                    heading_identifier(&text, kind)?;
                    primary = Some(text.clone());
                    if kind == Kind::Decision {
                        break;
                    }
                }
                if primary.is_some()
                    && level == HeadingLevel::H2
                    && text.trim().eq_ignore_ascii_case("0. Metadata")
                {
                    spec_metadata = true;
                }
            }
            Event::Start(Tag::Item) if spec_metadata && depth == 1 => {
                let item = body.get(range)?.lines().next()?.trim_start();
                if let Some(value) = item.strip_prefix("- **Identifier:**") {
                    let value = value.trim();
                    if declared.is_some() || base_identifier(value, kind).is_none() {
                        return None;
                    }
                    declared = Some(value.to_owned());
                }
            }
            _ => {}
        }
    }
    if spec_metadata && !complete {
        return None;
    }
    Some((primary?, declared))
}

fn display_title(raw: &str) -> String {
    const TITLE_LIMIT: usize = 180;
    let mut chars = raw.chars().map(|character| match character {
        '\u{061c}'
        | '\u{200e}'
        | '\u{200f}'
        | '\u{202a}'..='\u{202e}'
        | '\u{2066}'..='\u{2069}' => ' ',
        character if character.is_control() => ' ',
        character => character,
    });
    let mut title: String = chars.by_ref().take(TITLE_LIMIT).collect();
    if chars.next().is_some() {
        title.push('…');
    }
    title
}

fn caption(text: &str, complete: bool, kind: Kind) -> Option<String> {
    let prefix = if complete {
        text
    } else {
        &text[..=text.rfind('\n')?]
    };
    let (status, body) = separate_header(prefix.strip_prefix('\u{feff}').unwrap_or(prefix))?;
    let (heading, declared) = authored_heading(body, kind, complete)?;
    let (id, title) = heading_identifier(&heading, kind)?;
    let id = match &declared {
        Some(declared)
            if base_identifier(id, kind)?
                .eq_ignore_ascii_case(base_identifier(declared, kind)?)
                && (id == base_identifier(id, kind)? || id.eq_ignore_ascii_case(declared)) =>
        {
            declared
        }
        Some(_) => return None,
        None => id,
    };
    Some(format!(
        "{id} · {} · {}",
        status.unwrap_or("status unavailable"),
        display_title(title)
    ))
}

pub(super) fn unavailable(path: &Path) -> String {
    let name = path
        .file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy();
    format!("{} · metadata unavailable", display_title(&name))
}

pub(super) fn read_page(
    plant: &Plant,
    section: Section,
    records: &[Record],
    cancel: &AtomicBool,
) -> io::Result<Vec<String>> {
    let kind = match section {
        Section::Specifications => Kind::Specification,
        Section::Decisions => Kind::Decision,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "No authored metadata for this section",
            ));
        }
    };
    if records.len() > MAX_PAGE_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Metadata page exceeds its row limit",
        ));
    }
    let mut labels = Vec::with_capacity(records.len());
    for (path, version) in records {
        if cancel.load(Ordering::Acquire) {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "Metadata read cancelled",
            ));
        }
        let label = plant
            .read_segment(path, 0, None, Some(*version))
            .ok()
            .and_then(|preview| {
                let complete = !preview.lossy && preview.end == preview.total;
                let prefix = preview.text.get(..preview.valid_prefix_bytes)?;
                let label = caption(prefix, complete, kind)?;
                plant.validate_document_version(path, *version).ok()?;
                Some(label)
            })
            .unwrap_or_else(|| unavailable(path));
        labels.push(label);
    }
    if cancel.load(Ordering::Acquire) {
        return Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "Metadata read cancelled",
        ));
    }
    Ok(labels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dynamic_panes::{ProjectId, SyntheticProjects};
    use std::fs;

    #[test]
    fn uses_recorded_fields_without_interpreting_lifecycle() {
        let authored = "---\nstatus: 'draft'\n---\n\n<!-- # SPEC-7777: example -->\n\n\
            # SPEC-0007: Render **literal** status\n\n## 0. Metadata\n\n\
            - **Identifier:** SPEC-0007-reader\n\n## 1. Summary\n\n";
        assert_eq!(
            caption(authored, true, Kind::Specification).as_deref(),
            Some("SPEC-0007-reader · draft · Render literal status"),
        );
        let legacy = "# ADR-0032: Select a stable source\n\n## Status\n\nAccepted";
        assert_eq!(
            caption(legacy, true, Kind::Decision).as_deref(),
            Some("ADR-0032 · status unavailable · Select a stable source"),
        );
    }

    #[test]
    fn title_colons_are_preserved_after_other_valid_delimiters() {
        for separator in [" — ", " – ", " - ", ": "] {
            let input = format!("# ADR-0032{separator}Keep labels: associated with source");
            assert_eq!(
                caption(&input, true, Kind::Decision).as_deref(),
                Some("ADR-0032 · status unavailable · Keep labels: associated with source"),
            );
        }
    }

    #[test]
    fn falls_back_for_conflicting_and_unfinished_authored_metadata() {
        let mismatch =
            "# SPEC-0001: Heading\n\n## 0. Metadata\n\n- **Identifier:** SPEC-0002-other\n\n";
        assert!(caption(mismatch, true, Kind::Specification).is_none());
        let unfinished =
            "# SPEC-0001: Heading\n\n## 0. Metadata\n\n- **Identifier:** SPEC-0001-first\n";
        assert!(caption(unfinished, false, Kind::Specification).is_none());
        let frontmatter =
            "---\nstatus: draft\n'\"status\"': accepted\n---\n\n# ADR-0001: Heading\n";
        assert_eq!(
            caption(frontmatter, true, Kind::Decision).as_deref(),
            Some("ADR-0001 · status unavailable · Heading"),
        );
        let fenced = "```markdown\n# ADR-0001: Example\n```\n\n# Project index\n";
        assert!(caption(fenced, true, Kind::Decision).is_none());
    }

    #[test]
    fn only_listed_current_versions_are_enriched() {
        let fixtures = SyntheticProjects::create_in(&std::env::temp_dir()).unwrap();
        let root = fixtures.path(ProjectId::Alpha).unwrap();
        fs::create_dir(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), r#"{"seed":"cypress"}"#).unwrap();
        fs::create_dir_all(root.join("docs/graph/decisions")).unwrap();
        let path = PathBuf::from("docs/graph/decisions/adr.md");
        fs::write(root.join(&path), "# ADR-0012: Initial record").unwrap();
        let plant = Plant::open(root).unwrap();
        let version = plant.read(&path).unwrap().version;
        let cancel = AtomicBool::new(false);
        let records = [(path.clone(), version)];
        assert_eq!(
            read_page(&plant, Section::Decisions, &records, &cancel).unwrap(),
            ["ADR-0012 · status unavailable · Initial record"],
        );
        fs::write(root.join(&path), "# ADR-0012: Replacement").unwrap();
        assert_eq!(
            read_page(&plant, Section::Decisions, &records, &cancel).unwrap(),
            ["adr.md · metadata unavailable"],
        );
        assert!(read_page(
            &plant,
            Section::Decisions,
            &vec![records[0].clone(); MAX_PAGE_SIZE + 1],
            &cancel
        )
        .is_err());
        cancel.store(true, Ordering::Release);
        assert!(
            matches!(read_page(&plant, Section::Decisions, &records, &cancel), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
        fs::remove_dir_all(root.join(".cypress")).unwrap();
        fs::remove_dir_all(root.join("docs")).unwrap();
    }
}
