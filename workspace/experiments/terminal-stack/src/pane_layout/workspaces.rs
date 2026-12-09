//! Several named arrangements of panes in one window, shown one at a time.
//!
//! The shown workspace's layout lives with the caller (the main loop keeps
//! working on one `Layout`); the others wait here with their name, their tree
//! and the console that was selected in them. Switching exchanges the two.
//! Every layout of the window draws its ids from one sequence: before a layout
//! hands out an id again (it is shown, or a console moves into it) it is raised
//! past the highest id any workspace of the window has used, closed ones
//! included, so a console id is never reused for another console.

use super::{Close, ConsoleId, Layout, MoveError};

/// The most workspaces one window holds; the Ctrl+Shift+1 to 9 chords reach each.
pub const MAX_WORKSPACES: usize = 9;

#[derive(Clone, Debug)]
struct Slot {
    name: String,
    /// Empty for the shown workspace: its layout is the caller's.
    layout: Layout,
    selected: Option<ConsoleId>,
    /// The consoles of a hidden workspace, kept while it is hidden (its tree
    /// does not change then), so a per-turn look at them allocates nothing.
    members: Vec<ConsoleId>,
}

impl Slot {
    fn new(name: String) -> Self {
        Self {
            name,
            layout: Layout::default(),
            selected: None,
            members: Vec::new(),
        }
    }
}

/// What closing a workspace left to do: end these consoles' sessions, and
/// select `selected` in the workspace now shown (when it changed).
#[derive(Debug, PartialEq, Eq)]
pub struct Closed {
    pub consoles: Vec<ConsoleId>,
    /// `Some` when the closed workspace was the shown one: the selection of the
    /// workspace shown in its place.
    pub shown: Option<Option<ConsoleId>>,
}

#[derive(Clone, Debug)]
pub struct Workspaces {
    slots: Vec<Slot>,
    current: usize,
    /// The highest id any layout of the window has handed out.
    high_water: u64,
}

impl Default for Workspaces {
    fn default() -> Self {
        Self {
            slots: vec![Slot::new(default_name(0))],
            current: 0,
            high_water: 0,
        }
    }
}

/// The name a new workspace gets from its position ("Workspace 1").
pub fn default_name(index: usize) -> String {
    format!("Workspace {}", index + 1)
}

impl Workspaces {
    /// The window's workspaces as restored: each name, layout and selection, in
    /// order, and which one is shown. Returns the shown one's layout and
    /// selection for the caller to keep. The layouts must already use disjoint
    /// ids (see `Layout::starting_after`). An empty list is one empty workspace.
    pub fn restore(
        spaces: Vec<(String, Layout, Option<ConsoleId>)>,
        current: usize,
    ) -> (Self, Layout, Option<ConsoleId>) {
        let mut this = Self {
            slots: Vec::new(),
            current: 0,
            high_water: 0,
        };
        for (name, layout, selected) in spaces.into_iter().take(MAX_WORKSPACES) {
            this.high_water = this.high_water.max(layout.last_id());
            let members = layout.consoles();
            this.slots.push(Slot {
                name,
                layout,
                selected,
                members,
            });
        }
        if this.slots.is_empty() {
            this.slots.push(Slot::new(default_name(0)));
        }
        this.current = current.min(this.slots.len() - 1);
        let slot = &mut this.slots[this.current];
        let mut shown = std::mem::take(&mut slot.layout);
        slot.members.clear();
        shown.raise_ids(this.high_water);
        let selected = slot.selected.take();
        (this, shown, selected)
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }

    pub fn current(&self) -> usize {
        self.current
    }

    pub fn name(&self, index: usize) -> Option<&str> {
        self.slots.get(index).map(|slot| slot.name.as_str())
    }

    /// Every workspace's name, in order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.slots.iter().map(|slot| slot.name.as_str())
    }

    /// Whether another workspace can be added.
    pub fn can_add(&self) -> bool {
        self.slots.len() < MAX_WORKSPACES
    }

    /// The consoles of a hidden workspace (none for the shown one, whose
    /// consoles are in the caller's layout).
    pub fn hidden_members(&self, index: usize) -> &[ConsoleId] {
        self.slots
            .get(index)
            .filter(|_| index != self.current)
            .map_or(&[], |slot| slot.members.as_slice())
    }

    /// How many consoles the hidden workspaces hold together.
    pub fn hidden_total(&self) -> usize {
        (0..self.slots.len())
            .map(|index| self.hidden_members(index).len())
            .sum()
    }

    /// How many consoles all workspaces hold together.
    #[cfg(test)]
    pub fn total(&self, shown: &Layout) -> usize {
        shown.consoles().len() + self.hidden_total()
    }

    /// The layout and selection of a hidden workspace, for saving.
    pub fn hidden(&self, index: usize) -> Option<(&Layout, Option<ConsoleId>)> {
        self.slots
            .get(index)
            .filter(|_| index != self.current)
            .map(|slot| (&slot.layout, slot.selected))
    }

    fn note_ids(&mut self, shown: &Layout) {
        self.high_water = self.high_water.max(shown.last_id());
    }

    /// Shows workspace `to`: the shown layout and selection are put away and
    /// `to`'s come back. Returns the selection to restore, or `None` when `to`
    /// is the shown workspace or does not exist.
    pub fn switch(
        &mut self,
        to: usize,
        shown: &mut Layout,
        selected: Option<ConsoleId>,
    ) -> Option<Option<ConsoleId>> {
        if to == self.current || to >= self.slots.len() {
            return None;
        }
        self.note_ids(shown);
        let leaving = &mut self.slots[self.current];
        leaving.layout = std::mem::take(shown);
        leaving.selected = selected.filter(|id| leaving.layout.contains(*id));
        leaving.members = leaving.layout.consoles();
        let arriving = &mut self.slots[to];
        *shown = std::mem::take(&mut arriving.layout);
        arriving.members.clear();
        shown.raise_ids(self.high_water);
        self.current = to;
        Some(arriving.selected.take().filter(|id| {
            shown.contains(*id) && !shown.is_minimized(*id)
        }))
    }

    /// The workspace after (or before) the shown one, wrapping around; `None`
    /// with only one.
    pub fn step(&self, forward: bool) -> Option<usize> {
        let len = self.slots.len();
        (len > 1).then(|| {
            if forward {
                (self.current + 1) % len
            } else {
                (self.current + len - 1) % len
            }
        })
    }

    /// Adds an empty workspace at the end, hidden, named for its position
    /// ("Workspace 3"), or for the next free number when a rename took that
    /// name. Returns its index, or `None` at the cap.
    pub fn add(&mut self) -> Option<usize> {
        if !self.can_add() {
            return None;
        }
        let name = (self.slots.len()..)
            .map(default_name)
            .find(|name| self.slots.iter().all(|slot| slot.name != *name))
            .expect("a free name");
        self.slots.push(Slot::new(name));
        Some(self.slots.len() - 1)
    }

    /// Renames a workspace. `name` is already cleaned by the caller; an empty
    /// one gives the workspace its default name back. Returns whether it changed.
    pub fn rename(&mut self, index: usize, name: &str) -> bool {
        let name = if name.is_empty() {
            default_name(index)
        } else {
            name.to_owned()
        };
        match self.slots.get_mut(index) {
            Some(slot) if slot.name != name => {
                slot.name = name;
                true
            }
            _ => false,
        }
    }

    /// Removes workspace `index` and returns its consoles, whose sessions the
    /// caller ends. Closing the shown one shows its neighbour (the one before
    /// it, else the one after). The last workspace cannot be closed.
    pub fn close(
        &mut self,
        index: usize,
        shown: &mut Layout,
        selected: Option<ConsoleId>,
    ) -> Option<Closed> {
        if self.slots.len() < 2 || index >= self.slots.len() {
            return None;
        }
        self.note_ids(shown);
        let mut showing = None;
        if index == self.current {
            let neighbour = if index > 0 { index - 1 } else { index + 1 };
            showing = Some(self.switch(neighbour, shown, selected).unwrap_or(None));
        }
        let slot = self.slots.remove(index);
        if index < self.current {
            self.current -= 1;
        }
        Some(Closed {
            consoles: slot.layout.consoles(),
            shown: showing,
        })
    }

    /// Moves a console of the shown layout into hidden workspace `to`, keeping
    /// its id (so its session, title and state go with it). It arrives beside
    /// that workspace's tree and becomes its selection. Returns what the shown
    /// layout's close reported, for the caller to move the selection.
    pub fn move_console(
        &mut self,
        console: ConsoleId,
        to: usize,
        shown: &mut Layout,
    ) -> Result<Close, MoveError> {
        if to == self.current || to >= self.slots.len() || !shown.contains(console) {
            return Err(MoveError::Unknown);
        }
        self.note_ids(shown);
        let high_water = self.high_water;
        let target = &mut self.slots[to];
        let mut arrived = target.layout.clone();
        arrived.raise_ids(high_water);
        arrived.adopt(console)?;
        let close = shown.close(console).ok_or(MoveError::Unknown)?;
        target.layout = arrived;
        target.selected = Some(console);
        target.members = target.layout.consoles();
        self.high_water = self.high_water.max(target.layout.last_id());
        Ok(close)
    }
}

#[cfg(test)]
mod tests {
    use super::super::Axis;
    use super::*;

    /// One window: workspace 1 with two consoles, workspace 2 with one.
    fn two() -> (Workspaces, Layout, [ConsoleId; 3]) {
        let mut spaces = Workspaces::default();
        let mut shown = Layout::default();
        let a = shown.open_first().unwrap();
        let (b, _) = shown.split(a, Axis::Vertical).unwrap();
        let second = spaces.add().unwrap();
        assert_eq!(spaces.switch(second, &mut shown, Some(b)), Some(None));
        let c = shown.open_first().unwrap();
        (spaces, shown, [a, b, c])
    }

    #[test]
    fn each_workspace_keeps_its_own_tree_selection_zoom_and_dock() {
        let (mut spaces, mut shown, [a, b, c]) = two();
        assert_eq!(spaces.len(), 2);
        assert_eq!(spaces.current(), 1);
        assert_eq!(spaces.name(1), Some("Workspace 2"));
        assert_eq!(shown.consoles(), [c]);
        assert_eq!(spaces.hidden_members(0), [a, b]);
        assert_eq!(spaces.total(&shown), 3);
        // Back to the first: its selection, then zoom and a minimized pane stay
        // with it across another round trip.
        assert_eq!(spaces.switch(0, &mut shown, Some(c)), Some(Some(b)));
        assert_eq!(shown.consoles(), [a, b]);
        assert!(shown.zoom(a));
        assert!(shown.minimize(b));
        assert_eq!(spaces.switch(1, &mut shown, Some(a)), Some(Some(c)));
        assert_eq!(spaces.hidden_members(0), [a, b]);
        assert_eq!(spaces.switch(0, &mut shown, Some(c)), Some(Some(a)));
        assert_eq!(shown.zoomed(), Some(a));
        assert_eq!(shown.minimized(), [b]);
        // The shown one and a missing one are no switch.
        assert_eq!(spaces.switch(0, &mut shown, Some(a)), None);
        assert_eq!(spaces.switch(5, &mut shown, Some(a)), None);
        assert_eq!(spaces.hidden_members(0), [] as [ConsoleId; 0], "the shown one lists nothing");
    }

    #[test]
    fn a_selection_that_was_minimized_or_left_is_not_restored() {
        let (mut spaces, mut shown, [a, _, c]) = two();
        spaces.switch(0, &mut shown, Some(c));
        assert!(shown.minimize(a));
        assert_eq!(spaces.switch(1, &mut shown, Some(a)), Some(Some(c)));
        assert_eq!(spaces.switch(0, &mut shown, Some(c)), Some(None));
        // A stale id handed in is not kept either.
        assert_eq!(spaces.switch(1, &mut shown, Some(c)), Some(Some(c)));
        assert_eq!(spaces.switch(0, &mut shown, Some(c)), Some(None));
    }

    #[test]
    fn ids_stay_unique_across_workspaces_and_after_a_close() {
        let (mut spaces, mut shown, [a, b, c]) = two();
        let mut seen = vec![a, b, c];
        // Splitting in either workspace never repeats an id.
        for to in [0, 1, 0, 1] {
            let selected = shown.consoles()[0];
            spaces.switch(to, &mut shown, Some(selected));
            let (fresh, _) = shown.split(shown.consoles()[0], Axis::Horizontal).unwrap();
            assert!(!seen.contains(&fresh), "{fresh:?} reused");
            seen.push(fresh);
        }
        // A closed workspace's ids are not handed out again.
        let third = spaces.add().unwrap();
        spaces.switch(third, &mut shown, None);
        for _ in 0..3 {
            let id = match shown.consoles().first() {
                None => shown.open_first().unwrap(),
                Some(&first) => shown.split(first, Axis::Vertical).unwrap().0,
            };
            seen.push(id);
        }
        let closed = spaces.close(third, &mut shown, None).unwrap();
        assert_eq!(closed.consoles.len(), 3);
        let (fresh, _) = shown.split(shown.consoles()[0], Axis::Vertical).unwrap();
        assert!(!seen.contains(&fresh));
    }

    #[test]
    fn closing_shows_the_neighbour_and_the_last_one_stays() {
        let (mut spaces, mut shown, [a, b, c]) = two();
        let third = spaces.add().unwrap();
        assert_eq!(spaces.name(third), Some("Workspace 3"));
        // Closing a hidden one before the shown one keeps the shown one.
        let closed = spaces.close(0, &mut shown, Some(c)).unwrap();
        assert_eq!(closed.consoles, [a, b]);
        assert_eq!(closed.shown, None);
        assert_eq!(spaces.current(), 0);
        assert_eq!(shown.consoles(), [c]);
        assert_eq!(spaces.name(0), Some("Workspace 2"));
        // Closing the shown one shows the one before it, else the one after.
        let closed = spaces.close(0, &mut shown, Some(c)).unwrap();
        assert_eq!(closed.consoles, [c]);
        assert_eq!(closed.shown, Some(None));
        assert_eq!(spaces.len(), 1);
        assert_eq!(spaces.name(0), Some("Workspace 3"));
        assert!(shown.consoles().is_empty());
        assert_eq!(spaces.close(0, &mut shown, None), None, "the last one stays");
        // A new one is named for its position, or past a name already taken.
        assert_eq!(spaces.add(), Some(1));
        assert_eq!(spaces.name(1), Some("Workspace 2"));
        assert_eq!(spaces.add(), Some(2));
        assert_eq!(spaces.name(2), Some("Workspace 4"));
    }

    #[test]
    fn adding_stops_at_the_cap_and_names_follow_renames() {
        let mut spaces = Workspaces::default();
        while spaces.add().is_some() {}
        assert_eq!(spaces.len(), MAX_WORKSPACES);
        assert!(!spaces.can_add());
        assert!(spaces.rename(2, "Build"));
        assert!(!spaces.rename(2, "Build"), "unchanged");
        assert!(spaces.rename(2, ""), "empty gives the default back");
        assert_eq!(spaces.name(2), Some("Workspace 3"));
        assert!(!spaces.rename(MAX_WORKSPACES, "x"));
        assert_eq!(spaces.step(true), Some(1));
        assert_eq!(spaces.step(false), Some(MAX_WORKSPACES - 1), "wraps");
        assert_eq!(Workspaces::default().step(true), None);
    }

    #[test]
    fn a_console_moves_to_another_workspace_with_its_id_and_selection() {
        let (mut spaces, mut shown, [a, b, c]) = two();
        spaces.switch(0, &mut shown, Some(c));
        shown.minimize(b);
        // The minimized one moves and arrives shown, beside the target's tree.
        let close = spaces.move_console(b, 1, &mut shown).unwrap();
        assert_eq!(close, Close::Remaining { neighbor: a });
        assert_eq!(shown.consoles(), [a]);
        assert!(shown.minimized().is_empty());
        assert_eq!(spaces.hidden_members(1), [c, b]);
        assert_eq!(spaces.total(&shown), 3);
        assert_eq!(spaces.switch(1, &mut shown, Some(a)), Some(Some(b)), "it is selected there");
        assert!(!shown.is_minimized(b));
        // Into an empty workspace it fills it; the last one out leaves its
        // workspace empty.
        let empty = spaces.add().unwrap();
        assert_eq!(spaces.move_console(b, empty, &mut shown), Ok(Close::Remaining { neighbor: c }));
        assert_eq!(spaces.move_console(c, empty, &mut shown), Ok(Close::Empty));
        assert_eq!(spaces.hidden_members(empty), [b, c]);
        assert!(shown.root().is_none());
        // Not to the shown one, not a stranger, not past the end.
        assert_eq!(spaces.move_console(a, 1, &mut shown), Err(MoveError::Unknown));
        assert_eq!(spaces.move_console(b, 9, &mut shown), Err(MoveError::Unknown));
    }

    #[test]
    fn a_zoomed_target_is_unzoomed_so_the_arrival_shows() {
        let (mut spaces, mut shown, [a, _, c]) = two();
        let (d, _) = shown.split(c, Axis::Vertical).unwrap();
        assert!(shown.zoom(d));
        spaces.switch(0, &mut shown, Some(d));
        spaces.move_console(a, 1, &mut shown).unwrap();
        spaces.switch(1, &mut shown, None);
        assert_eq!(shown.zoomed(), None);
        assert_eq!(shown.consoles(), [c, d, a]);
    }

    #[test]
    fn restoring_puts_the_shown_one_with_the_caller_and_clamps_the_index() {
        let mut first = Layout::default();
        let a = first.open_first().unwrap();
        let mut second = Layout::starting_after(first.last_id());
        let b = second.open_first().unwrap();
        assert_ne!(a, b);
        let spaces = vec![
            ("Main".to_owned(), first.clone(), Some(a)),
            ("Build".to_owned(), second.clone(), Some(b)),
        ];
        let (restored, shown, selected) = Workspaces::restore(spaces.clone(), 1);
        assert_eq!((restored.current(), selected), (1, Some(b)));
        assert_eq!(shown.consoles(), [b]);
        assert_eq!(restored.hidden_members(0), [a]);
        assert_eq!(restored.names().collect::<Vec<_>>(), ["Main", "Build"]);
        let (restored, shown, _) = Workspaces::restore(spaces, 7);
        assert_eq!(restored.current(), 1, "clamped to the last");
        assert_eq!(shown.consoles(), [b]);
        let (restored, shown, selected) = Workspaces::restore(Vec::new(), 0);
        assert_eq!((restored.len(), selected), (1, None));
        assert!(shown.root().is_none());
    }
}
