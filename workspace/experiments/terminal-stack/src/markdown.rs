//! Bounded Markdown-to-native-text projection for the reader experiment.
//! Raw Markdown remains available separately. The projection never opens links.
mod outline;
mod table;

use crate::document_links::{self, DocumentLink};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use std::{
    borrow::Cow,
    collections::HashMap,
    ops::Range,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

const MAX_RENDER_BYTES: usize = 8 * 1024 * 1024;
const MAX_LINKS: usize = 4096;
const MAX_ANCHORS: usize = 4096;
const MAX_HEADING_BYTES: usize = 4096;
const MAX_ANCHOR_BYTES: usize = 1024;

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
    render_with_path(source, target, None, None, cancel)
}

pub fn render_document(
    source: &str,
    target: Option<usize>,
    current: &Path,
    cancel: &AtomicBool,
) -> Result<Rendered, &'static str> {
    render_with_path(source, target, Some(current), None, cancel)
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
    render_with_path(source, target, current, Some(columns), cancel)
}

fn render_with_path(
    source: &str,
    target: Option<usize>,
    current: Option<&Path>,
    native_columns: Option<usize>,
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
        outline: crate::authored_outline::Outline::default(),
        anchors: HashMap::new(),
    };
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
                        let relative =
                            if target >= range.start && source.get(range.clone()) == Some(leaf) {
                                let boundary = leaf.floor_char_boundary(target - range.start);
                                boundary
                                    + 2 * leaf[..boundary].bytes().filter(|byte| *byte == 0).count()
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
                Tag::Heading { id, .. } => {
                    newline(&mut out, 2);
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
                    stack.push('B');
                }
                Tag::Paragraph => {
                    if lists.is_empty() {
                        newline(&mut out, 2);
                    } else if out.text.ends_with('\n') {
                        indent_list(&mut out, list_text_indent(&lists));
                    }
                }
                Tag::CodeBlock(kind) => {
                    newline(&mut out, 2);
                    indent_list(&mut out, list_text_indent(&lists));
                    let caption = match kind {
                        pulldown_cmark::CodeBlockKind::Fenced(info) if !info.is_empty() => {
                            format!("[{info} source]\n")
                        }
                        _ => "[Code block]\n".to_owned(),
                    };
                    append(&mut out, &caption, 'D');
                    stack.push('C');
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
                        append(&mut out, &marker, 'C');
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
                    newline(&mut out, 2);
                    append(&mut out, "FRONTMATTER\n", 'B');
                    stack.push('C');
                }
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Heading(_) => {
                    stack.pop();
                    if let Some(heading) = heading.take() {
                        navigation_incomplete |= !heading.index(&mut out.anchors, &mut suffixes);
                    }
                    newline(&mut out, 1);
                }
                TagEnd::CodeBlock
                | TagEnd::BlockQuote(_)
                | TagEnd::Strong
                | TagEnd::Emphasis
                | TagEnd::MetadataBlock(_) => {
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
                        table.align(&mut out, native_columns, cancel)?;
                    }
                    newline(&mut out, 2);
                }
                TagEnd::Item => newline(&mut out, 1),
                TagEnd::Paragraph => newline(&mut out, 2),
                _ => {}
            },
            Event::Text(text) => {
                if let Some(heading) = &mut heading {
                    heading.push(&text);
                }
                append(&mut out, &text, style);
            }
            Event::Html(text) | Event::InlineHtml(text) => {
                append(&mut out, &text, style);
            }
            Event::Code(text) => {
                if let Some(heading) = &mut heading {
                    heading.push(&text);
                }
                append(&mut out, &text, 'C');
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
    debug_assert_eq!(out.text.len(), out.styles.len());
    Ok(out)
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
        for expected in [
            "FRONTMATTER",
            "SPEC-01: Résumé",
            "contract",
            "code",
            "• first",
            "key  |  value",
            "[mermaid source]",
            "graph A-->B",
            "../decision.md",
            "image not rendered",
        ] {
            assert!(rendered.text.contains(expected), "missing {expected}");
        }
        assert!(rendered.text[rendered.focus.unwrap() as usize..].contains("SPEC-01"));
        assert!(!rendered.incomplete);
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
                render_native(&source, Some(target), Some(path), columns, &cancel).unwrap();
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

        let rendered = render_native(
            "| wide | cell |\n| --- | --- |\n| 界 | text |",
            None,
            Some(path),
            standard,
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
            "[Code block]\n\tindent\n\n    two spaces stay\n",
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
}
