//! Process-free projection of the retained pane tree into private preferences.

use super::registry::SavedIdentity;
use crate::pane_layout::{Axis, ConsoleId, Layout, NodeId};
use serde_json::{json, Value};
use std::io;

const MAX_NODES: usize = 127;
// A persisted nonempty layout is a full binary tree.
pub(in crate::dynamic_panes) const MAX_SAVED_CONSOLES: usize = MAX_NODES.div_ceil(2);
const RATIO_UNITS: f64 = 10_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SavedNode {
    Split(Axis, u16),
    Console(Option<SavedIdentity>),
    /// A plain terminal: a console that belongs to no project. It carries no
    /// identity and no path; restoring it makes a stopped placeholder.
    Terminal,
}

/// What a console contributes to the saved layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::dynamic_panes) enum SavedConsole {
    /// A project console, with the project's identity when it is known.
    Project(Option<SavedIdentity>),
    /// A plain terminal (no project).
    Terminal,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::dynamic_panes) struct SavedLayout {
    nodes: Vec<SavedNode>,
    selected: Option<usize>,
}

pub(in crate::dynamic_panes) struct RestoredLayout {
    pub layout: Layout,
    pub consoles: Vec<(ConsoleId, Option<SavedIdentity>)>,
    /// The consoles that were plain terminals; their identity above is `None`.
    pub terminals: Vec<ConsoleId>,
    pub selected: Option<ConsoleId>,
}

#[derive(Default)]
pub(in crate::dynamic_panes) struct LayoutRevision {
    pub revision: u128,
    pub saved: SavedLayout,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::dynamic_panes) struct LayoutEdit {
    pub expected_revision: u128,
    pub saved: SavedLayout,
}

#[derive(Default)]
pub(in crate::dynamic_panes) struct LayoutChanges {
    revision: u128,
    restored_selection: Option<ConsoleId>,
    topology_changed: bool,
}

impl LayoutChanges {
    pub(in crate::dynamic_panes) fn observe(&mut self, revision: u128) -> bool {
        self.revision = revision;
        !self.topology_changed
    }

    pub(in crate::dynamic_panes) fn restore_selection(&mut self, selection: Option<ConsoleId>) {
        self.restored_selection = selection;
    }

    pub(in crate::dynamic_panes) fn advance_if_current(&mut self, expected: u128, revision: u128) {
        if self.revision == expected {
            self.revision = revision;
        }
    }

    pub(in crate::dynamic_panes) fn committed(
        &mut self,
        revision: u128,
        selected: Option<ConsoleId>,
    ) {
        self.revision = revision;
        self.restored_selection = selected;
        self.topology_changed = false;
    }

    pub(in crate::dynamic_panes) fn mark_topology_changed(&mut self) {
        self.topology_changed = true;
    }

    pub(in crate::dynamic_panes) fn topology_changed(&self) -> bool {
        self.topology_changed
    }

    pub(in crate::dynamic_panes) fn revision_for_edit(
        &self,
        selected: Option<ConsoleId>,
    ) -> Option<u128> {
        (self.topology_changed || self.restored_selection != selected).then_some(self.revision)
    }
}

impl LayoutRevision {
    pub(super) fn decode(value: &Value) -> io::Result<Self> {
        if value.is_null() {
            return Ok(Self::default());
        }
        let revision = Self::decode_revision(&value["revision"]).ok_or_else(invalid)?;
        let nodes = value["nodes"]
            .as_array()
            .filter(|nodes| nodes.len() <= MAX_NODES)
            .ok_or_else(invalid)?
            .iter()
            .map(decode_node)
            .collect::<io::Result<Vec<_>>>()?;
        let selected = if value["selected"].is_null() {
            None
        } else {
            Some(
                value["selected"]
                    .as_u64()
                    .and_then(|index| usize::try_from(index).ok())
                    .ok_or_else(invalid)?,
            )
        };
        let saved = SavedLayout { nodes, selected };
        // Validate tree shape and selected leaf before exposing preferences.
        saved.restore()?;
        Ok(Self { revision, saved })
    }

    pub(super) fn encode(&self) -> Value {
        let nodes: Vec<_> = self
            .saved
            .nodes
            .iter()
            .map(|node| match node {
                SavedNode::Console(identity) => json!({ "project": identity }),
                SavedNode::Terminal => json!({ "terminal": true }),
                SavedNode::Split(axis, ratio) => json!({
                    "split": match axis {
                        Axis::Horizontal => "horizontal",
                        Axis::Vertical => "vertical",
                    },
                    "ratio": ratio,
                }),
            })
            .collect();
        json!({
            "revision": self.encode_revision(),
            "nodes": nodes,
            "selected": self.saved.selected,
        })
    }

    pub(super) fn decode_revision(value: &Value) -> Option<u128> {
        if let Some(revision) = value.as_u64() {
            return Some(u128::from(revision));
        }
        let digits = value.as_str()?.strip_prefix("r-")?;
        if digits.len() != 32 {
            return None;
        }
        let revision = u128::from_str_radix(digits, 16).ok()?;
        (revision >= (1 << 127)).then_some(revision)
    }

    pub(super) fn encode_revision(&self) -> Value {
        if let Ok(revision) = u64::try_from(self.revision) {
            json!(revision)
        } else {
            json!(format!("r-{:032x}", self.revision))
        }
    }

    pub(super) fn apply(&mut self, edit: LayoutEdit) -> io::Result<()> {
        if self.revision != edit.expected_revision {
            return Err(io::Error::other(
                "Another window saved a newer layout; its layout was kept",
            ));
        }
        self.revision = if self.revision < u128::from(u64::MAX - 1) {
            self.revision + 1
        } else {
            // Moving to a disjoint opaque stamp keeps every outstanding
            // numeric save stale, including windows opened before exhaustion.
            loop {
                let mut bytes = [0; 16];
                crate::fsid::random_bytes(&mut bytes)?;
                let candidate = u128::from_be_bytes(bytes) | (1 << 127);
                if candidate != self.revision {
                    break candidate;
                }
            }
        };
        self.saved = edit.saved;
        Ok(())
    }
}

impl SavedLayout {
    pub(super) fn contains_project(&self, identity: SavedIdentity) -> bool {
        self.nodes.contains(&SavedNode::Console(Some(identity)))
    }

    /// Whether any saved console is a plain terminal. Only such a layout needs
    /// a file version that an older build refuses to read.
    pub(super) fn has_terminal(&self) -> bool {
        self.nodes.contains(&SavedNode::Terminal)
    }

    pub(in crate::dynamic_panes) fn capture(
        layout: &Layout,
        selected: Option<ConsoleId>,
        mut project: impl FnMut(ConsoleId) -> Option<SavedIdentity>,
    ) -> io::Result<Self> {
        Self::capture_with(layout, selected, |id| SavedConsole::Project(project(id)))
    }

    pub(in crate::dynamic_panes) fn capture_with(
        layout: &Layout,
        selected: Option<ConsoleId>,
        mut console: impl FnMut(ConsoleId) -> SavedConsole,
    ) -> io::Result<Self> {
        let mut saved = Self::default();
        let mut leaf = 0;
        let mut pending = layout.root().into_iter().collect::<Vec<_>>();
        while let Some(node) = pending.pop() {
            if saved.nodes.len() >= MAX_NODES {
                return Err(io::Error::other("Up to 64 panes can be saved"));
            }
            match node {
                NodeId::Console(id) => {
                    if selected == Some(id) {
                        saved.selected = Some(leaf);
                    }
                    leaf += 1;
                    saved.nodes.push(match console(id) {
                        SavedConsole::Project(identity) => SavedNode::Console(identity),
                        SavedConsole::Terminal => SavedNode::Terminal,
                    });
                }
                NodeId::Split(id) => {
                    let branch = layout.branch(id).ok_or_else(invalid)?;
                    let ratio = (branch.ratio * RATIO_UNITS).round() as u16;
                    saved.nodes.push(SavedNode::Split(
                        branch.axis,
                        ratio.clamp(1, RATIO_UNITS as u16 - 1),
                    ));
                    pending.push(branch.second);
                    pending.push(branch.first);
                }
            }
        }
        Ok(saved)
    }

    pub(in crate::dynamic_panes) fn restore(&self) -> io::Result<RestoredLayout> {
        let mut layout = Layout::default();
        let mut consoles = Vec::new();
        let mut terminals = Vec::new();
        let mut pending = Vec::new();
        if !self.nodes.is_empty() {
            pending.push(layout.open_first().ok_or_else(invalid)?);
        }
        for node in &self.nodes {
            let id = pending.pop().ok_or_else(invalid)?;
            match *node {
                SavedNode::Console(identity) => consoles.push((id, identity)),
                SavedNode::Terminal => {
                    consoles.push((id, None));
                    terminals.push(id);
                }
                SavedNode::Split(axis, ratio) => {
                    let (second, divider) = layout.split(id, axis).ok_or_else(invalid)?;
                    if !layout.resize(divider, f64::from(ratio) / RATIO_UNITS) {
                        return Err(invalid());
                    }
                    pending.push(second);
                    pending.push(id);
                }
            }
        }
        if !pending.is_empty() {
            return Err(invalid());
        }
        let selected = self
            .selected
            .map(|index| consoles.get(index).map(|(id, _)| *id).ok_or_else(invalid))
            .transpose()?;
        Ok(RestoredLayout {
            layout,
            consoles,
            terminals,
            selected,
        })
    }
}

fn decode_node(value: &Value) -> io::Result<SavedNode> {
    let record = value.as_object().ok_or_else(invalid)?;
    if let Some(terminal) = record.get("terminal").filter(|_| record.len() == 1) {
        return if terminal == &Value::Bool(true) {
            Ok(SavedNode::Terminal)
        } else {
            Err(invalid())
        };
    }
    if let Some(project) = record.get("project").filter(|_| record.len() == 1) {
        let identity = if project.is_null() {
            None
        } else {
            let (device, inode, seconds, nanos): SavedIdentity =
                serde_json::from_value(project.clone())?;
            if nanos >= 1_000_000_000 {
                return Err(invalid());
            }
            Some((device, inode, seconds, nanos))
        };
        return Ok(SavedNode::Console(identity));
    }
    if record.len() != 2 {
        return Err(invalid());
    }
    let axis = match value["split"].as_str() {
        Some("horizontal") => Axis::Horizontal,
        Some("vertical") => Axis::Vertical,
        _ => return Err(invalid()),
    };
    let ratio = value["ratio"]
        .as_u64()
        .filter(|ratio| (1..RATIO_UNITS as u64).contains(ratio))
        .ok_or_else(invalid)?;
    Ok(SavedNode::Split(axis, ratio as u16))
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Invalid workspace pane layout")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topology_round_trip_keeps_ratios_selection_and_original_project_identity() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (last, outer) = layout.split(first, Axis::Vertical).unwrap();
        let (middle, inner) = layout.split(first, Axis::Horizontal).unwrap();
        assert!(layout.resize(outer, 0.63));
        assert!(layout.resize(inner, 0.27));
        assert!(layout.zoom(last));
        let identity = (3, 42, 100, 11);
        let saved =
            SavedLayout::capture(&layout, Some(middle), |id| (id != last).then_some(identity))
                .unwrap();
        let version = LayoutRevision {
            revision: 15,
            saved: saved.clone(),
        };
        let loaded = LayoutRevision::decode(&version.encode()).unwrap();
        let restored = loaded.saved.restore().unwrap();
        assert_eq!(loaded.revision, 15);
        assert!(restored.layout.zoomed().is_none());
        assert_eq!(restored.selected, Some(restored.consoles[1].0));
        assert_eq!(restored.consoles[2].1, None);
        let captured = SavedLayout::capture(&restored.layout, restored.selected, |id| {
            restored
                .consoles
                .iter()
                .find(|(key, _)| *key == id)
                .unwrap()
                .1
        })
        .unwrap();
        assert_eq!(captured, saved);
    }

    #[test]
    fn a_plain_terminal_round_trips_as_a_console_without_identity() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, Axis::Vertical).unwrap();
        let identity = (3, 42, 100, 11);
        let saved = SavedLayout::capture_with(&layout, Some(second), |id| {
            if id == second {
                SavedConsole::Terminal
            } else {
                SavedConsole::Project(Some(identity))
            }
        })
        .unwrap();
        assert!(saved.has_terminal());
        let encoded = LayoutRevision {
            revision: 2,
            saved: saved.clone(),
        }
        .encode();
        assert_eq!(encoded["nodes"][2], json!({"terminal": true}));
        let restored = LayoutRevision::decode(&encoded).unwrap().saved.restore().unwrap();
        assert_eq!(restored.terminals, [restored.consoles[1].0]);
        assert_eq!(restored.consoles[0].1, Some(identity));
        assert_eq!(restored.consoles[1].1, None);
        assert_eq!(restored.selected, Some(restored.consoles[1].0));
    }

    #[test]
    fn plain_terminals_share_the_sixty_four_pane_limit() {
        let mut many = Layout::default();
        let mut last = many.open_first().unwrap();
        for _ in 1..MAX_SAVED_CONSOLES {
            last = many.split(last, Axis::Vertical).unwrap().0;
        }
        assert_eq!(many.consoles().len(), MAX_SAVED_CONSOLES);
        assert!(SavedLayout::capture_with(&many, None, |_| SavedConsole::Terminal).is_ok());
        many.split(last, Axis::Vertical).unwrap();
        assert!(SavedLayout::capture_with(&many, None, |_| SavedConsole::Terminal).is_err());
    }

    #[test]
    fn a_layout_written_by_the_previous_build_has_no_terminal() {
        // The shape the previous build wrote: project nodes only.
        let previous = json!({
            "revision": 4,
            "nodes": [
                {"split": "vertical", "ratio": 5000},
                {"project": [3, 42, 100, 11]},
                {"project": null},
            ],
            "selected": 1,
        });
        let loaded = LayoutRevision::decode(&previous).unwrap();
        assert!(!loaded.saved.has_terminal());
        let restored = loaded.saved.restore().unwrap();
        assert!(restored.terminals.is_empty());
        assert_eq!(restored.consoles.len(), 2);
        // A terminal node is exactly `{"terminal": true}`; anything else is damage.
        for bad in [
            json!({"terminal": false}),
            json!({"terminal": 1}),
            json!({"terminal": true, "x": 1}),
        ] {
            assert!(LayoutRevision::decode(&json!({
                "revision": 0, "nodes": [bad], "selected": null
            }))
            .is_err());
        }
    }

    #[test]
    fn selection_only_and_local_edits_use_the_observed_revision() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, Axis::Vertical).unwrap();

        let mut restored = LayoutChanges::default();
        assert!(restored.observe(5));
        restored.restore_selection(Some(first));
        assert_eq!(restored.revision_for_edit(Some(first)), None);
        assert_eq!(restored.revision_for_edit(Some(second)), Some(5));

        let mut local = LayoutChanges::default();
        local.mark_topology_changed();
        assert!(!local.observe(8));
        assert_eq!(local.revision_for_edit(Some(first)), Some(8));
    }

    #[test]
    fn incomplete_overflowing_or_misaddressed_topology_is_rejected() {
        let split = json!({"split": "vertical", "ratio": 5000});
        let leaf = json!({"project": null});
        for (nodes, selected) in [
            (vec![split.clone(), leaf.clone()], None),
            (vec![leaf.clone(), leaf.clone()], None),
            (vec![leaf.clone()], Some(1)),
            (vec![leaf; MAX_NODES + 1], None),
        ] {
            assert!(LayoutRevision::decode(&json!({
                "revision": 0, "nodes": nodes, "selected": selected
            }))
            .is_err());
        }
    }
}
