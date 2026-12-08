//! Bounded Markdown-to-native-text projection for the reader experiment.
//! Raw Markdown remains available separately. The projection never opens links.
mod outline;
mod table;
mod wrap;

use crate::document_links::{self, DocumentLink};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::{
    borrow::Cow,
    collections::HashMap,
    ops::Range,
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, RwLock,
    },
};

pub(crate) use table::Metrics as TableMetrics;
pub(crate) use wrap::wrap_prose;

/// The table faces the interface thread measured; rendering reads them from any thread.
static TABLE_METRICS: RwLock<Option<Arc<TableMetrics>>> = RwLock::new(None);

pub(crate) fn install_table_metrics(metrics: Option<TableMetrics>) {
    if let Ok(mut slot) = TABLE_METRICS.write() {
        *slot = metrics.map(Arc::new);
    }
}

fn installed_table_metrics() -> Option<Arc<TableMetrics>> {
    TABLE_METRICS.read().ok()?.clone()
}

const MAX_RENDER_BYTES: usize = 8 * 1024 * 1024;
const MAX_LINKS: usize = 4096;
const MAX_ANCHORS: usize = 4096;
const MAX_HEADING_BYTES: usize = 4096;
const MAX_ANCHOR_BYTES: usize = 1024;
/// Leading YAML metadata read for the document title and status, never rendered.
const MAX_METADATA_BYTES: usize = 8192;
/// A title or status shown in the inspector header.
const MAX_DISPLAY_FIELD_CHARS: usize = 160;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkSpan {
    pub range: Range<usize>,
    pub target: DocumentLink,
    pub(crate) image_alt: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeadingAnchor {
    pub formatted_byte: i32,
    pub source_byte: usize,
}

#[derive(Debug)]
pub struct Rendered {
    pub text: String,
    pub styles: String,
    pub focus: Option<i32>,
    pub incomplete: bool,
    pub links: Vec<LinkSpan>,
    /// The document's title: its frontmatter `title:`, else its first level-one
    /// heading. Display only; the rendered text is unchanged by it.
    pub title: Option<String>,
    /// The frontmatter `status:` word, when it is a plain scalar.
    pub status: Option<String>,
    pub(crate) outline: crate::authored_outline::Outline,
    anchors: HashMap<String, HeadingAnchor>,
}

impl Rendered {
    pub fn anchor(&self, fragment: &str) -> Option<HeadingAnchor> {
        self.anchors.get(fragment).copied()
    }
}

struct Heading {
    id: Option<String>,
    text: String,
    anchor: HeadingAnchor,
    too_long: bool,
}

impl Heading {
    fn push(&mut self, text: &str) {
        if self.id.is_none() && !self.too_long {
            if self.text.len().saturating_add(text.len()) > MAX_HEADING_BYTES {
                self.too_long = true;
            } else {
                self.text.push_str(text);
            }
        }
    }

    fn index(
        self,
        anchors: &mut HashMap<String, HeadingAnchor>,
        suffixes: &mut HashMap<String, usize>,
    ) -> bool {
        if self.too_long {
            return false;
        }
        if let Some(id) = self.id {
            anchors.entry(id).or_insert(self.anchor);
            return true;
        }
        // The reader's implicit IDs use lowercase letters and digits, hyphens
        // for whitespace, and preserve authored hyphens and underscores.
        let slug: String = self
            .text
            .trim()
            .chars()
            .flat_map(char::to_lowercase)
            .filter_map(|ch| match ch {
                ch if ch.is_whitespace() => Some('-'),
                ch if ch.is_alphanumeric() || matches!(ch, '-' | '_') => Some(ch),
                _ => None,
            })
            .collect();
        if slug.is_empty() {
            return true;
        }
        if slug.len() > MAX_ANCHOR_BYTES {
            return false;
        }
        let mut id = slug.clone();
        if anchors.contains_key(&id) {
            let suffix = suffixes.entry(slug.clone()).or_insert(1);
            loop {
                id = format!("{slug}-{suffix}");
                *suffix += 1;
                if id.len() > MAX_ANCHOR_BYTES {
                    return false;
                }
                if !anchors.contains_key(&id) {
                    break;
                }
            }
        }
        anchors.insert(id, self.anchor);
        true
    }
}

enum Destination {
    Link {
        raw: String,
        target: Option<DocumentLink>,
        start: usize,
    },
    Image {
        raw: String,
        start: usize,
        target: Result<DocumentLink, document_links::LinkError>,
    },
}

struct List {
    next: Option<u64>,
    indent: usize,
    marker_width: usize,
}

fn list_text_indent(lists: &[List]) -> usize {
    lists
        .last()
        .map_or(0, |list| (list.indent + list.marker_width).min(32))
}

fn indent_list(out: &mut Rendered, columns: usize) {
    if columns != 0 {
        append(out, &" ".repeat(columns), 'C');
    }
}

/// A code block's list indent is part of the block's surface: styled as the
/// block, so the fill has no gap at the left, and on every line of the block.
fn indent_code(out: &mut Rendered, columns: usize) {
    if columns != 0 {
        append(out, &" ".repeat(columns), 'P');
    }
}

/// The text of a code block as the display shows it: each line under the list
/// indent (`first`: the first line too), and an empty line holding one space. The
/// display fills a line's background only up to its last character, so a truly
/// empty line would be a gap in the block's surface.
fn code_text(leaf: &str, indent: usize, first: bool) -> String {
    let mut shown = String::with_capacity(leaf.len() + leaf.len() / 8);
    for (index, line) in leaf.split_inclusive('\n').enumerate() {
        if index > 0 || first {
            shown.extend(std::iter::repeat_n(' ', indent));
        }
        shown.push_str(if line == "\n" { " \n" } else { line });
    }
    shown
}

/// Where byte `boundary` of `leaf` falls in `code_text(leaf, indent, first)`; a
/// boundary at the start of a line falls after that line's indent.
fn code_offset(leaf: &str, boundary: usize, indent: usize, first: bool) -> usize {
    let before = &leaf[..boundary];
    let at_line_start = before.is_empty() && first || before.ends_with('\n');
    code_text(before, indent, first).len() + if at_line_start && boundary < leaf.len() { indent } else { 0 }
}

fn append(out: &mut Rendered, text: &str, style: char) -> bool {
    let safe = if text.contains('\0') {
        Cow::Owned(text.replace('\0', "�"))
    } else {
        Cow::Borrowed(text)
    };
    if out.text.len().saturating_add(safe.len()) > MAX_RENDER_BYTES {
        out.incomplete = true;
        return false;
    }
    out.text.push_str(&safe);
    out.styles.extend(std::iter::repeat_n(style, safe.len()));
    true
}
fn newline(out: &mut Rendered, count: usize) {
    if out.text.is_empty() {
        return;
    }
    let existing = out
        .text
        .bytes()
        .rev()
        .take(count)
        .take_while(|b| *b == b'\n')
        .count();
    if existing < count {
        let _ = append(out, &"\n".repeat(count - existing), 'A');
    }
}

pub fn render(
    source: &str,
    target: Option<usize>,
    cancel: &AtomicBool,
) -> Result<Rendered, &'static str> {
    render_with_path(source, target, None, None, None, false, cancel)
}

pub fn render_document(
    source: &str,
    target: Option<usize>,
    current: &Path,
    cancel: &AtomicBool,
) -> Result<Rendered, &'static str> {
    render_with_path(source, target, Some(current), None, None, false, cancel)
}

/// Compute the native table budget from the minimum text widget width. FLTK's
/// text area uses three pixels on each side, before adding a vertical scroll
/// bar. Reserve six more pixels for rounding and glyph overhang.
pub(crate) fn reader_table_columns(widget_width: i32, scrollbar: i32, glyph_width: f64) -> usize {
    if !glyph_width.is_finite() || glyph_width <= 0.0 {
        return 0;
    }
    let pixels = widget_width
        .saturating_sub(scrollbar.max(0))
        .saturating_sub(12)
        .max(0);
    (f64::from(pixels) / glyph_width).floor() as usize
}

pub(crate) fn render_native(
    source: &str,
    target: Option<usize>,
    current: Option<&Path>,
    columns: usize,
    cancel: &AtomicBool,
) -> Result<Rendered, &'static str> {
    render_native_with(source, target, current, columns, installed_table_metrics(), false, cancel)
}

/// `render_native` for the document inspector, whose header already shows the
/// title: a leading level-one heading that is the document's title is left out
/// of the formatted text (its anchor stays, at the start of the text).
pub(crate) fn render_native_untitled(
    source: &str,
    target: Option<usize>,
    current: Option<&Path>,
    columns: usize,
    cancel: &AtomicBool,
) -> Result<Rendered, &'static str> {
    render_native_with(source, target, current, columns, installed_table_metrics(), true, cancel)
}

fn render_native_with(
    source: &str,
    target: Option<usize>,
    current: Option<&Path>,
    columns: usize,
    metrics: Option<Arc<TableMetrics>>,
    skip_title: bool,
    cancel: &AtomicBool,
) -> Result<Rendered, &'static str> {
    render_with_path(source, target, current, Some(columns), metrics, skip_title, cancel)
}

fn render_with_path(
    source: &str,
    target: Option<usize>,
    current: Option<&Path>,
    native_columns: Option<usize>,
    metrics: Option<Arc<TableMetrics>>,
    skip_title: bool,
    cancel: &AtomicBool,
) -> Result<Rendered, &'static str> {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_MATH
        | Options::ENABLE_HEADING_ATTRIBUTES
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    let mut out = Rendered {
        text: String::new(),
        styles: String::new(),
        focus: None,
        incomplete: false,
        links: Vec::new(),
        title: None,
        status: None,
        outline: crate::authored_outline::Outline::default(),
        anchors: HashMap::new(),
    };
    // Leading YAML frontmatter is not drawn in the formatted view (the Source
    // view keeps it); only its `title:` and `status:` scalars reach the header.
    let mut in_metadata = false;
    let mut metadata = String::new();
    let mut h1_title: Option<String> = None;
    let mut first_h1: Option<String> = None;
    // The leading title heading, when it may be left out (see `skip_title`):
    // how many links the text had before it.
    let mut leading_h1: Option<usize> = None;
    // Where the last heading ended: a paragraph that follows it directly takes no
    // blank line between them.
    let mut heading_end = usize::MAX;
    let mut stack = vec!['A'];
    let mut destinations = Vec::new();
    let mut heading: Option<Heading> = None;
    let mut suffixes = HashMap::new();
    let mut navigation_incomplete = false;
    let mut lists: Vec<List> = Vec::new();
    let mut table = None;
    let mut table_cells = 0usize;
    let mut outline = outline::Builder::default();
    for (event, range) in Parser::new_ext(source, options).into_offset_iter() {
        if cancel.load(Ordering::Acquire) {
            return Err("Rendering cancelled");
        }
        if out.focus.is_none() {
            if let Some(target) = target {
                let leaf = match &event {
                    Event::Text(text)
                    | Event::Code(text)
                    | Event::Html(text)
                    | Event::InlineHtml(text) => Some(text.as_ref()),
                    _ => None,
                };
                if let Some(leaf) = leaf {
                    if range.end > target {
                        let relative = if in_metadata {
                            0
                        } else if target >= range.start && source.get(range.clone()) == Some(leaf)
                        {
                                let boundary = leaf.floor_char_boundary(target - range.start);
                                let nuls = leaf[..boundary].bytes().filter(|byte| *byte == 0).count();
                                let shown = if matches!(event, Event::Text(_))
                                    && stack.last() == Some(&'P')
                                {
                                    code_offset(
                                        leaf,
                                        boundary,
                                        list_text_indent(&lists),
                                        out.text.ends_with('\n'),
                                    )
                                } else {
                                    boundary
                                };
                                shown + 2 * nuls
                            } else {
                                0
                            };
                        out.focus = Some(
                            out.text
                                .len()
                                .saturating_add(relative)
                                .min(i32::MAX as usize) as i32,
                        );
                    }
                }
            }
        }
        if native_columns.is_some() && current.is_some() {
            outline.observe(&mut out.outline, &event, range.start);
        }
        let style = *stack.last().unwrap_or(&'A');
        match event {
            Event::Start(tag) => match tag {
                Tag::Heading { id, level, .. } => {
                    newline(&mut out, 2);
                    if level == HeadingLevel::H1 && first_h1.is_none() {
                        h1_title = Some(String::new());
                        if skip_title && out.text.is_empty() {
                            leading_h1 = Some(out.links.len());
                        }
                    }
                    if current.is_some() {
                        if out.anchors.len() == MAX_ANCHORS
                            || id.as_ref().is_some_and(|id| id.len() > MAX_ANCHOR_BYTES)
                        {
                            navigation_incomplete = true;
                        } else {
                            heading = Some(Heading {
                                id: id.map(|id| id.into_string()),
                                text: String::new(),
                                anchor: HeadingAnchor {
                                    formatted_byte: out.text.len() as i32,
                                    source_byte: range.start,
                                },
                                too_long: false,
                            });
                        }
                    }
                    // H1 is the title size, H2 the section size, deeper levels a
                    // smaller bold; see `reader_surface` for the style table.
                    stack.push(match level {
                        HeadingLevel::H1 => 'L',
                        HeadingLevel::H2 => 'B',
                        _ => 'M',
                    });
                }
                Tag::Paragraph => {
                    if lists.is_empty() {
                        let blank = if out.text.len() == heading_end { 1 } else { 2 };
                        newline(&mut out, blank);
                    } else if out.text.ends_with('\n') {
                        indent_list(&mut out, list_text_indent(&lists));
                    }
                }
                Tag::CodeBlock(kind) => {
                    newline(&mut out, 2);
                    // The block's own surface says it is code; only a language the
                    // fence names is kept, as a quiet line above it.
                    if let pulldown_cmark::CodeBlockKind::Fenced(info) = kind {
                        if !info.is_empty() {
                            indent_list(&mut out, list_text_indent(&lists));
                            append(&mut out, &format!("{info}\n"), 'D');
                        }
                    }
                    indent_code(&mut out, list_text_indent(&lists));
                    stack.push('P');
                }
                Tag::BlockQuote(_) => {
                    newline(&mut out, 2);
                    append(&mut out, "│ ", 'D');
                    stack.push('D');
                }
                Tag::List(start) => {
                    lists.push(List {
                        next: start,
                        indent: list_text_indent(&lists),
                        marker_width: 0,
                    });
                    newline(&mut out, 1);
                }
                Tag::Item => {
                    newline(&mut out, 1);
                    if let Some(list) = lists.last_mut() {
                        indent_list(&mut out, list.indent);
                        let marker = if let Some(next) = &mut list.next {
                            let number = *next;
                            *next = next.saturating_add(1);
                            format!("{number}. ")
                        } else {
                            "• ".to_owned()
                        };
                        list.marker_width = marker.chars().count();
                        append(&mut out, &marker, 'A');
                    }
                }
                Tag::Table(alignment) => {
                    newline(&mut out, 2);
                    if native_columns != Some(0) {
                        table = table::Table::new(out.text.len(), alignment);
                    }
                }
                Tag::TableHead | Tag::TableRow => {
                    newline(&mut out, 1);
                    table_cells = 0;
                }
                Tag::TableCell => {
                    if table_cells > 0 {
                        append(&mut out, "  |  ", 'D');
                    }
                    table_cells += 1;
                    if let Some(table) = &mut table {
                        table.start_cell(out.text.len());
                    }
                }
                Tag::Strong => stack.push('E'),
                Tag::Emphasis => stack.push('F'),
                Tag::Strikethrough => {
                    append(&mut out, "~~", 'D');
                }
                Tag::Link { dest_url, .. } => {
                    let mut target = current
                        .filter(|_| destinations.is_empty())
                        .and_then(|path| document_links::resolve(path, &dest_url).ok());
                    if target.is_some() && out.links.len() >= MAX_LINKS {
                        navigation_incomplete = true;
                        target = None;
                    }
                    stack.push(if target.is_some() { 'G' } else { 'A' });
                    destinations.push(Destination::Link {
                        raw: dest_url.into_string(),
                        target,
                        start: out.text.len(),
                    });
                }
                Tag::Image { dest_url, .. } => {
                    let target = current
                        .ok_or(document_links::LinkError::InvalidCurrentDocument)
                        .and_then(|path| document_links::resolve_image(path, &dest_url));
                    let start = out.text.len();
                    append(&mut out, "[Image: ", if target.is_ok() { 'G' } else { 'D' });
                    destinations.push(Destination::Image {
                        raw: dest_url.into_string(),
                        start,
                        target,
                    });
                }
                Tag::MetadataBlock(_) => {
                    in_metadata = true;
                    metadata.clear();
                }
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Heading(_) => {
                    stack.pop();
                    if let Some(text) = h1_title.take() {
                        first_h1 = Some(clean_display_field(&text));
                    }
                    if let Some(heading) = heading.take() {
                        navigation_incomplete |= !heading.index(&mut out.anchors, &mut suffixes);
                    }
                    newline(&mut out, 1);
                    if let Some(links) = leading_h1.take() {
                        let shown = first_h1.as_deref().filter(|title| !title.is_empty());
                        if shown.is_some() && (out.title.is_none() || out.title.as_deref() == shown) {
                            out.text.clear();
                            out.styles.clear();
                            out.links.truncate(links);
                            out.focus = out.focus.filter(|focus| *focus <= 0);
                        }
                    }
                    heading_end = out.text.len();
                }
                TagEnd::MetadataBlock(_) => {
                    in_metadata = false;
                    let (title, status) = metadata_fields(&metadata);
                    out.title = title;
                    out.status = status;
                }
                TagEnd::CodeBlock | TagEnd::BlockQuote(_) | TagEnd::Strong | TagEnd::Emphasis => {
                    if stack.len() > 1 {
                        stack.pop();
                    }
                    newline(
                        &mut out,
                        if matches!(tag, TagEnd::Strong | TagEnd::Emphasis) {
                            0
                        } else {
                            1
                        },
                    );
                }
                TagEnd::Link => {
                    if stack.len() > 1 {
                        stack.pop();
                    }
                    if let Some(Destination::Link { raw, target, start }) = destinations.pop() {
                        let end = out.text.len();
                        if let Some(target) =
                            target.filter(|_| start < end && out.links.len() < MAX_LINKS)
                        {
                            out.links.push(LinkSpan {
                                range: start..end,
                                target,
                                image_alt: None,
                            });
                        }
                        if !raw.is_empty() {
                            append(&mut out, &format!(" ({raw})"), 'D');
                        }
                    }
                }
                TagEnd::Strikethrough => {
                    append(&mut out, "~~", 'D');
                }
                TagEnd::Image => {
                    if let Some(Destination::Image { raw, start, target }) = destinations.pop() {
                        match target {
                            Ok(target) if out.links.len() < MAX_LINKS => {
                                let alt = out
                                    .text
                                    .get(start + "[Image: ".len()..)
                                    .unwrap_or("")
                                    .trim()
                                    .chars()
                                    .take(256)
                                    .collect();
                                append(&mut out, "]", 'G');
                                out.links.push(LinkSpan {
                                    range: start..out.text.len(),
                                    target,
                                    image_alt: Some(alt),
                                });
                                append(&mut out, &format!(" ({raw})"), 'D');
                            }
                            Ok(_) => {
                                navigation_incomplete = true;
                                append(&mut out, &format!("] ({raw}; image not rendered)"), 'D');
                            }
                            Err(reason) => {
                                append(
                                    &mut out,
                                    &format!("] ({raw}; image not rendered: {reason})"),
                                    'D',
                                );
                            }
                        }
                    }
                }
                TagEnd::List(_) => {
                    lists.pop();
                    newline(&mut out, 1);
                }
                TagEnd::TableCell => {
                    if let Some(table) = &mut table {
                        table.finish_cell(out.text.len());
                    }
                }
                TagEnd::TableHead | TagEnd::TableRow => {
                    if table.as_mut().is_some_and(|table| !table.finish_row()) {
                        table = None;
                    }
                    newline(&mut out, 1);
                }
                TagEnd::Table => {
                    if let Some(table) = table.take() {
                        table.align(&mut out, native_columns, metrics.as_deref(), cancel)?;
                    }
                    newline(&mut out, 2);
                }
                TagEnd::Item => newline(&mut out, 1),
                TagEnd::Paragraph => newline(&mut out, 2),
                _ => {}
            },
            Event::Text(text) => {
                if in_metadata {
                    if metadata.len() < MAX_METADATA_BYTES {
                        metadata.push_str(&text);
                    }
                    continue;
                }
                if let Some(heading) = &mut heading {
                    heading.push(&text);
                }
                if let Some(title) = &mut h1_title {
                    title.push_str(&text);
                }
                // A bold run that opens a block and ends in a colon is a field
                // label ("Related decision:"): a smaller muted bold.
                let style = if style == 'E' && text.trim_end().ends_with(':') && at_block_start(&out.text)
                {
                    'N'
                } else {
                    style
                };
                if style == 'P' {
                    let first = out.text.ends_with('\n');
                    let shown = code_text(&text, list_text_indent(&lists), first);
                    append(&mut out, &shown, style);
                } else {
                    append(&mut out, &text, style);
                }
            }
            Event::Html(text) | Event::InlineHtml(text) => {
                append(&mut out, &text, style);
            }
            Event::Code(text) => {
                if let Some(heading) = &mut heading {
                    heading.push(&text);
                }
                if let Some(title) = &mut h1_title {
                    title.push_str(&text);
                }
                // Inline code and identifiers read as the reference's green
                // monospace; a code block keeps the plain text colour.
                append(&mut out, &text, if stack.len() > 1 && style == 'P' { 'P' } else { 'J' });
            }
            Event::InlineMath(text) => {
                if let Some(heading) = &mut heading {
                    heading.push(&text);
                }
                append(&mut out, &format!("${text}$"), 'C');
            }
            Event::DisplayMath(text) => {
                newline(&mut out, 2);
                append(&mut out, &format!("$${text}$$"), 'C');
                newline(&mut out, 2);
            }
            Event::FootnoteReference(text) => {
                append(&mut out, &format!("[^{text}]"), 'D');
            }
            Event::SoftBreak => {
                if let Some(heading) = &mut heading {
                    heading.push(" ");
                }
                append(&mut out, " ", style);
            }
            Event::HardBreak => {
                if let Some(heading) = &mut heading {
                    heading.push(" ");
                }
                append(&mut out, "\n", style);
                indent_list(&mut out, list_text_indent(&lists));
            }
            Event::Rule => {
                newline(&mut out, 2);
                append(&mut out, "────────────", 'D');
                newline(&mut out, 2);
            }
            Event::TaskListMarker(checked) => {
                append(&mut out, if checked { "[x] " } else { "[ ] " }, 'C');
                if let Some(list) = lists.last_mut() {
                    list.marker_width += 4;
                }
            }
        }
        if out.incomplete {
            break;
        }
    }
    if out.incomplete {
        append(
            &mut out,
            "\n\n[Formatted view limited; open source for complete content.]",
            'D',
        );
    }
    out.incomplete |= navigation_incomplete;
    if out.title.is_none() {
        out.title = first_h1.filter(|title| !title.is_empty());
    }
    debug_assert_eq!(out.text.len(), out.styles.len());
    Ok(out)
}

/// Whether the next character starts a block: the start of the text, a line start
/// (after any list indent) or just after a bullet.
fn at_block_start(text: &str) -> bool {
    let trimmed = text.trim_end_matches(' ');
    trimmed.is_empty() || trimmed.ends_with('\n') || trimmed.ends_with('•')
}

/// A header field: control characters out, bounded, no leading or trailing space.
fn clean_display_field(value: &str) -> String {
    value
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .take(MAX_DISPLAY_FIELD_CHARS)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// The `title:` and `status:` scalars of leading YAML metadata. Only top-level
/// plain or quoted single-line values are read; anything structured (a block
/// scalar, a flow collection, an anchor) is left to the Source view, and the first
/// occurrence of a key wins. This is display text, never interpreted further.
fn metadata_fields(metadata: &str) -> (Option<String>, Option<String>) {
    let (mut title, mut status) = (None, None);
    for line in metadata.lines() {
        if line.starts_with(char::is_whitespace) || line.trim_start().starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let slot = match key.trim() {
            "title" => &mut title,
            "status" => &mut status,
            _ => continue,
        };
        if slot.is_some() {
            continue;
        }
        let value = value.trim();
        let value = match value.as_bytes() {
            [b'"', .., b'"'] | [b'\'', .., b'\''] if value.len() >= 2 => &value[1..value.len() - 1],
            _ => value,
        };
        if value.is_empty() || value.starts_with(['&', '*', '{', '[', '|', '>', '!', '%', '@', '`']) {
            continue;
        }
        let value = clean_display_field(value);
        if !value.is_empty() {
            *slot = Some(value);
        }
    }
    (title, status)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focuses_later_text_and_keeps_strikethrough_visible() {
        let source = "# Heading\n\nfirst line\nTARGET-34 second line with ~~obsolete~~ text\n";
        let target = source.find("TARGET-34").unwrap();
        let rendered = render(source, Some(target), &AtomicBool::new(false)).unwrap();
        assert!(rendered.text[rendered.focus.unwrap() as usize..].starts_with("TARGET-34"));
        assert!(rendered.text.contains("~~obsolete~~"));
    }
    #[test]
    fn renders_readable_blocks_and_preserves_safe_source_references() {
        let source = "---\nstatus: draft\n---\n\n# SPEC-01: Résumé\n\nA **contract** and `code`.\n\n- first\n- second\n\n| key | value |\n| --- | --- |\n| A | B |\n\n```mermaid\ngraph A-->B\n```\n\n[related](../decision.md) ![diagram](https://example.invalid/a.png)";
        let target = source.find("# SPEC-01").unwrap();
        let rendered = render(source, Some(target), &AtomicBool::new(false)).unwrap();
        assert_eq!(rendered.text.len(), rendered.styles.len());
        // Leading metadata is not drawn in the formatted view; its status and the
        // heading reach the header instead.
        assert!(!rendered.text.contains("FRONTMATTER") && !rendered.text.contains("status: draft"));
        assert_eq!(rendered.status.as_deref(), Some("draft"));
        assert_eq!(rendered.title.as_deref(), Some("SPEC-01: Résumé"));
        for expected in [
            "SPEC-01: Résumé",
            "contract",
            "code",
            "• first",
            "key  |  value",
            "mermaid\ngraph A-->B",
            "graph A-->B",
            "../decision.md",
            "image not rendered",
        ] {
            assert!(rendered.text.contains(expected), "missing {expected}");
        }
        assert!(rendered.text[rendered.focus.unwrap() as usize..].contains("SPEC-01"));
        assert!(!rendered.incomplete);
    }

    fn rendered(source: &str) -> Rendered {
        render(source, None, &AtomicBool::new(false)).unwrap()
    }

    /// The style letters of `needle` as drawn in `r`.
    fn styles_of<'a>(r: &'a Rendered, needle: &str) -> &'a str {
        let at = r.text.find(needle).unwrap_or_else(|| panic!("{needle} not drawn"));
        &r.styles[at..at + needle.len()]
    }

    #[test]
    fn frontmatter_is_hidden_and_its_title_and_status_reach_the_header() {
        let r = rendered(
            "---\nid: SPEC-0012\ntitle: \"Account settings\"\nstatus: active\n---\n# SPEC-0012: Account settings\n\nBody.\n",
        );
        assert!(!r.text.contains("id: SPEC-0012") && !r.text.contains("FRONTMATTER"));
        // The frontmatter title wins over the heading; status is the plain word.
        assert_eq!(r.title.as_deref(), Some("Account settings"));
        assert_eq!(r.status.as_deref(), Some("active"));
        assert!(r.text.contains("SPEC-0012: Account settings"));
    }

    #[test]
    fn without_a_frontmatter_title_the_first_level_one_heading_is_the_title() {
        let r = rendered("---\nstatus: accepted\n---\n# ADR-0024: Cursor ownership\n\n# A second one\n");
        assert_eq!(r.title.as_deref(), Some("ADR-0024: Cursor ownership"));
        assert_eq!(r.status.as_deref(), Some("accepted"));
        let plain = rendered("Just a paragraph.\n");
        assert_eq!((plain.title, plain.status), (None, None));
    }

    #[test]
    fn only_plain_scalars_are_read_from_metadata() {
        // A block scalar, a flow collection, an alias and an indented key are left
        // to the Source view; the first occurrence of a key wins; control
        // characters are blanked.
        let r = rendered("---\ntitle: >\n  folded\nstatus: [a, b]\n  title: nested\n---\nText\n");
        assert_eq!((r.title.clone(), r.status.clone()), (None, None));
        let r = rendered("---\ntitle: First\ntitle: Second\nstatus: 'in\tprogress'\n---\nText\n");
        assert_eq!(r.title.as_deref(), Some("First"));
        assert_eq!(r.status.as_deref(), Some("in progress"));
        let long = format!("---\ntitle: {}\n---\nText\n", "x".repeat(500));
        assert_eq!(rendered(&long).title.unwrap().chars().count(), MAX_DISPLAY_FIELD_CHARS);
    }

    #[test]
    fn metadata_does_not_move_the_focus_or_swallow_the_body() {
        let source = "---\nstatus: active\n---\n# Heading\n\nTARGET text\n";
        let target = source.find("TARGET").unwrap();
        let r = render(source, Some(target), &AtomicBool::new(false)).unwrap();
        assert!(r.text[r.focus.unwrap() as usize..].starts_with("TARGET"));
    }

    #[test]
    fn heading_levels_have_their_own_styles() {
        let r = rendered("# Title\n\n## Section\n\n### Minor\n\nbody text\n");
        assert_eq!(styles_of(&r, "Title"), "LLLLL");
        assert_eq!(styles_of(&r, "Section"), "BBBBBBB");
        assert_eq!(styles_of(&r, "Minor"), "MMMMM");
        assert_eq!(styles_of(&r, "body text"), "AAAAAAAAA");
    }

    #[test]
    fn a_bold_run_ending_in_a_colon_that_opens_a_block_is_a_field_label() {
        let r = rendered("**Related decision:** [ADR-0024](../d.md)\n\nSome **bold** word and **tail:** here\n");
        assert_eq!(styles_of(&r, "Related decision:"), "NNNNNNNNNNNNNNNNN");
        // Mid-sentence bold stays ordinary bold, colon or not.
        assert_eq!(styles_of(&r, "bold"), "EEEE");
        assert_eq!(styles_of(&r, "tail:"), "EEEEE");
    }

    #[test]
    fn list_markers_use_the_body_face_not_the_code_face() {
        let r = rendered("- first\n- second\n\n1. one\n2. two\n");
        // The bullet is three bytes, plus the space.
        assert_eq!(styles_of(&r, "\u{2022} "), "AAAA");
        assert_eq!(styles_of(&r, "1. "), "AAA");
    }

    #[test]
    fn preserves_ordered_list_starts_and_nested_list_counters() {
        let source = "7. seven\n8. eight\n   - nested bullet\n   - another bullet\n9. nine\n\n   3. inner three\n   4. inner four\n\nAfter the list.\n\n5. restarted\n6. continued\n";
        let rendered = render(source, None, &AtomicBool::new(false)).unwrap();
        let markers = [
            "7. seven",
            "8. eight",
            "  • nested bullet",
            "  • another bullet",
            "9. nine",
            "  3. inner three",
            "  4. inner four",
            "5. restarted",
            "6. continued",
        ];
        let mut previous = 0;
        for marker in markers {
            let offset = rendered.text[previous..].find(marker).unwrap_or_else(|| {
                panic!(
                    "missing or out-of-order marker {marker:?}: {:?}",
                    rendered.text
                )
            });
            previous += offset + marker.len();
        }
        assert_eq!(rendered.text.len(), rendered.styles.len());
        assert!(!rendered.incomplete);
    }

    #[test]
    fn aligns_table_cells_by_display_width_and_preserves_links_focus_and_anchors() {
        use unicode_width::UnicodeWidthStr;

        let source = "# Before\n\n[early](early.md)\n\n| Item | Count | Center |\n| :--- | ---: | :---: |\n| 界 | 7 | é |\n| [label](local.md) | 42 | `xy` |\n\n# After\n\n[later](later.md)";
        let target = source.find("é |").unwrap();
        let rendered = render_document(
            source,
            Some(target),
            Path::new("index.md"),
            &AtomicBool::new(false),
        )
        .unwrap();
        let rows: Vec<_> = rendered
            .text
            .lines()
            .filter(|line| line.contains('|'))
            .collect();
        assert_eq!(rows.len(), 3);
        let separators = |row: &str| {
            row.match_indices('|')
                .map(|(index, _)| row[..index].width())
                .collect::<Vec<_>>()
        };
        assert_eq!(separators(rows[0]), separators(rows[1]));
        assert_eq!(separators(rows[0]), separators(rows[2]));
        assert!(rendered
            .text
            .lines()
            .any(|line| line.contains('-') && line.matches('+').count() == 2));
        assert!(rows[1].split('|').nth(1).unwrap().ends_with("7  "));
        assert!(rows[1].split('|').nth(2).unwrap().starts_with("    é"));
        assert!(rendered.text[rendered.focus.unwrap() as usize..].starts_with('é'));
        let ranges = rendered
            .links
            .iter()
            .map(|link| &rendered.text[link.range.clone()])
            .collect::<Vec<_>>();
        assert_eq!(ranges, ["early", "label", "later"]);
        assert_eq!(&rendered.styles[rendered.links[1].range.clone()], "JJJJJ");
        let anchor = rendered.anchor("after").unwrap();
        assert!(source[anchor.source_byte..].starts_with("# After"));
        assert!(rendered.text[anchor.formatted_byte as usize..].starts_with("After"));
        assert_eq!(rendered.text.len(), rendered.styles.len());
    }

    #[test]
    fn wide_or_long_tables_fall_back_without_losing_cell_text() {
        let wide = format!(
            "| Column | Note |\n| --- | --- |\n| {} | Wide last cell |",
            "界".repeat(75)
        );
        let long = format!(
            "| Column | Note |\n| --- | --- |\n{}| Last row | Last cell |",
            "| row | cell |\n".repeat(256)
        );
        for (source, marker) in [(wide, "Wide last cell"), (long, "Last row  |  Last cell")] {
            let rendered = render(&source, None, &AtomicBool::new(false)).unwrap();
            assert!(rendered.text.contains(marker));
            assert!(!rendered.text.lines().any(|line| line.contains("--+--")));
            assert_eq!(rendered.text.len(), rendered.styles.len());
            assert!(!rendered.incomplete);
        }
    }

    #[test]
    fn measured_tables_align_in_pixels_without_ascii_rules_and_keep_offsets() {
        let metrics = Arc::new(TableMetrics::new([[7.0; 95], [8.0; 95], [7.0; 95]], 8.0).unwrap());
        let source = "# Top\n\n| Field | Value |\n| :-- | --: |\n| a | [one](x.md) |\n| longer name | 7 |\n\n# After";
        let target = source.find("one").unwrap();
        let path = Path::new("index.md");
        let rendered = render_native_with(
            source,
            Some(target),
            Some(path),
            80,
            Some(metrics.clone()),
            false,
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(!rendered.text.contains("--+--") && !rendered.text.contains("---"));
        assert!(!rendered.text.contains('|'));
        assert_eq!(rendered.text.len(), rendered.styles.len());
        let lines: Vec<_> = rendered.text.lines().collect();
        let first = rendered.text.find("Field").unwrap();
        assert_eq!(&rendered.styles[first..first + 5], "QQQQQ");
        let body = rendered.text.find("a  ").unwrap();
        assert!(rendered.styles[body..].starts_with('R'));
        // Columns start at the same pixel in every row: equal width faces make
        // the value column's start the same character offset.
        let value = |line: &str, needle: &str| line.find(needle).unwrap();
        let header = lines.iter().find(|line| line.starts_with("Field")).unwrap();
        let wide = lines.iter().find(|line| line.starts_with("longer name")).unwrap();
        assert_eq!(
            value(header, "Value") + "Value".len(),
            wide.len(),
            "right-aligned values end together"
        );
        assert_eq!(&rendered.text[rendered.links[0].range.clone()], "one");
        assert_eq!(&rendered.styles[rendered.links[0].range.clone()], "GGG");
        assert!(rendered.text[rendered.focus.unwrap() as usize..].starts_with("one"));
        let anchor = rendered.anchor("after").unwrap();
        assert!(rendered.text[anchor.formatted_byte as usize..].starts_with("After"));
        // Too wide for the budget: the flat fallback, no table styles.
        let narrow = render_native_with(
            source,
            None,
            Some(path),
            10,
            Some(metrics),
            false,
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(!narrow.styles.contains('Q') && narrow.text.contains("Field  |  Value"));
    }

    #[test]
    fn native_table_budget_falls_back_before_rules_or_rows_would_wrap() {
        let standard = reader_table_columns(420, 16, 8.4);
        let compact = reader_table_columns(320, 16, 8.4);
        assert_eq!(standard, 46);
        assert_eq!(reader_table_columns(445 - 16, 16, 8.4), 47);
        assert_eq!(compact, 34);
        assert_eq!(reader_table_columns(0, 16, 8.4), 0);
        assert_eq!(reader_table_columns(420, 16, f64::NAN), 0);
        let source = format!(
            "Paragraph content\n\n| Record | Count |\n| --- | ---: |\n| {} | [one](a.md) |\n\n# Later",
            "x".repeat(27)
        );
        let target = source.find("one").unwrap();
        let cancel = AtomicBool::new(false);
        let path = Path::new("index.md");
        for (columns, aligned) in [(0, false), (compact, false), (standard, true)] {
            let rendered =
                render_native_with(&source, Some(target), Some(path), columns, None, false, &cancel)
                    .unwrap();
            let rule = rendered.text.lines().find(|line| line.contains("--+--"));
            assert_eq!(rule.is_some(), aligned);
            if let Some(rule) = rule {
                assert!(rule.len() <= columns);
                assert!(rendered
                    .text
                    .lines()
                    .filter(|line| line.contains('|'))
                    .all(|line| line.len() <= columns));
            }
            assert!(rendered.text.starts_with("Paragraph content\n\n"));
            assert!(rendered.text[rendered.focus.unwrap() as usize..].starts_with("one"));
            assert_eq!(&rendered.text[rendered.links[0].range.clone()], "one");
            let anchor = rendered.anchor("later").unwrap();
            assert!(rendered.text[anchor.formatted_byte as usize..].starts_with("Later"));
        }

        let rendered = render_native_with(
            "| wide | cell |\n| --- | --- |\n| 界 | text |",
            None,
            Some(path),
            standard,
            None,
            false,
            &cancel,
        )
        .unwrap();
        assert!(rendered.text.contains("界  |  text"));
        assert!(!rendered.text.contains("--+--"));
    }

    #[test]
    fn list_continuations_align_and_code_block_bytes_are_preserved() {
        let source = "10. first  \n    wrapped hard break\n\n    loose paragraph\n\n    - [x] nested task  \n      nested continuation\n\nEnd.\n\n```\n\tindent\n\n    two spaces stay\n```\n";
        let rendered = render(source, None, &AtomicBool::new(false)).unwrap();
        for expected in [
            "10. first\n    wrapped hard break",
            "\n\n    loose paragraph",
            "    • [x] nested task\n          nested continuation",
            "\tindent\n \n    two spaces stay\n",
        ] {
            assert!(
                rendered.text.contains(expected),
                "missing {expected:?} in {:?}",
                rendered.text
            );
        }
        assert_eq!(rendered.text.len(), rendered.styles.len());
    }

    #[test]
    fn indexes_local_link_labels_by_formatted_utf8_byte_range() {
        let source = "É [Résumé **code**](../other.md#résumé) [here](#heading) \
                      [external](https://example.invalid/a.md) [absolute](/a.md) \
                      [encoded](%2e%2e/a.md) ![image](other.md)\n\n[reference][ref]\n\n\
                      [ref]: local.md";
        let document = Path::new("docs/specs/current.md");
        let rendered = render_document(source, None, document, &AtomicBool::new(false)).unwrap();
        let links = rendered
            .links
            .iter()
            .map(|link| {
                (
                    &rendered.text[link.range.clone()],
                    // Windows joins with a backslash; the target is the same path.
                    link.target.path.to_str().unwrap().replace('\\', "/"),
                    link.target.fragment.as_deref(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            links,
            [
                ("Résumé code", "docs/other.md".to_owned(), Some("résumé")),
                ("here", "docs/specs/current.md".to_owned(), Some("heading")),
                ("reference", "docs/specs/local.md".to_owned(), None),
            ]
        );
        assert_eq!(
            &rendered.styles[rendered.links[0].range.clone()],
            "GGGGGGGGGEEEE"
        );
        assert!(rendered.text.contains(" (../other.md#résumé)"));
        assert!(rendered.text.contains("image not rendered"));
    }

    #[test]
    fn indexes_heading_offsets_and_resolves_generated_and_explicit_ids() {
        let source = "É first\n\n# Résumé [Contract](local.md) `V2`\n\n\
                      # Résumé Contract V2\n\n# A heading {#Custom-ID}\n\n\
                      Setext heading\n--------------\n\n```\n# Decoy heading\n```";
        let rendered = render_document(
            source,
            None,
            Path::new("current.md"),
            &AtomicBool::new(false),
        )
        .unwrap();
        for (id, heading, formatted) in [
            (
                "résumé-contract-v2",
                "# Résumé [Contract]",
                "Résumé Contract",
            ),
            (
                "résumé-contract-v2-1",
                "# Résumé Contract V2",
                "Résumé Contract V2",
            ),
            ("Custom-ID", "# A heading", "A heading"),
            ("setext-heading", "Setext heading", "Setext heading"),
        ] {
            let anchor = rendered
                .anchor(id)
                .unwrap_or_else(|| panic!("missing {id}"));
            assert!(source[anchor.source_byte..].starts_with(heading));
            assert!(rendered.text[anchor.formatted_byte as usize..].starts_with(formatted));
        }
        assert!(rendered.anchor("decoy-heading").is_none());
        assert!(rendered.anchor("custom-id").is_none());
    }

    #[test]
    fn caps_link_and_anchor_metadata_without_truncating_the_text() {
        let source = format!(
            "{}\n\n{}\n\nEnd of document.",
            "[local](other.md) ".repeat(MAX_LINKS + 1),
            "# Repeated heading\n".repeat(MAX_ANCHORS + 1),
        );
        let rendered = render_document(
            &source,
            None,
            Path::new("current.md"),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(rendered.links.len(), MAX_LINKS);
        assert_eq!(rendered.anchors.len(), MAX_ANCHORS);
        assert!(rendered.anchor("repeated-heading-4095").is_some());
        assert!(rendered.anchor("repeated-heading-4096").is_none());
        assert!(rendered.text.contains("End of document."));
        assert!(rendered.incomplete);
    }

    /// The lines the display draws as code: the styled-`P` lines of the text.
    fn code_lines(r: &Rendered) -> Vec<String> {
        r.text
            .split_inclusive('\n')
            .scan(0, |at, line| {
                let start = *at;
                *at += line.len();
                Some((start, line))
            })
            .filter(|(start, line)| {
                line.len() > 1 && r.styles.as_bytes()[*start..*start + line.len() - 1].iter().all(|s| *s == b'P')
                    || *line == " \n" && r.styles.as_bytes()[*start] == b'P'
            })
            .map(|(_, line)| line.trim_end_matches('\n').to_owned())
            .collect()
    }

    #[test]
    fn every_flavour_of_code_block_keeps_each_line_byte_for_byte() {
        let long = format!("x = {}", "value + ".repeat(40));
        let blocks: Vec<(&str, Vec<String>)> = vec![
            ("```json", vec!["{".into(), "  \"a\": {".into(), "    \"b\": [1, 2]".into(), "  }".into(), "}".into()]),
            ("```", vec!["\tone tab".into(), "\t\ttwo tabs".into(), "  \tspaces then tab".into()]),
            ("~~~sh", vec!["if x; then".into(), "    echo \"deep\"".into(), "        echo deeper".into(), "fi".into()]),
            ("```", vec!["trailing spaces   ".into(), "    ".into(), "after".into()]),
            ("```", vec![long.clone(), "short".into()]),
            ("```", vec!["├── docs/".into(), "│   └── notes.md".into(), "        └── deep (a + b)".into()]),
        ];
        for (fence, lines) in blocks {
            let close = if fence.starts_with('~') { "~~~" } else { "```" };
            let source = format!("Intro.\n\n{fence}\n{}\n{close}\n\nOutro.\n", lines.join("\n"));
            let r = rendered(&source);
            assert_eq!(code_lines(&r), lines, "{fence}: {:?}", r.text);
            assert_eq!(r.text.len(), r.styles.len());
        }
    }

    #[test]
    fn an_empty_line_of_code_keeps_the_surface_and_trailing_spaces_stay() {
        let r = rendered("```\na\n\nb  \n```\n");
        assert_eq!(code_lines(&r), vec!["a", " ", "b  "]);
        assert!(r.text.contains("a\n \nb  \n"));
        assert!(!r.text.contains("\n\n\n"));
    }

    #[test]
    fn an_indented_code_block_keeps_its_relative_indentation() {
        let r = rendered("Intro.\n\n    four\n        eight\n    four again\n\nOutro.\n");
        assert_eq!(code_lines(&r), vec!["four", "    eight", "four again"]);
    }

    #[test]
    fn code_in_a_list_item_sits_under_the_item_on_every_line_and_keeps_its_shape() {
        let r = rendered("- item\n\n  ```sh\n  cd /srv\n      echo nested\n\n  make\n  ```\n\n1. num\n\n   ```\n   a\n     b\n   ```\n");
        assert_eq!(
            code_lines(&r),
            vec!["  cd /srv", "      echo nested", "   ", "  make", "   a", "     b"]
        );
    }

    #[test]
    fn the_focus_inside_a_code_block_lands_on_the_same_character() {
        let source = "- item\n\n  ```\n  one\n\n    target here\n  ```\n";
        let at = source.find("target").unwrap();
        let r = render(source, Some(at), &AtomicBool::new(false)).unwrap();
        let focus = r.focus.unwrap() as usize;
        assert!(r.text[focus..].starts_with("target here"), "{:?}", &r.text[focus..]);
        let plain = "```\none\n\n  target here\n```\n";
        let at = plain.find("target").unwrap();
        let r = render(plain, Some(at), &AtomicBool::new(false)).unwrap();
        assert!(r.text[r.focus.unwrap() as usize..].starts_with("target here"));
    }

    #[test]
    fn prose_is_broken_for_the_viewport_and_code_is_not_and_offsets_do_not_move() {
        let source = "A paragraph with enough words to need several lines at this width, and [a link](#here) inside.\n\n```\n        └── a very long line of code that is wider than the viewport by far (and so stays whole)\n```\n\n## here\n";
        let r = render_document(source, None, Path::new("docs/a.md"), &AtomicBool::new(false)).unwrap();
        let broken = wrap_prose(&r.text, &r.styles, 200.0, &mut |_, _| 8.0);
        assert_eq!(broken.len(), r.text.len());
        assert!(broken.lines().count() > r.text.lines().count());
        assert!(broken.contains("        └── a very long line of code that is wider than the viewport by far (and so stays whole)\n"));
        for link in &r.links {
            assert_eq!(broken[link.range.clone()].replace('\n', " "), r.text[link.range.clone()]);
        }
        for (a, b) in broken.chars().zip(r.text.chars()) {
            assert!(a == b || (a == '\n' && b == ' '));
        }
    }
}
