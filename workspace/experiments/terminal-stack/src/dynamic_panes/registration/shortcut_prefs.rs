//! The user's keyboard shortcut overrides, stored beside the bookmarks in
//! `workspace.json` as an optional `"shortcuts"` object of command id to chord
//! text (`{"console.close": "Ctrl+Shift+J", "console.zoom": "None"}`), omitted
//! when there are none. Like the bookmarks it needs no schema version: an older
//! build ignores the key and a file without it loads with the defaults.
//!
//! Only the shape is checked here (bounded count and lengths, strings, no
//! control characters). Whether an id exists and a chord is allowed is the
//! shortcuts module's call when it installs them, which ignores a bad entry and
//! keeps that command's default; nothing in the file can stop the load.
use serde_json::{Map, Value};

/// The most entries kept: more than the registry has rows.
pub(in crate::dynamic_panes) const MAX: usize = 64;
/// Bytes, for an id and for a chord text.
const TEXT_LIMIT: usize = 64;

fn storable(text: &str) -> bool {
    !text.is_empty() && text.len() <= TEXT_LIMIT && !text.chars().any(char::is_control)
}

/// The stored overrides, in file order; a damaged value gives none, a damaged
/// entry is dropped.
pub(in crate::dynamic_panes) fn decode(value: &Value) -> Vec<(String, String)> {
    let Some(object) = value.as_object() else {
        return Vec::new();
    };
    object
        .iter()
        .filter_map(|(id, text)| {
            let text = text.as_str()?;
            (storable(id) && storable(text)).then(|| (id.clone(), text.to_owned()))
        })
        .take(MAX)
        .collect()
}

/// The `"shortcuts"` object, or `None` when there is nothing to store.
pub(in crate::dynamic_panes) fn encode(overrides: &[(String, String)]) -> Option<Value> {
    let object: Map<String, Value> = overrides
        .iter()
        .filter(|(id, text)| storable(id) && storable(text))
        .take(MAX)
        .map(|(id, text)| (id.clone(), Value::String(text.clone())))
        .collect();
    (!object.is_empty()).then_some(Value::Object(object))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn overrides_round_trip_and_none_is_omitted() {
        let overrides = vec![
            ("console.close".to_owned(), "Ctrl+Shift+J".to_owned()),
            ("console.zoom".to_owned(), "None".to_owned()),
        ];
        let value = encode(&overrides).unwrap();
        let mut decoded = decode(&value);
        decoded.sort();
        assert_eq!(decoded, overrides);
        assert_eq!(encode(&[]), None);
    }

    #[test]
    fn a_damaged_value_drops_entries_never_the_file() {
        for damaged in [json!(null), json!(7), json!("Ctrl+Shift+J"), json!([["a", "b"]])] {
            assert!(decode(&damaged).is_empty(), "{damaged}");
        }
        let long = "x".repeat(TEXT_LIMIT + 1);
        let value = json!({
            "console.close": "Ctrl+Shift+J",
            "console.zoom": 5,
            "console.menu": "Ctrl+Shift+\u{7}",
            long.clone(): "Ctrl+Shift+K",
            "console.rename": long,
        });
        assert_eq!(decode(&value), [("console.close".to_owned(), "Ctrl+Shift+J".to_owned())]);
    }
}
