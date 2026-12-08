//! The right document inspector's saved layout (collapsed state and width).
//!
//! Kept beside, not inside, `preferences.rs`: it is a small independent record
//! with its own decoding rules, in the same shape as the sidebar's.
use serde_json::{json, Value};

/// Each field is optional so a file written before this existed, or with one
/// field damaged, still loads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::dynamic_panes) struct ReaderPrefs {
    pub(in crate::dynamic_panes) collapsed: Option<bool>,
    /// The expanded width in logical pixels, always within `WIDTH_RANGE`.
    pub(in crate::dynamic_panes) width: Option<i32>,
    /// "Hide the document inspector when a terminal is clicked". `None` means
    /// the default, which is on (the owner asked for it).
    pub(in crate::dynamic_panes) hide_on_terminal_click: Option<bool>,
}

impl ReaderPrefs {
    /// The effective value of the hide-on-click preference.
    pub(in crate::dynamic_panes) fn hides_on_terminal_click(self) -> bool {
        self.hide_on_terminal_click.unwrap_or(false)
    }

    /// The widths a saved file may name. The reader clamps live drags to its
    /// own range; this only rejects nonsense read from disk.
    pub(in crate::dynamic_panes) const WIDTH_RANGE: std::ops::RangeInclusive<i32> = 200..=2400;

    pub(super) fn is_default(self) -> bool {
        self == Self::default()
    }
}

/// A field of the wrong type, or a width outside `ReaderPrefs::WIDTH_RANGE`, is
/// ignored on its own.
pub(super) fn decode(value: &Value) -> ReaderPrefs {
    ReaderPrefs {
        collapsed: value["collapsed"].as_bool(),
        width: value["width"]
            .as_i64()
            .and_then(|width| i32::try_from(width).ok())
            .filter(|width| ReaderPrefs::WIDTH_RANGE.contains(width)),
        hide_on_terminal_click: value["hide_on_terminal_click"].as_bool(),
    }
}

/// `null` when nothing is saved, so an untouched file stays as small as before.
pub(super) fn encode(reader: ReaderPrefs) -> Value {
    if reader.is_default() {
        return Value::Null;
    }
    json!({
        "collapsed": reader.collapsed,
        "width": reader.width,
        "hide_on_terminal_click": reader.hide_on_terminal_click,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_field_is_ignored_on_its_own() {
        for (value, expected) in [
            (
                json!({"collapsed": true, "width": 480}),
                ReaderPrefs { collapsed: Some(true), width: Some(480), ..Default::default() },
            ),
            (
                json!({"collapsed": "yes", "width": 480}),
                ReaderPrefs { collapsed: None, width: Some(480), ..Default::default() },
            ),
            (
                json!({"collapsed": false, "width": 12}),
                ReaderPrefs { collapsed: Some(false), width: None, ..Default::default() },
            ),
            (
                json!({"collapsed": false, "width": 99999}),
                ReaderPrefs { collapsed: Some(false), width: None, ..Default::default() },
            ),
            (json!({"width": 1.5}), ReaderPrefs::default()),
            (Value::Null, ReaderPrefs::default()),
            (json!("text"), ReaderPrefs::default()),
        ] {
            assert_eq!(decode(&value), expected, "{value}");
        }
    }

    #[test]
    fn nothing_saved_stays_null_and_a_layout_round_trips_small() {
        assert_eq!(encode(ReaderPrefs::default()), Value::Null);
        let layout = ReaderPrefs {
            collapsed: Some(false),
            width: Some(445),
            hide_on_terminal_click: Some(false),
        };
        assert!(encode(layout).to_string().len() < 96);
        assert_eq!(decode(&encode(layout)), layout);
    }

    #[test]
    fn hiding_on_a_terminal_click_defaults_to_off_and_a_damaged_value_is_ignored() {
        assert!(!ReaderPrefs::default().hides_on_terminal_click());
        let off = decode(&json!({"hide_on_terminal_click": false}));
        assert_eq!(off.hide_on_terminal_click, Some(false));
        assert!(!off.hides_on_terminal_click());
        let on = decode(&json!({"hide_on_terminal_click": true}));
        assert!(on.hides_on_terminal_click());
        // A value of the wrong type falls back to the default (off).
        let damaged = decode(&json!({"collapsed": true, "hide_on_terminal_click": "no"}));
        assert_eq!(damaged.hide_on_terminal_click, None);
        assert!(!damaged.hides_on_terminal_click());
        // Only that preference saved: the record is small and is not "default".
        let only = ReaderPrefs { hide_on_terminal_click: Some(false), ..Default::default() };
        assert!(!only.is_default());
        assert_eq!(decode(&encode(only)), only);
    }
}
