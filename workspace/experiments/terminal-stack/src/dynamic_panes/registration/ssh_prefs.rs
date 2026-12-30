//! Saved SSH rows and pane snapshots share one target format.
use super::clean_name;
use crate::dynamic_panes::ssh::{Edit, Kind, Pane, Program, Row, Target};
use serde_json::{json, Value};
use std::io;

impl Target {
    fn decode(value: &Value) -> Option<Self> {
        let kind = match value["kind"].as_str()? {
            "project" => Kind::Project,
            "bookmark" => Kind::Bookmark,
            _ => return None,
        };
        let program = value["program"].as_str()?;
        let target = Self {
            kind,
            destination: value["destination"].as_str()?.to_owned(),
            folder: value["folder"].as_str()?.to_owned(),
            program: Program::ALL.into_iter().find(|p| p.key() == program)?,
        };
        target.validate().ok()?;
        Some(target)
    }

    fn encode(&self) -> Value {
        json!({
            "kind": match self.kind { Kind::Project => "project", Kind::Bookmark => "bookmark" },
            "destination": self.destination, "folder": self.folder, "program": self.program.key(),
        })
    }
}

impl Pane {
    pub(super) fn decode(value: &Value) -> Option<Self> {
        if value.as_object()?.len() != 5 {
            return None;
        }
        let pane = Self {
            target: Target::decode(value)?,
            session: value["session"].as_str()?.to_owned(),
        };
        pane.validate().ok()?;
        Some(pane)
    }

    pub(super) fn encode(&self) -> Value {
        let mut value = self.target.encode();
        value["session"] = json!(self.session);
        value
    }
}

impl Edit {
    pub(super) fn apply(self, rows: &mut Vec<Row>) -> io::Result<()> {
        // Only Add can insert. A queued edit must still identify the same
        // launch choice after another window removes or replaces the row.
        let index = |target: &Target| {
            rows.iter()
                .position(|row| row.target == *target)
                .ok_or_else(|| io::Error::other("This SSH folder was removed or changed"))
        };
        match self {
            Self::Add(row) => {
                let target = &row.target;
                target.validate().map_err(io::Error::other)?;
                if rows.iter().any(|old| target.matches_row(old)) {
                    return Err(io::Error::other("This SSH folder is already saved"));
                }
                if rows
                    .iter()
                    .filter(|old| old.target.kind == target.kind)
                    .count()
                    >= 64
                {
                    return Err(io::Error::other("This list already has 64 SSH folders"));
                }
                rows.push(row);
            }
            Self::Touch(target, time) => {
                let i = index(&target)?;
                rows[i].last_opened = time;
            }
            Self::Pin(target, pinned) => {
                let i = index(&target)?;
                rows[i].pinned = pinned;
            }
            Self::Rename(target, name) => {
                let i = index(&target)?;
                rows[i].name = name;
            }
            Self::Remove(target) => {
                rows.remove(index(&target)?);
            }
        }
        Ok(())
    }
}

pub(super) fn decode(value: &Value) -> Vec<Row> {
    let mut rows = Vec::new();
    for item in value.as_array().into_iter().flatten() {
        let Some(target) = Target::decode(item) else {
            continue;
        };
        let mut row = Row::new(target);
        if let Some(name) = item["name"]
            .as_str()
            .map(clean_name)
            .filter(|s| !s.is_empty())
        {
            row.name = name;
        }
        row.pinned = item["pinned"].as_bool().unwrap_or(false);
        row.last_opened = item["last_opened"].as_u64().unwrap_or(0);
        // A full list must not hide good records of the other kind.
        if Edit::Add(row).apply(&mut rows).is_err() {
            continue;
        }
    }
    rows
}

pub(super) fn encode(rows: &[Row]) -> Value {
    rows.iter()
        .map(|row| {
            let mut value = row.target.encode();
            value["name"] = json!(clean_name(&row.name));
            value["pinned"] = json!(row.pinned);
            value["last_opened"] = json!(row.last_opened);
            value
        })
        .collect()
}
