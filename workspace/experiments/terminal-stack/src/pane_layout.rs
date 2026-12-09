//! Standalone model for a future FLTK pane layout.
//!
//! Keep Frame, project and PTY ownership in a registry keyed by ConsoleId.
//! Each Split projects to a native FLTK Tile with two touching children.
//! Commit the divider's release position as a ratio keyed by SplitId.
//! Project zoom in a separate host, moving the existing console widget while
//! keeping the split tree and all sessions alive. Detach retained widgets
//! before clearing obsolete FLTK groups, which own and delete their children.

use std::collections::HashMap;

mod move_to;
mod workspaces;
pub use move_to::{Edge, MoveError, MoveTarget, DOCK_SHARE};
pub use workspaces::{default_name as default_workspace_name, Workspaces, MAX_WORKSPACES};

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ConsoleId(u64);

impl ConsoleId {
    pub(crate) fn serial(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SplitId(u64);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum NodeId {
    Console(ConsoleId),
    Split(SplitId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Axis {
    /// Horizontal divider, with a pane above and one below.
    Horizontal,
    /// Vertical divider, with a pane to the left and one to the right.
    Vertical,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    fn axis(self) -> Axis {
        match self {
            Self::Left | Self::Right => Axis::Vertical,
            Self::Up | Self::Down => Axis::Horizontal,
        }
    }

    fn forward(self) -> bool {
        matches!(self, Self::Right | Self::Down)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Order {
    Earlier,
    Later,
}

impl Order {
    pub fn adjacent_index(self, index: usize, len: usize) -> Option<usize> {
        match self {
            Self::Earlier => index.checked_sub(1),
            Self::Later => index.checked_add(1).filter(|next| *next < len),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Branch {
    pub axis: Axis,
    pub ratio: f64,
    pub first: NodeId,
    pub second: NodeId,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Close {
    Empty,
    Remaining { neighbor: ConsoleId },
}

#[derive(Clone, Debug)]
struct Entry {
    parent: Option<SplitId>,
    branch: Option<Branch>,
}

#[derive(Clone, Debug, Default)]
pub struct Layout {
    root: Option<NodeId>,
    zoomed: Option<ConsoleId>,
    /// Consoles minimized to the dock, in minimize order. They keep their place
    /// in the tree (so a restore returns each to its slot) and are left out of
    /// the projection, which is built from [`Layout::visible`].
    minimized: Vec<ConsoleId>,
    // Child links store IDs so lookup and destruction do not recurse on deep trees.
    nodes: HashMap<NodeId, Entry>,
    last_id: u64,
}

impl Layout {
    /// An empty layout whose ids continue after `last_id`, so the layouts of
    /// several workspaces in one window never hand out the same console id.
    pub fn starting_after(last_id: u64) -> Self {
        Self {
            last_id,
            ..Self::default()
        }
    }

    /// The highest id this layout has handed out (or was told about).
    pub fn last_id(&self) -> u64 {
        self.last_id
    }

    /// Makes the next id this layout hands out greater than `at_least`.
    pub fn raise_ids(&mut self, at_least: u64) {
        self.last_id = self.last_id.max(at_least);
    }

    /// Whether the console is in this layout (shown or minimized).
    pub fn contains(&self, console: ConsoleId) -> bool {
        self.nodes.contains_key(&NodeId::Console(console))
    }

    pub fn root(&self) -> Option<NodeId> {
        self.root
    }

    pub fn branch(&self, id: SplitId) -> Option<&Branch> {
        self.nodes.get(&NodeId::Split(id))?.branch.as_ref()
    }

    pub fn zoomed(&self) -> Option<ConsoleId> {
        self.zoomed
    }

    /// The minimized consoles, in the order they were minimized.
    pub fn minimized(&self) -> &[ConsoleId] {
        &self.minimized
    }

    pub fn is_minimized(&self, console: ConsoleId) -> bool {
        self.minimized.contains(&console)
    }

    /// Every console in tree order except the minimized ones.
    pub fn visible_consoles(&self) -> Vec<ConsoleId> {
        let mut consoles = self.consoles();
        consoles.retain(|id| !self.is_minimized(*id));
        consoles
    }

    /// Takes a console out of the tiling without closing it. A zoomed console
    /// is un-zoomed first. Returns whether anything changed.
    pub fn minimize(&mut self, console: ConsoleId) -> bool {
        if !self.nodes.contains_key(&NodeId::Console(console)) || self.is_minimized(console) {
            return false;
        }
        if self.zoomed == Some(console) {
            self.restore();
        }
        self.minimized.push(console);
        true
    }

    /// Returns a minimized console to its own slot.
    pub fn unminimize(&mut self, console: ConsoleId) -> bool {
        let before = self.minimized.len();
        self.minimized.retain(|id| *id != console);
        self.minimized.len() != before
    }

    pub fn unminimize_all(&mut self) -> bool {
        !std::mem::take(&mut self.minimized).is_empty()
    }

    /// The console that should take the selection when `console` leaves the
    /// tiling: the next visible one in tree order, else the previous.
    pub fn visible_neighbor(&self, console: ConsoleId) -> Option<ConsoleId> {
        let all = self.consoles();
        let at = all.iter().position(|id| *id == console)?;
        all[at + 1..]
            .iter()
            .chain(all[..at].iter().rev())
            .copied()
            .find(|id| !self.is_minimized(*id))
    }

    /// The tree as it is tiled: a copy without the minimized consoles, where a
    /// split that lost one side is replaced by the other. Console and split ids
    /// are unchanged, so a divider drag in the copy names the real split.
    pub fn visible(&self) -> Layout {
        let mut view = Layout {
            root: None,
            zoomed: self.zoomed,
            minimized: Vec::new(),
            nodes: HashMap::new(),
            last_id: self.last_id,
        };
        let Some(root) = self.root else { return view };
        // Post-order without recursion: `kept[node]` is the node standing in
        // for it in the view, or `None` when everything under it is minimized.
        let mut kept: HashMap<NodeId, Option<NodeId>> = HashMap::new();
        let mut pending = vec![(root, false)];
        while let Some((node, ready)) = pending.pop() {
            match node {
                NodeId::Console(id) => {
                    let keep = (!self.is_minimized(id)).then_some(node);
                    if keep.is_some() {
                        view.nodes.insert(node, Entry { parent: None, branch: None });
                    }
                    kept.insert(node, keep);
                }
                NodeId::Split(id) => {
                    let branch = self.branch(id).expect("existing split");
                    if !ready {
                        pending.push((node, true));
                        pending.push((branch.second, false));
                        pending.push((branch.first, false));
                        continue;
                    }
                    let (first, second) = (kept[&branch.first], kept[&branch.second]);
                    let keep = match (first, second) {
                        (Some(first), Some(second)) => {
                            for child in [first, second] {
                                view.nodes.get_mut(&child).expect("kept child").parent = Some(id);
                            }
                            view.nodes.insert(
                                node,
                                Entry {
                                    parent: None,
                                    branch: Some(Branch { first, second, ..*branch }),
                                },
                            );
                            Some(node)
                        }
                        (one, other) => one.or(other),
                    };
                    kept.insert(node, keep);
                }
            }
        }
        view.root = kept[&root];
        view
    }

    pub fn consoles(&self) -> Vec<ConsoleId> {
        let mut pending = self.root.into_iter().collect::<Vec<_>>();
        let mut consoles = Vec::new();
        while let Some(node) = pending.pop() {
            match node {
                NodeId::Console(id) => consoles.push(id),
                NodeId::Split(id) => {
                    let branch = self.branch(id).expect("existing split");
                    pending.push(branch.second);
                    pending.push(branch.first);
                }
            }
        }
        consoles
    }

    /// Swaps a console with its neighbour in tree order. Minimized consoles
    /// are skipped: the move is between two that are shown.
    pub fn move_relative(&mut self, console: ConsoleId, order: Order) -> bool {
        let consoles = self.visible_consoles();
        let Some(index) = consoles.iter().position(|&id| id == console) else {
            return false;
        };
        let Some(other) = order.adjacent_index(index, consoles.len()) else {
            return false;
        };
        let first = NodeId::Console(console);
        let second = NodeId::Console(consoles[other]);
        let first_parent = self.nodes[&first].parent;
        let second_parent = self.nodes[&second].parent;
        if first_parent == second_parent {
            let parent = first_parent.expect("two leaves under a split");
            let branch = self
                .nodes
                .get_mut(&NodeId::Split(parent))
                .unwrap()
                .branch
                .as_mut()
                .unwrap();
            std::mem::swap(&mut branch.first, &mut branch.second);
        } else {
            self.replace_child(first_parent, first, second);
            self.replace_child(second_parent, second, first);
            self.nodes.get_mut(&first).unwrap().parent = second_parent;
            self.nodes.get_mut(&second).unwrap().parent = first_parent;
        }
        true
    }

    pub fn adjacent(&self, console: ConsoleId, direction: Direction) -> Option<ConsoleId> {
        self.adjacent_with(console, direction, |_, branch| branch.ratio)
    }

    pub fn adjacent_with(
        &self,
        console: ConsoleId,
        direction: Direction,
        ratio: impl Fn(SplitId, &Branch) -> f64,
    ) -> Option<ConsoleId> {
        let mut node = NodeId::Console(console);
        // Keep the source pane's center on the axis perpendicular to the
        // motion. It selects a touching pane when a neighbor contains splits.
        let mut center = 0.5;
        while let Some(parent) = self.nodes.get(&node)?.parent {
            let branch = self.branch(parent)?;
            let first = node == branch.first;
            if branch.axis == direction.axis() {
                if first == direction.forward() {
                    node = if first { branch.second } else { branch.first };
                    loop {
                        match node {
                            NodeId::Console(id) => return Some(id),
                            NodeId::Split(id) => {
                                let branch = self.branch(id)?;
                                let divider = ratio(id, branch);
                                let first = if branch.axis == direction.axis() {
                                    direction.forward()
                                } else if center <= divider {
                                    center /= divider;
                                    true
                                } else {
                                    center = (center - divider) / (1.0 - divider);
                                    false
                                };
                                node = if first { branch.first } else { branch.second };
                            }
                        }
                    }
                }
            } else {
                let divider = ratio(parent, branch);
                center = if first {
                    center * divider
                } else {
                    divider + center * (1.0 - divider)
                };
            }
            node = NodeId::Split(parent);
        }
        None
    }

    pub fn open_first(&mut self) -> Option<ConsoleId> {
        if self.root.is_some() {
            return None;
        }
        let id = ConsoleId(self.last_id.checked_add(1)?);
        self.nodes.try_reserve(1).ok()?;
        let root = NodeId::Console(id);
        self.nodes.insert(
            root,
            Entry {
                parent: None,
                branch: None,
            },
        );
        self.root = Some(root);
        self.last_id = id.0;
        Some(id)
    }

    pub fn split(&mut self, target: ConsoleId, axis: Axis) -> Option<(ConsoleId, SplitId)> {
        let first = NodeId::Console(target);
        let parent = self.nodes.get(&first)?.parent;
        let new_id = ConsoleId(self.last_id.checked_add(1)?);
        let split = SplitId(self.last_id.checked_add(2)?);
        self.nodes.try_reserve(2).ok()?;
        let second = NodeId::Console(new_id);
        let divider = NodeId::Split(split);
        self.nodes.insert(
            divider,
            Entry {
                parent,
                branch: Some(Branch {
                    axis,
                    ratio: 0.5,
                    first,
                    second,
                }),
            },
        );
        self.nodes.insert(
            second,
            Entry {
                parent: Some(split),
                branch: None,
            },
        );
        self.nodes.get_mut(&first).expect("existing console").parent = Some(split);
        self.replace_child(parent, first, divider);
        self.last_id = split.0;
        self.restore();
        Some((new_id, split))
    }

    pub fn resize(&mut self, split: SplitId, ratio: f64) -> bool {
        if !(ratio > 0.0 && ratio < 1.0) {
            return false;
        }
        let Some(branch) = self
            .nodes
            .get_mut(&NodeId::Split(split))
            .and_then(|entry| entry.branch.as_mut())
        else {
            return false;
        };
        branch.ratio = ratio;
        true
    }

    pub fn zoom(&mut self, target: ConsoleId) -> bool {
        if !self.nodes.contains_key(&NodeId::Console(target)) {
            return false;
        }
        if self.is_minimized(target) {
            return false;
        }
        self.zoomed = Some(target);
        true
    }

    pub fn restore(&mut self) {
        self.zoomed = None;
    }

    pub fn close(&mut self, target: ConsoleId) -> Option<Close> {
        let console = NodeId::Console(target);
        let entry = self.nodes.remove(&console)?;
        self.minimized.retain(|id| *id != target);
        if self.zoomed == Some(target) {
            self.restore();
        }
        let Some(parent) = entry.parent else {
            self.root = None;
            return Some(Close::Empty);
        };
        let parent_id = NodeId::Split(parent);
        let Entry {
            branch,
            parent: grandparent,
        } = self.nodes.remove(&parent_id).expect("existing parent");
        let Branch { first, second, .. } = branch.expect("split node");
        let sibling = if first == console { second } else { first };
        self.nodes
            .get_mut(&sibling)
            .expect("existing sibling")
            .parent = grandparent;
        self.replace_child(grandparent, parent_id, sibling);
        let mut neighbor = sibling;
        loop {
            match neighbor {
                NodeId::Console(neighbor) => return Some(Close::Remaining { neighbor }),
                NodeId::Split(split) => {
                    neighbor = self.branch(split).expect("existing split").first
                }
            }
        }
    }

    fn replace_child(&mut self, parent: Option<SplitId>, previous: NodeId, replacement: NodeId) {
        if let Some(parent) = parent {
            let branch = self
                .nodes
                .get_mut(&NodeId::Split(parent))
                .and_then(|entry| entry.branch.as_mut())
                .expect("existing parent split");
            if branch.first == previous {
                branch.first = replacement;
            } else {
                debug_assert_eq!(branch.second, previous);
                branch.second = replacement;
            }
        } else {
            debug_assert_eq!(self.root, Some(previous));
            self.root = Some(replacement);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reorder_changes_leaf_order_across_nested_splits_without_moving_zoom_or_dividers() {
        let mut layout = Layout::default();
        let left = layout.open_first().unwrap();
        let (top, outer) = layout.split(left, Axis::Vertical).unwrap();
        let (bottom, inner) = layout.split(top, Axis::Horizontal).unwrap();
        assert!(layout.resize(outer, 0.61));
        assert!(layout.resize(inner, 0.38));
        assert!(layout.zoom(top));

        assert!(!layout.move_relative(left, Order::Earlier));
        assert!(layout.move_relative(top, Order::Earlier));
        assert_eq!(layout.consoles(), [top, left, bottom]);
        assert_eq!(layout.zoomed(), Some(top));
        assert_eq!(layout.branch(outer).unwrap().ratio, 0.61);
        assert_eq!(layout.branch(inner).unwrap().ratio, 0.38);
        assert!(layout.move_relative(bottom, Order::Earlier));
        assert_eq!(layout.consoles(), [top, bottom, left]);
        assert_eq!(
            layout.close(top),
            Some(Close::Remaining { neighbor: bottom })
        );
        assert_eq!(layout.consoles(), [bottom, left]);
    }

    #[test]
    fn directional_navigation_uses_the_touching_branch_at_the_source_center() {
        let mut layout = Layout::default();
        let left = layout.open_first().unwrap();
        let (right_top, _) = layout.split(left, Axis::Vertical).unwrap();
        let (right_bottom, right_divider) = layout.split(right_top, Axis::Horizontal).unwrap();
        let (left_bottom, left_divider) = layout.split(left, Axis::Horizontal).unwrap();
        assert!(layout.resize(right_divider, 0.33));
        assert!(layout.resize(left_divider, 0.5));

        assert_eq!(layout.adjacent(left, Direction::Right), Some(right_top));
        assert_eq!(
            layout.adjacent(left_bottom, Direction::Right),
            Some(right_bottom)
        );
        assert_eq!(
            layout.adjacent(right_bottom, Direction::Left),
            Some(left_bottom)
        );
        assert_eq!(
            layout.adjacent(right_bottom, Direction::Up),
            Some(right_top)
        );
        assert_eq!(layout.adjacent(right_top, Direction::Right), None);
    }

    #[test]
    fn zoom_preserves_mixed_branch_ratios_and_identities() {
        let mut layout = Layout::default();
        let left = layout.open_first().unwrap();
        let (top, outer) = layout.split(left, Axis::Vertical).unwrap();
        let (bottom, inner) = layout.split(top, Axis::Horizontal).unwrap();
        assert!(layout.resize(outer, 0.6));
        assert!(layout.resize(inner, 0.25));
        assert!(layout.zoom(bottom));
        assert_eq!(layout.zoomed(), Some(bottom));
        layout.restore();
        assert_eq!(layout.zoomed(), None);
        assert_eq!(layout.root(), Some(NodeId::Split(outer)));
        assert_eq!(
            layout.branch(outer),
            Some(&Branch {
                axis: Axis::Vertical,
                ratio: 0.6,
                first: NodeId::Console(left),
                second: NodeId::Split(inner),
            })
        );
        assert_eq!(
            layout.branch(inner),
            Some(&Branch {
                axis: Axis::Horizontal,
                ratio: 0.25,
                first: NodeId::Console(top),
                second: NodeId::Console(bottom),
            })
        );
    }

    #[test]
    fn closing_a_zoomed_console_promotes_its_sibling_and_rejects_stale_ids() {
        let mut layout = Layout::default();
        let left = layout.open_first().unwrap();
        let (right, outer) = layout.split(left, Axis::Vertical).unwrap();
        let (bottom, inner) = layout.split(right, Axis::Horizontal).unwrap();
        assert!(layout.zoom(left));
        assert_eq!(
            layout.close(left),
            Some(Close::Remaining { neighbor: right })
        );
        assert_eq!(layout.zoomed(), None);
        assert!(!layout.resize(outer, 0.6));
        assert!(layout.resize(inner, 0.6));
        assert!(layout.zoom(bottom));
        assert_eq!(
            layout.close(right),
            Some(Close::Remaining { neighbor: bottom })
        );
        assert_eq!(layout.zoomed(), Some(bottom));
        assert_eq!(layout.close(left), None);
        assert!(!layout.zoom(left));
        assert_eq!(layout.split(left, Axis::Horizontal), None);
        assert_eq!(layout.close(bottom), Some(Close::Empty));
        assert_eq!(layout.root(), None);
        assert_eq!(layout.zoomed(), None);
        assert_ne!(layout.open_first(), Some(left));
    }

    #[test]
    fn supports_deep_layouts_and_keeps_state_when_ids_run_out() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, split) = layout.split(first, Axis::Vertical).unwrap();
        assert!(layout.resize(split, 0.7));
        for invalid in [0.0, 1.0, -0.5, 1.5, f64::NAN, f64::INFINITY] {
            assert!(!layout.resize(split, invalid));
        }
        for _ in 0..10_000 {
            layout.split(second, Axis::Horizontal).unwrap();
        }
        assert!(layout.zoom(first));
        layout.last_id = u64::MAX - 1;
        assert_eq!(layout.split(first, Axis::Horizontal), None);
        assert_eq!(layout.zoomed(), Some(first));
        assert_eq!(layout.branch(split).unwrap().ratio, 0.7);
        assert_eq!(
            layout.close(first),
            Some(Close::Remaining { neighbor: second })
        );
        assert_eq!(layout.nodes.len(), 20_001);
    }

    fn tree() -> (Layout, [ConsoleId; 4]) {
        let mut layout = Layout::default();
        let a = layout.open_first().unwrap();
        let (b, _) = layout.split(a, Axis::Vertical).unwrap();
        let (c, _) = layout.split(b, Axis::Horizontal).unwrap();
        let (d, _) = layout.split(a, Axis::Horizontal).unwrap();
        (layout, [a, d, b, c])
    }

    #[test]
    fn minimizing_keeps_every_console_and_restoring_returns_each_to_its_slot() {
        let (mut layout, [a, d, b, c]) = tree();
        assert_eq!(layout.consoles(), [a, d, b, c]);
        let before: Vec<_> = layout.consoles();
        assert!(layout.minimize(d));
        assert!(!layout.minimize(d), "already minimized");
        assert!(layout.minimize(b));
        assert_eq!(layout.consoles(), before, "the tree keeps every console in place");
        assert_eq!(layout.visible_consoles(), [a, c]);
        assert_eq!(layout.minimized(), [d, b], "minimize order");
        assert!(layout.unminimize(d));
        assert_eq!(layout.visible_consoles(), [a, d, c]);
        assert!(layout.unminimize(b));
        assert!(!layout.unminimize(b));
        assert_eq!(layout.visible_consoles(), before);
    }

    #[test]
    fn the_shown_tree_collapses_a_split_that_lost_a_side_and_keeps_ids_and_ratios() {
        let mut layout = Layout::default();
        let left = layout.open_first().unwrap();
        let (right_top, outer) = layout.split(left, Axis::Vertical).unwrap();
        let (right_bottom, inner) = layout.split(right_top, Axis::Horizontal).unwrap();
        assert!(layout.resize(outer, 0.3));
        assert!(layout.resize(inner, 0.7));
        layout.minimize(right_top);
        let view = layout.visible();
        // The inner split lost a side: the bottom pane sits directly in the outer one.
        assert_eq!(view.branch(inner), None);
        assert_eq!(
            view.branch(outer),
            Some(&Branch {
                axis: Axis::Vertical,
                ratio: 0.3,
                first: NodeId::Console(left),
                second: NodeId::Console(right_bottom),
            })
        );
        assert_eq!(view.consoles(), [left, right_bottom]);
        // Only one side left: it fills the work area as the root.
        layout.minimize(left);
        let view = layout.visible();
        assert_eq!(view.root(), Some(NodeId::Console(right_bottom)));
        // Everything minimized: nothing is shown, the real tree is untouched.
        layout.minimize(right_bottom);
        assert_eq!(layout.visible().root(), None);
        assert_eq!(layout.consoles().len(), 3);
        assert_eq!(layout.root(), Some(NodeId::Split(outer)));
        assert_eq!(layout.branch(inner).unwrap().ratio, 0.7);
    }

    #[test]
    fn minimizing_a_zoomed_console_unzooms_and_a_minimized_one_cannot_zoom() {
        let (mut layout, [a, _, b, _]) = tree();
        assert!(layout.zoom(b));
        assert!(layout.minimize(b));
        assert_eq!(layout.zoomed(), None);
        assert!(!layout.zoom(b));
        assert!(layout.zoom(a));
        assert_eq!(layout.visible().zoomed(), Some(a));
    }

    #[test]
    fn the_selection_moves_to_the_next_shown_console_then_the_previous() {
        let (mut layout, [a, d, b, c]) = tree();
        assert_eq!(layout.visible_neighbor(d), Some(b));
        layout.minimize(b);
        assert_eq!(layout.visible_neighbor(d), Some(c));
        layout.minimize(c);
        assert_eq!(layout.visible_neighbor(d), Some(a), "wraps back to the previous");
        layout.minimize(a);
        assert_eq!(layout.visible_neighbor(d), None, "the last shown one");
    }

    #[test]
    fn closing_a_minimized_console_removes_it_from_the_dock_and_ordering_skips_it() {
        let (mut layout, [a, d, b, c]) = tree();
        layout.minimize(d);
        layout.minimize(b);
        // Moving a pane swaps with the next shown one, never a hidden one.
        assert!(layout.move_relative(a, Order::Later));
        assert_eq!(layout.visible_consoles(), [c, a]);
        assert!(layout.close(d).is_some());
        assert_eq!(layout.minimized(), [b]);
        assert!(layout.close(b).is_some());
        assert!(layout.minimized().is_empty());
        assert_eq!(layout.consoles().len(), 2);
    }
}
