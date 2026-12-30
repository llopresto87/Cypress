//! Process-free projection of the retained pane tree into private preferences.

use super::registry::SavedIdentity;
use crate::dynamic_panes::harness_resume::{self, Record};
use crate::dynamic_panes::ssh;
use crate::pane_layout::{default_workspace_name, Axis, ConsoleId, Layout, NodeId, MAX_WORKSPACES};
use serde_json::{json, Value};
use std::io;

const MAX_NODES: usize = 127;
// A persisted nonempty layout is a full binary tree.
pub(in crate::dynamic_panes) const MAX_SAVED_CONSOLES: usize = MAX_NODES.div_ceil(2);
const RATIO_UNITS: f64 = 10_000.0;

#[derive(Clone, Debug, PartialEq, Eq)]
enum SavedNode {
    Split(Axis, u16),
    Console(Option<SavedIdentity>),
    /// A plain terminal: a console that belongs to no project. It carries no
    /// identity and no path; restoring it makes a stopped placeholder.
    Terminal,
    Ssh(ssh::Pane),
}

/// What a console contributes to the saved layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::dynamic_panes) enum SavedConsole {
    /// A project console, with the project's identity when it is known.
    Project(Option<SavedIdentity>),
    /// A plain terminal (no project).
    Terminal,
    Ssh(ssh::Pane),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::dynamic_panes) struct SavedLayout {
    nodes: Vec<SavedNode>,
    selected: Option<usize>,
    /// The user's own pane titles as (console index in saved order, text), in
    /// ascending index order, at most one per console. Stored beside the nodes
    /// (`"titles"`), not in them, so a build that does not know the key reads the
    /// layout exactly as before and ignores it.
    titles: Vec<(usize, String)>,
    /// The minimized consoles as console indexes in saved order, in the order
    /// they were minimized. Stored beside the nodes (`"minimized"`), omitted
    /// when none, so a build that does not know the key shows every pane.
    minimized: Vec<usize>,
    /// The folder each plain terminal was started in, as (console index in saved
    /// order, absolute path), ascending, at most one per console and only for
    /// plain terminals. Stored beside the nodes (`"cwds"`) and omitted when
    /// there is none, so a build that does not know the key reads the layout as
    /// before. Restoring uses it only when the folder still exists.
    cwds: Vec<(usize, String)>,
    /// The coding harness that ran in a console when the layout was saved,
    /// and its session, as (console index in saved order, record), ascending.
    /// Stored beside the nodes (`"sessions"`) and omitted when there is none,
    /// so a build that does not know the key reads the layout as before.
    sessions: Vec<(usize, Record)>,
    /// The first workspace's name (`"name"`), kept only when it is not the
    /// default "Workspace 1". Absent from every other workspace's own entry,
    /// which always carries its name.
    name: Option<String>,
    /// The window's other workspaces, in order (`"workspaces"`), omitted when
    /// the window has one. Each is a layout of its own beside its name: its
    /// nodes, its selection and its titles, minimized panes, start folders and
    /// harness sessions, all of whose console indexes count that workspace's own
    /// leaves. The first workspace is the layout above, so a build that does not
    /// know the key reads it exactly as before and ignores the rest.
    workspaces: Vec<(String, SavedLayout)>,
    /// Which workspace was showing (`"workspace"`): 0 is the first and is
    /// omitted.
    current: usize,
}

/// The longest folder path a saved layout keeps for one terminal, in bytes.
const MAX_CWD_BYTES: usize = 1024;

/// The longest custom pane title, in characters.
pub(in crate::dynamic_panes) const MAX_TITLE_CHARS: usize = 40;

/// A user-typed pane title as stored and shown: control characters and runs of
/// whitespace collapse to one space, the ends are trimmed, and at most
/// [`MAX_TITLE_CHARS`] characters stay (never splitting a character).
pub(in crate::dynamic_panes) fn sanitize_title(raw: &str) -> String {
    let mut out = String::new();
    let mut gap = false;
    for ch in raw.chars() {
        if ch.is_whitespace() || ch.is_control() {
            gap = !out.is_empty();
            continue;
        }
        if gap {
            out.push(' ');
            gap = false;
        }
        out.push(ch);
    }
    let mut kept: String = out.chars().take(MAX_TITLE_CHARS).collect();
    kept.truncate(kept.trim_end().len());
    kept
}

pub(in crate::dynamic_panes) struct RestoredLayout {
    pub layout: Layout,
    pub consoles: Vec<(ConsoleId, Option<SavedIdentity>)>,
    /// The custom titles, for the consoles that have one.
    pub titles: Vec<(ConsoleId, String)>,
    /// The consoles that were plain terminals; their identity above is `None`.
    pub terminals: Vec<ConsoleId>,
    pub ssh: Vec<(ConsoleId, ssh::Pane)>,
    /// The start folder of the plain terminals that had one saved.
    pub cwds: Vec<(ConsoleId, std::path::PathBuf)>,
    /// The harness session each console had, for the consoles that had one.
    pub sessions: Vec<(ConsoleId, Record)>,
    pub selected: Option<ConsoleId>,
    /// The first workspace's name, when one was saved.
    pub name: Option<String>,
    /// The other workspaces with their names (empty when the default one is
    /// meant), in order. Their console ids continue after the first's, so no
    /// two consoles of the window share an id.
    pub workspaces: Vec<(String, RestoredLayout)>,
    /// Which workspace was showing: 0 is the first.
    pub current: usize,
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
        let mut saved = SavedLayout::decode_fields(value)?;
        // Validate tree shape and selected leaf before exposing preferences.
        saved.restore()?;
        saved.name = value["name"]
            .as_str()
            .map(sanitize_title)
            .filter(|name| !name.is_empty());
        let (workspaces, current) =
            decode_workspaces(&value["workspaces"], &value["workspace"], saved.console_count())?;
        saved.workspaces = workspaces;
        saved.validate_ssh()?;
        saved.current = current;
        Ok(Self { revision, saved })
    }

    pub(super) fn encode(&self) -> Value {
        let mut layout = self.saved.encode_fields();
        layout["revision"] = self.encode_revision();
        if let Some(name) = &self.saved.name {
            layout["name"] = json!(name);
        }
        if !self.saved.workspaces.is_empty() {
            layout["workspaces"] = self
                .saved
                .workspaces
                .iter()
                .map(|(name, saved)| {
                    let mut entry = saved.encode_fields();
                    entry["name"] = json!(name);
                    entry
                })
                .collect();
        }
        if self.saved.current != 0 {
            layout["workspace"] = json!(self.saved.current);
        }
        layout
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
        edit.saved.validate_ssh()?;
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
    /// The fields one workspace's layout has, wherever it is stored: the nodes,
    /// the selection and the per-console lists. Damage in a list drops only that
    /// entry; damage in the nodes or the selection is an error.
    fn decode_fields(value: &Value) -> io::Result<Self> {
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
        let leaves: Vec<_> = nodes
            .iter()
            .filter(|node| !matches!(node, SavedNode::Split(..)))
            .collect();
        let consoles = leaves.len();
        let mut sessions = harness_resume::decode_saved(&value["sessions"], consoles);
        sessions.retain(|(index, _)| !matches!(leaves[*index], SavedNode::Ssh(_)));
        let terminal_leaves: Vec<bool> = leaves
            .iter()
            .map(|node| matches!(node, SavedNode::Terminal))
            .collect();
        Ok(Self {
            nodes,
            selected,
            titles: decode_titles(&value["titles"], consoles),
            minimized: decode_minimized(&value["minimized"], consoles),
            cwds: decode_cwds(&value["cwds"], &terminal_leaves),
            sessions,
            ..Self::default()
        })
    }

    fn encode_fields(&self) -> Value {
        let nodes: Vec<_> = self
            .nodes
            .iter()
            .map(|node| match node {
                SavedNode::Console(identity) => json!({ "project": identity }),
                SavedNode::Ssh(pane) => json!({ "ssh": pane.encode() }),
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
        let mut layout = json!({
            "nodes": nodes,
            "selected": self.selected,
        });
        if !self.titles.is_empty() {
            layout["titles"] = self
                .titles
                .iter()
                .map(|(index, title)| json!([index, title]))
                .collect();
        }
        if !self.minimized.is_empty() {
            layout["minimized"] = json!(self.minimized);
        }
        if !self.cwds.is_empty() {
            layout["cwds"] = self
                .cwds
                .iter()
                .map(|(index, path)| json!([index, path]))
                .collect();
        }
        if !self.sessions.is_empty() {
            layout["sessions"] = self
                .sessions
                .iter()
                .map(|(index, record)| json!([index, record.encode()]))
                .collect();
        }
        layout
    }

    /// The consoles of this workspace alone.
    fn console_count(&self) -> usize {
        self.nodes
            .iter()
            .filter(|node| !matches!(node, SavedNode::Split(..)))
            .count()
    }

    /// Every workspace's layout, the first one first.
    fn all(&self) -> impl Iterator<Item = &SavedLayout> {
        std::iter::once(self).chain(self.workspaces.iter().map(|(_, saved)| saved))
    }

    pub(super) fn contains_project(&self, identity: SavedIdentity) -> bool {
        self.all()
            .any(|saved| saved.nodes.contains(&SavedNode::Console(Some(identity))))
    }

    fn ssh_panes(&self) -> impl Iterator<Item = &ssh::Pane> {
        self.all().flat_map(|saved| &saved.nodes).filter_map(|node| match node {
            SavedNode::Ssh(pane) => Some(pane),
            _ => None,
        })
    }

    pub(super) fn has_ssh(&self) -> bool {
        self.ssh_panes().next().is_some()
    }

    fn validate_ssh(&self) -> io::Result<()> {
        let mut names = std::collections::HashSet::new();
        for pane in self.ssh_panes() {
            pane.validate()?;
            if !names.insert(&pane.session) {
                return Err(invalid());
            }
        }
        Ok(())
    }

    pub(super) fn has_terminal(&self) -> bool {
        self.all().any(|saved| saved.nodes.contains(&SavedNode::Terminal))
    }

    /// The window's workspaces as (name, layout, selection), the shown one at
    /// `current`, with each console's kind, title, start folder and harness
    /// session. A single workspace with the default name is saved exactly as a
    /// window without workspaces was. All workspaces together keep the limit of
    /// 64 panes.
    pub(in crate::dynamic_panes) fn capture_workspaces(
        spaces: &[(&str, &Layout, Option<ConsoleId>)],
        current: usize,
        mut console: impl FnMut(ConsoleId) -> SavedConsole,
        mut title: impl FnMut(ConsoleId) -> Option<String>,
        mut folder: impl FnMut(ConsoleId) -> Option<std::path::PathBuf>,
        mut session: impl FnMut(ConsoleId) -> Option<Record>,
    ) -> io::Result<Self> {
        let mut captured = Vec::with_capacity(spaces.len());
        let mut total = 0;
        for (name, layout, selected) in spaces.iter().take(MAX_WORKSPACES) {
            let saved = Self::capture_resumable(
                layout,
                *selected,
                &mut console,
                &mut title,
                &mut folder,
                &mut session,
            )?;
            total += saved.console_count();
            if total > MAX_SAVED_CONSOLES {
                return Err(io::Error::other("Up to 64 panes can be saved"));
            }
            captured.push((sanitize_title(name), saved));
        }
        let mut spaces = captured.into_iter();
        let (name, mut first) = spaces.next().unwrap_or_default();
        first.name = (!name.is_empty() && name != default_workspace_name(0)).then_some(name);
        first.workspaces = spaces.collect();
        first.current = current.min(first.workspaces.len());
        Ok(first)
    }

    // Kept for the tests and as the narrower forms of `capture_placed`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(in crate::dynamic_panes) fn capture(
        layout: &Layout,
        selected: Option<ConsoleId>,
        mut project: impl FnMut(ConsoleId) -> Option<SavedIdentity>,
    ) -> io::Result<Self> {
        Self::capture_with(layout, selected, |id| SavedConsole::Project(project(id)))
    }

    // Kept for the tests and as the narrower forms of `capture_placed`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(in crate::dynamic_panes) fn capture_with(
        layout: &Layout,
        selected: Option<ConsoleId>,
        console: impl FnMut(ConsoleId) -> SavedConsole,
    ) -> io::Result<Self> {
        Self::capture_titled(layout, selected, console, |_| None)
    }

    /// `capture_with`, also saving each console's custom title (sanitised; an
    /// empty one is not saved).
    // Kept for the tests and as the narrower forms of `capture_placed`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(in crate::dynamic_panes) fn capture_titled(
        layout: &Layout,
        selected: Option<ConsoleId>,
        console: impl FnMut(ConsoleId) -> SavedConsole,
        title: impl FnMut(ConsoleId) -> Option<String>,
    ) -> io::Result<Self> {
        Self::capture_placed(layout, selected, console, title, |_| None)
    }

    /// `capture_titled`, also saving the folder each plain terminal started in
    /// (kept only for a plain terminal, only when it is storable).
    // Kept for the tests and as the narrower form of `capture_resumable`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(in crate::dynamic_panes) fn capture_placed(
        layout: &Layout,
        selected: Option<ConsoleId>,
        console: impl FnMut(ConsoleId) -> SavedConsole,
        title: impl FnMut(ConsoleId) -> Option<String>,
        folder: impl FnMut(ConsoleId) -> Option<std::path::PathBuf>,
    ) -> io::Result<Self> {
        Self::capture_resumable(layout, selected, console, title, folder, |_| None)
    }

    /// `capture_placed`, also saving the harness session each console had.
    pub(in crate::dynamic_panes) fn capture_resumable(
        layout: &Layout,
        selected: Option<ConsoleId>,
        mut console: impl FnMut(ConsoleId) -> SavedConsole,
        mut title: impl FnMut(ConsoleId) -> Option<String>,
        mut folder: impl FnMut(ConsoleId) -> Option<std::path::PathBuf>,
        mut session: impl FnMut(ConsoleId) -> Option<Record>,
    ) -> io::Result<Self> {
        let mut saved = Self::default();
        let mut leaf = 0;
        let mut leaves = std::collections::HashMap::new();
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
                    leaves.insert(id, leaf);
                    if let Some(title) = title(id)
                        .map(|title| sanitize_title(&title))
                        .filter(|title| !title.is_empty())
                    {
                        saved.titles.push((leaf, title));
                    }
                    let kind = console(id);
                    if !matches!(kind, SavedConsole::Ssh(_)) {
                        if let Some(record) = session(id) {
                            saved.sessions.push((leaf, record));
                        }
                    }
                    if kind == SavedConsole::Terminal {
                        if let Some(path) = folder(id).filter(|path| cwd_storable(path)) {
                            saved.cwds.push((leaf, path.to_string_lossy().into_owned()));
                        }
                    }
                    leaf += 1;
                    saved.nodes.push(match kind {
                        SavedConsole::Project(identity) => SavedNode::Console(identity),
                        SavedConsole::Terminal => SavedNode::Terminal,
                        SavedConsole::Ssh(pane) => SavedNode::Ssh(pane),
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
        saved.minimized = layout
            .minimized()
            .iter()
            .filter_map(|id| leaves.get(id).copied())
            .collect();
        Ok(saved)
    }

    /// Every workspace's layout with fresh console ids, unique across the
    /// window. A workspace that cannot be rebuilt was dropped when it was read.
    pub(in crate::dynamic_panes) fn restore(&self) -> io::Result<RestoredLayout> {
        let mut first = self.restore_after(0)?;
        let mut last_id = first.layout.last_id();
        for (name, saved) in &self.workspaces {
            let restored = saved.restore_after(last_id)?;
            last_id = restored.layout.last_id();
            first.workspaces.push((name.clone(), restored));
        }
        first.name = self.name.clone();
        first.current = self.current.min(first.workspaces.len());
        Ok(first)
    }

    /// This workspace's own layout, its ids continuing after `last_id`.
    fn restore_after(&self, last_id: u64) -> io::Result<RestoredLayout> {
        let mut layout = Layout::starting_after(last_id);
        let mut consoles = Vec::new();
        let mut terminals = Vec::new();
        let mut ssh = Vec::new();
        let mut pending = Vec::new();
        if !self.nodes.is_empty() {
            pending.push(layout.open_first().ok_or_else(invalid)?);
        }
        for node in &self.nodes {
            let id = pending.pop().ok_or_else(invalid)?;
            match *node {
                SavedNode::Console(identity) => consoles.push((id, identity)),
                SavedNode::Ssh(ref pane) => {
                    consoles.push((id, None));
                    ssh.push((id, pane.clone()));
                }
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
        let mut selected = self
            .selected
            .map(|index| consoles.get(index).map(|(id, _)| *id).ok_or_else(invalid))
            .transpose()?;
        // The minimized consoles come back minimized, in minimize order.
        for index in &self.minimized {
            if let Some((id, _)) = consoles.get(*index) {
                layout.minimize(*id);
            }
        }
        // A selected console is always on screen: if the saved selection was
        // minimized, the next visible one takes it (none when all are hidden).
        if let Some(id) = selected.filter(|id| layout.is_minimized(*id)) {
            selected = layout.visible_neighbor(id);
        }
        let titles = self
            .titles
            .iter()
            .filter_map(|(index, title)| Some((consoles.get(*index)?.0, title.clone())))
            .collect();
        let cwds = self
            .cwds
            .iter()
            .filter_map(|(index, path)| {
                Some((consoles.get(*index)?.0, std::path::PathBuf::from(path)))
            })
            .collect();
        let sessions = self
            .sessions
            .iter()
            .filter_map(|(index, record)| Some((consoles.get(*index)?.0, record.clone())))
            .collect();
        Ok(RestoredLayout {
            layout,
            consoles,
            titles,
            terminals,
            ssh,
            cwds,
            sessions,
            selected,
            name: None,
            workspaces: Vec::new(),
            current: 0,
        })
    }
}

/// The window's other workspaces, tolerantly: a value that is not an array
/// gives none, and an entry that is damaged (not an object, nodes or selection
/// unreadable, a tree that does not rebuild) is dropped by itself, as is one
/// that would take all workspaces past 64 panes or past the cap of workspaces.
/// A missing or empty name is left empty (the window gives the default one).
/// The shown index follows its entry; when that entry was dropped, or the index
/// is damaged, the first workspace shows.
/// A malformed SSH leaf invalidates the layout even in another workspace:
/// dropping that pane could incorrectly make another pane eligible for resume.
fn decode_workspaces(
    value: &Value,
    shown: &Value,
    first: usize,
) -> io::Result<(Vec<(String, SavedLayout)>, usize)> {
    let mut kept = Vec::new();
    let mut current = 0;
    let wanted = shown.as_u64().and_then(|index| usize::try_from(index).ok()).unwrap_or(0);
    let mut total = first;
    for (raw, entry) in value
        .as_array()
        .into_iter()
        .flatten()
        .take(MAX_WORKSPACES - 1)
        .enumerate()
    {
        if !entry.is_object() {
            continue;
        }
        let Ok(saved) = SavedLayout::decode_fields(entry) else {
            if entry["nodes"].as_array().is_some_and(|nodes| {
                nodes.iter().any(|node| node.get("ssh").is_some())
            }) {
                return Err(invalid());
            }
            continue;
        };
        if saved.restore_after(0).is_err() || total + saved.console_count() > MAX_SAVED_CONSOLES {
            if saved.has_ssh() {
                return Err(invalid());
            }
            continue;
        }
        total += saved.console_count();
        let name = entry["name"].as_str().map(sanitize_title).unwrap_or_default();
        kept.push((name, saved));
        if wanted == raw + 1 {
            current = kept.len();
        }
    }
    Ok((kept, current))
}

/// The saved titles, tolerantly: a value that is not an array of
/// `[index, text]` pairs, or a pair that is damaged (wrong type, an index past
/// the last console, a repeated index), is dropped, never the layout. Each text
/// is sanitised again, so a file edited by hand cannot exceed the cap.
fn decode_titles(value: &Value, consoles: usize) -> Vec<(usize, String)> {
    let mut titles: Vec<(usize, String)> = Vec::new();
    for pair in value.as_array().into_iter().flatten().take(MAX_SAVED_CONSOLES) {
        let Some(pair) = pair.as_array().filter(|pair| pair.len() == 2) else {
            continue;
        };
        let (Some(index), Some(text)) = (
            pair[0].as_u64().and_then(|index| usize::try_from(index).ok()),
            pair[1].as_str().map(sanitize_title),
        ) else {
            continue;
        };
        if index < consoles && !text.is_empty() && titles.iter().all(|(seen, _)| *seen != index) {
            titles.push((index, text));
        }
    }
    titles.sort_by_key(|(index, _)| *index);
    titles
}

/// Whether a folder can be saved with a terminal: absolute, within the byte
/// limit, with no control character.
fn cwd_storable(path: &std::path::Path) -> bool {
    path.is_absolute()
        && path.as_os_str().len() <= MAX_CWD_BYTES
        && !path.to_string_lossy().chars().any(char::is_control)
}

/// The saved start folders, tolerantly: a value that is not an array of
/// `[index, path]` pairs, or a pair that is damaged (wrong type, an index past
/// the last console or at a console that is not a plain terminal, a repeated
/// index, a path that is relative, too long or has control characters), is
/// dropped, never the layout.
fn decode_cwds(value: &Value, terminal_leaves: &[bool]) -> Vec<(usize, String)> {
    let mut cwds: Vec<(usize, String)> = Vec::new();
    for pair in value.as_array().into_iter().flatten().take(MAX_SAVED_CONSOLES) {
        let Some(pair) = pair.as_array().filter(|pair| pair.len() == 2) else {
            continue;
        };
        let (Some(index), Some(path)) = (
            pair[0].as_u64().and_then(|index| usize::try_from(index).ok()),
            pair[1].as_str(),
        ) else {
            continue;
        };
        if terminal_leaves.get(index) == Some(&true)
            && cwd_storable(std::path::Path::new(path))
            && cwds.iter().all(|(seen, _)| *seen != index)
        {
            cwds.push((index, path.to_owned()));
        }
    }
    cwds.sort_by_key(|(index, _)| *index);
    cwds
}

/// The saved minimized list, tolerantly: anything that is not an array of
/// console indexes is dropped, and so is any entry that is damaged (wrong type,
/// past the last console, repeated). Never the layout.
fn decode_minimized(value: &Value, consoles: usize) -> Vec<usize> {
    let mut minimized: Vec<usize> = Vec::new();
    for entry in value.as_array().into_iter().flatten().take(MAX_SAVED_CONSOLES) {
        let Some(index) = entry.as_u64().and_then(|index| usize::try_from(index).ok()) else {
            continue;
        };
        if index < consoles && !minimized.contains(&index) {
            minimized.push(index);
        }
    }
    minimized
}

fn decode_node(value: &Value) -> io::Result<SavedNode> {
    let record = value.as_object().ok_or_else(invalid)?;
    if let Some(ssh) = record.get("ssh") {
        if record.len() != 1 {
            return Err(invalid());
        }
        return ssh::Pane::decode(ssh).map(SavedNode::Ssh).ok_or_else(invalid);
    }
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
            Some((super::registry::durable_device(device), inode, seconds, nanos))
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
    use super::super::bookmark_prefs::absolute_for_test as abs;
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
        let identity = (0, 42, 100, 11);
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
        let identity = (0, 42, 100, 11);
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
    fn titles_are_sanitised_trimmed_and_capped_by_characters() {
        assert_eq!(sanitize_title("  fix \n\t login\u{7}  now "), "fix login now");
        assert_eq!(sanitize_title("   \n "), "");
        let long = "é".repeat(60);
        assert_eq!(sanitize_title(&long).chars().count(), MAX_TITLE_CHARS);
        assert_eq!(sanitize_title(&"😀".repeat(41)).chars().count(), 40);
        // The cut never leaves a trailing space.
        assert_eq!(sanitize_title(&format!("{} tail", "a".repeat(39))), "a".repeat(39));
        // Whatever else is typed is kept.
        assert_eq!(sanitize_title("<b>&\"'日本語"), "<b>&\"'日本語");
    }

    fn titled_layout() -> (Layout, Vec<ConsoleId>) {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, Axis::Vertical).unwrap();
        let (third, _) = layout.split(second, Axis::Horizontal).unwrap();
        (layout, vec![first, second, third])
    }

    #[test]
    fn custom_titles_round_trip_with_their_consoles_and_old_files_still_load() {
        let (layout, ids) = titled_layout();
        let saved = SavedLayout::capture_titled(
            &layout,
            Some(ids[1]),
            |id| {
                if id == ids[2] {
                    SavedConsole::Terminal
                } else {
                    SavedConsole::Project(Some((0, 42, 100, 11)))
                }
            },
            |id| {
                if id == ids[0] {
                    Some("  fix\nlogin ".into())
                } else if id == ids[2] {
                    Some("build box".into())
                } else {
                    Some("   ".into())
                }
            },
        )
        .unwrap();
        let encoded = LayoutRevision { revision: 9, saved }.encode();
        assert_eq!(encoded["titles"], json!([[0, "fix login"], [2, "build box"]]));
        let loaded = LayoutRevision::decode(&encoded).unwrap();
        let restored = loaded.saved.restore().unwrap();
        let titles: Vec<_> = restored
            .titles
            .iter()
            .map(|(id, title)| {
                (restored.consoles.iter().position(|(c, _)| c == id).unwrap(), title.as_str())
            })
            .collect();
        assert_eq!(titles, [(0, "fix login"), (2, "build box")]);
        // Without titles the key is absent: the file is what the previous build wrote.
        let plain =
            SavedLayout::capture_with(&layout, None, |_| SavedConsole::Project(None)).unwrap();
        assert!(LayoutRevision { revision: 1, saved: plain }.encode().get("titles").is_none());
        // A file from before titles existed loads with none.
        let old = json!({"revision": 4, "nodes": [{"project": null}], "selected": 0});
        assert!(LayoutRevision::decode(&old).unwrap().saved.restore().unwrap().titles.is_empty());
    }

    #[test]
    fn a_damaged_titles_value_drops_the_titles_never_the_layout() {
        let base = |titles: Value| {
            json!({
                "revision": 1,
                "nodes": [{"split": "vertical", "ratio": 5000}, {"project": null}, {"terminal": true}],
                "selected": 0,
                "titles": titles,
            })
        };
        for damaged in [
            json!("text"),
            json!(7),
            json!({"0": "x"}),
            json!([["0", "x"]]),
            json!([[0]]),
            json!([[0, 5]]),
            json!([[0, "x", "y"]]),
            json!([[-1, "x"]]),
            json!([[2, "past the last console"]]),
            json!([[1, "   "]]),
            json!([null, 3]),
        ] {
            let loaded = LayoutRevision::decode(&base(damaged.clone()))
                .unwrap_or_else(|error| panic!("{damaged}: {error}"));
            assert!(loaded.saved.restore().unwrap().titles.is_empty(), "{damaged}");
        }
        // Good entries beside bad ones survive; a repeated index keeps the first;
        // a hand-edited long text is cut to the cap.
        let long = "x".repeat(500);
        let loaded = LayoutRevision::decode(&base(json!([
            [1, long], [1, "again"], ["bad"], [0, "ok"]
        ])))
        .unwrap();
        assert_eq!(loaded.saved.restore().unwrap().titles.len(), 2);
        assert_eq!(loaded.saved.titles[0], (0, "ok".to_owned()));
        assert_eq!(loaded.saved.titles[1].1.chars().count(), MAX_TITLE_CHARS);
    }

    #[test]
    fn sixty_four_maximal_titles_stay_far_inside_the_preferences_size_cap() {
        let mut layout = Layout::default();
        let mut last = layout.open_first().unwrap();
        for _ in 1..MAX_SAVED_CONSOLES {
            last = layout.split(last, Axis::Vertical).unwrap().0;
        }
        let saved = SavedLayout::capture_titled(
            &layout,
            None,
            |_| SavedConsole::Terminal,
            |_| Some("😀".repeat(100)),
        )
        .unwrap();
        assert_eq!(saved.titles.len(), MAX_SAVED_CONSOLES);
        let bytes = LayoutRevision { revision: 1, saved }.encode().to_string().len();
        // 64 titles of 40 four-byte characters, plus the nodes, against 256 KiB.
        assert!(bytes < 32 * 1024, "{bytes}");
    }

    #[test]
    fn harness_sessions_round_trip_with_their_consoles_and_old_files_still_load() {
        use crate::dynamic_panes::harness_resume::Harness;
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, Axis::Vertical).unwrap();
        let (third, _) = layout.split(second, Axis::Horizontal).unwrap();
        let claude = Record::new(Harness::Claude, Some("3f2c8d4e-1b2a-4c5d-9e8f-0a1b2c3d4e5f"), false);
        let opencode = Record::new(Harness::OpenCode, None, true);
        let saved = SavedLayout::capture_resumable(
            &layout,
            Some(first),
            |id| if id == first { SavedConsole::Project(None) } else { SavedConsole::Terminal },
            |_| None,
            |_| None,
            |id| {
                if id == first {
                    Some(claude.clone())
                } else if id == third {
                    Some(opencode.clone())
                } else {
                    None
                }
            },
        )
        .unwrap();
        let encoded = LayoutRevision { revision: 3, saved }.encode();
        assert_eq!(encoded["sessions"].as_array().unwrap().len(), 2);
        let restored = LayoutRevision::decode(&encoded).unwrap().saved.restore().unwrap();
        assert_eq!(restored.sessions.len(), 2);
        // Each record comes back on the console in the same place.
        let leaves = restored.layout.consoles();
        let by_place: Vec<Option<&Record>> = leaves
            .iter()
            .map(|id| restored.sessions.iter().find(|(console, _)| console == id).map(|(_, record)| record))
            .collect();
        assert_eq!(by_place.iter().filter(|record| record.is_some()).count(), 2);
        assert!(by_place.contains(&Some(&claude)) && by_place.contains(&Some(&opencode)));
        // No record: the key is absent, and a file without the key loads.
        let plain = SavedLayout::capture_with(&layout, None, |_| SavedConsole::Terminal).unwrap();
        let plain = LayoutRevision { revision: 1, saved: plain }.encode();
        assert!(plain.get("sessions").is_none());
        assert!(LayoutRevision::decode(&plain).unwrap().saved.restore().unwrap().sessions.is_empty());
        // A damaged value or entry drops only itself, never the layout.
        for damaged in [json!("x"), json!([[0, {"harness": "nope"}]]), json!([[7, {"harness": "codex"}]])] {
            let mut value = encoded.clone();
            value["sessions"] = damaged.clone();
            let loaded = LayoutRevision::decode(&value).unwrap();
            assert!(loaded.saved.restore().unwrap().sessions.is_empty(), "{damaged}");
        }
    }

    #[test]
    fn sixty_four_maximal_titles_folders_and_sessions_stay_inside_the_preferences_size_cap() {
        use crate::dynamic_panes::harness_resume::Harness;
        let mut layout = Layout::default();
        let mut last = layout.open_first().unwrap();
        for _ in 1..MAX_SAVED_CONSOLES {
            last = layout.split(last, Axis::Vertical).unwrap().0;
        }
        let folder = std::path::PathBuf::from(super::super::bookmark_prefs::absolute_for_test("/x"))
            .join("y".repeat(MAX_CWD_BYTES - 16));
        let id = "a".repeat(128);
        let saved = SavedLayout::capture_resumable(
            &layout,
            None,
            |_| SavedConsole::Terminal,
            |_| Some("😀".repeat(100)),
            |_| Some(folder.clone()),
            |_| Some(Record::new(Harness::Prime, Some(&id), false)),
        )
        .unwrap();
        assert_eq!(saved.sessions.len(), MAX_SAVED_CONSOLES);
        assert_eq!(saved.cwds.len(), MAX_SAVED_CONSOLES);
        let bytes = LayoutRevision { revision: 1, saved }.encode().to_string().len();
        // Every per-console record at its largest, far below 256 KiB.
        assert!(bytes < 128 * 1024, "{bytes}");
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

    fn three_consoles() -> (Layout, [ConsoleId; 3]) {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, Axis::Vertical).unwrap();
        let (third, _) = layout.split(second, Axis::Horizontal).unwrap();
        (layout, [first, second, third])
    }

    #[test]
    fn minimized_consoles_round_trip_in_order_and_leave_no_key_when_none() {
        let (mut layout, [first, second, third]) = three_consoles();
        assert!(layout.minimize(third));
        assert!(layout.minimize(first));
        let saved = SavedLayout::capture_with(&layout, Some(second), |_| SavedConsole::Terminal).unwrap();
        let encoded = LayoutRevision { revision: 3, saved }.encode();
        // Leaf order is first, second, third: the list is in minimize order.
        assert_eq!(encoded["minimized"], json!([2, 0]));
        let restored = LayoutRevision::decode(&encoded).unwrap().saved.restore().unwrap();
        let ids: Vec<_> = restored.consoles.iter().map(|(id, _)| *id).collect();
        assert_eq!(restored.layout.minimized(), [ids[2], ids[0]]);
        assert_eq!(restored.selected, Some(ids[1]));
        // Nothing minimized: no key, the file is what the previous build wrote.
        let (plain, _) = three_consoles();
        let saved = SavedLayout::capture_with(&plain, None, |_| SavedConsole::Terminal).unwrap();
        assert!(LayoutRevision { revision: 1, saved }.encode().get("minimized").is_none());
    }

    /// The layout as nested text: leaves by their label, so two layouts with
    /// different ids but the same arrangement compare equal.
    fn arrangement(layout: &Layout, node: NodeId, label: &dyn Fn(ConsoleId) -> String) -> String {
        match node {
            NodeId::Console(id) => label(id),
            NodeId::Split(id) => {
                let branch = layout.branch(id).unwrap();
                format!(
                    "({:?} {:.4} {} {})",
                    branch.axis,
                    branch.ratio,
                    arrangement(layout, branch.first, label),
                    arrangement(layout, branch.second, label)
                )
            }
        }
    }

    #[test]
    fn a_moved_layout_saves_and_restores_with_titles_selection_and_dock_state_on_their_panes() {
        use crate::pane_layout::{Edge, MoveTarget};
        let mut layout = Layout::default();
        let a = layout.open_first().unwrap();
        let (b, outer) = layout.split(a, Axis::Vertical).unwrap();
        let (c, _) = layout.split(b, Axis::Horizontal).unwrap();
        let (d, _) = layout.split(a, Axis::Horizontal).unwrap();
        assert!(layout.resize(outer, 0.35));
        let name = |id: ConsoleId| {
            ["a", "b", "c", "d"][[a, b, c, d].iter().position(|x| *x == id).unwrap()].to_owned()
        };
        let title_of = |id: ConsoleId| (id != b).then(|| format!("title {}", name(id)));
        assert!(layout.minimize(d));
        // Moving changes the order panes are saved in: every title, the
        // selection and the minimized one must follow its own pane.
        for target in [
            MoveTarget::Beside(a, Edge::Below),
            MoveTarget::Workspace(Edge::Left),
            MoveTarget::Swap(b),
        ] {
            for moved in [c, d, a] {
                let mut layout = layout.clone();
                layout.move_console(moved, target).unwrap();
                let before = arrangement(&layout, layout.root().unwrap(), &name);
                let saved = SavedLayout::capture_titled(
                    &layout,
                    Some(c),
                    |_| SavedConsole::Terminal,
                    title_of,
                )
                .unwrap();
                let encoded = LayoutRevision { revision: 5, saved }.encode();
                let restored =
                    LayoutRevision::decode(&encoded).unwrap().saved.restore().unwrap();
                // Restored ids are new; map them back through the saved leaf order.
                let order = layout.consoles();
                let back = |id: ConsoleId| {
                    let at = restored.consoles.iter().position(|(x, _)| *x == id).unwrap();
                    name(order[at])
                };
                assert_eq!(
                    arrangement(&restored.layout, restored.layout.root().unwrap(), &back),
                    before,
                    "{target:?} of {}",
                    name(moved)
                );
                for (id, title) in &restored.titles {
                    assert_eq!(*title, format!("title {}", back(*id)));
                }
                assert_eq!(restored.titles.len(), 3, "every title but b's");
                assert_eq!(restored.selected.map(back), Some("c".into()));
                assert_eq!(
                    restored.layout.minimized().iter().map(|id| back(*id)).collect::<Vec<_>>(),
                    ["d"]
                );
            }
        }
    }

    #[test]
    fn a_saved_selection_that_is_minimized_moves_to_a_shown_console() {
        let (mut layout, [first, second, third]) = three_consoles();
        layout.minimize(second);
        let saved =
            SavedLayout::capture_with(&layout, Some(second), |_| SavedConsole::Terminal).unwrap();
        let restored = saved.restore().unwrap();
        let ids: Vec<_> = restored.consoles.iter().map(|(id, _)| *id).collect();
        assert_eq!(restored.selected, Some(ids[2]), "the next shown console");
        // Everything minimized: nothing is selected.
        layout.minimize(first);
        layout.minimize(third);
        let saved =
            SavedLayout::capture_with(&layout, Some(second), |_| SavedConsole::Terminal).unwrap();
        let restored = saved.restore().unwrap();
        assert_eq!(restored.selected, None);
        assert_eq!(restored.layout.minimized().len(), 3);
    }

    #[test]
    fn a_damaged_minimized_value_drops_the_value_never_the_layout() {
        let base = |minimized: Value| {
            json!({
                "revision": 1,
                "nodes": [{"split": "vertical", "ratio": 5000}, {"terminal": true}, {"terminal": true}],
                "selected": 0,
                "minimized": minimized,
            })
        };
        for damaged in [
            json!("1"),
            json!(7),
            json!({"a": 1}),
            json!(null),
            json!([-1]),
            json!([2]),
            json!(["x", 1.5, null]),
        ] {
            let loaded = LayoutRevision::decode(&base(damaged.clone())).unwrap();
            assert!(loaded.saved.restore().unwrap().layout.minimized().is_empty(), "{damaged}");
        }
        let loaded = LayoutRevision::decode(&base(json!([1, 1, 9, "x", 0]))).unwrap();
        assert_eq!(loaded.saved.minimized, [1, 0], "repeats and strays are dropped");
        // A build that ignores the key reads the same nodes.
        let mut without = base(json!([1]));
        without.as_object_mut().unwrap().remove("minimized");
        assert_eq!(
            LayoutRevision::decode(&without).unwrap().saved.nodes,
            LayoutRevision::decode(&base(json!([1]))).unwrap().saved.nodes
        );
    }

    #[test]
    fn sixty_four_minimized_consoles_stay_inside_the_limits() {
        let mut layout = Layout::default();
        let mut last = layout.open_first().unwrap();
        for _ in 1..MAX_SAVED_CONSOLES {
            last = layout.split(last, Axis::Vertical).unwrap().0;
        }
        for id in layout.consoles() {
            layout.minimize(id);
        }
        let saved = SavedLayout::capture_with(&layout, None, |_| SavedConsole::Terminal).unwrap();
        assert_eq!(saved.minimized.len(), MAX_SAVED_CONSOLES);
        let text = serde_json::to_string(&LayoutRevision { revision: 1, saved }.encode()).unwrap();
        assert!(text.len() < 16 * 1024, "{} bytes", text.len());
    }

    #[test]
    fn start_folders_round_trip_only_for_plain_terminals_and_leave_no_key_when_none() {
        let (layout, ids) = titled_layout();
        let kind = |id: ConsoleId| {
            if id == ids[0] {
                SavedConsole::Project(Some((0, 42, 100, 11)))
            } else {
                SavedConsole::Terminal
            }
        };
        let folder = |id: ConsoleId| Some(std::path::PathBuf::from(abs(&format!("/work/{}", id.serial()))));
        let saved =
            SavedLayout::capture_placed(&layout, None, kind, |_| None, folder).unwrap();
        // The project console's folder is not kept, the two terminals' are.
        assert_eq!(saved.cwds.len(), 2);
        assert!(saved.cwds.iter().all(|(index, _)| *index != 0));
        let encoded = LayoutRevision { revision: 4, saved }.encode();
        assert_eq!(encoded["cwds"].as_array().unwrap().len(), 2);
        let loaded = LayoutRevision::decode(&encoded).unwrap();
        let restored = loaded.saved.restore().unwrap();
        assert_eq!(restored.cwds.len(), 2);
        for (id, path) in &restored.cwds {
            assert!(restored.terminals.contains(id));
            assert!(path.starts_with(abs("/work")));
        }
        // No folders: no key, the file is what the previous build wrote.
        let none = SavedLayout::capture_with(&layout, None, kind).unwrap();
        assert!(LayoutRevision { revision: 1, saved: none }.encode().get("cwds").is_none());
        // A file from before start folders loads with none.
        let mut old = encoded.clone();
        old.as_object_mut().unwrap().remove("cwds");
        assert!(LayoutRevision::decode(&old).unwrap().saved.restore().unwrap().cwds.is_empty());
    }

    #[test]
    fn damaged_start_folders_are_dropped_one_at_a_time_never_the_layout() {
        let (layout, ids) = titled_layout();
        let saved = SavedLayout::capture_with(&layout, None, |id| {
            if id == ids[0] {
                SavedConsole::Project(None)
            } else {
                SavedConsole::Terminal
            }
        })
        .unwrap();
        let base = LayoutRevision { revision: 1, saved }.encode();
        let with = |cwds: Value| {
            let mut value = base.clone();
            value["cwds"] = cwds;
            LayoutRevision::decode(&value).unwrap()
        };
        let long = abs(&format!("/{}", "x".repeat(MAX_CWD_BYTES)));
        for damaged in [
            json!("text"),
            json!(7),
            json!({"1": "/a"}),
            json!([[1]]),
            json!([[1, 5]]),
            json!([["1", "/a"]]),
            json!([[1, "relative"]]),
            json!([[0, abs("/project/console")]]),
            json!([[9, abs("/past/the/end")]]),
            json!([[1, abs("/ctl\u{7}x")]]),
            json!([[1, long]]),
        ] {
            let loaded = with(damaged.clone());
            assert!(loaded.saved.restore().unwrap().cwds.is_empty(), "{damaged}");
            assert_eq!(loaded.saved.restore().unwrap().layout.consoles().len(), 3);
        }
        // Good entries survive their damaged neighbours; a repeat is dropped.
        let loaded = with(json!([
            [1, abs("/ok/a")],
            [1, abs("/ok/b")],
            "junk",
            [2, abs("/ok/c")],
            [0, abs("/no")]
        ]));
        let restored = loaded.saved.restore().unwrap();
        let paths: Vec<_> = restored.cwds.iter().map(|(_, path)| path.to_str().unwrap()).collect();
        assert_eq!(paths, [abs("/ok/a"), abs("/ok/c")]);
    }

    #[test]
    fn sixty_four_maximal_start_folders_stay_far_inside_the_preferences_size_cap() {
        let mut layout = Layout::default();
        let mut last = layout.open_first().unwrap();
        for _ in 1..MAX_SAVED_CONSOLES {
            last = layout.split(last, Axis::Vertical).unwrap().0;
        }
        let root = abs("/");
        let long = format!("{root}{}", "d".repeat(MAX_CWD_BYTES - root.len()));
        let saved = SavedLayout::capture_placed(
            &layout,
            None,
            |_| SavedConsole::Terminal,
            |_| None,
            |_| Some(std::path::PathBuf::from(&long)),
        )
        .unwrap();
        assert_eq!(saved.cwds.len(), MAX_SAVED_CONSOLES);
        let text = serde_json::to_string(&LayoutRevision { revision: 1, saved }.encode()).unwrap();
        assert!(text.len() < 80 * 1024, "{} bytes", text.len());
        // One byte over the limit is not kept at all.
        let over = format!("{long}d");
        let saved = SavedLayout::capture_placed(
            &layout,
            None,
            |_| SavedConsole::Terminal,
            |_| None,
            |_| Some(std::path::PathBuf::from(&over)),
        )
        .unwrap();
        assert!(saved.cwds.is_empty());
    }

    /// Three workspaces: the first with two project consoles, the second with
    /// one terminal, the third with two terminals (one minimized). Ids continue
    /// across them as the window keeps them.
    fn three_workspaces() -> Vec<(String, Layout, Option<ConsoleId>)> {
        let mut first = Layout::default();
        let a = first.open_first().unwrap();
        let (b, _) = first.split(a, Axis::Vertical).unwrap();
        let mut second = Layout::starting_after(first.last_id());
        let c = second.open_first().unwrap();
        let mut third = Layout::starting_after(second.last_id());
        let d = third.open_first().unwrap();
        let (e, _) = third.split(d, Axis::Horizontal).unwrap();
        third.minimize(d);
        vec![
            ("Workspace 1".to_owned(), first, Some(b)),
            ("Build".to_owned(), second, Some(c)),
            ("Logs".to_owned(), third, Some(e)),
        ]
    }

    fn capture_three(
        spaces: &[(String, Layout, Option<ConsoleId>)],
        current: usize,
    ) -> SavedLayout {
        use crate::dynamic_panes::harness_resume::Harness;
        let views: Vec<(&str, &Layout, Option<ConsoleId>)> = spaces
            .iter()
            .map(|(name, layout, selected)| (name.as_str(), layout, *selected))
            .collect();
        let first: Vec<ConsoleId> = spaces[0].1.consoles();
        SavedLayout::capture_workspaces(
            &views,
            current,
            |id| {
                if first.contains(&id) {
                    SavedConsole::Project(Some((0, 42, 100, 11)))
                } else {
                    SavedConsole::Terminal
                }
            },
            |id| Some(format!("title {}", id.serial())),
            |id| (!first.contains(&id)).then(|| std::path::PathBuf::from(abs(&format!("/w/{}", id.serial())))),
            |id| (id.serial() % 2 == 1).then(|| Record::new(Harness::Codex, None, true)),
        )
        .unwrap()
    }

    #[test]
    fn several_workspaces_round_trip_with_their_own_lists_names_and_the_shown_one() {
        let spaces = three_workspaces();
        let saved = capture_three(&spaces, 2);
        let encoded = LayoutRevision { revision: 6, saved: saved.clone() }.encode();
        // The first workspace is the layout a previous build reads; its default
        // name is not written.
        assert!(encoded.get("name").is_none());
        assert_eq!(encoded["nodes"].as_array().unwrap().len(), 3);
        assert_eq!(encoded["workspace"], json!(2));
        let others = encoded["workspaces"].as_array().unwrap();
        assert_eq!(others.len(), 2);
        assert_eq!(others[0]["name"], json!("Build"));
        assert_eq!(others[1]["minimized"], json!([0]));
        let loaded = LayoutRevision::decode(&encoded).unwrap();
        assert_eq!(loaded.saved, saved);
        let restored = loaded.saved.restore().unwrap();
        assert_eq!(restored.current, 2);
        assert_eq!(restored.workspaces.len(), 2);
        assert_eq!(restored.workspaces[1].0, "Logs");
        // Every console of the window has its own id.
        let mut ids: Vec<ConsoleId> = restored.consoles.iter().map(|(id, _)| *id).collect();
        for (_, space) in &restored.workspaces {
            ids.extend(space.consoles.iter().map(|(id, _)| *id));
        }
        let count = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!((count, ids.len()), (5, 5));
        // Each list landed on its own workspace's consoles, in place.
        let logs = &restored.workspaces[1].1;
        assert_eq!(logs.layout.minimized(), [logs.consoles[0].0]);
        assert_eq!(logs.selected, Some(logs.consoles[1].0));
        assert_eq!(logs.terminals.len(), 2);
        assert_eq!(logs.cwds.len(), 2);
        assert!(restored.cwds.is_empty(), "project consoles keep no folder");
        assert_eq!(restored.titles.len(), 2);
    }

    #[test]
    fn a_harness_session_belongs_to_the_console_of_its_own_workspace() {
        use crate::dynamic_panes::harness_resume::Harness;
        let spaces = three_workspaces();
        let target = spaces[1].1.consoles()[0];
        let views: Vec<(&str, &Layout, Option<ConsoleId>)> =
            spaces.iter().map(|(n, l, s)| (n.as_str(), l, *s)).collect();
        let record = Record::new(Harness::Claude, Some("3f2c8d4e-1b2a-4c5d-9e8f-0a1b2c3d4e5f"), false);
        let saved = SavedLayout::capture_workspaces(
            &views,
            0,
            |_| SavedConsole::Terminal,
            |_| None,
            |_| None,
            |id| (id == target).then(|| record.clone()),
        )
        .unwrap();
        let encoded = LayoutRevision { revision: 1, saved }.encode();
        // Index 0 of the second workspace, not of the first.
        assert!(encoded.get("sessions").is_none());
        assert_eq!(encoded["workspaces"][0]["sessions"][0][0], json!(0));
        let restored = LayoutRevision::decode(&encoded).unwrap().saved.restore().unwrap();
        assert!(restored.sessions.is_empty());
        let build = &restored.workspaces[0].1;
        assert_eq!(build.sessions, [(build.consoles[0].0, record)]);
    }

    #[test]
    fn one_default_workspace_writes_the_file_of_before_and_an_old_file_is_one_workspace() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        layout.split(first, Axis::Vertical).unwrap();
        let single = SavedLayout::capture_workspaces(
            &[("Workspace 1", &layout, Some(first))],
            0,
            |_| SavedConsole::Terminal,
            |_| None,
            |_| None,
            |_| None,
        )
        .unwrap();
        let plain = SavedLayout::capture_with(&layout, Some(first), |_| SavedConsole::Terminal).unwrap();
        assert_eq!(single, plain);
        let encoded = LayoutRevision { revision: 2, saved: single }.encode();
        for key in ["name", "workspaces", "workspace"] {
            assert!(encoded.get(key).is_none(), "{key}");
        }
        // A renamed single workspace keeps its name, and only that.
        let named = SavedLayout::capture_workspaces(
            &[("  Main\n", &layout, None)],
            0,
            |_| SavedConsole::Terminal,
            |_| None,
            |_| None,
            |_| None,
        )
        .unwrap();
        let encoded = LayoutRevision { revision: 2, saved: named }.encode();
        assert_eq!(encoded["name"], json!("Main"));
        assert!(encoded.get("workspaces").is_none());
        // A file from before workspaces: one workspace, shown, without a name.
        let old = json!({"revision": 4, "nodes": [{"project": null}], "selected": 0});
        let restored = LayoutRevision::decode(&old).unwrap().saved.restore().unwrap();
        assert!(restored.workspaces.is_empty());
        assert_eq!((restored.current, restored.name), (0, None));
        assert_eq!(restored.consoles.len(), 1);
    }

    #[test]
    fn a_damaged_workspace_entry_drops_itself_never_the_window() {
        let good = |name: &str| json!({"name": name, "nodes": [{"terminal": true}], "selected": 0});
        let base = |workspaces: Value, shown: Value| {
            json!({
                "revision": 1,
                "nodes": [{"terminal": true}],
                "selected": 0,
                "workspaces": workspaces,
                "workspace": shown,
            })
        };
        for damaged in [json!("text"), json!(7), json!({"0": {}}), json!(null)] {
            let loaded = LayoutRevision::decode(&base(damaged.clone(), json!(1))).unwrap();
            let restored = loaded.saved.restore().unwrap();
            assert!(restored.workspaces.is_empty(), "{damaged}");
            assert_eq!(restored.current, 0, "{damaged}");
        }
        let entries = json!([
            "not an object",
            {"name": "bad nodes", "nodes": "x"},
            {"name": "bad selection", "nodes": [{"terminal": true}], "selected": 4},
            {"name": "unfinished tree", "nodes": [{"split": "vertical", "ratio": 5000}], "selected": null},
            good("Kept"),
            {"name": 5, "nodes": [], "selected": null, "titles": "junk"},
            good(&"x".repeat(300)),
        ]);
        // The shown index names the raw entry: 5 is "Kept" (entry 4, plus one).
        let loaded = LayoutRevision::decode(&base(entries.clone(), json!(5))).unwrap();
        let names: Vec<_> = loaded.saved.workspaces.iter().map(|(name, _)| name.chars().count()).collect();
        assert_eq!(names, [4, 0, MAX_TITLE_CHARS], "a damaged name is empty, a long one is cut");
        assert_eq!(loaded.saved.current, 1);
        let restored = loaded.saved.restore().unwrap();
        assert_eq!(restored.workspaces.len(), 3);
        assert!(restored.workspaces[1].1.consoles.is_empty(), "an empty workspace stays");
        // Pointing at a dropped entry, or damaged, shows the first.
        for shown in [json!(2), json!(-1), json!("1"), json!(99)] {
            let loaded = LayoutRevision::decode(&base(entries.clone(), shown.clone())).unwrap();
            assert_eq!(loaded.saved.current, 0, "{shown}");
        }
        // A damaged first workspace is still a damaged layout, as before.
        let mut broken = base(json!([good("Kept")]), json!(1));
        broken["nodes"] = json!("x");
        assert!(LayoutRevision::decode(&broken).is_err());
    }

    #[test]
    fn all_workspaces_together_keep_the_sixty_four_pane_limit_and_the_workspace_cap() {
        // Capture: 64 panes spread over workspaces save; one more does not.
        let mut layouts = Vec::new();
        let mut last_id = 0;
        for size in [30, 30, 4] {
            let mut layout = Layout::starting_after(last_id);
            let mut leaf = layout.open_first().unwrap();
            for _ in 1..size {
                leaf = layout.split(leaf, Axis::Vertical).unwrap().0;
            }
            last_id = layout.last_id();
            layouts.push(layout);
        }
        let views: Vec<(&str, &Layout, Option<ConsoleId>)> =
            layouts.iter().map(|layout| ("w", layout, None)).collect();
        let capture = |views: &[(&str, &Layout, Option<ConsoleId>)]| {
            SavedLayout::capture_workspaces(views, 0, |_| SavedConsole::Terminal, |_| None, |_| None, |_| None)
        };
        let saved = capture(&views).unwrap();
        let encoded = LayoutRevision { revision: 1, saved }.encode();
        let mut extra = Layout::starting_after(last_id);
        extra.open_first().unwrap();
        let mut over = views.clone();
        over.push(("one more", &extra, None));
        assert!(capture(&over).is_err());
        // Read: a workspace that would pass 64 panes is dropped, the rest kept.
        let mut value = encoded.clone();
        value["workspaces"].as_array_mut().unwrap().push(json!({
            "name": "too many", "nodes": [{"terminal": true}], "selected": null
        }));
        let loaded = LayoutRevision::decode(&value).unwrap();
        assert_eq!(loaded.saved.workspaces.len(), 2);
        // Read: entries past the cap of workspaces are dropped.
        let mut value = json!({"revision": 1, "nodes": [], "selected": null});
        value["workspaces"] = (0..20)
            .map(|index| json!({"name": format!("w{index}"), "nodes": [], "selected": null}))
            .collect();
        let loaded = LayoutRevision::decode(&value).unwrap();
        assert_eq!(loaded.saved.workspaces.len(), MAX_WORKSPACES - 1);
    }

    #[test]
    fn nine_full_workspaces_at_their_largest_stay_inside_the_preferences_size_cap() {
        use crate::dynamic_panes::harness_resume::Harness;
        let mut layouts = Vec::new();
        let mut last_id = 0;
        // 64 panes over nine workspaces: seven of seven and two of eight.
        for size in [7, 7, 7, 7, 7, 7, 7, 8, 7] {
            let mut layout = Layout::starting_after(last_id);
            let mut leaf = layout.open_first().unwrap();
            for _ in 1..size {
                leaf = layout.split(leaf, Axis::Vertical).unwrap().0;
            }
            for id in layout.consoles() {
                layout.minimize(id);
            }
            last_id = layout.last_id();
            layouts.push(layout);
        }
        let total: usize = layouts.iter().map(|layout| layout.consoles().len()).sum();
        assert_eq!(total, MAX_SAVED_CONSOLES);
        let name = "😀".repeat(100);
        let views: Vec<(&str, &Layout, Option<ConsoleId>)> =
            layouts.iter().map(|layout| (name.as_str(), layout, None)).collect();
        let root = abs("/");
        let folder = std::path::PathBuf::from(format!("{root}{}", "d".repeat(MAX_CWD_BYTES - root.len())));
        let id = "a".repeat(128);
        let saved = SavedLayout::capture_workspaces(
            &views,
            8,
            |_| SavedConsole::Terminal,
            |_| Some("😀".repeat(100)),
            |_| Some(folder.clone()),
            |_| Some(Record::new(Harness::Prime, Some(&id), false)),
        )
        .unwrap();
        let text = LayoutRevision { revision: 1, saved }.encode().to_string();
        assert!(text.len() < 160 * 1024, "{} bytes against 256 KiB", text.len());
        let loaded = LayoutRevision::decode(&serde_json::from_str(&text).unwrap()).unwrap();
        assert_eq!(loaded.saved.workspaces.len(), 8);
        assert_eq!(loaded.saved.current, 8);
    }

    #[test]
    fn a_project_or_terminal_in_a_hidden_workspace_counts_for_the_file() {
        let spaces = three_workspaces();
        let views: Vec<(&str, &Layout, Option<ConsoleId>)> =
            spaces.iter().map(|(n, l, s)| (n.as_str(), l, *s)).collect();
        let hidden = spaces[2].1.consoles()[0];
        let identity = (9, 9, 9, 9);
        let saved = SavedLayout::capture_workspaces(
            &views,
            0,
            |id| {
                if id == hidden {
                    SavedConsole::Project(Some(identity))
                } else if spaces[1].1.contains(id) {
                    SavedConsole::Terminal
                } else {
                    SavedConsole::Project(None)
                }
            },
            |_| None,
            |_| None,
            |_| None,
        )
        .unwrap();
        assert!(saved.contains_project(identity));
        assert!(saved.has_terminal());
        assert!(!saved.nodes.contains(&SavedNode::Terminal), "the first workspace has none");
    }
}
