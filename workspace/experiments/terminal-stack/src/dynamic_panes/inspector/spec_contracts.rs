//! Bounded view of a selected specification's authored contracts and failure modes.

use super::{
    catalog::{CatalogView, Row},
    record_metadata::Record,
    source_prefix,
};
use crate::plant::{CatalogEntry, Plant};
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag};
use std::{io, sync::atomic::AtomicBool};

const SCAN_BYTES: usize = 4 * 1024 * 1024;
const ENTRY_LIMIT: usize = 1024;
const FIELD_BYTES: usize = 448;
const FIELDS: [&str; 4] = ["Given", "When", "Then", "Check"];

#[derive(Clone, Copy)]
enum Kind {
    Contract,
    Failure,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Self::Contract => "Contract",
            Self::Failure => "Failure",
        }
    }

    fn from_section(heading: &str) -> Option<Self> {
        if heading.eq_ignore_ascii_case("4. Functional contracts") {
            Some(Self::Contract)
        } else if heading.eq_ignore_ascii_case("7. Failure modes") {
            Some(Self::Failure)
        } else {
            None
        }
    }
}

#[derive(Default)]
enum Field {
    #[default]
    Absent,
    Value(String),
    Multiple,
}

struct Entry<'a> {
    offset: usize,
    kind: Kind,
    slug: &'a str,
    fields: [Field; FIELDS.len()],
}

fn first_line(raw: &str) -> &str {
    raw.split(['\r', '\n']).next().unwrap_or_default()
}

pub(super) fn is_contract_slug(slug: &str) -> bool {
    slug.len() <= 128
        && slug.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
        && slug
            .bytes()
            .all(|byte| matches!(byte, b'A'..=b'Z' | b'0'..=b'9' | b'_'))
}

fn slug(title: &str, kind: Kind) -> Option<&str> {
    let (label, slug) = title.split_once(':')?;
    let slug = slug.trim();
    (label.eq_ignore_ascii_case(kind.label()) && is_contract_slug(slug)).then_some(slug)
}

fn field(text: &str) -> Option<(usize, &str)> {
    let (label, raw) = text.split_once(':')?;
    let (label, value) = if let Some(label) = label.strip_prefix("**") {
        (label, raw.strip_prefix("**")?)
    } else {
        (label, raw)
    };
    let index = FIELDS.iter().position(|field| label == *field)?;
    Some((index, value.trim()))
}

fn preview(raw: &str) -> String {
    let end = raw.floor_char_boundary((FIELD_BYTES - '…'.len_utf8()).min(raw.len()));
    let mut preview: String = raw[..end]
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    if end < raw.len() {
        preview.push('…');
    }
    preview
}

fn project<'a>(
    text: &'a str,
    truncated: bool,
    cancel: &AtomicBool,
) -> io::Result<(Vec<Entry<'a>>, bool)> {
    source_prefix::active(cancel)?;
    let Some(body) = source_prefix::markdown_body(text) else {
        return Ok((Vec::new(), true));
    };
    let base = text.len() - body.len();
    let mut entries: Vec<Entry<'a>> = Vec::new();
    let mut kind = None;
    let mut active = false;
    let mut depth = 0;
    for (event, span) in Parser::new(body).into_offset_iter() {
        source_prefix::active(cancel)?;
        match event {
            Event::Start(tag) => {
                match tag {
                    Tag::Heading { level, .. } if depth == 0 => {
                        let raw = &body[span.clone()];
                        active = false;
                        if level <= HeadingLevel::H2 {
                            kind = (level == HeadingLevel::H2)
                                .then(|| {
                                    source_prefix::atx_heading(raw, "##")
                                        .and_then(Kind::from_section)
                                })
                                .flatten();
                        } else if level == HeadingLevel::H3 {
                            if let Some(kind) = kind {
                                if let Some(slug) = source_prefix::atx_heading(raw, "###")
                                    .and_then(|title| slug(title, kind))
                                {
                                    if entries.len() == ENTRY_LIMIT {
                                        return Ok((entries, true));
                                    }
                                    entries.push(Entry {
                                        offset: base + span.start,
                                        kind,
                                        slug,
                                        fields: Default::default(),
                                    });
                                    active = true;
                                }
                            }
                        }
                    }
                    Tag::Item if active && depth == 1 => {
                        let item = &body[span];
                        let line = first_line(item);
                        if let Some(text) = line.trim_start().strip_prefix(['-', '+', '*']) {
                            if let Some((index, value)) = field(text.trim_start()) {
                                let target =
                                    &mut entries.last_mut().expect("active contract entry").fields
                                        [index];
                                *target = match target {
                                    Field::Absent => {
                                        let mut value = preview(value);
                                        if !item[line.len()..].trim().is_empty() {
                                            value.push_str(" · First line only · See source");
                                        }
                                        Field::Value(value)
                                    }
                                    _ => Field::Multiple,
                                };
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
    if truncated && active {
        entries.last_mut().expect("active contract entry").fields = Default::default();
    }
    Ok((entries, truncated))
}

pub(super) fn owns_unique_contract(
    text: &str,
    slug: &str,
    offset: u64,
    cancel: &AtomicBool,
) -> io::Result<bool> {
    let (entries, incomplete) = project(text, false, cancel)?;
    let mut matching = entries.iter().filter(|entry| entry.slug == slug);
    Ok(!incomplete
        && matching.next().is_some_and(|entry| {
            matches!(entry.kind, Kind::Contract) && entry.offset as u64 == offset
        })
        && matching.next().is_none())
}

pub(super) fn load(plant: &Plant, record: &Record, cancel: &AtomicBool) -> io::Result<CatalogView> {
    let (path, version) = record;
    let entry = CatalogEntry {
        path: path.clone(),
        version: *version,
    };
    plant.validate_single_link_document_version(path, *version)?;
    let (text, truncated) = source_prefix::read(plant, &entry, SCAN_BYTES, cancel)?;
    let (contracts, incomplete) = project(&text, truncated, cancel)?;
    plant.validate_single_link_document_version(path, *version)?;
    source_prefix::active(cancel)?;
    let mut rows = vec![Row::graph(
        path.clone(),
        "Open specification source".into(),
        Some(*version),
    )];
    for entry in contracts {
        source_prefix::active(cancel)?;
        let caption = format!(
            "{} · {} · Byte {}",
            entry.kind.label(),
            entry.slug,
            entry.offset
        );
        let mut row = Row::graph(path.clone(), caption.clone(), Some(*version));
        row.offset = Some(entry.offset as u64);
        if matches!(entry.kind, Kind::Contract) {
            row.contract_slug = Some(entry.slug.to_owned());
        }
        let mut tooltip = caption;
        for (field, value) in FIELDS.iter().zip(entry.fields) {
            let value = match value {
                Field::Absent => continue,
                Field::Value(ref value) => value.as_str(),
                Field::Multiple => "Multiple authored entries · See source",
            };
            tooltip.push_str(&format!("\n{field} · {value}"));
        }
        row.record_metadata = Some(tooltip);
        rows.push(row);
    }
    Ok(CatalogView::ready(rows, incomplete))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    #[test]
    fn specs_keep_authored_sections_fields_and_duplicate_source_locations() {
        let text = concat!(
            "---\r\nnotes: |\r\n  ## 4. Functional contracts\r\n  ### Contract: NOT_BODY\r\n---\r\n",
            "# SPEC-0001\r\n\r\n### Contract: OUTSIDE\r\n\r\n",
            "## 4. Functional contracts\r\n\r\n",
            "### Contract: FIRST_CONTRACT ###\r\n\r\n",
            "- **Given:** source input\r\n- **When:** fixture runs\r\n- Then: authored output\r\n",
            "- **Check:** run — fixture --check\r\n- Check: covered — authored second entry\r\n\r\n",
            "> - Check: wrong nested value\r\n\r\n",
            "### Contract: FIRST_CONTRACT\r\n\r\n",
            "```md\r\n- Check: fake\r\n### Contract: FENCED\r\n```\r\n\r\n",
            "### Contract: LITERAL_HASH#\r\n\r\n",
            "## 7. Failure modes\r\n\r\n",
            "### Failure: AUTHORED_FAILURE\r\n\r\n- Check: review — recorded wording\r\n",
        );
        let cancel = AtomicBool::new(false);
        let (entries, incomplete) = project(text, false, &cancel).unwrap();
        assert!(!incomplete);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].slug, "FIRST_CONTRACT");
        assert_eq!(entries[1].slug, entries[0].slug);
        assert!(entries[1].offset > entries[0].offset);
        assert!(text[entries[0].offset..].starts_with("### Contract: FIRST_CONTRACT ###"));
        assert!(matches!(&entries[0].fields[0], Field::Value(value) if value == "source input"));
        assert!(matches!(&entries[0].fields[1], Field::Value(value) if value == "fixture runs"));
        assert!(matches!(&entries[0].fields[2], Field::Value(value) if value == "authored output"));
        assert!(matches!(entries[0].fields[3], Field::Multiple));
        assert!(matches!(entries[1].fields[3], Field::Absent));
        assert_eq!(entries[2].kind.label(), "Failure");
        assert!(text[entries[2].offset..].starts_with("### Failure: AUTHORED_FAILURE"));
        assert!(
            matches!(&entries[2].fields[3], Field::Value(value) if value == "review — recorded wording")
        );
    }

    #[test]
    fn specs_limit_rows_and_leave_partial_fields_unprojected() {
        let cancel = AtomicBool::new(false);
        let source = "## 4. Functional contracts\n\n### Contract: HERE\n\n- **Check:** authored\n";
        let (entries, incomplete) = project(source, true, &cancel).unwrap();
        assert!(incomplete);
        assert!(matches!(entries[0].fields[3], Field::Absent));
        let many = format!(
            "## 4. Functional contracts\n\n{}",
            "### Contract: HERE\n\n".repeat(ENTRY_LIMIT + 1)
        );
        assert!(
            matches!(project(&many, false, &cancel), Ok((entries, true)) if entries.len() == ENTRY_LIMIT)
        );
        assert!(
            matches!(project(source, false, &AtomicBool::new(true)), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
    }

    #[test]
    fn specs_open_the_exact_versioned_heading() {
        let root =
            std::env::temp_dir().join(format!("cypress-spec-contracts-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/specs/SPEC-0001.md");
        fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
        let source = concat!(
            "# SPEC-0001: Échantillon\r\n\r\n## 4. Functional contracts\r\n\r\n",
            "### Contract: HERE\r\n\r\n- **Given:** input\r\n",
            "- **Check:** test\r\n  continuation remains in source\r\n",
        );
        fs::write(root.join(path), source).unwrap();
        let plant = Plant::open(&root).unwrap();
        let version = plant.single_link_document_version(path).unwrap();
        let record = (path.to_owned(), version);
        let cancel = AtomicBool::new(false);
        let view = load(&plant, &record, &cancel).unwrap();
        let row = &view.visible()[1];
        assert_eq!(
            row.offset,
            Some(source.find("### Contract").unwrap() as u64)
        );
        assert_eq!(row.version, Some(version));
        let tooltip = row.record_metadata.as_deref().unwrap();
        assert!(tooltip.contains("\nGiven · input\nCheck · test · First line only · See source"));
        assert!(!tooltip.contains("continuation remains in source"));
        let opened = plant
            .read_segment(path, row.offset.unwrap(), None, row.version)
            .unwrap();
        assert!(opened.text.starts_with("### Contract: HERE"));
        assert!(opened.text.contains("continuation remains in source"));
        fs::write(root.join(path), "# Replaced\n").unwrap();
        assert!(load(&plant, &record, &cancel).is_err());
        assert!(plant
            .read_segment(path, row.offset.unwrap(), None, row.version)
            .is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
