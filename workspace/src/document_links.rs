//! Lexical resolution of local Markdown references.
//!
//! This module never opens files. A resolved path is relative to the plant root,
//! not a grant of filesystem access: callers must open it through the plant's
//! root-confined, no-symlink reader (`Plant::read_segment`). Fragment lookup is
//! left to the document reader. Percent escapes are deliberately unsupported;
//! they must not be decoded after this check.

use std::{
    fmt,
    path::{Component, Path, PathBuf},
};

const MAX_REFERENCE_BYTES: usize = 4096;
const MAX_FRAGMENT_BYTES: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentLink {
    /// Project-relative path, to be opened only through the plant reader.
    pub path: PathBuf,
    /// Fragment as supplied; its interpretation belongs to the reader.
    pub fragment: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkError {
    InvalidCurrentDocument,
    Empty,
    TooLong,
    Malformed,
    Encoded,
    Query,
    ExternalOrAbsolute,
    OutsideRoot,
    NotMarkdown,
    NotPng,
    ImageFragment,
}

impl fmt::Display for LinkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidCurrentDocument => {
                "The current document is not a project-relative Markdown path"
            }
            Self::Empty => "The reference is empty",
            Self::TooLong => "The reference is too long",
            Self::Malformed => "The reference is malformed",
            Self::Encoded => "Percent-encoded references are not supported",
            Self::Query => "References with query strings are not supported",
            Self::ExternalOrAbsolute => "External or absolute references cannot be opened here",
            Self::OutsideRoot => "The reference leaves the project root",
            Self::NotMarkdown => "The reference does not identify a Markdown document",
            Self::NotPng => "Only local PNG images can be opened",
            Self::ImageFragment => "Image fragments are unsupported",
        })
    }
}

impl std::error::Error for LinkError {}

fn is_markdown(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
}

/// Resolve a Markdown destination against a project-relative current document.
///
/// Only local `.md` destinations and same-document fragments are supported.
/// No URL decoding, filesystem access, heading interpretation, or execution is
/// performed. Resolution alone does not establish that the target exists or
/// that any directory component is safe to follow.
pub fn resolve(current: &Path, destination: &str) -> Result<DocumentLink, LinkError> {
    let link = resolve_relative(current, destination)?;
    if !is_markdown(&link.path) {
        return Err(LinkError::NotMarkdown);
    }
    Ok(link)
}

pub(crate) fn resolve_image(current: &Path, destination: &str) -> Result<DocumentLink, LinkError> {
    let link = resolve_relative(current, destination)?;
    if link.fragment.is_some() {
        return Err(LinkError::ImageFragment);
    }
    if link
        .path
        .extension()
        .is_none_or(|ext| !ext.eq_ignore_ascii_case("png"))
    {
        return Err(LinkError::NotPng);
    }
    Ok(link)
}

fn resolve_relative(current: &Path, destination: &str) -> Result<DocumentLink, LinkError> {
    if current.as_os_str().is_empty()
        || !current
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
        || !is_markdown(current)
    {
        return Err(LinkError::InvalidCurrentDocument);
    }
    if destination.is_empty() {
        return Err(LinkError::Empty);
    }
    if destination.len() > MAX_REFERENCE_BYTES {
        return Err(LinkError::TooLong);
    }
    if destination.chars().any(char::is_control) || destination.contains('\\') {
        return Err(LinkError::Malformed);
    }
    if destination.contains('%') {
        return Err(LinkError::Encoded);
    }
    if destination.contains('?') {
        return Err(LinkError::Query);
    }
    let (path, fragment) = match destination.split_once('#') {
        Some((path, fragment)) => {
            if fragment.is_empty() || fragment.contains('#') {
                return Err(LinkError::Malformed);
            }
            if fragment.len() > MAX_FRAGMENT_BYTES {
                return Err(LinkError::TooLong);
            }
            (path, Some(fragment.to_owned()))
        }
        None => (destination, None),
    };
    if path.is_empty() {
        // The only nonempty destination with an empty path is a fragment.
        return Ok(DocumentLink {
            path: current.to_owned(),
            fragment,
        });
    }
    if path.contains(':') || Path::new(path).is_absolute() {
        return Err(LinkError::ExternalOrAbsolute);
    }

    let mut resolved = current.parent().unwrap_or_else(|| Path::new("")).to_owned();
    for component in Path::new(path).components() {
        match component {
            Component::Normal(part) => resolved.push(part),
            Component::CurDir => {}
            Component::ParentDir => {
                if !resolved.pop() {
                    return Err(LinkError::OutsideRoot);
                }
            }
            Component::RootDir | Component::Prefix(_) => return Err(LinkError::ExternalOrAbsolute),
        }
    }
    Ok(DocumentLink {
        path: resolved,
        fragment,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CURRENT: &str = "docs/graph/specs/spec.md";

    #[test]
    fn image_destinations_share_relative_checks_and_limit_the_format() {
        let source = Path::new(CURRENT);
        let link = resolve_image(source, "../assets/Design résumé.PNG").unwrap();
        assert_eq!(link.path, Path::new("docs/graph/assets/Design résumé.PNG"));
        for target in [
            "https://host/image.png",
            "../../../..//image.png",
            "%2e%2e/p.png",
            "/image.png",
            "image.png#fragment",
            "image.png?query",
            "image.svg",
            "image.jpg",
            "image.gif",
            "image.webp",
            "data:image/png;base64,abc",
        ] {
            assert!(resolve_image(source, target).is_err(), "{target}");
        }
    }

    #[test]
    fn resolves_local_files_and_fragments_without_accessing_them() {
        for (reference, expected, fragment) in [
            ("#contract-1", CURRENT, Some("contract-1")),
            (
                "./other.md#details",
                "docs/graph/specs/other.md",
                Some("details"),
            ),
            (
                "../decisions/ADR-034.md#context",
                "docs/graph/decisions/ADR-034.md",
                Some("context"),
            ),
            ("../../../README.md", "README.md", None),
            (
                "notes/Design résumé.MD",
                "docs/graph/specs/notes/Design résumé.MD",
                None,
            ),
        ] {
            let link = resolve(Path::new(CURRENT), reference).unwrap();
            assert_eq!(link.path, Path::new(expected));
            assert_eq!(link.fragment.as_deref(), fragment);
        }
    }

    #[test]
    fn rejects_escape_and_untrusted_url_forms() {
        for reference in ["../../../../outside.md", "a/../../../../../outside.md"] {
            assert_eq!(
                resolve(Path::new(CURRENT), reference),
                Err(LinkError::OutsideRoot)
            );
        }
        for reference in [
            "/etc/passwd.md",
            "//host/share.md",
            "https://example.com/a.md",
            "file:///tmp/a.md",
            "C:/a.md",
            "javascript:alert.md",
        ] {
            assert_eq!(
                resolve(Path::new(CURRENT), reference),
                Err(LinkError::ExternalOrAbsolute)
            );
        }
        for reference in ["%2e%2e/secret.md", "%252e%252e/secret.md", "foo%2fbar.md"] {
            assert_eq!(
                resolve(Path::new(CURRENT), reference),
                Err(LinkError::Encoded)
            );
        }
    }

    #[test]
    fn rejects_ambiguous_malformed_or_unsupported_references() {
        assert_eq!(resolve(Path::new(CURRENT), ""), Err(LinkError::Empty));
        for reference in ["#", "a.md#x#y", "a\\b.md", "a\0b.md", "a\nb.md"] {
            assert_eq!(
                resolve(Path::new(CURRENT), reference),
                Err(LinkError::Malformed)
            );
        }
        for reference in ["a.md?x=1", "#heading?x"] {
            assert_eq!(
                resolve(Path::new(CURRENT), reference),
                Err(LinkError::Query)
            );
        }
        for reference in ["image.png", "..", "not-markdown"] {
            assert_eq!(
                resolve(Path::new(CURRENT), reference),
                Err(LinkError::NotMarkdown)
            );
        }
        assert_eq!(
            resolve(Path::new(CURRENT), &"a".repeat(MAX_REFERENCE_BYTES + 1)),
            Err(LinkError::TooLong)
        );
        assert_eq!(
            resolve(
                Path::new(CURRENT),
                &format!("#{}", "a".repeat(MAX_FRAGMENT_BYTES + 1))
            ),
            Err(LinkError::TooLong)
        );
    }

    #[test]
    fn rejects_untrusted_current_paths() {
        for current in [
            "",
            "/tmp/current.md",
            "../current.md",
            "docs/../current.md",
            "notes.txt",
        ] {
            assert_eq!(
                resolve(Path::new(current), "#section"),
                Err(LinkError::InvalidCurrentDocument)
            );
        }
    }
}
