//! Explicitly invoked, read-only pointer-to-source comparison experiment.
pub(crate) mod scoped_reference;
#[cfg(test)]
mod project_files_tests;

use crate::{document_links::DocumentLink, identifier, markdown, plant};
use std::{
    io,
    ops::Range,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
        Arc,
    },
    thread,
};

// Matches the identifier search's per-file limit, so every file that can be
// resolved by this experiment fits in the scrollable source buffer.
const MAX_SOURCE_BYTES: u64 = 4 * 1024 * 1024;
#[derive(Clone)]
struct SourcePage {
    window: crate::source_pages::Window,
    version: plant::FileVersion,
    lossy: bool,
    unresolved_heading: Option<String>,
    history: crate::source_pages::History,
}

pub(crate) struct LoadedSource {
    page: Option<SourcePage>,
    evidence: Option<crate::recorded_evidence::Projection>,
    path: PathBuf,
    version: plant::FileVersion,
    pub(crate) text: String,
    focus_byte: Option<i32>,
    pub(crate) formatted: markdown::Rendered,
    filename: String,
    raw_limited: bool,
    limited: bool,
    candidate: bool,
}
struct Lookup {
    results: identifier::Results,
    primary: Option<usize>,
    source: Option<Result<LoadedSource, String>>,
    owner_notice: Option<&'static str>,
}
enum Completed {
    Search(Lookup),
    Selected {
        source: LoadedSource,
        incomplete: bool,
    },
    SourceRecord(LoadedSource),
    Linked(DocumentTransition, Result<LoadedSource, String>),
    /// A clicked project file that is shown as a plain message (binary, too
    /// large): its plant-relative path, the status headline, the message.
    Notice(PathBuf, String, String),
    Resumed(Result<(LoadedSource, bool, bool), String>),
    Refreshed(Result<LoadedSource, String>),
    SourcePage(Result<LoadedSource, String>),
    WholeSource(Result<(WholeSourceMatches, Option<LoadedSource>), String>),
    Tables(Result<crate::reader_tables::View, String>),
    Image(Result<crate::reader_image::Loaded, crate::reader_image::LoadError>),
}
type Outcome = (u64, Result<Completed, String>);
pub struct ReaderUpdate {
    pub text: String,
    pub focus_byte: Option<i32>,
    pub status: String,
    pub status_tooltip: Option<String>,
    pub styles: Option<String>,
    pub source_available: bool,
    pub source_mode: bool,
    /// Keep the current text buffer and scroll position for status-only updates.
    pub preserve_view: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkHit {
    generation: u64,
    index: usize,
    pub range: Range<usize>,
}

pub enum LinkActivation {
    Loading,
    Focus(i32),
    Unavailable(String),
    ImageLoading {
        title: String,
        filename: String,
        target: crate::reader_image::Target,
    },
}

#[derive(Clone, Copy)]
pub(crate) enum DocumentMovement {
    Back,
    Forward,
}

const DOCUMENT_HISTORY_LIMIT: usize = 12;

struct WholeSourceMatches {
    path: PathBuf,
    version: plant::FileVersion,
    query: String,
    offsets: Vec<u64>,
    selected: usize,
    incomplete: bool,
}

pub(crate) enum WholeSourceFind<'a> {
    Idle,
    Searching,
    Matches {
        selected: Option<(usize, u64)>,
        width: usize,
        count: usize,
        incomplete: bool,
    },
    Failed(&'a str),
}

#[derive(Clone)]
pub(crate) struct DocumentVisit {
    path: PathBuf,
    version: plant::FileVersion,
    window: Option<crate::source_pages::Window>,
    unresolved_heading: Option<String>,
    formatted_byte: Option<i32>,
    source_byte: Option<i32>,
    source_mode: bool,
    incomplete: bool,
    candidate: bool,
}

impl DocumentVisit {
    pub(crate) fn label(&self) -> String {
        self.path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .chars()
            .take(160)
            .map(|ch| if ch.is_control() { '�' } else { ch })
            .collect()
    }
}

#[derive(Clone)]
struct DocumentTransition {
    previous: DocumentVisit,
    movement: Option<DocumentMovement>,
    source_mode: bool,
    incomplete: bool,
}

#[derive(Default)]
struct DocumentHistory {
    back: std::collections::VecDeque<DocumentVisit>,
    forward: std::collections::VecDeque<DocumentVisit>,
}

impl DocumentHistory {
    fn visits(&self, movement: DocumentMovement) -> &std::collections::VecDeque<DocumentVisit> {
        match movement {
            DocumentMovement::Back => &self.back,
            DocumentMovement::Forward => &self.forward,
        }
    }

    fn remove(&mut self, movement: DocumentMovement) {
        match movement {
            DocumentMovement::Back => self.back.pop_back(),
            DocumentMovement::Forward => self.forward.pop_back(),
        };
    }

    fn arrive(&mut self, transition: DocumentTransition) {
        if let Some(movement) = transition.movement {
            self.remove(movement);
        } else {
            self.forward.clear();
        }
        let stack = match transition.movement {
            Some(DocumentMovement::Back) => &mut self.forward,
            _ => &mut self.back,
        };
        if stack.len() == DOCUMENT_HISTORY_LIMIT {
            stack.pop_front();
        }
        stack.push_back(transition.previous);
    }
}

pub(crate) fn load_source(
    plant: &plant::Plant,
    hit: &identifier::Hit,
    cancel: &AtomicBool,
) -> Result<LoadedSource, String> {
    load_source_with_layout(plant, hit, None, false, cancel)
}

fn load_source_with_layout(
    plant: &plant::Plant,
    hit: &identifier::Hit,
    native_columns: Option<usize>,
    paging: bool,
    cancel: &AtomicBool,
) -> Result<LoadedSource, String> {
    if paging && hit.version.size > MAX_SOURCE_BYTES {
        if cancel.load(Ordering::Acquire) {
            return Err("Source load cancelled".into());
        }
        let preview = plant
            .read_segment(&hit.path, hit.offset, None, Some(hit.version))
            .map_err(|error| error.to_string())?;
        if preview.start != hit.offset {
            return Err("Recorded source offset is not a UTF-8 character boundary".into());
        }
        return paged_source(preview, None, cancel);
    }
    let start = if hit.version.size > MAX_SOURCE_BYTES && hit.offset >= MAX_SOURCE_BYTES {
        hit.offset
    } else {
        0
    };
    let source = load_document_with_layout(
        plant,
        &hit.path,
        start,
        Some(hit.version),
        Some(hit.offset),
        native_columns,
        cancel,
    )?;
    if paging && source.raw_limited {
        let preview = plant
            .read_segment(&hit.path, hit.offset, None, Some(hit.version))
            .map_err(|error| error.to_string())?;
        if preview.start != hit.offset {
            return Err("Recorded source offset is not a UTF-8 character boundary".into());
        }
        return paged_source(preview, None, cancel);
    }
    Ok(source)
}

fn authored_owner_offset(source: &LoadedSource, token: &str) -> Result<Option<u64>, &'static str> {
    use crate::authored_outline::Kind;
    let outline = &source.formatted.outline;
    // `limited` already covers a clipped or lossy read and a render cut short;
    // a clipped filter string on a long table row does not hide any heading.
    if source.raw_limited || source.limited || source.page.is_some() || outline.entries_clipped {
        return Err("The authored title inspection was incomplete. Choose a candidate source.");
    }
    let mut titles = outline.entries.iter().filter(|entry| {
        if entry.kind != Kind::Heading || entry.level != 1 {
            return false;
        }
        let Some((id, suffix)) = entry.label.split_at_checked(token.len()) else {
            return false;
        };
        let suffix = suffix.strip_prefix(':').unwrap_or(suffix);
        id.eq_ignore_ascii_case(token)
            && (suffix.is_empty() || suffix.starts_with(char::is_whitespace))
    });
    let Some(title) = titles.next() else {
        return Ok(None);
    };
    Ok(titles.next().is_none().then_some(title.byte as u64))
}

/// The identifier a record file name starts with: `SPEC-0007` for
/// `SPEC-0007-prompt-token-estimate-accuracy.md`. Only a name of the owner
/// shape (kind, number, slug, `.md`) has one.
fn file_name_identifier(token: &str) -> Option<&str> {
    let stem = token.strip_suffix(".md")?;
    let mut parts = stem.splitn(3, '-');
    let (kind, number, slug) = (parts.next()?, parts.next()?, parts.next()?);
    let valid = kind.bytes().all(|b| b.is_ascii_alphabetic())
        && !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_alphanumeric())
        && !slug.is_empty();
    valid.then(|| &token[..kind.len() + 1 + number.len()])
}

/// A printed file name (the last piece of a path such as
/// `docs/graph/specs/SPEC-0007-prompt-token-estimate-accuracy.md`) opens the
/// owner record whose file name it is, found through its identifier. It opens
/// nothing else: the owner's file name must equal the printed one.
fn lookup_legacy_reference(
    plant: &plant::Plant,
    token: &str,
    native_columns: Option<usize>,
    paging: bool,
    cancel: &AtomicBool,
) -> io::Result<Completed> {
    if let Some(id) = file_name_identifier(token) {
        let done = lookup_identifier(plant, id, native_columns, paging, cancel)?;
        if let Completed::Search(lookup) = &done {
            let named = lookup.primary.is_some_and(|index| {
                lookup.results.hits[index]
                    .path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.eq_ignore_ascii_case(token))
            });
            if named {
                return Ok(done);
            }
        }
    }
    lookup_identifier(plant, token, native_columns, paging, cancel)
}

/// A full printed record path (`docs/graph/specs/<file>.md`,
/// `docs/graph/decisions/<file>.md`) opens the owner record found by the same
/// project-local lookup as its file name, and only when that record is exactly
/// `<folder>/<file>` in this plant. Anything else (a different slug, a copy in
/// a nested or archive folder, a file that is not there) opens nothing and
/// shows the not-found state; no other file is offered.
fn lookup_record_path(
    plant: &plant::Plant,
    folder: &str,
    file: &str,
    native_columns: Option<usize>,
    paging: bool,
    cancel: &AtomicBool,
) -> io::Result<Completed> {
    let not_found = |incomplete: bool| {
        Completed::Search(Lookup {
            results: identifier::Results {
                hits: Vec::new(),
                incomplete,
            },
            primary: None,
            source: None,
            owner_notice: Some("No matching owner record was established."),
        })
    };
    let Some(id) = file_name_identifier(file) else {
        return Ok(not_found(false));
    };
    let done = lookup_identifier(plant, id, native_columns, paging, cancel)?;
    if let Completed::Search(lookup) = &done {
        let exact = lookup.primary.is_some_and(|index| {
            let path = &lookup.results.hits[index].path;
            path.parent() == Some(std::path::Path::new("docs/graph").join(folder).as_path())
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.eq_ignore_ascii_case(file))
        });
        if exact && lookup.source.is_some() {
            return Ok(done);
        }
        return Ok(not_found(lookup.results.incomplete));
    }
    Ok(not_found(false))
}

fn lookup_identifier(
    plant: &plant::Plant,
    token: &str,
    native_columns: Option<usize>,
    paging: bool,
    cancel: &AtomicBool,
) -> io::Result<Completed> {
    let scoped = identifier::find_owner_cancellable(plant, token, cancel)?;
    let known_owner_kind = scoped.is_some();
    // A filename that carries the identifier is the canonical home. An
    // incomplete listing or read elsewhere cannot hide it; only a second
    // matching filename makes it ambiguous. The incompleteness stays disclosed.
    let trusted = scoped.as_ref().and_then(|owner| {
        if owner.ambiguous {
            None
        } else {
            identifier::primary_source(&owner.results, token)
        }
    });
    let owner_incomplete = scoped
        .as_ref()
        .is_some_and(|owner| owner.results.incomplete || owner.listing_incomplete);
    let mut owner_notice = scoped.as_ref().and_then(|owner| {
        if owner.ambiguous {
            Some("More than one matching owner filename was found.")
        } else if trusted.is_none() && owner_incomplete {
            Some("The owner collection could not be inspected completely.")
        } else if trusted.is_none() {
            Some("No matching owner record was established.")
        } else {
            None
        }
    });
    let (mut results, mut primary) = if let (Some(owner), Some(primary)) = (scoped, trusted) {
        let mut results = owner.results;
        results.incomplete |= owner_incomplete;
        (results, Some(primary))
    } else {
        let mut results = identifier::find_cancellable(plant, token, cancel)?;
        results.incomplete |= owner_incomplete;
        let primary = if known_owner_kind {
            None
        } else {
            identifier::primary_source(&results, token)
        };
        (results, primary)
    };
    let mut source = None;
    if let Some(index) = primary {
        let hit = &results.hits[index];
        let loaded = load_source_with_layout(plant, hit, native_columns, paging, cancel);
        source = match loaded {
            Ok(document) if known_owner_kind => {
                let title = authored_owner_offset(&document, token);
                if let Ok(Some(offset)) = title {
                    if offset == hit.offset {
                        Some(Ok(document))
                    } else {
                        let position = identifier::Hit {
                            offset,
                            ..hit.clone()
                        };
                        Some(load_source_with_layout(
                            plant,
                            &position,
                            native_columns,
                            paging,
                            cancel,
                        ))
                    }
                } else {
                    primary = None;
                    results.incomplete |= title.is_err();
                    owner_notice = Some(title.err().unwrap_or(
                        "The matching filename has no verified authored title. Choose a candidate source.",
                    ));
                    for occurrence in &mut results.hits {
                        occurrence.heading = false;
                    }
                    None
                }
            }
            Ok(mut document) => {
                document.candidate = !identifier::filename_identifies(&hit.path, token);
                Some(Ok(document))
            }
            Err(error) => Some(Err(error)),
        };
    }
    Ok(Completed::Search(Lookup {
        results,
        primary,
        source,
        owner_notice,
    }))
}

fn load_project_search_match(
    plant: &plant::Plant,
    hit: &crate::document_search::DocumentHit,
    query: &str,
    native_columns: Option<usize>,
    paging: bool,
    cancel: &AtomicBool,
) -> Result<LoadedSource, String> {
    if cancel.load(Ordering::Acquire) {
        return Err("Source load cancelled".into());
    }
    let preview =
        crate::document_search::read_match(plant, &hit.path, hit.offset, hit.version, query)
            .map_err(|error| error.to_string())?;
    if paging && hit.version.size > MAX_SOURCE_BYTES {
        return paged_source(preview, None, cancel);
    }
    let source = load_document_with_layout(
        plant,
        &hit.path,
        0,
        Some(hit.version),
        Some(hit.offset),
        native_columns,
        cancel,
    )?;
    if source.focus_byte.is_some() {
        return Ok(source);
    }
    if paging {
        return paged_source(preview, None, cancel);
    }
    // A lossy or clipped document lacks reliable display offsets. Start an
    // explicitly incomplete snapshot at the exact, revalidated match instead.
    let mut excerpt = load_document_with_layout(
        plant,
        &hit.path,
        hit.offset,
        Some(hit.version),
        None,
        native_columns,
        cancel,
    )?;
    excerpt.focus_byte = Some(0);
    Ok(excerpt)
}

#[cfg(test)]
fn load_document(
    plant: &plant::Plant,
    path: &Path,
    start: u64,
    version: Option<plant::FileVersion>,
    offset: Option<u64>,
    cancel: &AtomicBool,
) -> Result<LoadedSource, String> {
    load_document_with_layout(plant, path, start, version, offset, None, cancel)
}

fn load_document_with_layout(
    plant: &plant::Plant,
    path: &Path,
    start: u64,
    mut version: Option<plant::FileVersion>,
    offset: Option<u64>,
    native_columns: Option<usize>,
    cancel: &AtomicBool,
) -> Result<LoadedSource, String> {
    let mut position = start;
    let mut body = String::new();
    let mut lossy = false;
    let complete = loop {
        if cancel.load(Ordering::Acquire) {
            return Err("Source load cancelled".into());
        }
        let part = plant
            .read_segment(path, position, Some(false), version)
            .map_err(|error| error.to_string())?;
        version = Some(part.version);
        lossy |= part.lossy;
        let text = if part.text.contains('\0') {
            lossy = true;
            part.text.replace('\0', "�")
        } else {
            part.text
        };
        let remaining = (MAX_SOURCE_BYTES as usize).saturating_sub(body.len());
        if text.len() > remaining {
            let mut end = remaining;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            body.push_str(&text[..end]);
            if !lossy {
                position += end as u64;
            }
            break false;
        }
        body.push_str(&text);
        position = part.end;
        if position >= part.total {
            break start == 0;
        }
        if body.len() == MAX_SOURCE_BYTES as usize {
            break false;
        }
    };
    let target = offset
        .filter(|offset| !lossy && *offset >= start && *offset < position)
        .map(|offset| (offset - start) as usize);
    // Link definitions and heading identities require the full, intact source.
    // In particular, a clipped final line may parse as a different destination.
    let mut formatted = if let Some(columns) = native_columns {
        let current = (complete && !lossy).then_some(path);
        markdown::render_native_untitled(&body, target, current, columns, cancel)
    } else if complete && !lossy {
        markdown::render_document(&body, target, path, cancel)
    } else {
        markdown::render(&body, target, cancel)
    }
    .map_err(str::to_owned)?;
    formatted.outline.incomplete |= !complete || formatted.incomplete;
    Ok(LoadedSource {
        page: None,
        evidence: None,
        path: path.to_owned(),
        version: version.expect("a document read always captured its first version"),
        text: body,
        focus_byte: target.map(|offset| offset as i32),
        filename: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .chars()
            .map(|ch| if ch.is_control() { '�' } else { ch })
            .collect(),
        raw_limited: !complete || lossy,
        limited: !complete || lossy || formatted.incomplete,
        candidate: false,
        formatted,
    })
}

fn paged_source(
    preview: plant::Preview,
    unresolved_heading: Option<String>,
    cancel: &AtomicBool,
) -> Result<LoadedSource, String> {
    let evidence =
        plant::is_evidence_path(&preview.path).then(|| crate::recorded_evidence::project(&preview));
    let path = preview.path;
    let filename = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .replace(char::is_control, "�");
    let lossy = preview.lossy || preview.text.contains('\0');
    Ok(LoadedSource {
        evidence,
        page: Some(SourcePage {
            window: crate::source_pages::Window {
                start: preview.start,
                end: preview.end,
                total: preview.total,
            },
            version: preview.version,
            lossy,
            unresolved_heading,
            history: crate::source_pages::History::default(),
        }),
        path,
        version: preview.version,
        text: preview.text.replace('\0', "�"),
        focus_byte: Some(0),
        formatted: markdown::render("", None, cancel).map_err(str::to_owned)?,
        filename,
        raw_limited: false,
        limited: false,
        candidate: false,
    })
}

fn check_catalog_origin(
    plant: &plant::Plant,
    origin: Option<&(PathBuf, plant::FileVersion)>,
) -> Result<(), String> {
    if let Some((path, version)) = origin {
        plant
            .validate_document_version(path, *version)
            .map_err(|_| {
                String::from(
                    "Relationship source changed or became unavailable. Refresh the Inspector.",
                )
            })?;
    }
    Ok(())
}

fn find_whole_source(
    plant: &plant::Plant,
    path: PathBuf,
    version: plant::FileVersion,
    query: String,
    previous: bool,
    cached: Option<WholeSourceMatches>,
    cancel: &AtomicBool,
) -> Result<(WholeSourceMatches, Option<LoadedSource>), String> {
    let matches = if let Some(mut found) = cached {
        let count = found.offsets.len();
        if count > 0 {
            found.selected = if previous {
                (found.selected + count - 1) % count
            } else {
                (found.selected + 1) % count
            };
        }
        found
    } else {
        let found = crate::document_search::find(plant, &path, version, &query, cancel)
            .map_err(|error| error.to_string())?;
        let selected = if previous {
            found.offsets.len().saturating_sub(1)
        } else {
            0
        };
        WholeSourceMatches {
            path,
            version,
            query,
            offsets: found.offsets,
            selected,
            incomplete: found.incomplete,
        }
    };
    if cancel.load(Ordering::Acquire) {
        return Err("Search cancelled".into());
    }
    plant
        .validate_document_version(&matches.path, matches.version)
        .map_err(|error| error.to_string())?;
    let opened = matches
        .offsets
        .get(matches.selected)
        .map(|offset| {
            let preview = crate::document_search::read_match(
                plant,
                &matches.path,
                *offset,
                matches.version,
                &matches.query,
            )
            .map_err(|error| error.to_string())?;
            paged_source(preview, None, cancel)
        })
        .transpose()?;
    Ok((matches, opened))
}

/// Lines shown above the line a printed `path:line` names.
const LINE_CONTEXT: u32 = 3;

/// Open a file of the project that a terminal printed a path to. The plant
/// decides what the file is through its confined handles (`admit_project_file`):
/// Markdown opens as any plant document, a text file as paged Source (at its
/// line, with a few lines above), and a binary or too large file as a message
/// with no content.
fn open_project_file(
    plant: &plant::Plant,
    path: PathBuf,
    line: Option<u32>,
    native_columns: Option<usize>,
    paging: bool,
    cancel: &AtomicBool,
) -> Result<Completed, String> {
    let shown = |text: String, headline: &str| {
        Ok(Completed::Notice(path.clone(), headline.to_owned(), text))
    };
    match plant
        .admit_project_file(&path)
        .map_err(|error| format!("{}: {error}", path.display()))?
    {
        plant::ProjectFile::Markdown => {
            load_opened_document(plant, &path, None, native_columns, paging, cancel).map(|source| {
                Completed::Selected {
                    source,
                    incomplete: false,
                }
            })
        }
        plant::ProjectFile::Binary => shown("Binary file".into(), "Binary file"),
        plant::ProjectFile::TooLarge(size) => shown(
            format!("File too large to preview: {} KB", size.div_ceil(1024)),
            "File too large",
        ),
        plant::ProjectFile::Text { size } => {
            let start_line = line.map(|line| u64::from(line.saturating_sub(LINE_CONTEXT).max(1)));
            let (start, target) = match (line, start_line) {
                (Some(line), Some(first)) => {
                    let target = plant
                        .project_line_offset(&path, u64::from(line))
                        .map_err(|error| error.to_string())?;
                    // A line past the end names nothing: show the file's start.
                    if target >= size {
                        (0, None)
                    } else {
                        let start = plant
                            .project_line_offset(&path, first)
                            .map_err(|error| error.to_string())?;
                        (start.min(target), Some(target))
                    }
                }
                _ => (0, None),
            };
            if cancel.load(Ordering::Acquire) {
                return Err("Source load cancelled".into());
            }
            let preview = plant
                .read_segment(&path, start, None, None)
                .map_err(|error| error.to_string())?;
            let base = preview.start;
            let mut source = paged_source(preview, None, cancel)?;
            source.focus_byte = Some(
                target
                    .map_or(0, |target| target.saturating_sub(base))
                    .min(source.text.len() as u64) as i32,
            );
            Ok(Completed::SourceRecord(source))
        }
    }
}

/// A saved or history visit to a project text file is read again only after the
/// plant admits the path once more (the admission lives in memory only).
fn readmit_project_file(plant: &plant::Plant, path: &Path) {
    let markdown = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
    if !markdown && !plant::is_evidence_path(path) && !plant::is_batch_record_path(path) {
        let _ = plant.admit_project_file(path);
    }
}

fn reopen_history_visit(
    plant: &plant::Plant,
    visit: DocumentVisit,
    native_columns: Option<usize>,
    paging: bool,
    cancel: &AtomicBool,
) -> Result<LoadedSource, String> {
    readmit_project_file(plant, &visit.path);
    let mut source = if let Some(window) = visit.window {
        if cancel.load(Ordering::Acquire) {
            return Err("Source load cancelled".into());
        }
        let preview = if window.end > window.start {
            plant.read_source_window(&visit.path, visit.version, window.start, window.end)
        } else {
            plant.read_segment(&visit.path, 0, None, Some(visit.version))
        }
        .map_err(|error| error.to_string())?;
        paged_source(preview, visit.unresolved_heading, cancel)?
    } else {
        load_opened_document(
            plant,
            &visit.path,
            Some(visit.version),
            native_columns,
            paging,
            cancel,
        )?
    };
    let bounded = |position: i32, text: &str| {
        text.floor_char_boundary((position.max(0) as usize).min(text.len())) as i32
    };
    let projected_text = source
        .evidence
        .as_ref()
        .map_or(source.formatted.text.as_str(), |evidence| &evidence.text);
    source.formatted.focus = visit
        .formatted_byte
        .map(|byte| bounded(byte, projected_text));
    source.focus_byte = visit.source_byte.map(|byte| bounded(byte, &source.text));
    source.candidate = visit.candidate;
    Ok(source)
}

fn load_opened_document(
    plant: &plant::Plant,
    path: &Path,
    version: Option<plant::FileVersion>,
    native_columns: Option<usize>,
    paging: bool,
    cancel: &AtomicBool,
) -> Result<LoadedSource, String> {
    // A batch record or a project text file (not Markdown) is raw paged Source.
    let raw_source = plant::is_batch_record_path(path)
        || path
            .extension()
            .is_none_or(|ext| !ext.eq_ignore_ascii_case("md")) && !plant::is_evidence_path(path);
    let evidence = plant::is_evidence_path(path);
    if paging || evidence || raw_source {
        if cancel.load(Ordering::Acquire) {
            return Err("Source load cancelled".into());
        }
        let first = plant
            .read_segment(path, 0, None, version)
            .map_err(|error| error.to_string())?;
        if evidence
            || raw_source
            || first.total > MAX_SOURCE_BYTES
            || first.lossy
            || first.text.contains('\0')
        {
            return paged_source(first, None, cancel);
        }
        let source = load_document_with_layout(
            plant,
            path,
            0,
            Some(first.version),
            None,
            native_columns,
            cancel,
        )?;
        if source.raw_limited {
            return paged_source(first, None, cancel);
        }
        return Ok(source);
    }
    load_document_with_layout(plant, path, 0, version, None, native_columns, cancel)
}

impl LoadedSource {
    fn raw_pages_only(&self) -> bool {
        self.page.is_some() && self.evidence.is_none()
    }

    fn supports_tables(&self) -> bool {
        self.evidence.is_none() && !plant::is_batch_record_path(&self.path)
    }

    fn focus_fragment(&mut self, fragment: Option<&str>) -> Result<i32, String> {
        let (formatted_byte, source_byte) = if let Some(fragment) = fragment {
            let anchor = self.formatted.anchor(fragment).ok_or_else(|| {
                if self.limited {
                    format!("Heading unavailable in this excerpt · #{fragment}")
                } else {
                    format!("Heading not found · #{fragment}")
                }
            })?;
            (anchor.formatted_byte, anchor.source_byte as i32)
        } else {
            (0, 0)
        };
        self.formatted.focus = Some(formatted_byte);
        self.focus_byte = Some(source_byte);
        Ok(formatted_byte)
    }
}
struct Request {
    generation: u64,
    project: usize,
    action: RequestAction,
}
enum RequestAction {
    Search(String),
    CatalogRecord(
        PathBuf,
        plant::FileVersion,
        Option<(PathBuf, plant::FileVersion)>,
    ),
    SearchMatch(crate::document_search::DocumentHit, String),
    SourcePosition(crate::document_search::DocumentHit),
    /// A file of the project named by a printed path, at a line when it had one.
    ProjectFile(PathBuf, Option<u32>),
    Tables(PathBuf, plant::FileVersion),
    WholeSource {
        path: PathBuf,
        version: plant::FileVersion,
        query: String,
        previous: bool,
        cached: Option<WholeSourceMatches>,
    },
    Selected {
        hit: identifier::Hit,
        incomplete: bool,
    },
    Link(DocumentLink, DocumentTransition),
    History(DocumentVisit, DocumentTransition),
    Resume(DocumentVisit),
    Image(crate::reader_image::Target),
    Refresh(PathBuf),
    SourcePage {
        path: PathBuf,
        expected: SourcePage,
        recorded: Option<crate::source_pages::Window>,
        candidate: bool,
        boundary: u64,
        previous: bool,
    },
}

fn wrap_path(path: &Path) -> String {
    let mut result = String::new();
    for (index, ch) in path.to_string_lossy().chars().enumerate() {
        if index > 0 && index % 34 == 0 {
            result.push('\n');
        }
        result.push(ch);
    }
    result
}

pub struct LinkDemo {
    plants: std::collections::BTreeMap<usize, plant::Plant>,
    tx: SyncSender<Outcome>,
    rx: Receiver<Outcome>,
    active: Option<Arc<AtomicBool>>,
    pending: Option<Request>,
    generation: u64,
    results: Option<identifier::Results>,
    selected: usize,
    project: usize,
    source: Option<LoadedSource>,
    /// The project file a message (binary, too large) stands for.
    notice: Option<PathBuf>,
    document_history: DocumentHistory,
    whole_source_find: Option<Result<WholeSourceMatches, String>>,
    whole_source_find_active: bool,
    tables_active: bool,
    tables_result: Option<Result<crate::reader_tables::View, String>>,
    source_incomplete: bool,
    source_mode: bool,
    table_columns: usize,
    paging: bool,
    images_enabled: bool,
    image_result: Option<Result<crate::reader_image::Loaded, crate::reader_image::LoadError>>,
}
impl LinkDemo {
    pub fn from_environment() -> io::Result<Self> {
        let open = |key| {
            let path = std::env::var_os(key).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Both explicit plant paths are required",
                )
            })?;
            plant::Plant::open(Path::new(&path))
        };
        let demo = Self::new([
            open("CYPRESS_READONLY_PLANT_CASA")?,
            open("CYPRESS_READONLY_PLANT_QUICK")?,
        ]);
        demo.validate_scratch_base(&crate::shell_scratch_base())?;
        Ok(demo)
    }

    fn validate_scratch_base(&self, base: &Path) -> io::Result<()> {
        for plant in self.plants.values() {
            if plant.contains_directory(base)? {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "The shell temporary directory must be outside both read-only plants",
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn plant(&self, project: usize) -> &plant::Plant {
        &self.plants[&project]
    }

    pub(crate) fn new(plants: impl IntoIterator<Item = plant::Plant>) -> Self {
        let (tx, rx) = mpsc::sync_channel(1);
        Self {
            plants: plants.into_iter().enumerate().collect(),
            tx,
            rx,
            active: None,
            pending: None,
            generation: 0,
            results: None,
            selected: 0,
            project: 0,
            source: None,
            notice: None,
            document_history: DocumentHistory::default(),
            whole_source_find: None,
            whole_source_find_active: false,
            tables_active: false,
            tables_result: None,
            source_incomplete: false,
            source_mode: false,
            table_columns: 0,
            paging: false,
            images_enabled: false,
            image_result: None,
        }
    }
    pub(crate) fn register_plant(&mut self, project: usize, plant: plant::Plant) {
        self.plants.insert(project, plant);
    }

    pub(crate) fn remove_plant(&mut self, project: usize) {
        if self.plants.remove(&project).is_some() && self.project == project {
            self.clear();
        }
    }

    pub(crate) fn has_plant(&self, project: usize) -> bool {
        self.plants.contains_key(&project)
    }

    pub(crate) fn enable_source_paging(&mut self) {
        self.paging = true;
    }

    pub(crate) fn source_window(&self) -> Option<crate::source_pages::Window> {
        self.source.as_ref()?.page.as_ref().map(|page| page.window)
    }

    pub(crate) fn tables_available(&self) -> bool {
        self.source
            .as_ref()
            .is_some_and(LoadedSource::supports_tables)
    }

    pub(crate) fn begin_tables(&mut self) -> bool {
        if self.pending.is_some()
            || self
                .active
                .as_ref()
                .is_some_and(|cancel| !cancel.load(Ordering::Acquire))
        {
            return false;
        }
        let Some(source) = self
            .source
            .as_ref()
            .filter(|source| source.supports_tables())
        else {
            return false;
        };
        let action = RequestAction::Tables(source.path.clone(), source.version);
        self.cancel_navigation();
        self.tables_active = true;
        self.pending = Some(Request {
            generation: self.generation,
            project: self.project,
            action,
        });
        if self.active.is_none() {
            self.start_pending();
        }
        true
    }

    pub(crate) fn cancel_tables(&mut self) {
        if self.tables_active {
            self.cancel_navigation();
        }
        self.tables_result = None;
    }

    pub(crate) fn take_tables(&mut self) -> Option<Result<crate::reader_tables::View, String>> {
        self.tables_result.take()
    }

    pub(crate) fn start_whole_source_find(&mut self, query: String, previous: bool) -> bool {
        if self.pending.is_some()
            || self
                .active
                .as_ref()
                .is_some_and(|cancel| !cancel.load(Ordering::Acquire))
        {
            return false;
        }
        let Some(source) = self
            .source
            .as_ref()
            .filter(|source| source.raw_pages_only())
        else {
            return false;
        };
        let (path, version) = (source.path.clone(), source.version);
        let cached = self
            .whole_source_find
            .take()
            .and_then(Result::ok)
            .filter(|found| found.path == path && found.version == version && found.query == query);
        self.cancel_navigation();
        self.whole_source_find_active = true;
        self.pending = Some(Request {
            generation: self.generation,
            project: self.project,
            action: RequestAction::WholeSource {
                path,
                version,
                query,
                previous,
                cached,
            },
        });
        if self.active.is_none() {
            self.start_pending();
        }
        true
    }

    pub(crate) fn whole_source_find(&self) -> WholeSourceFind<'_> {
        if self.whole_source_find_active {
            return WholeSourceFind::Searching;
        }
        match self.whole_source_find.as_ref() {
            Some(Ok(found)) => WholeSourceFind::Matches {
                selected: found
                    .offsets
                    .get(found.selected)
                    .map(|offset| (found.selected, *offset)),
                width: found.query.len(),
                count: found.offsets.len(),
                incomplete: found.incomplete,
            },
            Some(Err(error)) => WholeSourceFind::Failed(error),
            None => WholeSourceFind::Idle,
        }
    }

    pub(crate) fn clear_whole_source_find(&mut self) {
        if self.whole_source_find_active {
            self.cancel_navigation();
        }
        self.whole_source_find = None;
    }

    pub(crate) fn request_source_page(
        &mut self,
        movement: crate::source_pages::Move,
        window: crate::source_pages::Window,
    ) -> bool {
        let Some((path, mut expected, candidate)) = self.source.as_ref().and_then(|source| {
            source
                .page
                .as_ref()
                .map(|page| (source.path.clone(), page.clone(), source.candidate))
        }) else {
            return false;
        };
        if expected.window != window || self.active.is_some() || self.pending.is_some() {
            return false;
        }
        let Some((boundary, previous)) = window.boundary(movement) else {
            return false;
        };
        let recorded = expected.history.move_from(movement, window);
        self.cancel_navigation();
        self.pending = Some(Request {
            generation: self.generation,
            project: self.project,
            action: RequestAction::SourcePage {
                path,
                expected,
                recorded,
                candidate,
                boundary,
                previous,
            },
        });
        self.start_pending();
        true
    }

    pub(crate) fn set_table_columns(&mut self, columns: usize) {
        self.table_columns = columns;
    }
    pub fn name(&self, project: usize) -> &str {
        &self.plants[&project].name
    }
    pub(crate) fn enable_images(&mut self) {
        self.images_enabled = true;
    }

    pub(crate) fn take_image(
        &mut self,
    ) -> Option<Result<crate::reader_image::Loaded, crate::reader_image::LoadError>> {
        self.image_result.take()
    }

    pub(crate) fn cancel_image(&mut self) {
        self.cancel_navigation();
    }

    fn cancel_navigation(&mut self) {
        self.whole_source_find_active = false;
        self.tables_active = false;
        self.tables_result = None;
        self.image_result = None;
        self.generation = self.generation.wrapping_add(1);
        if let Some(cancel) = &self.active {
            cancel.store(true, Ordering::Release);
        }
        self.pending = None;
    }
    pub(crate) fn clear(&mut self) {
        self.cancel_navigation();
        self.results = None;
        self.source = None;
        self.notice = None;
        self.document_history = DocumentHistory::default();
        self.whole_source_find = None;
    }

    pub(crate) fn current_path(&self) -> Option<&Path> {
        self.source.as_ref().map(|source| source.path.as_path())
    }

    /// The path the inspector names: the open document's, or the file a
    /// message stands for.
    pub(crate) fn shown_path(&self) -> Option<&Path> {
        self.current_path().or(self.notice.as_deref())
    }

    pub(crate) fn document_visit(&self, position: Option<i32>) -> Option<DocumentVisit> {
        let source = self.source.as_ref()?;
        let (formatted_byte, source_byte) = if self.source_mode {
            (source.formatted.focus, position.or(source.focus_byte))
        } else {
            (position.or(source.formatted.focus), source.focus_byte)
        };
        Some(DocumentVisit {
            path: source.path.clone(),
            version: source.version,
            window: source.page.as_ref().map(|page| page.window),
            unresolved_heading: source
                .page
                .as_ref()
                .and_then(|page| page.unresolved_heading.clone()),
            formatted_byte,
            source_byte,
            source_mode: self.source_mode,
            incomplete: self.source_incomplete,
            candidate: source.candidate,
        })
    }

    pub(crate) fn document_history_available(&self) -> (bool, bool) {
        (
            !self.document_history.back.is_empty(),
            !self.document_history.forward.is_empty(),
        )
    }

    pub(crate) fn resume_document(&mut self, project: usize, visit: DocumentVisit) -> bool {
        if !self.has_plant(project) {
            return false;
        }
        self.clear();
        self.project = project;
        self.pending = Some(Request {
            generation: self.generation,
            project,
            action: RequestAction::Resume(visit),
        });
        if self.active.is_none() {
            self.start_pending();
        }
        true
    }

    pub(crate) fn move_document_history(
        &mut self,
        movement: DocumentMovement,
        position: i32,
    ) -> bool {
        if self.active.is_some()
            || self.pending.is_some()
            || !self.plants.contains_key(&self.project)
        {
            return false;
        }
        let Some(visit) = self.document_history.visits(movement).back().cloned() else {
            return false;
        };
        let Some(previous) = self.document_visit(Some(position)) else {
            return false;
        };
        let transition = DocumentTransition {
            previous,
            movement: Some(movement),
            source_mode: visit.source_mode,
            incomplete: visit.incomplete,
        };
        self.cancel_navigation();
        self.pending = Some(Request {
            generation: self.generation,
            project: self.project,
            action: RequestAction::History(visit, transition),
        });
        self.start_pending();
        true
    }

    pub(crate) fn watched_document(&self) -> Option<(PathBuf, plant::FileVersion)> {
        self.source
            .as_ref()
            .map(|source| (source.path.clone(), source.version))
    }

    pub(crate) fn freeze_document(&mut self) {
        self.cancel_navigation();
    }

    pub(crate) fn refresh_document(&mut self) -> bool {
        let Some(path) = self.source.as_ref().map(|source| source.path.clone()) else {
            return false;
        };
        if !self.plants.contains_key(&self.project) {
            return false;
        }
        self.cancel_navigation();
        self.pending = Some(Request {
            generation: self.generation,
            project: self.project,
            action: RequestAction::Refresh(path),
        });
        if self.active.is_none() {
            self.start_pending();
        }
        true
    }

    pub(crate) fn can_choose(&self) -> bool {
        self.source.is_none()
            && self.results.is_some()
            && self.active.is_none()
            && self.pending.is_none()
    }

    pub fn switch(&mut self, project: usize) -> String {
        self.clear();
        self.project = project;
        format!(
            "READ-ONLY LINK EXPERIMENT\n\nProject: {}\n\nClick a terminal token to search.\nShells run in a temporary directory.",
            self.name(project)
        )
    }
    pub fn begin(&mut self, project: usize, token: String) -> String {
        self.clear();
        self.project = project;
        self.pending = Some(Request {
            generation: self.generation,
            project,
            action: RequestAction::Search(token),
        });
        if self.active.is_none() {
            self.start_pending();
        }
        format!(
            "READ-ONLY LINK EXPERIMENT\n\nProject: {}\n\nSearching source records…\n\nClick a pane to resume input.",
            self.name(project)
        )
    }
    pub(crate) fn begin_catalog_record(
        &mut self,
        project: usize,
        path: PathBuf,
        version: plant::FileVersion,
        origin: Option<(PathBuf, plant::FileVersion)>,
    ) {
        self.clear();
        self.project = project;
        self.pending = Some(Request {
            generation: self.generation,
            project,
            action: RequestAction::CatalogRecord(path, version, origin),
        });
        if self.active.is_none() {
            self.start_pending();
        }
    }

    pub(crate) fn begin_search_match(
        &mut self,
        project: usize,
        hit: crate::document_search::DocumentHit,
        query: String,
    ) {
        self.clear();
        self.project = project;
        self.pending = Some(Request {
            generation: self.generation,
            project,
            action: RequestAction::SearchMatch(hit, query),
        });
        if self.active.is_none() {
            self.start_pending();
        }
    }

    /// Open the project file `path` (relative to the plant root) that a
    /// terminal printed, at `line` when the print had one.
    pub(crate) fn begin_project_file(&mut self, project: usize, path: PathBuf, line: Option<u32>) {
        self.clear();
        self.project = project;
        self.pending = Some(Request {
            generation: self.generation,
            project,
            action: RequestAction::ProjectFile(path, line),
        });
        if self.active.is_none() {
            self.start_pending();
        }
    }

    pub(crate) fn begin_source_position(
        &mut self,
        project: usize,
        hit: crate::document_search::DocumentHit,
    ) {
        self.clear();
        self.project = project;
        self.pending = Some(Request {
            generation: self.generation,
            project,
            action: RequestAction::SourcePosition(hit),
        });
        if self.active.is_none() {
            self.start_pending();
        }
    }

    fn start_pending(&mut self) {
        let Some(request) = self.pending.take() else {
            return;
        };
        let plant = self.plants[&request.project].clone();
        let tx = self.tx.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let native_columns = Some(self.table_columns);
        let paging = self.paging;
        self.active = Some(cancel.clone());
        let generation = request.generation;
        let source_page_request = matches!(&request.action, RequestAction::SourcePage { .. });
        let whole_source_request = matches!(&request.action, RequestAction::WholeSource { .. });
        let table_request = matches!(&request.action, RequestAction::Tables(_, _));
        let refresh_request = matches!(&request.action, RequestAction::Refresh(_));
        let resume_request = matches!(&request.action, RequestAction::Resume(_));
        let link_transition = match &request.action {
            RequestAction::Link(_, transition) | RequestAction::History(_, transition) => {
                Some(transition.clone())
            }
            _ => None,
        };
        let image_request = matches!(&request.action, RequestAction::Image(_));
        let worker = thread::Builder::new()
            .name("workspace-reader".into())
            .spawn(move || {
                let result = match request.action {
                    RequestAction::Search(token) => {
                        if let Some(reference) = scoped_reference::parse(&token) {
                            scoped_reference::resolve(
                                reference,
                                &plant,
                                native_columns,
                                paging,
                                &cancel,
                            )
                        } else {
                            lookup_legacy_reference(&plant, &token, native_columns, paging, &cancel)
                                .map_err(|error| error.to_string())
                        }
                    }
                    RequestAction::CatalogRecord(path, version, origin) => {
                        check_catalog_origin(&plant, origin.as_ref()).and_then(|()| {
                            let source = load_opened_document(
                                &plant,
                                &path,
                                Some(version),
                                native_columns,
                                paging,
                                &cancel,
                            )?;
                            check_catalog_origin(&plant, origin.as_ref())?;
                            Ok(Completed::Selected {
                                source,
                                incomplete: false,
                            })
                        })
                    }

                    RequestAction::SearchMatch(hit, query) => load_project_search_match(
                        &plant,
                        &hit,
                        &query,
                        native_columns,
                        paging,
                        &cancel,
                    )
                    .map(Completed::SourceRecord),
                    RequestAction::SourcePosition(hit) => plant
                        .read_segment(&hit.path, hit.offset, Some(false), Some(hit.version))
                        .map_err(|error| error.to_string())
                        .and_then(|preview| paged_source(preview, None, &cancel))
                        .map(Completed::SourceRecord),
                    RequestAction::ProjectFile(path, line) => {
                        open_project_file(&plant, path, line, native_columns, paging, &cancel)
                    }
                    RequestAction::WholeSource {
                        path,
                        version,
                        query,
                        previous,
                        cached,
                    } => Ok(Completed::WholeSource(find_whole_source(
                        &plant, path, version, query, previous, cached, &cancel,
                    ))),
                    RequestAction::Tables(path, version) => Ok(Completed::Tables(
                        crate::reader_tables::load(&plant, &path, version, &cancel)
                            .map_err(|error| error.to_string()),
                    )),
                    RequestAction::Selected { hit, incomplete } => {
                        load_source_with_layout(&plant, &hit, native_columns, paging, &cancel).map(
                            |mut source| {
                                source.candidate = true;
                                Completed::Selected { source, incomplete }
                            },
                        )
                    }
                    RequestAction::Link(link, transition) => Ok(Completed::Linked(
                        transition,
                        load_opened_document(
                            &plant,
                            &link.path,
                            None,
                            native_columns,
                            paging,
                            &cancel,
                        )
                        .and_then(|mut source| {
                            if let Some(fragment) = link.fragment {
                                if let Some(page) = &mut source.page {
                                    page.unresolved_heading = Some(fragment);
                                } else {
                                    source.focus_fragment(Some(&fragment))?;
                                }
                            }
                            Ok(source)
                        }),
                    )),
                    RequestAction::History(visit, transition) => Ok(Completed::Linked(
                        transition,
                        reopen_history_visit(&plant, visit, native_columns, paging, &cancel),
                    )),
                    RequestAction::Resume(visit) => {
                        let (source_mode, incomplete) = (visit.source_mode, visit.incomplete);
                        Ok(Completed::Resumed(
                            reopen_history_visit(&plant, visit, native_columns, paging, &cancel)
                                .map(|source| (source, source_mode, incomplete)),
                        ))
                    }
                    RequestAction::Image(target) => {
                        Ok(Completed::Image(crate::reader_image::load(
                            &plant,
                            &target.path,
                            &target.source,
                            target.source_version,
                            &cancel,
                        )))
                    }
                    RequestAction::Refresh(path) => {
                        readmit_project_file(&plant, &path);
                        Ok(Completed::Refreshed(load_opened_document(
                        &plant,
                        &path,
                        None,
                        native_columns,
                        paging,
                        &cancel,
                        )))
                    }
                    RequestAction::SourcePage {
                        path,
                        expected,
                        recorded,
                        candidate,
                        boundary,
                        previous,
                    } => {
                        let result = if cancel.load(Ordering::Acquire) {
                            Err("Source load cancelled".to_owned())
                        } else {
                            let preview = match recorded {
                                Some(window) => plant.read_source_window(
                                    &path,
                                    expected.version,
                                    window.start,
                                    window.end,
                                ),
                                None => plant.read_segment(
                                    &path,
                                    boundary,
                                    Some(previous),
                                    Some(expected.version),
                                ),
                            };
                            preview
                                .map_err(|error| error.to_string())
                                .and_then(|preview| {
                                    paged_source(preview, expected.unresolved_heading, &cancel)
                                })
                                .map(|mut source| {
                                    source.candidate = candidate;
                                    if let Some(page) = &mut source.page {
                                        page.history = expected.history;
                                    }
                                    source
                                })
                        };
                        Ok(Completed::SourcePage(result))
                    }
                };
                let _ = tx.send((request.generation, result));
                fltk::app::awake();
            });
        if let Err(error) = worker {
            let error = error.to_string();
            let result = if source_page_request {
                Ok(Completed::SourcePage(Err(error)))
            } else if whole_source_request {
                Ok(Completed::WholeSource(Err(error)))
            } else if table_request {
                Ok(Completed::Tables(Err(error)))
            } else if refresh_request {
                Ok(Completed::Refreshed(Err(error)))
            } else if resume_request {
                Ok(Completed::Resumed(Err(error)))
            } else if let Some(transition) = link_transition {
                Ok(Completed::Linked(transition, Err(error)))
            } else if image_request {
                Ok(Completed::Image(Err(
                    crate::reader_image::LoadError::ImageUnavailable(error),
                )))
            } else {
                Err(error)
            };
            let _ = self.tx.try_send((generation, result));
            fltk::app::awake();
        }
    }
    pub fn poll(&mut self) -> Option<ReaderUpdate> {
        let (generation, outcome) = self.rx.try_recv().ok()?;
        self.active = None;
        let label = if generation == self.generation {
            match outcome {
                Ok(Completed::Image(result)) => {
                    self.image_result = Some(result);
                    None
                }
                Ok(Completed::Search(lookup)) if lookup.results.hits.is_empty() => {
                    let suffix = if lookup.results.incomplete {
                        "Search incomplete; absence is not established."
                    } else {
                        "No source occurrence found."
                    };
                    Some(ReaderUpdate {
                        text: format!(
                            "READ-ONLY LINK EXPERIMENT\n\nProject: {}\n\n{}\n{suffix}",
                            self.name(self.project),
                            lookup.owner_notice.unwrap_or("")
                        ),
                        focus_byte: None,
                        status: "READ-ONLY INSPECTOR".into(),
                        status_tooltip: None,
                        styles: None,
                        source_available: false,
                        source_mode: false,
                        preserve_view: false,
                    })
                }
                Ok(Completed::Search(lookup)) => {
                    let incomplete = lookup.results.incomplete;
                    self.selected = lookup.primary.unwrap_or(0);
                    self.results = Some(lookup.results);
                    match lookup.source {
                        Some(Ok(source)) => {
                            self.source_mode = source.raw_pages_only();
                            self.source = Some(source);
                            self.source_incomplete = incomplete;
                            self.source_update()
                        }
                        Some(Err(error)) => Some(ReaderUpdate {
                            text: format!("Unable to open source: {error}"),
                            focus_byte: None,
                            status: "SOURCE UNAVAILABLE".into(),
                            status_tooltip: None,
                            styles: None,
                            source_available: false,
                            source_mode: false,
                            preserve_view: false,
                        }),
                        None => Some(ReaderUpdate {
                            text: format!(
                                "{}\n\n{}",
                                lookup
                                    .owner_notice
                                    .unwrap_or("Source ownership is ambiguous."),
                                self.choice_label()
                            ),
                            focus_byte: None,
                            status: "CHOOSE SOURCE".into(),
                            status_tooltip: None,
                            styles: None,
                            source_available: false,
                            source_mode: false,
                            preserve_view: false,
                        }),
                    }
                }
                Ok(Completed::Selected { source, incomplete }) => {
                    self.source_mode = source.raw_pages_only();
                    self.source = Some(source);
                    self.source_incomplete = incomplete;
                    self.source_update()
                }
                Ok(Completed::SourceRecord(source)) => {
                    self.source = Some(source);
                    self.source_incomplete = false;
                    self.source_mode = true;
                    self.source_update()
                }
                Ok(Completed::Notice(path, headline, text)) => {
                    self.source = None;
                    self.notice = Some(path);
                    self.source_incomplete = false;
                    self.source_mode = false;
                    Some(ReaderUpdate {
                        text,
                        focus_byte: None,
                        status: headline,
                        status_tooltip: None,
                        styles: None,
                        source_available: false,
                        source_mode: false,
                        preserve_view: false,
                    })
                }
                Ok(Completed::Resumed(Ok((source, source_mode, incomplete)))) => {
                    self.source_mode = source_mode || source.raw_pages_only();
                    self.source = Some(source);
                    self.source_incomplete = incomplete;
                    self.source_update()
                }
                Ok(Completed::Resumed(Err(error))) => Some(ReaderUpdate {
                    text: format!(
                        "Could not reopen the saved version. Open the document from the inspector to read its current version.\n\n{error}"
                    ),
                    focus_byte: None,
                    status: "Saved document unavailable".into(),
                    status_tooltip: None,
                    styles: None,
                    source_available: false,
                    source_mode: false,
                    preserve_view: false,
                }),
                Ok(Completed::Linked(transition, Ok(source))) => {
                    // A pointer press on the old document may have occurred
                    // while the worker was loading the destination.
                    self.generation = self.generation.wrapping_add(1);
                    self.results = None;
                    self.source_mode = transition.source_mode || source.raw_pages_only();
                    self.source = Some(source);
                    self.source_incomplete = transition.incomplete;
                    self.document_history.arrive(transition);
                    self.source_update()
                }
                Ok(Completed::Refreshed(Ok(source))) => {
                    self.results = None;
                    self.source_mode |= source.raw_pages_only();
                    self.source = Some(source);
                    self.source_incomplete = false;
                    self.source_update()
                }
                Ok(Completed::Refreshed(Err(error))) => Some(ReaderUpdate {
                    text: String::new(),
                    focus_byte: None,
                    status: "Refresh failed · Previous snapshot".into(),
                    status_tooltip: Some(error),
                    styles: None,
                    source_available: true,
                    source_mode: self.source_mode,
                    preserve_view: true,
                }),
                Ok(Completed::SourcePage(Ok(source))) => {
                    self.source_mode |= source.raw_pages_only();
                    self.source = Some(source);
                    self.source_update()
                }
                Ok(Completed::WholeSource(result)) => {
                    self.whole_source_find_active = false;
                    let mut moved = false;
                    self.whole_source_find = Some(result.map(|(found, source)| {
                        if let Some(mut source) = source {
                            source.candidate = self.source.as_ref().is_some_and(|current| current.candidate);
                            self.source_mode = true;
                            self.source = Some(source);
                            moved = true;
                        }
                        found
                    }));
                    self.source_update().map(|mut update| {
                        update.preserve_view = !moved;
                        update
                    })
                }
                Ok(Completed::Tables(result)) => {
                    self.tables_active = false;
                    self.tables_result = Some(result);
                    None
                }
                Ok(Completed::SourcePage(Err(error))) => Some(ReaderUpdate {
                    text: String::new(),
                    focus_byte: None,
                    status: "Source chunk unavailable".into(),
                    status_tooltip: Some(format!(
                        "{error}. The previous source chunk is still displayed."
                    )),
                    styles: None,
                    source_available: self.is_evidence(),
                    source_mode: self.source_mode,
                    preserve_view: true,
                }),
                Ok(Completed::Linked(transition, Err(error))) => {
                    let status = if let Some(movement) = transition.movement {
                        self.document_history.remove(movement);
                        "History entry unavailable · Skipped"
                    } else {
                        "LINK UNAVAILABLE"
                    };
                    Some(ReaderUpdate {
                        text: String::new(),
                        focus_byte: None,
                        status: status.into(),
                        status_tooltip: Some(error),
                        styles: None,
                        source_available: self
                            .source
                            .as_ref()
                            .is_some_and(|source| !source.raw_pages_only()),
                        source_mode: self.source_mode,
                        preserve_view: true,
                    })
                }
                Err(error) => Some(ReaderUpdate {
                    text: format!(
                        "Could not read the project's records: {error}"
                    ),
                    focus_byte: None,
                    status: "INSPECTION FAILED".into(),
                    status_tooltip: None,
                    styles: None,
                    source_available: false,
                    source_mode: false,
                    preserve_view: false,
                }),
            }
        } else {
            None
        };
        if self.pending.is_some() {
            self.start_pending();
        }
        label
    }
    pub fn source_status(&self) -> Option<(String, String)> {
        let source = self.source.as_ref()?;
        if let Some(page) = &source.page {
            let mut label = page.window.label();
            if let Some(evidence) = &source.evidence {
                if !self.source_mode {
                    label = label.replacen("Source", "Records", 1);
                }
                for issue in &evidence.issues {
                    label.push_str(" · ");
                    label.push_str(issue);
                }
                return Some((
                    label,
                    "Recorded evidence snapshot. Use Source to inspect the JSONL for this page. Freshness and acceptance are not evaluated.".into(),
                ));
            }
            let mut detail = String::from(
                "Paged Source. Whole-document formatting and outline are unavailable.",
            );
            if source.candidate {
                label.push_str(" · Candidate");
                detail.push_str(" This source occurrence is a candidate.");
            }
            if self.source_incomplete {
                label.push_str(" · Inspection incomplete");
                detail.push_str(" Source occurrence inspection was incomplete.");
            }
            if page.lossy {
                label.push_str(" · Invalid text replaced");
                detail.push_str(" Invalid UTF-8 or NUL is shown with replacement characters. The byte range still represents the original file.");
            }
            if let Some(fragment) = &page.unresolved_heading {
                label.push_str(" · Heading unavailable");
                detail.push_str(&format!(
                    " Heading #{fragment} cannot be verified in paged Source."
                ));
            }
            return Some((label, detail));
        }
        let limited = self.source_incomplete || source.limited;
        let kind = if limited && source.candidate {
            "INCOMPLETE CANDIDATE"
        } else if limited {
            "INCOMPLETE"
        } else if source.candidate {
            "CANDIDATE"
        } else {
            // The plain case needs no caption: the tab strip already says what
            // is open, source view included.
            ""
        };
        let chars: Vec<char> = source.filename.chars().collect();
        let visible_name = if chars.len() > 38 {
            format!(
                "{}…{}",
                chars[..24].iter().collect::<String>(),
                chars[chars.len() - 13..].iter().collect::<String>()
            )
        } else {
            source.filename.clone()
        };
        Some((
            format!("{kind}\n{visible_name}"),
            format!(
                "{}{}\nSnapshot from when the file was opened. Reopen to check for changes.",
                if kind.is_empty() { String::new() } else { format!("{kind} · ") },
                source.filename
            ),
        ))
    }

    fn source_update(&self) -> Option<ReaderUpdate> {
        let source = self.source.as_ref()?;
        let (status, status_tooltip) = self.source_status()?;
        Some(ReaderUpdate {
            text: if self.source_mode {
                source.text.clone()
            } else if let Some(evidence) = &source.evidence {
                evidence.text.clone()
            } else {
                source.formatted.text.clone()
            },
            styles: if self.source_mode || source.evidence.is_some() {
                None
            } else {
                Some(source.formatted.styles.clone())
            },
            focus_byte: if self.source_mode {
                source.focus_byte
            } else {
                source.formatted.focus
            },
            status,
            status_tooltip: Some(status_tooltip),
            source_available: !source.raw_pages_only(),
            source_mode: self.source_mode,
            preserve_view: false,
        })
    }
    /// The open document's title and status for the inspector header: display
    /// text taken from the rendered document, never read from disk again.
    pub(crate) fn document_summary(&self) -> Option<(Option<&str>, Option<&str>)> {
        let formatted = &self.source.as_ref()?.formatted;
        Some((formatted.title.as_deref(), formatted.status.as_deref()))
    }

    pub(crate) fn authored_outline(&self) -> Option<&crate::authored_outline::Outline> {
        if self.active.is_some() || self.pending.is_some() {
            return None;
        }
        let outline = &self.source.as_ref()?.formatted.outline;
        (!outline.entries.is_empty()).then_some(outline)
    }

    pub(crate) fn document_view(&self) -> Option<ReaderUpdate> {
        self.source_update()
    }

    pub(crate) fn open_outline_source(&mut self, byte: usize) -> Option<ReaderUpdate> {
        let source = self.source.as_mut()?;
        if byte >= source.text.len() || !source.text.is_char_boundary(byte) {
            return None;
        }
        source.focus_byte = i32::try_from(byte).ok();
        self.source_mode = true;
        self.cancel_navigation();
        self.source_update()
    }

    pub fn toggle_source(&mut self) -> Option<ReaderUpdate> {
        if self.source.as_ref()?.raw_pages_only() {
            return None;
        }
        self.cancel_navigation();
        self.source_mode = !self.source_mode;
        self.source_update()
    }

    pub(crate) fn is_evidence(&self) -> bool {
        self.source
            .as_ref()
            .is_some_and(|source| source.evidence.is_some())
    }

    pub fn link_at(&self, byte: usize) -> Option<LinkHit> {
        if self.source_mode {
            return None;
        }
        let links = &self.source.as_ref()?.formatted.links;
        let (index, span) = links
            .iter()
            .enumerate()
            .filter(|(_, span)| span.range.contains(&byte))
            .min_by_key(|(_, span)| span.range.len())?;
        Some(LinkHit {
            generation: self.generation,
            index,
            range: span.range.clone(),
        })
    }

    pub(crate) fn formatted_link_count(&self) -> usize {
        if self.source_mode {
            return 0;
        }
        self.source
            .as_ref()
            .map_or(0, |source| source.formatted.links.len())
    }

    pub(crate) fn formatted_link(&self, index: usize) -> Option<(LinkHit, &str)> {
        if self.source_mode {
            return None;
        }
        let source = self.source.as_ref()?;
        let span = source.formatted.links.get(index)?;
        let label = source.formatted.text.get(span.range.clone())?;
        Some((
            LinkHit {
                generation: self.generation,
                index,
                range: span.range.clone(),
            },
            label,
        ))
    }

    pub fn activate_link(&mut self, hit: LinkHit) -> Option<LinkActivation> {
        if self.source_mode || hit.generation != self.generation {
            return None;
        }
        let source = self.source.as_ref()?;
        let span = source.formatted.links.get(hit.index)?;
        if span.range != hit.range {
            return None;
        }
        let link = span.target.clone();
        if let Some(alt) = &span.image_alt {
            if !self.images_enabled {
                return Some(LinkActivation::Unavailable(
                    "Image viewing is available in the workspace Reader".into(),
                ));
            }
            let filename = link
                .path
                .file_name()?
                .to_string_lossy()
                .chars()
                .take(160)
                .collect::<String>();
            let title = if alt.is_empty() {
                filename.clone()
            } else {
                alt.replace(char::is_control, " ")
            };
            let target = crate::reader_image::Target {
                path: link.path,
                source: source.path.clone(),
                source_version: source.version,
            };
            if !self.reload_image(target.clone()) {
                return None;
            }
            return Some(LinkActivation::ImageLoading {
                title,
                filename,
                target,
            });
        }
        let same_document = source.path == link.path;
        let previous = self.document_visit(i32::try_from(hit.range.start).ok())?;
        let transition = DocumentTransition {
            previous,
            movement: None,
            source_mode: false,
            incomplete: false,
        };
        self.cancel_navigation();
        if same_document {
            return Some(
                match self
                    .source
                    .as_mut()?
                    .focus_fragment(link.fragment.as_deref())
                {
                    Ok(position) => {
                        self.document_history.arrive(transition);
                        LinkActivation::Focus(position)
                    }
                    Err(error) => LinkActivation::Unavailable(error),
                },
            );
        }
        self.pending = Some(Request {
            generation: self.generation,
            project: self.project,
            action: RequestAction::Link(link, transition),
        });
        if self.active.is_none() {
            self.start_pending();
        }
        Some(LinkActivation::Loading)
    }
    pub(crate) fn reload_image(&mut self, target: crate::reader_image::Target) -> bool {
        if !self.images_enabled
            || self.source_mode
            || !self.source.as_ref().is_some_and(|source| {
                source.path == target.source && source.version == target.source_version
            })
        {
            return false;
        }
        self.cancel_navigation();
        self.pending = Some(Request {
            generation: self.generation,
            project: self.project,
            action: RequestAction::Image(target),
        });
        if self.active.is_none() {
            self.start_pending();
        }
        true
    }

    fn choice_label(&self) -> String {
        let Some(results) = &self.results else {
            return String::new();
        };
        let hit = &results.hits[self.selected];
        format!(
            "READ-ONLY LINK EXPERIMENT\n\nProject: {}\n\nMatch {} of {}{}\n{}\nline {}{}\n\nUp/Down: choose · Enter: open\nClick a pane to resume input.",
            self.name(self.project),
            self.selected + 1,
            results.hits.len(),
            if results.incomplete {
                " · incomplete"
            } else {
                ""
            },
            wrap_path(&hit.path),
            hit.line,
            if hit.heading { " · heading" } else { "" }
        )
    }
    pub fn step(&mut self, delta: isize) -> Option<String> {
        let len = self.results.as_ref()?.hits.len();
        self.cancel_navigation();
        self.source = None;
        self.selected = (self.selected as isize + delta).rem_euclid(len as isize) as usize;
        Some(self.choice_label())
    }
    pub fn open(&mut self) -> Option<String> {
        let results = self.results.as_ref()?;
        let hit = results.hits.get(self.selected)?.clone();
        let incomplete = results.incomplete;
        self.source = None;
        self.cancel_navigation();
        self.pending = Some(Request {
            generation: self.generation,
            project: self.project,
            action: RequestAction::Selected { hit, incomplete },
        });
        if self.active.is_none() {
            self.start_pending();
        }
        Some("Loading selected source…".into())
    }
}

impl Drop for LinkDemo {
    fn drop(&mut self) {
        if let Some(cancel) = &self.active {
            cancel.store(true, Ordering::Release);
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};

    #[test]
    fn project_search_match_opens_verified_source_at_its_exact_byte() {
        let root = std::env::temp_dir().join(format!(
            "cypress-native-search-focus-{}",
            std::process::id()
        ));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = PathBuf::from("docs/graph/specs/search.md");
        let plant = plant::Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        for (contents, expected_focus) in [
            (b"# Heading\n\nmatch-sequence\n".as_slice(), 11),
            (b"\xFF\n\nmatch-sequence\n".as_slice(), 0),
        ] {
            fs::write(root.join(&path), contents).unwrap();
            let version = plant.read(&path).unwrap().version;
            let offset = contents
                .windows(5)
                .position(|bytes| bytes == b"match")
                .unwrap() as u64;
            let hit = crate::document_search::DocumentHit {
                path: path.clone(),
                offset,
                version,
            };
            let loaded =
                load_project_search_match(&plant, &hit, "match-sequence", None, false, &cancel)
                    .unwrap();
            assert_eq!(loaded.focus_byte, Some(expected_focus));
            assert!(loaded.text[expected_focus as usize..].starts_with("match-sequence"));
            assert!(
                load_project_search_match(&plant, &hit, "wrong", None, false, &cancel).is_err()
            );
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn scratch_base_cannot_be_inside_either_read_only_plant() {
        let temp = std::env::temp_dir().join(format!(
            "cypress-link-scratch-boundary-{}",
            std::process::id()
        ));
        let open_fixture = |name| {
            let root = temp.join(name);
            fs::create_dir_all(root.join(".cypress")).unwrap();
            fs::create_dir_all(root.join("docs/graph")).unwrap();
            fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
            plant::Plant::open(&root).unwrap()
        };
        let demo = LinkDemo::new([open_fixture("first"), open_fixture("second")]);
        let nested = temp.join("second/docs");
        let alias = temp.join("alias");
        std::os::unix::fs::symlink(&nested, &alias).unwrap();
        assert!(demo.validate_scratch_base(&temp).is_ok());
        for path in [temp.join("first"), nested, alias] {
            assert_eq!(
                demo.validate_scratch_base(&path).unwrap_err().kind(),
                io::ErrorKind::InvalidInput,
            );
        }
        fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn authored_tables_worker_retains_exact_row_source_and_rejects_replaced_files() {
        use std::time::{Duration, Instant};

        let root =
            std::env::temp_dir().join(format!("cypress-reader-tables-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = PathBuf::from("docs/graph/sample.md");
        let body = "# Title\r\n\r\n| Key | Status |\r\n| --- | --- |\r\n| café | held |\r\n";
        fs::write(root.join(&path), body).unwrap();
        let plant = plant::Plant::open(&root).unwrap();
        let version = plant.read(&path).unwrap().version;
        let mut demo = LinkDemo::new([plant]);
        let deadline = Instant::now() + Duration::from_secs(3);
        demo.begin_catalog_record(0, path.clone(), version, None);
        while demo.poll().is_none() {
            assert!(Instant::now() < deadline, "document worker did not finish");
            std::thread::sleep(Duration::from_millis(5));
        }
        let tables = |demo: &mut LinkDemo| {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                demo.poll();
                if let Some(result) = demo.take_tables() {
                    break result;
                }
                assert!(Instant::now() < deadline, "table worker did not finish");
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        assert!(demo.begin_tables());
        let view = tables(&mut demo).unwrap();
        assert_eq!(view.presentation().1, "Key\ncafé\n\nStatus\nheld\n");
        let offset = view.offset().unwrap();
        let update = demo.open_outline_source(offset).unwrap();
        assert_eq!(update.focus_byte, Some(offset as i32));
        assert!(update.text[offset..].starts_with("| café | held |"));
        fs::write(root.join(&path), "# Changed\n").unwrap();
        assert!(demo.begin_tables());
        assert!(tables(&mut demo).is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn whole_source_find_crosses_chunks_and_rejects_stale_matches() {
        use std::time::{Duration, Instant};

        let root =
            std::env::temp_dir().join(format!("cypress-whole-source-find-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = PathBuf::from("docs/graph/sample.md");
        let text = format!("{}needle\n{}needle", "x".repeat(8190), "é".repeat(4500));
        fs::write(root.join(&path), &text).unwrap();
        let plant = plant::Plant::open(&root).unwrap();
        let version = plant.read(&path).unwrap().version;
        let mut demo = LinkDemo::new([plant]);
        let wait = |demo: &mut LinkDemo| {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                if let Some(update) = demo.poll() {
                    break update;
                }
                assert!(
                    Instant::now() < deadline,
                    "source find worker did not finish"
                );
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        demo.begin_source_position(
            0,
            crate::document_search::DocumentHit {
                path: path.clone(),
                offset: 8197,
                version,
            },
        );
        wait(&mut demo);
        assert!(demo.start_whole_source_find("obsolete".into(), false));
        demo.clear_whole_source_find();
        assert!(demo.start_whole_source_find("needle".into(), false));
        let first = wait(&mut demo);
        assert!(first.text.starts_with("needle"));
        assert_eq!(demo.source_window().unwrap().start, 8190);
        assert!(matches!(
            demo.whole_source_find(),
            WholeSourceFind::Matches {
                selected: Some((0, 8190)),
                count: 2,
                incomplete: false,
                ..
            }
        ));
        assert!(demo.start_whole_source_find("needle".into(), true));
        wait(&mut demo);
        assert_eq!(demo.source_window().unwrap().start, 17197);
        fs::write(root.join(path), "# Changed\n").unwrap();
        assert!(demo.start_whole_source_find("needle".into(), false));
        let unavailable = wait(&mut demo);
        assert!(unavailable.preserve_view);
        assert_eq!(demo.source_window().unwrap().start, 17197);
        assert!(matches!(
            demo.whole_source_find(),
            WholeSourceFind::Failed(_)
        ));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn document_history_and_resume_reopen_only_the_recorded_version() {
        use std::time::{Duration, Instant};

        let root =
            std::env::temp_dir().join(format!("cypress-document-history-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let first = PathBuf::from("docs/graph/first.md");
        let second = PathBuf::from("docs/graph/second.md");
        fs::write(
            root.join(&first),
            "# First\n\n[Second document](second.md#destination)\n",
        )
        .unwrap();
        fs::write(
            root.join(&second),
            "A preface\n\n[Jump](#destination)\n\n# Destination\n\nBody\n",
        )
        .unwrap();
        let plant = plant::Plant::open(&root).unwrap();
        let version = plant.read(&first).unwrap().version;
        let mut demo = LinkDemo::new([plant.clone(), plant]);
        let wait = |demo: &mut LinkDemo| {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                if let Some(update) = demo.poll() {
                    break update;
                }
                assert!(Instant::now() < deadline, "history worker did not finish");
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        demo.begin_catalog_record(0, first.clone(), version, None);
        wait(&mut demo);
        assert_eq!(demo.document_history_available(), (false, false));
        let (link, _) = demo.formatted_link(0).unwrap();
        let previous_position = link.range.start as i32;
        assert!(matches!(
            demo.activate_link(link),
            Some(LinkActivation::Loading)
        ));
        wait(&mut demo);
        assert_eq!(demo.document_history_available(), (true, false));
        let raw = demo.toggle_source().unwrap();
        let target_position = raw.focus_byte.unwrap();
        assert!(demo.move_document_history(DocumentMovement::Back, target_position));
        let back = wait(&mut demo);
        assert_eq!(demo.current_path(), Some(first.as_path()));
        assert!(!back.source_mode);
        assert_eq!(back.focus_byte, Some(previous_position));
        assert_eq!(demo.document_history_available(), (false, true));
        assert!(demo.move_document_history(DocumentMovement::Forward, previous_position));
        let forwards = wait(&mut demo);
        assert_eq!(demo.current_path(), Some(second.as_path()));
        assert!(forwards.source_mode);
        assert_eq!(forwards.focus_byte, Some(target_position));
        fs::write(root.join(&first), "# Changed source\n").unwrap();
        assert!(demo.move_document_history(DocumentMovement::Back, target_position));
        let changed = wait(&mut demo);
        assert!(changed.preserve_view);
        assert_eq!(changed.status, "History entry unavailable · Skipped");
        assert_eq!(demo.current_path(), Some(second.as_path()));
        assert_eq!(demo.document_history_available(), (false, false));
        demo.toggle_source().unwrap();
        for _ in 0..=DOCUMENT_HISTORY_LIMIT {
            let (anchor, _) = demo.formatted_link(0).unwrap();
            assert!(matches!(
                demo.activate_link(anchor),
                Some(LinkActivation::Focus(_))
            ));
        }
        assert_eq!(demo.document_history.back.len(), DOCUMENT_HISTORY_LIMIT);
        assert!(demo.move_document_history(DocumentMovement::Back, 0));
        wait(&mut demo);
        assert_eq!(demo.document_history_available(), (true, true));
        let (anchor, _) = demo.formatted_link(0).unwrap();
        assert!(matches!(
            demo.activate_link(anchor),
            Some(LinkActivation::Focus(_))
        ));
        assert_eq!(demo.document_history_available(), (true, false));
        demo.switch(1);
        assert_eq!(demo.document_history_available(), (false, false));
        let version = demo.plant(0).read(&second).unwrap().version;
        demo.begin_source_position(
            0,
            crate::document_search::DocumentHit {
                path: second.clone(),
                offset: target_position as u64,
                version,
            },
        );
        wait(&mut demo);
        let window = demo.source_window().expect("bounded source window");
        let saved = demo.document_visit(Some(1)).unwrap();
        demo.switch(1);
        assert!(demo.current_path().is_none());
        assert!(demo.resume_document(0, saved.clone()));
        let resumed = wait(&mut demo);
        assert!(resumed.source_mode);
        assert_eq!(resumed.focus_byte, Some(1));
        assert_eq!(demo.source_window(), Some(window));
        assert_eq!(demo.document_history_available(), (false, false));
        fs::write(root.join(&second), "# Newly replaced document\n").unwrap();
        assert!(demo.resume_document(0, saved));
        let unavailable = wait(&mut demo);
        assert_eq!(unavailable.status, "Saved document unavailable");
        assert!(demo.current_path().is_none());
        assert!(!unavailable.text.contains("Newly replaced document"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn follows_formatted_links_within_the_active_plant_and_preserves_failed_views() {
        use std::{
            os::unix::fs::symlink,
            time::{Duration, Instant},
        };

        fn update(demo: &mut LinkDemo) -> ReaderUpdate {
            let deadline = Instant::now() + Duration::from_secs(5);
            loop {
                if let Some(update) = demo.poll() {
                    return update;
                }
                assert!(
                    Instant::now() < deadline,
                    "linked document did not finish loading"
                );
                std::thread::sleep(Duration::from_millis(5));
            }
        }

        fn hit(demo: &LinkDemo, label: &str) -> LinkHit {
            let source = demo.source.as_ref().unwrap();
            let byte = source.formatted.text.find(label).unwrap();
            demo.link_at(byte)
                .unwrap_or_else(|| panic!("missing link for {label}"))
        }

        let temp =
            std::env::temp_dir().join(format!("cypress-link-navigation-{}", std::process::id()));
        let root = temp.join("plant");
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::create_dir_all(root.join("node_modules")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        fs::write(temp.join("outside.md"), "Outside the plant").unwrap();
        fs::write(root.join("node_modules/excluded.md"), "Excluded dependency").unwrap();
        symlink(temp.join("outside.md"), root.join("docs/symlink.md")).unwrap();
        symlink(&temp, root.join("docs/symlink-dir")).unwrap();
        let current = Path::new("docs/graph/specs/current.md");
        fs::write(
            root.join(current),
            concat!(
                "# Current\n\n[Jump within](#résumé) [Missing anchor](#absent)\n\n",
                "[Open linked](../../linked.md#destination) [Missing fragment](../../linked.md#absent)\n\n",
                "[Missing file](../../missing.md) [Symlink file](../../symlink.md) ",
                "[Symlink directory](../../symlink-dir/outside.md) [Excluded](../../../node_modules/excluded.md)\n\n",
                "[URL](https://example.invalid/a.md) [Escape](../../../../outside.md)\n\n# Résumé\n",
            ),
        )
        .unwrap();
        fs::write(
            root.join("docs/linked.md"),
            "A preface\n\n# Destination\n\n[Back to current](graph/specs/current.md)\n",
        )
        .unwrap();

        let plant = plant::Plant::open(&root).unwrap();
        let source =
            load_document(&plant, current, 0, None, None, &AtomicBool::new(false)).unwrap();
        let mut demo = LinkDemo::new([plant.clone(), plant]);
        let current_text = source.formatted.text.clone();
        demo.source = Some(source);
        fs::remove_file(root.join(current)).unwrap();

        for label in ["URL", "Escape"] {
            assert!(demo.link_at(current_text.find(label).unwrap()).is_none());
        }
        let jump = hit(&demo, "Jump within");
        let jump_byte = jump.range.start;
        assert!(demo.link_at(jump.range.end).is_none());
        let Some(LinkActivation::Focus(focus)) = demo.activate_link(jump.clone()) else {
            panic!("same-document anchor did not return a focus");
        };
        assert!(current_text[focus as usize..].starts_with("Résumé"));
        assert!(
            demo.activate_link(jump).is_none(),
            "consumed hit remained current"
        );
        let raw = demo.toggle_source().unwrap();
        assert!(raw.text[raw.focus_byte.unwrap() as usize..].starts_with("# Résumé"));
        assert!(demo.link_at(jump_byte).is_none());
        demo.toggle_source().unwrap();
        let missing = hit(&demo, "Missing anchor");
        assert!(matches!(
            demo.activate_link(missing),
            Some(LinkActivation::Unavailable(_))
        ));
        assert_eq!(demo.source_update().unwrap().focus_byte, Some(focus));

        for label in [
            "Missing fragment",
            "Missing file",
            "Symlink file",
            "Symlink directory",
            "Excluded",
        ] {
            let link = hit(&demo, label);
            assert!(matches!(
                demo.activate_link(link),
                Some(LinkActivation::Loading)
            ));
            let failure = update(&mut demo);
            assert!(failure.preserve_view);
            assert!(failure.source_available);
            assert_eq!(failure.status, "LINK UNAVAILABLE");
            let kept = demo.source_update().unwrap();
            assert_eq!(kept.text, current_text);
            assert_eq!(kept.focus_byte, Some(focus));
        }

        let link = hit(&demo, "Open linked");
        assert!(matches!(
            demo.activate_link(link),
            Some(LinkActivation::Loading)
        ));
        let stale_hit = hit(&demo, "Jump within");
        let linked = update(&mut demo);
        assert!(!linked.preserve_view);
        assert!(linked.text[linked.focus_byte.unwrap() as usize..].starts_with("Destination"));
        assert_eq!(
            demo.source.as_ref().unwrap().path,
            Path::new("docs/linked.md")
        );
        assert!(demo.activate_link(stale_hit).is_none());
        let raw = demo.toggle_source().unwrap();
        assert!(raw.text[raw.focus_byte.unwrap() as usize..].starts_with("# Destination"));

        demo.toggle_source().unwrap();
        let back = hit(&demo, "Back to current");
        assert!(matches!(
            demo.activate_link(back),
            Some(LinkActivation::Loading)
        ));
        demo.switch(1);
        let deadline = Instant::now() + Duration::from_secs(5);
        while demo.active.is_some() {
            assert!(
                demo.poll().is_none(),
                "old link result reached the new project"
            );
            assert!(
                Instant::now() < deadline,
                "cancelled link worker did not finish"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(demo.source.is_none());
        fs::remove_dir_all(&temp).unwrap();
    }

    #[test]
    fn large_source_pages_find_exact_offsets_and_retain_version_on_failed_navigation() {
        use std::time::{Duration, Instant};

        let root =
            std::env::temp_dir().join(format!("cypress-paged-source-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = PathBuf::from("large.md");
        let title = "# Large file\n";
        let text = format!(
            "{title}{}🔍{}\nexact-window-marker 🧭\n",
            "x".repeat(16_383 - title.len()),
            "y".repeat(MAX_SOURCE_BYTES as usize),
        );
        fs::write(root.join(&path), &text).unwrap();
        let plant = plant::Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        let hits =
            crate::document_search::find_project(&plant, "exact-window-marker", &cancel).unwrap();
        let hit = hits.hits.into_iter().next().unwrap();
        assert_eq!(
            hit.offset as usize,
            text.find("exact-window-marker").unwrap()
        );
        let mut demo = LinkDemo::new([plant]);
        demo.enable_source_paging();
        fn wait(demo: &mut LinkDemo) -> ReaderUpdate {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                if let Some(update) = demo.poll() {
                    return update;
                }
                assert!(Instant::now() < deadline, "source worker did not complete");
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        demo.begin_catalog_record(0, path.clone(), hit.version, None);
        let first = wait(&mut demo);
        let first_window = demo.source_window().unwrap();
        assert_eq!(first_window.start, 0);
        assert!(first_window.end <= 8192);
        assert_eq!(first.text, text[..first_window.end as usize]);
        assert!(!first.source_available);
        assert!(demo.toggle_source().is_none());
        assert!(demo.authored_outline().is_none());

        assert!(demo.request_source_page(crate::source_pages::Move::Next, first_window));
        let second = wait(&mut demo);
        let second_window = demo.source_window().unwrap();
        assert_eq!((second_window.start, second_window.end), (8192, 16383));
        demo.source.as_mut().unwrap().candidate = true;
        demo.source_incomplete = true;
        assert!(demo.request_source_page(crate::source_pages::Move::Next, second_window));
        let third = wait(&mut demo);
        let third_window = demo.source_window().unwrap();
        assert!(third.text.starts_with('🔍'));
        assert!(
            third.status.contains("Candidate") && third.status.contains("Inspection incomplete")
        );
        assert!(demo.request_source_page(crate::source_pages::Move::Previous, third_window));
        assert_eq!(wait(&mut demo).text, second.text);
        assert_eq!(demo.source_window(), Some(second_window));
        assert!(demo.request_source_page(crate::source_pages::Move::Next, second_window));
        assert_eq!(wait(&mut demo).text, third.text);
        assert_eq!(demo.source_window(), Some(third_window));

        let link_path = PathBuf::from("index.md");
        fs::write(
            root.join(&link_path),
            "[Open paging](large.md#unverified-fragment)",
        )
        .unwrap();
        let link_version = demo.plant(0).read(&link_path).unwrap().version;
        demo.begin_catalog_record(0, link_path, link_version, None);
        let index = wait(&mut demo);
        let link = demo
            .link_at(index.text.find("Open paging").unwrap())
            .unwrap();
        assert!(matches!(
            demo.activate_link(link),
            Some(LinkActivation::Loading)
        ));
        let linked = wait(&mut demo);
        assert!(linked.status.contains("Heading unavailable"));
        assert_eq!(demo.source_window().unwrap().start, 0);
        assert!(!linked.source_available);

        demo.begin_search_match(0, hit.clone(), "exact-window-marker".into());
        let matched = wait(&mut demo);
        let current = demo.source_window().unwrap();
        assert_eq!(current.start, hit.offset);
        assert_eq!(matched.focus_byte, Some(0));
        assert!(matched.text.starts_with("exact-window-marker"));

        fs::write(root.join(&path), format!("{text}changed")).unwrap();
        assert!(demo.request_source_page(crate::source_pages::Move::Previous, current));
        let failure = wait(&mut demo);
        assert!(failure.preserve_view);
        assert!(failure.status_tooltip.unwrap().contains("changed"));
        assert_eq!(demo.source_window(), Some(current));
        assert_eq!(demo.source_update().unwrap().text, matched.text);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn small_raw_file_that_expands_under_replacement_keeps_access_to_its_tail() {
        let root =
            std::env::temp_dir().join(format!("cypress-paged-encoding-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("malformed.md");
        let mut bytes = vec![b'x'; 8200];
        bytes.extend(std::iter::repeat_n(0xff, (MAX_SOURCE_BYTES / 2) as usize));
        bytes.extend_from_slice(b"END");
        fs::write(root.join(path), &bytes).unwrap();
        let plant = plant::Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        let source = load_opened_document(&plant, path, None, Some(90), true, &cancel).unwrap();
        let first = source.page.unwrap();
        assert_eq!(first.window.total, bytes.len() as u64);
        assert!(first.window.total < MAX_SOURCE_BYTES);
        assert_eq!(first.window.end, 8192);
        let tail = plant
            .read_segment(path, bytes.len() as u64 - 6, None, Some(first.version))
            .unwrap();
        assert!(tail.lossy);
        assert!(tail.text.ends_with("END"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn bounds_linked_source_bytes_without_splitting_utf8() {
        let root = std::env::temp_dir().join(format!("cypress-link-limit-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("large.md");
        let starter = "a".repeat(MAX_SOURCE_BYTES as usize - 1);
        fs::write(root.join(path), format!("{starter}é\n\n# Outside limit\n")).unwrap();
        let plant = plant::Plant::open(&root).unwrap();
        let mut loaded =
            load_document(&plant, path, 0, None, None, &AtomicBool::new(false)).unwrap();
        assert_eq!(loaded.text, starter);
        assert!(loaded.limited);
        assert!(loaded.focus_fragment(Some("outside-limit")).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn incomplete_source_keeps_text_without_link_or_heading_navigation() {
        let root =
            std::env::temp_dir().join(format!("cypress-link-context-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let plant = plant::Plant::open(&root).unwrap();
        let path = Path::new("current.md");
        let prefix = "[Jump][ref] [Local](other.md)\n\n# Earlier heading\n\n";
        let cancel = AtomicBool::new(false);
        for (clipped_line, remainder) in [("[ref]: target.md", "x"), ("# Destination", "Wrong")] {
            let padding =
                "x".repeat(MAX_SOURCE_BYTES as usize - prefix.len() - 2 - clipped_line.len());
            let source = format!("{prefix}{padding}\n\n{clipped_line}{remainder}\n");
            fs::write(root.join(path), source).unwrap();
            let loaded =
                load_document_with_layout(&plant, path, 0, None, None, Some(90), &cancel).unwrap();
            assert!(loaded.limited);
            assert!(loaded.formatted.outline.entries.is_empty());
            assert!(loaded.text.ends_with(clipped_line));
            assert!(loaded.formatted.text.contains("Earlier heading"));
            assert!(loaded.formatted.links.is_empty());
            assert!(loaded.formatted.anchor("earlier-heading").is_none());
            assert!(loaded.formatted.anchor("destination").is_none());
        }
        fs::write(root.join(path), format!("{prefix}\0\n")).unwrap();
        let lossy = load_document(&plant, path, 0, None, None, &cancel).unwrap();
        assert!(lossy.limited);
        assert!(lossy.formatted.links.is_empty());
        assert!(lossy.formatted.anchor("earlier-heading").is_none());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn clipped_source_start_never_claims_fenced_example_is_an_authored_heading() {
        let root =
            std::env::temp_dir().join(format!("cypress-outline-fence-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("source.md");
        let text = "# Real heading\n\n~~~md\n# Fenced example\n~~~\n";
        fs::write(root.join(path), text).unwrap();
        let plant = plant::Plant::open(&root).unwrap();
        let start = text.find("# Fenced").unwrap() as u64;
        let cancel = AtomicBool::new(false);
        let excerpt =
            load_document_with_layout(&plant, path, start, None, None, Some(90), &cancel).unwrap();
        assert!(excerpt.text.contains("# Fenced example"));
        assert!(excerpt.formatted.outline.entries.is_empty());
        let complete =
            load_document_with_layout(&plant, path, 0, None, None, Some(90), &cancel).unwrap();
        assert_eq!(complete.formatted.outline.entries.len(), 1);
        assert_eq!(complete.formatted.outline.entries[0].label, "Real heading");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn loads_entire_source_and_preserves_exact_match_offset() {
        let root = std::env::temp_dir().join(format!("cypress-link-source-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::write(
            root.join(".cypress/seed.json"),
            br#"{"seed":"cypress","version":"fixture"}"#,
        )
        .unwrap();
        let path = PathBuf::from("docs/graph/specs/SPEC-0001-fixture.md");
        let source = format!(
            "{}\n# SPEC-0001: target\n{}\nSOURCE_END\n",
            "é".repeat(5000),
            "after ".repeat(2000)
        );
        fs::write(root.join(&path), &source).unwrap();
        let plant = plant::Plant::open(&root).unwrap();
        let matches = identifier::find(&plant, "SPEC-0001").unwrap();
        let index = identifier::primary_source(&matches, "SPEC-0001").unwrap();
        let hit = &matches.hits[index];
        let cancel = AtomicBool::new(false);
        let loaded = load_source(&plant, hit, &cancel).unwrap();
        assert_eq!(loaded.text, source);
        let position = loaded.focus_byte.unwrap() as usize;
        assert!(loaded.text[position..].starts_with("# SPEC-0001: target"));
        assert!(loaded.text.ends_with("SOURCE_END\n"));
        assert!(
            loaded.formatted.text[loaded.formatted.focus.unwrap() as usize..]
                .contains("SPEC-0001: target")
        );
        assert!(
            loaded.formatted.text.ends_with("SOURCE_END\n\n")
                || loaded.formatted.text.ends_with("SOURCE_END\n")
        );
        assert!(!loaded.limited);
        cancel.store(true, Ordering::Release);
        assert!(load_source(&plant, hit, &cancel).is_err());
        cancel.store(false, Ordering::Release);
        fs::write(root.join(&path), "changed").unwrap();
        assert!(load_source(&plant, hit, &cancel).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_printed_file_name_opens_only_the_owner_file_it_names() {
        assert_eq!(
            file_name_identifier("SPEC-0007-prompt-token-estimate-accuracy.md"),
            Some("SPEC-0007")
        );
        assert_eq!(file_name_identifier("adr-0001-x.md"), Some("adr-0001"));
        assert_eq!(file_name_identifier("SPEC-0007.md"), None);
        assert_eq!(file_name_identifier("README.md"), None);
        let root = std::env::temp_dir().join(format!("cypress-link-fname-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        fs::write(
            root.join("docs/graph/specs/SPEC-0007-long-name.md"),
            "# SPEC-0007 \u{2014} Title\n\nBody\n",
        )
        .unwrap();
        let plant = plant::Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        let opens = |token: &str| {
            let Completed::Search(lookup) =
                lookup_legacy_reference(&plant, token, Some(90), true, &cancel).unwrap()
            else {
                panic!("expected lookup")
            };
            lookup.primary.is_some() && lookup.source.is_some_and(|source| source.is_ok())
        };
        assert!(opens("SPEC-0007-long-name.md"));
        // A different slug is another file: it must not open this one.
        assert!(!opens("SPEC-0007-other-name.md"));
        fs::remove_dir_all(root).unwrap();
    }

    /// What `scoped_reference` makes of a printed token: the opened file, or
    /// `None` for the not-found state.
    fn opened_record(
        plant: &plant::Plant,
        token: &str,
        cancel: &AtomicBool,
    ) -> Option<std::path::PathBuf> {
        let reference = scoped_reference::parse(token)
            .unwrap_or_else(|| panic!("{token} is not a record path"));
        match scoped_reference::resolve(reference, plant, Some(90), true, cancel).unwrap() {
            Completed::Search(lookup) => {
                let index = lookup.primary?;
                assert!(lookup.source.is_some_and(|source| source.is_ok()), "{token}");
                Some(lookup.results.hits[index].path.clone())
            }
            _ => panic!("expected a lookup"),
        }
    }

    #[test]
    fn a_printed_record_path_opens_only_the_owner_file_at_that_path() {
        let root = std::env::temp_dir().join(format!("cypress-link-rpath-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        for (dir, name, title) in [
            ("specs", "spec-0012-account-settings.md", "SPEC-0012"),
            ("decisions", "adr-0001-target-architecture.md", "ADR-0001"),
            ("specs/archive", "SPEC-0030-old.md", "SPEC-0030"),
        ] {
            fs::create_dir_all(root.join("docs/graph").join(dir)).unwrap();
            fs::write(
                root.join("docs/graph").join(dir).join(name),
                format!("# {title} \u{2014} Title\n\nBody\n"),
            )
            .unwrap();
        }
        let plant = plant::Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        let opened = |token| opened_record(&plant, token, &cancel);
        assert!(opened("docs/graph/specs/spec-0012-account-settings.md")
            .is_some_and(|path| path.ends_with("specs/spec-0012-account-settings.md")));
        assert!(opened("docs/graph/decisions/adr-0001-target-architecture.md")
            .is_some_and(|path| path.ends_with("decisions/adr-0001-target-architecture.md")));
        // Another slug, another number, a file that is not there: not found.
        assert_eq!(opened("docs/graph/specs/spec-0012-other-name.md"), None);
        assert_eq!(opened("docs/graph/specs/spec-0099-missing.md"), None);
        // The file exists in the other folder than the one printed.
        assert_eq!(opened("docs/graph/decisions/adr-0012-account-settings.md"), None);
        fs::remove_dir_all(root).unwrap();
    }

    /// Read-only: the owner's real plant. Opt in with CYPRESS_REAL_PLANT.
    #[test]
    #[ignore = "reads a real plant: set CYPRESS_REAL_PLANT"]
    fn a_real_plants_record_paths_open_their_owning_files() {
        let Some(root) = std::env::var_os("CYPRESS_REAL_PLANT") else {
            return;
        };
        let plant = plant::Plant::open(std::path::Path::new(&root)).unwrap();
        let cancel = AtomicBool::new(false);
        for (token, file) in [
            (
                "docs/graph/specs/SPEC-0007-prompt-token-estimate-accuracy.md",
                Some("specs/SPEC-0007-prompt-token-estimate-accuracy.md"),
            ),
            (
                "docs/graph/decisions/adr-0001-target-architecture.md",
                Some("decisions/adr-0001-target-architecture.md"),
            ),
            ("docs/graph/specs/SPEC-0007-other-slug.md", None),
        ] {
            let path = opened_record(&plant, token, &cancel);
            eprintln!("{token}: {path:?}");
            match file {
                Some(file) => assert!(
                    path.as_ref().is_some_and(|path| path.ends_with(file)),
                    "{token} -> {path:?}"
                ),
                None => assert_eq!(path, None, "{token}"),
            }
        }
    }

    #[test]
    fn a_long_table_row_does_not_stop_the_owner_from_opening() {
        let root = std::env::temp_dir().join(format!("cypress-link-longrow-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let cell = "word ".repeat(400);
        let text = format!("# SPEC-0007 \u{2014} Long\n\n| a | b |\n|---|---|\n| {cell} | x |\n");
        fs::write(root.join("docs/graph/specs/SPEC-0007-long.md"), text).unwrap();
        let plant = plant::Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        let Completed::Search(lookup) =
            lookup_legacy_reference(&plant, "SPEC-0007", Some(90), true, &cancel).unwrap()
        else {
            panic!("expected lookup")
        };
        assert!(lookup.primary.is_some(), "{:?}", lookup.owner_notice);
        assert!(lookup.source.is_some_and(|source| source.is_ok()));
        fs::remove_dir_all(root).unwrap();
    }

    /// Read-only: resolves a real plant's references through the production
    /// lookup. Opt in with the plant path in CYPRESS_REAL_PLANT.
    #[test]
    #[ignore = "reads a real plant: set CYPRESS_REAL_PLANT"]
    fn a_real_plants_references_resolve_to_their_owning_files() {
        let Some(root) = std::env::var_os("CYPRESS_REAL_PLANT") else {
            return;
        };
        let plant = plant::Plant::open(std::path::Path::new(&root)).unwrap();
        let cancel = AtomicBool::new(false);
        let expect = [
            ("SPEC-0007", Some("specs/SPEC-0007-prompt-token-estimate-accuracy.md")),
            ("SPEC-0040", Some("specs/SPEC-0040-qwen4-snapshot-buffer-growth.md")),
            ("SPEC-0034", Some("specs/SPEC-0034-qwen4-synthetic-identity-bridge.md")),
            ("ADR-0001", Some("decisions/adr-0001-target-architecture.md")),
            ("ADR-0002", Some("decisions/adr-0002-q4-native-mtp-training.md")),
            ("ADR-001", None),
            // The file-name piece of a printed path.
            (
                "SPEC-0007-prompt-token-estimate-accuracy.md",
                Some("specs/SPEC-0007-prompt-token-estimate-accuracy.md"),
            ),
            (
                "adr-0001-target-architecture.md",
                Some("decisions/adr-0001-target-architecture.md"),
            ),
        ];
        for (token, file) in expect {
            let Completed::Search(lookup) =
                lookup_legacy_reference(&plant, token, Some(90), true, &cancel).unwrap()
            else {
                panic!("expected lookup")
            };
            let primary = lookup.primary.map(|i| lookup.results.hits[i].path.clone());
            eprintln!(
                "{token}: primary={primary:?} source_ok={:?} hits={} notice={:?}",
                lookup.source.as_ref().map(|s| s.is_ok()),
                lookup.results.hits.len(),
                lookup.owner_notice
            );
            match file {
                Some(file) => {
                    let primary = primary.unwrap_or_else(|| panic!("{token} did not resolve"));
                    assert!(primary.ends_with(file), "{token} -> {primary:?}");
                    assert!(lookup.source.is_some_and(|s| s.is_ok()), "{token} did not load");
                }
                None => assert!(primary.is_none() && lookup.source.is_none(), "{token}"),
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn canonical_spec_opens_directly_when_the_collection_listing_is_incomplete() {
        let root = std::env::temp_dir().join(format!("cypress-link-bound-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        fs::write(
            root.join("docs/graph/specs/SPEC-0008-example-spec.md"),
            "# SPEC-0008: Example\n\nBody.\n",
        )
        .unwrap();
        for n in 0..70 {
            fs::write(
                root.join(format!("docs/graph/specs/SPEC-01{n:02}-other.md")),
                "Mentions SPEC-0008.\n",
            )
            .unwrap();
        }
        std::os::unix::fs::symlink("elsewhere", root.join("docs/graph/specs/link.md")).unwrap();
        let plant = plant::Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        let Completed::Search(lookup) =
            lookup_identifier(&plant, "SPEC-0008", Some(90), true, &cancel).unwrap()
        else {
            panic!("expected lookup")
        };
        assert!(lookup.primary.is_some() && lookup.source.is_some_and(|s| s.is_ok()));
        assert_eq!(lookup.results.hits.len(), 1);
        assert!(lookup.results.incomplete, "the incomplete listing stays disclosed");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn legacy_filename_needs_a_genuine_authored_identifier_title() {
        let root = std::env::temp_dir().join(format!("cypress-link-title-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let file = root.join("docs/graph/specs/SPEC-0001-fixture.md");
        let code = "```md\n# SPEC-0001: Fenced example\n```\n";
        fs::write(&file, code).unwrap();
        let plant = plant::Plant::open(&root).unwrap();
        let cancel = AtomicBool::new(false);
        let Completed::Search(lookup) =
            lookup_legacy_reference(&plant, "SPEC-0001", Some(90), true, &cancel).unwrap()
        else {
            panic!("expected lookup")
        };
        assert!(lookup.primary.is_none() && lookup.source.is_none());
        assert!(!lookup.results.hits[0].heading);

        let authored = format!("{code}\n# SPEC-0001: Authored title\n");
        fs::write(&file, &authored).unwrap();
        let Completed::Search(lookup) =
            lookup_legacy_reference(&plant, "SPEC-0001", Some(90), true, &cancel).unwrap()
        else {
            panic!("expected lookup")
        };
        let document = lookup.source.unwrap().unwrap();
        assert_eq!(
            document.focus_byte,
            Some(authored.rfind("# SPEC").unwrap() as i32)
        );
        assert!(!document.candidate);

        fs::write(&file, "# SPEC-0001:OTHER\n\nMentions SPEC-0001.\n").unwrap();
        let Completed::Search(lookup) =
            lookup_legacy_reference(&plant, "SPEC-0001", Some(90), true, &cancel).unwrap()
        else {
            panic!("expected lookup")
        };
        assert!(lookup.primary.is_none() && lookup.source.is_none());

        let clipped = format!(
            "# SPEC-0001: First title\n\n{}\n# SPEC-0001: Duplicate title\n",
            "## Intervening heading\n\n".repeat(2050)
        );
        fs::write(&file, clipped).unwrap();
        let Completed::Search(lookup) =
            lookup_legacy_reference(&plant, "SPEC-0001", Some(90), true, &cancel).unwrap()
        else {
            panic!("expected lookup")
        };
        assert!(lookup.results.incomplete);
        assert!(lookup.primary.is_none() && lookup.source.is_none());
        assert_eq!(lookup.results.hits.len(), 2);

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn explicitly_selected_occurrence_loads_full_formatted_document() {
        use std::time::{Duration, Instant};
        let root =
            std::env::temp_dir().join(format!("cypress-link-selected-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::write(
            root.join(".cypress/seed.json"),
            br#"{"seed":"cypress","version":"fixture"}"#,
        )
        .unwrap();
        let path = root.join("docs/graph/specs/SPEC-0001-fixture.md");
        let source = format!("# SPEC-0001\n\n{}\n\nEND MARKER\n", "body ".repeat(1000));
        fs::write(path, &source).unwrap();
        let plant = plant::Plant::open(&root).unwrap();
        let results = identifier::find(&plant, "SPEC-0001").unwrap();
        let (tx, rx) = mpsc::sync_channel(1);
        let mut demo = LinkDemo {
            plants: [(0, plant.clone()), (1, plant)].into(),
            tx,
            rx,
            active: None,
            pending: None,
            generation: 0,
            results: Some(results),
            selected: 0,
            project: 0,
            source: None,
            notice: None,
            source_incomplete: false,
            source_mode: false,
            table_columns: 0,
            paging: false,
            images_enabled: false,
            image_result: None,
            document_history: DocumentHistory::default(),
            whole_source_find: None,
            whole_source_find_active: false,
            tables_active: false,
            tables_result: None,
        };
        assert_eq!(demo.open().as_deref(), Some("Loading selected source…"));
        let deadline = Instant::now() + Duration::from_secs(5);
        let update = loop {
            if let Some(update) = demo.poll() {
                break update;
            }
            assert!(Instant::now() < deadline, "selected source did not load");
            std::thread::sleep(Duration::from_millis(5));
        };
        assert!(update.source_available);
        assert!(update.status.contains("CANDIDATE"));
        assert!(update.text.contains("END MARKER"));
        let long_name = format!("SPEC-0001-{}-decision.md", "very-long-name-".repeat(5));
        demo.source.as_mut().unwrap().filename = long_name.clone();
        let titled = demo.source_update().unwrap();
        assert_eq!(titled.status.lines().count(), 2);
        assert!(titled.status.lines().nth(1).unwrap().chars().count() <= 38);
        assert!(titled.status_tooltip.unwrap().contains(&long_name));
        let raw = demo.toggle_source().unwrap();
        assert_eq!(raw.text, source);
        // A second matching owner filename prevents automatic selection, even
        // when that file contains no mention of the identifier.
        fs::write(
            root.join("docs/graph/specs/SPEC-0001-other.md"),
            "No identifier here\n",
        )
        .unwrap();
        demo.begin(0, "SPEC-0001".into());
        let deadline = Instant::now() + Duration::from_secs(5);
        let choice = loop {
            if let Some(update) = demo.poll() {
                break update;
            }
            assert!(Instant::now() < deadline, "owner lookup did not complete");
            std::thread::sleep(Duration::from_millis(5));
        };
        assert_eq!(choice.status, "CHOOSE SOURCE");
        assert!(choice
            .text
            .contains("More than one matching owner filename"));
        assert!(demo.open().is_some());
        assert!(demo.toggle_source().is_none());
        let deadline = Instant::now() + Duration::from_secs(5);
        let opened = loop {
            if let Some(update) = demo.poll() {
                break update;
            }
            assert!(Instant::now() < deadline, "chosen source did not load");
            std::thread::sleep(Duration::from_millis(5));
        };
        assert!(opened.source_available);
        assert!(opened.text.contains("END MARKER"));
        // A result from the old project must not reappear after context changes.
        demo.begin(0, "SPEC-0001".into());
        demo.switch(1);
        let deadline = Instant::now() + Duration::from_secs(5);
        while demo.active.is_some() {
            assert!(
                demo.poll().is_none(),
                "stale source reached the new project"
            );
            assert!(Instant::now() < deadline, "cancelled worker did not finish");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(demo.source.is_none());
        fs::remove_dir_all(root).unwrap();
    }
}
