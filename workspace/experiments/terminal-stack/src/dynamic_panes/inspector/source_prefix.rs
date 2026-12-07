use crate::plant::{CatalogEntry, Plant};
use std::{
    io,
    sync::atomic::{AtomicBool, Ordering},
};

pub(super) fn active(cancel: &AtomicBool) -> io::Result<()> {
    if cancel.load(Ordering::Acquire) {
        Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "Catalog read cancelled",
        ))
    } else {
        Ok(())
    }
}

pub(super) fn read(
    plant: &Plant,
    entry: &CatalogEntry,
    limit: usize,
    cancel: &AtomicBool,
) -> io::Result<(String, bool)> {
    let mut text = String::new();
    let mut position = 0;
    let incomplete = loop {
        active(cancel)?;
        let segment =
            plant.read_segment(&entry.path, position, Some(false), Some(entry.version))?;
        let valid = &segment.text[..segment.valid_prefix_bytes];
        let prefix_end = valid.find('\0').unwrap_or(valid.len());
        let remaining = limit - text.len();
        let end = valid.floor_char_boundary(prefix_end.min(remaining));
        text.push_str(&valid[..end]);
        if segment.lossy || end < valid.len() {
            break true;
        }
        if segment.end == segment.total {
            break false;
        }
        if text.len() == limit || segment.end <= position {
            break true;
        }
        position = segment.end;
    };
    if incomplete {
        // A cutoff can turn a partial line into an apparent Markdown row.
        text.truncate(text.rfind(['\r', '\n']).map_or(0, |end| end + 1));
    }
    Ok((text, incomplete))
}

pub(super) fn markdown_body(text: &str) -> Option<&str> {
    let source = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = source.split_inclusive(['\r', '\n']);
    fn delimiter(line: &str) -> &str {
        line.trim_end_matches(['\r', '\n', ' ', '\t'])
    }
    let Some(opening) = lines.next().filter(|line| delimiter(line) == "---") else {
        return Some(text);
    };
    let mut offset = opening.len();
    for line in lines {
        offset += line.len();
        if matches!(delimiter(line), "---" | "...") {
            if line.ends_with('\r') && source[offset..].starts_with('\n') {
                offset += 1;
            }
            return Some(&source[offset..]);
        }
    }
    None
}

pub(super) fn atx_heading<'a>(raw: &'a str, marker: &str) -> Option<&'a str> {
    let tail = raw
        .split(['\r', '\n'])
        .next()
        .unwrap_or_default()
        .trim_start()
        .strip_prefix(marker)?;
    if !tail.starts_with([' ', '\t']) {
        return None;
    }
    let title = tail.trim();
    let no_hash = title.trim_end_matches('#');
    Some(if no_hash.ends_with([' ', '\t']) {
        no_hash.trim_end()
    } else {
        title
    })
}
