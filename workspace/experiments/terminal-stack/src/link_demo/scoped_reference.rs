//! Terminal reference forms whose document scope is present in the observed token.

use super::{load_opened_document, load_source_with_layout, Completed, Lookup};
use crate::{
    authored_outline::Kind,
    identifier::{filename_identifies, Hit, Results},
    plant::{Collection, Plant},
};
use std::{
    io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

const MAX_SPEC_FILES: usize = 8;
const MAX_DECLARATIONS: usize = 64;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Reference<'a> {
    Contract { spec: &'a str, slug: &'a str },
    Node(&'a str),
    Plan(&'a str),
    /// A full plant-relative owner-record path, `docs/graph/specs/<file>.md` or
    /// `docs/graph/decisions/<file>.md`: the folder and the file name.
    Record {
        folder: &'a str,
        file: &'a str,
    },
}

/// `docs/graph/specs/SPEC-0007-x.md` and `docs/graph/decisions/adr-0001-x.md`
/// and nothing else: the exact prefix, one of the two owner folders, and a file
/// name of the owner shape whose kind belongs to that folder. No `./`, no
/// absolute or drive path, no `..`, no nested (archive) folder.
fn record_path(value: &str) -> Option<(&str, &str)> {
    let rest = value.strip_prefix("docs/graph/")?;
    let (folder, file) = rest.split_once('/')?;
    let kind = match folder {
        "specs" => "spec",
        "decisions" => "adr",
        _ => return None,
    };
    let safe = !file.starts_with('.')
        && file
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'));
    let (head, _) = file.split_once('-')?;
    (safe && head.eq_ignore_ascii_case(kind) && super::file_name_identifier(file).is_some())
        .then_some((folder, file))
}

pub(crate) fn parse(value: &str) -> Option<Reference<'_>> {
    if value.len() > 128 {
        return None;
    }
    if let Some((spec, slug)) = value.split_once('/') {
        let spec_number = spec.strip_prefix("SPEC-");
        if spec_number.is_some_and(|number| {
            number.len() == 4 && number.bytes().all(|byte| byte.is_ascii_digit())
        }) && slug.len() >= 3
            && slug.as_bytes()[0].is_ascii_uppercase()
            && slug
                .bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
        {
            return Some(Reference::Contract { spec, slug });
        }
    }
    if let Some((folder, file)) = record_path(value) {
        return Some(Reference::Record { folder, file });
    }
    let file = value.strip_prefix("docs/graph/").unwrap_or(value);
    if file.starts_with("plans/")
        && file.ends_with(".md")
        && file.split('/').all(|part| {
            !part.is_empty()
                && !part.starts_with('.')
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
        })
    {
        return Some(Reference::Plan(file));
    }
    if let Some((kind, name)) = value.split_once('.') {
        if matches!(
            kind,
            "subsystem"
                | "stack"
                | "platform"
                | "data"
                | "crosscut"
                | "domain"
                | "expertise"
                | "deviation"
        ) && name
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_lowercase())
            && name.split('.').all(|part| {
                !part.is_empty()
                    && part.bytes().all(|byte| {
                        byte.is_ascii_lowercase()
                            || byte.is_ascii_digit()
                            || matches!(byte, b'-' | b'_')
                    })
            })
            && !name.ends_with(".md")
        {
            return Some(Reference::Node(value));
        }
    }
    None
}

pub(super) fn resolve(
    reference: Reference<'_>,
    plant: &Plant,
    native_columns: Option<usize>,
    paging: bool,
    cancel: &AtomicBool,
) -> Result<Completed, String> {
    let (path, candidate) = match reference {
        Reference::Contract { spec, slug } => {
            return contract(plant, spec, slug, native_columns, paging, cancel)
                .map(Completed::Search)
                .map_err(|error| error.to_string());
        }
        Reference::Record { folder, file } => {
            return super::lookup_record_path(plant, folder, file, native_columns, paging, cancel)
                .map_err(|error| error.to_string());
        }
        Reference::Node(id) => (
            PathBuf::from("docs/graph/nodes").join(format!("{id}.md")),
            true,
        ),
        Reference::Plan(file) => (Path::new("docs/graph").join(file), false),
    };
    load_opened_document(plant, &path, None, native_columns, paging, cancel).map(|mut source| {
        source.candidate = candidate;
        Completed::Selected {
            source,
            incomplete: false,
        }
    })
}

fn check_cancel(cancel: &AtomicBool) -> io::Result<()> {
    if cancel.load(Ordering::Acquire) {
        return Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "Contract lookup cancelled",
        ));
    }
    Ok(())
}

fn contract(
    plant: &Plant,
    spec: &str,
    slug: &str,
    native_columns: Option<usize>,
    paging: bool,
    cancel: &AtomicBool,
) -> io::Result<Lookup> {
    let mut results = Results {
        hits: Vec::new(),
        incomplete: false,
    };
    let catalog = match plant.list_versioned_cancellable(Collection::Specifications, cancel) {
        Ok(catalog) => catalog,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(Lookup {
                results,
                primary: None,
                source: None,
                owner_notice: Some("Specification collection unavailable."),
            });
        }
        Err(error) => return Err(error),
    };
    let mut records = catalog
        .records
        .into_iter()
        .filter(|record| filename_identifies(&record.path, spec));
    let contract = format!("Contract: {slug}");
    let failure = format!("Failure: {slug}");
    results.incomplete = catalog.incomplete;
    for record in records.by_ref().take(MAX_SPEC_FILES) {
        check_cancel(cancel)?;
        if record.version.size > super::MAX_SOURCE_BYTES {
            results.incomplete = true;
            continue;
        }
        let source = match load_opened_document(
            plant,
            &record.path,
            Some(record.version),
            native_columns,
            paging,
            cancel,
        ) {
            Ok(source) => source,
            Err(_) => {
                check_cancel(cancel)?;
                results.incomplete = true;
                continue;
            }
        };
        results.incomplete |=
            source.limited || source.page.is_some() || source.formatted.outline.incomplete;
        let mut previous = 0;
        let mut line = 1u64;
        for entry in source.formatted.outline.entries.iter().filter(|entry| {
            entry.kind == Kind::Heading
                && entry.level == 3
                && (entry.label == contract || entry.label == failure)
        }) {
            check_cancel(cancel)?;
            let Some(prefix) = source.text.get(previous..entry.byte) else {
                results.incomplete = true;
                continue;
            };
            line += prefix.bytes().filter(|&byte| byte == b'\n').count() as u64;
            previous = entry.byte;
            results.hits.push(Hit {
                path: record.path.clone(),
                line,
                offset: entry.byte as u64,
                heading: true,
                version: record.version,
            });
            if results.hits.len() == MAX_DECLARATIONS {
                results.incomplete = true;
                break;
            }
        }
        if results.hits.len() == MAX_DECLARATIONS {
            break;
        }
    }
    results.incomplete |= records.next().is_some();
    let primary = (!results.incomplete && results.hits.len() == 1).then_some(0);
    let source = primary.map(|index| {
        load_source_with_layout(plant, &results.hits[index], native_columns, paging, cancel).map(
            |mut source| {
                source.candidate = true;
                source
            },
        )
    });
    let notice = if results.incomplete {
        "Authored contract heading inspection was incomplete."
    } else if results.hits.len() > 1 {
        "Multiple authored contract headings match. Choose a candidate source."
    } else {
        "No authored contract heading matched in the named specification."
    };
    Ok(Lookup {
        results,
        primary,
        source,
        owner_notice: Some(notice),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn only_project_scoped_syntax_is_a_terminal_reference() {
        assert_eq!(
            parse("SPEC-0007/DOC_SCOPE"),
            Some(Reference::Contract {
                spec: "SPEC-0007",
                slug: "DOC_SCOPE"
            }),
        );
        assert_eq!(
            parse("docs/graph/plans/grill/increment-01-description.md"),
            Some(Reference::Plan("plans/grill/increment-01-description.md")),
        );
        assert_eq!(
            parse("subsystem.audit"),
            Some(Reference::Node("subsystem.audit"))
        );
        for unsupported in [
            "DOC_SCOPE",
            "source.md",
            "increment-01",
            "https://example.com/plans/grill.md",
            "plans/grill/../other.md",
            "docs/graph/plans//grill.md",
            "plans/%2e%2e/file.md",
            "SPEC-0007/DOC_SCOPE/other",
            "subsystem.audit.md",
        ] {
            assert_eq!(parse(unsupported), None, "{unsupported}");
        }
    }

    #[test]
    fn contract_scope_checks_authored_headings_and_reports_duplicates_or_incomplete_scans(
    ) -> io::Result<()> {
        let root =
            std::env::temp_dir().join(format!("cypress-contract-reference-{}", std::process::id()));
        fs::create_dir(&root)?;
        fs::create_dir(root.join(".cypress"))?;
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#)?;
        let specs = root.join("docs/graph/specs");
        fs::create_dir_all(&specs)?;
        let first = specs.join("SPEC-0007-owner.md");
        let text = "# Spec\n\n`DOC_SCOPE` is mentioned.\n\n~~~md\n### Contract: DOC_SCOPE\n~~~\n\n### Contract: DOC_SCOPE\n\nAuthored body\n";
        fs::write(first, text)?;
        fs::write(
            specs.join("SPEC-9999-other.md"),
            "### Contract: DOC_SCOPE\n",
        )?;
        let plant = Plant::open(&root)?;
        let cancel = AtomicBool::new(false);
        let found = contract(&plant, "SPEC-0007", "DOC_SCOPE", Some(90), true, &cancel)?;
        assert_eq!(found.primary, Some(0));
        assert_eq!(found.results.hits.len(), 1);
        assert_eq!(
            found.results.hits[0].offset as usize,
            text.rfind("### Contract:").unwrap()
        );
        assert!(found.source.unwrap().unwrap().candidate);

        fs::create_dir(specs.join("nested"))?;
        let other = specs.join("nested/SPEC-0007-second.md");
        fs::write(&other, "### Failure: DOC_SCOPE\n")?;
        let duplicates = contract(&plant, "SPEC-0007", "DOC_SCOPE", Some(90), true, &cancel)?;
        assert!(duplicates.primary.is_none() && duplicates.source.is_none());
        assert_eq!(duplicates.results.hits.len(), 2);
        assert!(!duplicates.results.incomplete);

        fs::File::create(&other)?.set_len(super::super::MAX_SOURCE_BYTES + 1)?;
        let partial = contract(&plant, "SPEC-0007", "DOC_SCOPE", Some(90), true, &cancel)?;
        assert!(partial.primary.is_none() && partial.results.incomplete);
        assert_eq!(partial.results.hits.len(), 1);
        cancel.store(true, Ordering::Release);
        assert!(contract(&plant, "SPEC-0007", "DOC_SCOPE", Some(90), true, &cancel).is_err());
        fs::remove_dir_all(&root)?;
        Ok(())
    }
}
