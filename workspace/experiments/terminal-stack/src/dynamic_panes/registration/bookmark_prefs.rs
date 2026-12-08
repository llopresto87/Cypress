//! The Bookmarks list: folders without a plant from which a plain terminal can
//! be reopened. Kept beside, not inside, `preferences.rs`: a small independent
//! record with its own decoding and bounding rules, in the shape of the
//! launcher's records.
//!
//! Stored as an optional `"bookmarks"` list in `workspace.json`, omitted when
//! empty. It needs no schema version: a build that does not know the key
//! ignores it, and a file without it loads with no bookmarks.
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// One bookmarked folder. Only workspace preferences: nothing inside the folder
/// is read or written, and no command line is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::dynamic_panes) struct BookmarkRecord {
    /// The folder's canonical path when it was added: the record's identity.
    pub(in crate::dynamic_panes) path: PathBuf,
    /// The name shown, and the title a terminal opened from it starts with.
    pub(in crate::dynamic_panes) name: String,
    pub(in crate::dynamic_panes) pinned: bool,
    /// Seconds since the Unix epoch of the last opening (or the last time a
    /// terminal closed in this folder); 0 when never.
    pub(in crate::dynamic_panes) last_opened: u64,
}

impl BookmarkRecord {
    /// The most bookmarks kept: pinned ones stay, the least recently opened
    /// unpinned one makes room.
    pub(in crate::dynamic_panes) const MAX: usize = 64;
    pub(in crate::dynamic_panes) const NAME_LIMIT: usize = 40;
    /// Bytes. Shorter than the launcher's so 64 of them stay far inside the
    /// preferences size cap with the rest of the file.
    pub(in crate::dynamic_panes) const PATH_LIMIT: usize = 1024;

    pub(in crate::dynamic_panes) fn new(path: PathBuf, last_opened: u64) -> Self {
        Self {
            name: default_name(&path),
            path,
            pinned: false,
            last_opened,
        }
    }
}

/// The folder's own name (the whole path for a root), shortened to the limit.
pub(in crate::dynamic_panes) fn default_name(path: &Path) -> String {
    let raw = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| path.display().to_string());
    let name = clean_name(&raw);
    if name.is_empty() {
        "folder".to_owned()
    } else {
        name
    }
}

/// A user-typed name as stored: control characters and whitespace runs become
/// one space, the ends are trimmed, and at most `NAME_LIMIT` characters stay.
pub(in crate::dynamic_panes) fn clean_name(raw: &str) -> String {
    super::sanitize_title(raw)
        .chars()
        .take(BookmarkRecord::NAME_LIMIT)
        .collect::<String>()
        .trim_end()
        .to_owned()
}

/// Whether a path can be stored at all: absolute, within the byte limit, with
/// no control character.
pub(in crate::dynamic_panes) fn storable(path: &Path) -> bool {
    path.is_absolute()
        && path.as_os_str().len() <= BookmarkRecord::PATH_LIMIT
        && !path.to_string_lossy().chars().any(char::is_control)
}

/// What a store did with a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::dynamic_panes) enum Stored {
    /// Kept, replacing the record of the same folder.
    Replaced,
    /// Kept as a new record (possibly after evicting the oldest unpinned one).
    Added,
    /// Not kept: the list is full of pinned records.
    Full,
}

/// Insert or replace the record for `record.path`. At the limit the least
/// recently opened record that is not pinned goes; when every record is pinned
/// the new one is not kept, so the list never grows past the limit and never
/// loses a pin.
pub(in crate::dynamic_panes) fn upsert(
    records: &mut Vec<BookmarkRecord>,
    record: BookmarkRecord,
) -> Stored {
    if let Some(existing) = records.iter_mut().find(|saved| saved.path == record.path) {
        *existing = record;
        return Stored::Replaced;
    }
    if records.len() >= BookmarkRecord::MAX {
        let evict = records
            .iter()
            .enumerate()
            .filter(|(_, saved)| !saved.pinned)
            .min_by_key(|(_, saved)| saved.last_opened)
            .map(|(index, _)| index);
        match evict {
            Some(index) => {
                records.remove(index);
            }
            None => return Stored::Full,
        }
    }
    records.push(record);
    Stored::Added
}

/// Drop the record for `path`; whether there was one.
pub(in crate::dynamic_panes) fn remove(records: &mut Vec<BookmarkRecord>, path: &Path) -> bool {
    let before = records.len();
    records.retain(|record| record.path != path);
    records.len() != before
}

/// One change the preference writer applies to the saved list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::dynamic_panes) enum BookmarkEdit {
    Upsert(BookmarkRecord),
    Remove(PathBuf),
}

impl BookmarkEdit {
    pub(super) fn apply(self, records: &mut Vec<BookmarkRecord>) {
        match self {
            Self::Upsert(record) => {
                upsert(records, record);
            }
            Self::Remove(path) => {
                remove(records, &path);
            }
        }
    }
}

/// Saved bookmarks, tolerantly. An entry that is damaged (no absolute path, a
/// path over the limit, control characters, a repeated folder) is dropped on its
/// own and the others still load; a name that is missing or damaged becomes the
/// folder's name; a pin or time of the wrong type becomes its default.
pub(super) fn decode(value: &Value) -> Vec<BookmarkRecord> {
    let mut records: Vec<BookmarkRecord> = Vec::new();
    for item in value.as_array().into_iter().flatten() {
        let Some(path) = item["path"].as_str().map(PathBuf::from) else {
            continue;
        };
        if !storable(&path) || records.iter().any(|record| record.path == path) {
            continue;
        }
        let name = item["name"]
            .as_str()
            .map(clean_name)
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| default_name(&path));
        records.push(BookmarkRecord {
            path,
            name,
            pinned: item["pinned"].as_bool().unwrap_or(false),
            last_opened: item["last_opened"].as_u64().unwrap_or(0),
        });
        if records.len() == BookmarkRecord::MAX {
            break;
        }
    }
    records
}

/// `null` when there are none, so an untouched file stays as small as before
/// (the key is then written as null and read back as absent).
pub(super) fn encode(records: &[BookmarkRecord]) -> Value {
    if records.is_empty() {
        return Value::Null;
    }
    Value::Array(
        records
            .iter()
            .map(|record| {
                json!({
                    "path": record.path,
                    "name": record.name,
                    "pinned": record.pinned,
                    "last_opened": record.last_opened,
                })
            })
            .collect(),
    )
}

/// A test path that is absolute on every platform: `/w/a` is relative on
/// Windows, where a record (which must be absolute) is dropped as damaged.
#[cfg(test)]
pub(in crate::dynamic_panes) fn absolute_for_test(path: &str) -> String {
    if cfg!(windows) {
        format!("C:{}", path.replace('/', "\\"))
    } else {
        path.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::absolute_for_test as abs;
    use super::*;

    fn record(path: &str, last_opened: u64) -> BookmarkRecord {
        BookmarkRecord::new(PathBuf::from(path), last_opened)
    }

    #[test]
    fn a_name_comes_from_the_folder_and_is_bounded() {
        assert_eq!(default_name(Path::new("/work/notes-site")), "notes-site");
        assert_eq!(default_name(Path::new("/")), "/");
        assert_eq!(default_name(Path::new("/a/\u{7}b")), "b");
        let long = format!("/w/{}", "é".repeat(100));
        assert_eq!(
            default_name(Path::new(&long)).chars().count(),
            BookmarkRecord::NAME_LIMIT
        );
        assert_eq!(clean_name("  my \t  folder \n"), "my folder");
        assert_eq!(clean_name("\u{7}\u{7}"), "");
    }

    #[test]
    fn a_folder_is_kept_once_and_replaced_in_place() {
        let mut list = vec![record("/w/a", 1)];
        let mut again = record("/w/a", 9);
        again.pinned = true;
        assert_eq!(upsert(&mut list, again.clone()), Stored::Replaced);
        assert_eq!(list, vec![again]);
        assert_eq!(upsert(&mut list, record("/w/b", 2)), Stored::Added);
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn at_the_limit_the_oldest_unpinned_makes_room_and_a_pin_never_goes() {
        let mut list: Vec<BookmarkRecord> = (0..BookmarkRecord::MAX)
            .map(|index| record(&format!("/w/{index}"), 100 + index as u64))
            .collect();
        list[0].pinned = true; // the oldest, but pinned
        assert_eq!(upsert(&mut list, record("/w/new", 500)), Stored::Added);
        assert_eq!(list.len(), BookmarkRecord::MAX);
        assert!(list.iter().any(|r| r.path == Path::new("/w/0")), "the pin stays");
        assert!(!list.iter().any(|r| r.path == Path::new("/w/1")), "the next oldest went");
        for item in &mut list {
            item.pinned = true;
        }
        assert_eq!(upsert(&mut list, record("/w/more", 900)), Stored::Full);
        assert_eq!(list.len(), BookmarkRecord::MAX);
        assert!(list.iter().all(|r| r.pinned));
    }

    #[test]
    fn removing_names_whether_anything_went() {
        let mut list = vec![record("/w/a", 1), record("/w/b", 2)];
        assert!(remove(&mut list, Path::new("/w/a")));
        assert!(!remove(&mut list, Path::new("/w/a")));
        assert_eq!(list.len(), 1);
    }

    #[test]
    fn records_round_trip_through_json() {
        let mut first = record(&abs("/w/a"), 5);
        first.pinned = true;
        first.name = "Alpha notes".to_owned();
        let list = vec![first, record(&abs("/w/b"), 0)];
        assert_eq!(decode(&encode(&list)), list);
        assert_eq!(encode(&[]), Value::Null);
        assert!(decode(&Value::Null).is_empty());
        assert!(decode(&json!({"path": abs("/w/a")})).is_empty(), "not a list");
    }

    #[test]
    fn damaged_entries_are_dropped_one_at_a_time() {
        let value = json!([
            {"path": abs("/w/ok"), "name": "Fine", "pinned": true, "last_opened": 7},
            {"path": "relative/dir"},
            {"path": 12},
            {"name": "no path"},
            {"path": abs("/w/ctl\u{7}x")},
            {"path": abs(&format!("/w/{}", "x".repeat(BookmarkRecord::PATH_LIMIT)))},
            {"path": abs("/w/ok"), "name": "Again"},
            {"path": abs("/w/typed"), "name": 5, "pinned": "yes", "last_opened": -3},
            "text",
        ]);
        let records = decode(&value);
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].name, "Fine");
        assert!(records[0].pinned && records[0].last_opened == 7);
        assert_eq!(records[1].name, "typed", "a damaged name becomes the folder's");
        assert!(!records[1].pinned && records[1].last_opened == 0);
    }

    #[test]
    fn a_hand_edited_file_cannot_exceed_the_limits() {
        let items: Vec<Value> = (0..BookmarkRecord::MAX + 10)
            .map(|index| json!({"path": abs(&format!("/w/{index}")), "name": "n".repeat(500)}))
            .collect();
        let records = decode(&Value::Array(items));
        assert_eq!(records.len(), BookmarkRecord::MAX);
        assert!(records
            .iter()
            .all(|r| r.name.chars().count() <= BookmarkRecord::NAME_LIMIT));
    }

    #[test]
    fn sixty_four_maximal_records_stay_far_inside_the_preferences_size_cap() {
        let records: Vec<BookmarkRecord> = (0..BookmarkRecord::MAX)
            .map(|index| {
                let mut path = abs(&format!("/{index:02}/"));
                path.push_str(&"d".repeat(BookmarkRecord::PATH_LIMIT - path.len()));
                let mut record = record(&path, u64::MAX);
                record.name = "é".repeat(BookmarkRecord::NAME_LIMIT);
                record
            })
            .collect();
        let bytes = serde_json::to_vec(&encode(&records)).unwrap();
        assert!(bytes.len() < 100 * 1024, "{} bytes", bytes.len());
        assert_eq!(decode(&encode(&records)).len(), BookmarkRecord::MAX);
    }
}
