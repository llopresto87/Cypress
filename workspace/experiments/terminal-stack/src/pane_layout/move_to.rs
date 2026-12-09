//! Moving one console to another place in the tiling tree.
//!
//! A move detaches the console (its parent split collapses and the sibling
//! takes the freed space, as `close` does) and splits the destination along the
//! matching axis. It runs on a clone and commits only on success, so a move that
//! cannot fit leaves the layout, its ids, ratios and zoom exactly as they were.

use super::{Axis, Branch, ConsoleId, Entry, Layout, NodeId, SplitId};

/// The share of the workspace a console docked to a workspace edge takes.
pub const DOCK_SHARE: f64 = 0.3;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Edge {
    Left,
    Right,
    Above,
    Below,
}

impl Edge {
    fn axis(self) -> Axis {
        match self {
            Self::Left | Self::Right => Axis::Vertical,
            Self::Above | Self::Below => Axis::Horizontal,
        }
    }

    /// Whether the moved console is the first child (left or top).
    fn moved_first(self) -> bool {
        matches!(self, Self::Left | Self::Above)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoveTarget {
    /// Dock beside another console, on the named side of it.
    Beside(ConsoleId, Edge),
    /// Dock to the outermost edge of the whole workspace.
    Workspace(Edge),
    /// Exchange positions with another console, keeping the split ratios.
    Swap(ConsoleId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoveError {
    /// The moved console or the target is not in the layout.
    Unknown,
    /// No node id is left for the new split.
    Exhausted,
}

impl std::fmt::Display for MoveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Unknown => "That console is no longer in the layout",
            Self::Exhausted => "The layout cannot take another split",
        })
    }
}

impl Layout {
    /// Moves `console` to `target`. `Ok(true)` means the layout changed and zoom
    /// was cleared; `Ok(false)` means it was already there and nothing changed.
    pub fn move_console(
        &mut self,
        console: ConsoleId,
        target: MoveTarget,
    ) -> Result<bool, MoveError> {
        let moved = NodeId::Console(console);
        if !self.nodes.contains_key(&moved) {
            return Err(MoveError::Unknown);
        }
        if let MoveTarget::Beside(other, _) | MoveTarget::Swap(other) = target {
            if !self.nodes.contains_key(&NodeId::Console(other)) {
                return Err(MoveError::Unknown);
            }
            if other == console {
                return Ok(false);
            }
        }
        if self.already_there(console, target) {
            return Ok(false);
        }
        let mut next = self.clone();
        next.restore();
        match target {
            MoveTarget::Swap(other) => next.swap_leaves(console, other),
            MoveTarget::Beside(other, edge) => {
                next.detach(console);
                next.dock(console, NodeId::Console(other), edge, 0.5)?;
            }
            MoveTarget::Workspace(edge) => {
                next.detach(console);
                let root = next.root.expect("a pane remains after detaching");
                next.dock(console, root, edge, DOCK_SHARE)?;
            }
        }
        *self = next;
        Ok(true)
    }

    /// Takes in a console that lives in another workspace's layout, keeping its
    /// id: it fills an empty layout, or takes the right half beside the whole
    /// tree. Zoom is cleared so the arrival is on screen. Fails, changing
    /// nothing, when the id is already here or no split id is left.
    pub fn adopt(&mut self, console: ConsoleId) -> Result<(), MoveError> {
        let moved = NodeId::Console(console);
        if self.nodes.contains_key(&moved) || console.0 > self.last_id {
            return Err(MoveError::Unknown);
        }
        let mut next = self.clone();
        next.restore();
        next.nodes.insert(moved, Entry { parent: None, branch: None });
        match next.root {
            None => next.root = Some(moved),
            Some(root) => next.dock(console, root, Edge::Right, 0.5)?,
        }
        *self = next;
        Ok(())
    }

    fn already_there(&self, console: ConsoleId, target: MoveTarget) -> bool {
        let moved = NodeId::Console(console);
        let Some(parent) = self.nodes[&moved].parent else {
            // The only pane: there is nowhere else to be.
            return true;
        };
        let branch = self.branch(parent).expect("existing parent");
        match target {
            MoveTarget::Swap(_) => false,
            MoveTarget::Beside(other, edge) => {
                let sibling = if branch.first == moved { branch.second } else { branch.first };
                sibling == NodeId::Console(other)
                    && branch.axis == edge.axis()
                    && (branch.first == moved) == edge.moved_first()
            }
            MoveTarget::Workspace(edge) => {
                self.root == Some(NodeId::Split(parent))
                    && branch.axis == edge.axis()
                    && (branch.first == moved) == edge.moved_first()
            }
        }
    }

    /// Takes the console out of the tree. Its parent split disappears and the
    /// sibling takes its place. The console stays registered, parentless.
    fn detach(&mut self, console: ConsoleId) {
        let node = NodeId::Console(console);
        let parent = self.nodes[&node].parent.expect("a console with a sibling");
        let parent_id = NodeId::Split(parent);
        let Entry { branch, parent: grandparent } =
            self.nodes.remove(&parent_id).expect("existing parent");
        let Branch { first, second, .. } = branch.expect("split node");
        let sibling = if first == node { second } else { first };
        self.nodes.get_mut(&sibling).expect("existing sibling").parent = grandparent;
        self.replace_child(grandparent, parent_id, sibling);
        self.nodes.get_mut(&node).expect("moved console").parent = None;
    }

    /// Puts the detached console on the named side of `anchor` in a new split.
    fn dock(
        &mut self,
        console: ConsoleId,
        anchor: NodeId,
        edge: Edge,
        moved_share: f64,
    ) -> Result<(), MoveError> {
        let id = self.last_id.checked_add(1).ok_or(MoveError::Exhausted)?;
        let split = SplitId(id);
        let moved = NodeId::Console(console);
        let parent = self.nodes[&anchor].parent;
        let (first, second, ratio) = if edge.moved_first() {
            (moved, anchor, moved_share)
        } else {
            (anchor, moved, 1.0 - moved_share)
        };
        let divider = NodeId::Split(split);
        self.nodes.insert(
            divider,
            Entry { parent, branch: Some(Branch { axis: edge.axis(), ratio, first, second }) },
        );
        self.nodes.get_mut(&anchor).expect("existing anchor").parent = Some(split);
        self.nodes.get_mut(&moved).expect("moved console").parent = Some(split);
        self.replace_child(parent, anchor, divider);
        self.last_id = id;
        Ok(())
    }

    /// Exchanges two leaves, whatever their parents, keeping every ratio.
    fn swap_leaves(&mut self, a: ConsoleId, b: ConsoleId) {
        let (a, b) = (NodeId::Console(a), NodeId::Console(b));
        let (pa, pb) = (self.nodes[&a].parent, self.nodes[&b].parent);
        if pa == pb {
            let parent = pa.expect("two leaves under a split");
            let branch = self
                .nodes
                .get_mut(&NodeId::Split(parent))
                .and_then(|entry| entry.branch.as_mut())
                .expect("split node");
            std::mem::swap(&mut branch.first, &mut branch.second);
        } else {
            self.replace_child(pa, a, b);
            self.replace_child(pb, b, a);
            self.nodes.get_mut(&a).unwrap().parent = pb;
            self.nodes.get_mut(&b).unwrap().parent = pa;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// The tree as nested values, with `skip` collapsed away.
    #[derive(Debug, PartialEq)]
    enum Shape {
        Leaf(ConsoleId),
        Split(Axis, u64, Box<Shape>, Box<Shape>),
    }

    fn shape(layout: &Layout, node: NodeId, skip: Option<ConsoleId>) -> Option<Shape> {
        match node {
            NodeId::Console(id) => (Some(id) != skip).then_some(Shape::Leaf(id)),
            NodeId::Split(id) => {
                let b = layout.branch(id).unwrap();
                match (shape(layout, b.first, skip), shape(layout, b.second, skip)) {
                    (Some(f), Some(s)) => {
                        Some(Shape::Split(b.axis, b.ratio.to_bits(), Box::new(f), Box::new(s)))
                    }
                    (one, other) => one.or(other),
                }
            }
        }
    }

    fn whole(layout: &Layout, skip: Option<ConsoleId>) -> Option<Shape> {
        shape(layout, layout.root().unwrap(), skip)
    }

    /// Parent links agree with child links, every node is reachable, the tree
    /// is normalised (a split always has two children), nothing is orphaned.
    fn assert_consistent(layout: &Layout) {
        let root = layout.root().unwrap();
        assert_eq!(layout.nodes[&root].parent, None);
        let mut seen = HashSet::new();
        let mut pending = vec![root];
        while let Some(node) = pending.pop() {
            assert!(seen.insert(node), "node reached twice");
            if let NodeId::Split(id) = node {
                let b = layout.branch(id).unwrap();
                assert_ne!(b.first, b.second);
                assert!(b.ratio > 0.0 && b.ratio < 1.0);
                for child in [b.first, b.second] {
                    assert_eq!(layout.nodes[&child].parent, Some(id));
                    pending.push(child);
                }
            } else {
                assert!(layout.nodes[&node].branch.is_none());
            }
        }
        assert_eq!(seen.len(), layout.nodes.len(), "orphan nodes");
    }

    struct Rng(u64);
    impl Rng {
        fn next(&mut self, n: usize) -> usize {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((self.0 >> 33) as usize) % n
        }
    }

    fn random_layout(rng: &mut Rng, panes: usize) -> Layout {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let mut ids = vec![first];
        while ids.len() < panes {
            let target = ids[rng.next(ids.len())];
            let axis = if rng.next(2) == 0 { Axis::Vertical } else { Axis::Horizontal };
            let (new, split) = layout.split(target, axis).unwrap();
            assert!(layout.resize(split, 0.2 + 0.1 * rng.next(7) as f64));
            ids.push(new);
        }
        layout
    }

    const EDGES: [Edge; 4] = [Edge::Left, Edge::Right, Edge::Above, Edge::Below];

    #[test]
    fn random_moves_keep_every_console_once_and_the_rest_arranged() {
        let mut rng = Rng(7);
        for round in 0..600 {
            let panes = 2 + rng.next(9);
            let mut layout = random_layout(&mut rng, panes);
            let all = layout.consoles();
            let console = all[rng.next(all.len())];
            let other = all[rng.next(all.len())];
            let edge = EDGES[rng.next(4)];
            let target = match rng.next(3) {
                0 => MoveTarget::Beside(other, edge),
                1 => MoveTarget::Workspace(edge),
                _ => MoveTarget::Swap(other),
            };
            let before_rest = whole(&layout, Some(console));
            let before = whole(&layout, None);
            let changed = layout.move_console(console, target).unwrap();
            assert_consistent(&layout);
            let mut sorted_before = all.clone();
            sorted_before.sort();
            let mut after = layout.consoles();
            assert_eq!(after.len(), all.len(), "round {round}");
            after.sort();
            assert_eq!(after, sorted_before, "round {round}");
            if !changed {
                assert_eq!(whole(&layout, None), before, "round {round}: {target:?}");
            } else if !matches!(target, MoveTarget::Swap(_)) {
                assert_eq!(whole(&layout, Some(console)), before_rest, "round {round}");
            }
        }
    }

    #[test]
    fn beside_places_the_console_on_the_named_side_with_an_even_split() {
        for (edge, axis, first) in [
            (Edge::Left, Axis::Vertical, true),
            (Edge::Right, Axis::Vertical, false),
            (Edge::Above, Axis::Horizontal, true),
            (Edge::Below, Axis::Horizontal, false),
        ] {
            let mut layout = Layout::default();
            let a = layout.open_first().unwrap();
            let (b, outer) = layout.split(a, Axis::Vertical).unwrap();
            let (c, _) = layout.split(b, Axis::Horizontal).unwrap();
            assert!(layout.resize(outer, 0.7));
            assert_eq!(layout.move_console(a, MoveTarget::Beside(c, edge)), Ok(true));
            assert_consistent(&layout);
            let parent = layout.nodes[&NodeId::Console(a)].parent.unwrap();
            let branch = layout.branch(parent).unwrap();
            assert_eq!((branch.axis, branch.ratio), (axis, 0.5));
            let (mine, theirs) =
                if first { (branch.first, branch.second) } else { (branch.second, branch.first) };
            assert_eq!((mine, theirs), (NodeId::Console(a), NodeId::Console(c)));
            assert!(layout.consoles().contains(&b));
        }
    }

    #[test]
    fn a_collapsed_sibling_takes_the_freed_space() {
        let mut layout = Layout::default();
        let a = layout.open_first().unwrap();
        let (b, outer) = layout.split(a, Axis::Vertical).unwrap();
        let (c, inner) = layout.split(b, Axis::Horizontal).unwrap();
        assert!(layout.resize(inner, 0.25));
        // Moving a below c leaves [b over (c over a)].
        assert_eq!(layout.move_console(a, MoveTarget::Beside(c, Edge::Below)), Ok(true));
        assert_eq!(layout.root(), Some(NodeId::Split(inner)));
        assert!(layout.branch(outer).is_none());
        assert_eq!(layout.branch(inner).unwrap().ratio, 0.25);
        assert_eq!(layout.consoles(), [b, c, a]);
    }

    #[test]
    fn workspace_docking_takes_the_outer_edge_and_leaves_the_rest_whole() {
        let mut layout = Layout::default();
        let a = layout.open_first().unwrap();
        let (b, _) = layout.split(a, Axis::Vertical).unwrap();
        let (c, _) = layout.split(b, Axis::Horizontal).unwrap();
        for (edge, axis, first) in [
            (Edge::Left, Axis::Vertical, true),
            (Edge::Right, Axis::Vertical, false),
            (Edge::Above, Axis::Horizontal, true),
            (Edge::Below, Axis::Horizontal, false),
        ] {
            assert_eq!(layout.move_console(c, MoveTarget::Workspace(edge)), Ok(true));
            assert_consistent(&layout);
            let Some(NodeId::Split(root)) = layout.root() else { panic!() };
            let branch = layout.branch(root).unwrap();
            assert_eq!(branch.axis, axis);
            assert_eq!(branch.first == NodeId::Console(c), first);
            let share = if first { branch.ratio } else { 1.0 - branch.ratio };
            assert!((share - DOCK_SHARE).abs() < 1e-9, "{edge:?} {share}");
            // Docking again where it already is changes nothing, ratio included.
            assert!(layout.resize(root, 0.5));
            assert_eq!(layout.move_console(c, MoveTarget::Workspace(edge)), Ok(false));
            assert_eq!(layout.branch(root).unwrap().ratio, 0.5);
        }
    }

    #[test]
    fn swap_exchanges_positions_and_keeps_the_ratios() {
        let mut layout = Layout::default();
        let a = layout.open_first().unwrap();
        let (b, outer) = layout.split(a, Axis::Vertical).unwrap();
        let (c, inner) = layout.split(b, Axis::Horizontal).unwrap();
        assert!(layout.resize(outer, 0.61));
        assert!(layout.resize(inner, 0.38));
        assert_eq!(layout.move_console(a, MoveTarget::Swap(c)), Ok(true));
        assert_eq!(layout.consoles(), [c, b, a]);
        assert_eq!(layout.branch(outer).unwrap().ratio, 0.61);
        assert_eq!(layout.branch(inner).unwrap().ratio, 0.38);
        // Siblings swap too.
        assert_eq!(layout.move_console(b, MoveTarget::Swap(a)), Ok(true));
        assert_eq!(layout.consoles(), [c, a, b]);
        assert_consistent(&layout);
    }

    #[test]
    fn moving_onto_itself_or_where_it_already_is_changes_nothing() {
        let mut layout = Layout::default();
        let a = layout.open_first().unwrap();
        assert_eq!(layout.move_console(a, MoveTarget::Workspace(Edge::Left)), Ok(false));
        assert_eq!(layout.move_console(a, MoveTarget::Beside(a, Edge::Below)), Ok(false));
        let (b, split) = layout.split(a, Axis::Horizontal).unwrap();
        assert!(layout.resize(split, 0.8));
        assert!(layout.zoom(a));
        let before = whole(&layout, None);
        assert_eq!(layout.move_console(b, MoveTarget::Beside(a, Edge::Below)), Ok(false));
        assert_eq!(layout.move_console(a, MoveTarget::Beside(b, Edge::Above)), Ok(false));
        assert_eq!(layout.move_console(b, MoveTarget::Workspace(Edge::Below)), Ok(false));
        assert_eq!(layout.move_console(a, MoveTarget::Swap(a)), Ok(false));
        assert_eq!(whole(&layout, None), before);
        assert_eq!(layout.zoomed(), Some(a), "a no-op keeps zoom");
    }

    #[test]
    fn a_real_move_clears_zoom_and_unknown_ids_are_refused() {
        let mut layout = Layout::default();
        let a = layout.open_first().unwrap();
        let (b, _) = layout.split(a, Axis::Vertical).unwrap();
        assert!(layout.zoom(b));
        assert_eq!(layout.move_console(a, MoveTarget::Beside(b, Edge::Below)), Ok(true));
        assert_eq!(layout.zoomed(), None);
        let (c, _) = layout.split(a, Axis::Vertical).unwrap();
        layout.close(c);
        assert!(layout.zoom(a));
        let before = whole(&layout, None);
        assert_eq!(layout.move_console(c, MoveTarget::Swap(a)), Err(MoveError::Unknown));
        assert_eq!(
            layout.move_console(a, MoveTarget::Beside(c, Edge::Left)),
            Err(MoveError::Unknown)
        );
        assert_eq!(whole(&layout, None), before);
        assert_eq!(layout.zoomed(), Some(a));
    }

    #[test]
    fn a_move_that_cannot_get_an_id_fails_and_changes_nothing() {
        let mut layout = Layout::default();
        let a = layout.open_first().unwrap();
        let (b, _) = layout.split(a, Axis::Vertical).unwrap();
        let (c, _) = layout.split(b, Axis::Horizontal).unwrap();
        assert!(layout.zoom(a));
        layout.last_id = u64::MAX;
        let before = whole(&layout, None);
        assert_eq!(
            layout.move_console(a, MoveTarget::Beside(c, Edge::Below)),
            Err(MoveError::Exhausted)
        );
        assert_eq!(whole(&layout, None), before);
        assert_eq!(layout.zoomed(), Some(a));
        assert_consistent(&layout);
        // A swap needs no id.
        assert_eq!(layout.move_console(a, MoveTarget::Swap(c)), Ok(true));
    }

    #[test]
    fn deep_trees_move_without_recursion_trouble() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let mut last = first;
        for i in 0..3_000 {
            let axis = if i % 2 == 0 { Axis::Vertical } else { Axis::Horizontal };
            last = layout.split(last, axis).unwrap().0;
        }
        assert_eq!(layout.move_console(first, MoveTarget::Beside(last, Edge::Above)), Ok(true));
        assert_eq!(layout.move_console(last, MoveTarget::Workspace(Edge::Right)), Ok(true));
        assert_eq!(layout.consoles().len(), 3_001);
        assert_eq!(layout.nodes.len(), 6_001);
    }
}
