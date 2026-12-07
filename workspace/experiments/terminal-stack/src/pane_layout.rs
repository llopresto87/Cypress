//! Standalone model for a future FLTK pane layout.
//!
//! Keep Frame, project and PTY ownership in a registry keyed by ConsoleId.
//! Each Split projects to a native FLTK Tile with two touching children.
//! Commit the divider's release position as a ratio keyed by SplitId.
//! Project zoom in a separate host, moving the existing console widget while
//! keeping the split tree and all sessions alive. Detach retained widgets
//! before clearing obsolete FLTK groups, which own and delete their children.

use std::collections::HashMap;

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

#[derive(Debug)]
struct Entry {
    parent: Option<SplitId>,
    branch: Option<Branch>,
}

#[derive(Debug, Default)]
pub struct Layout {
    root: Option<NodeId>,
    zoomed: Option<ConsoleId>,
    // Child links store IDs so lookup and destruction do not recurse on deep trees.
    nodes: HashMap<NodeId, Entry>,
    last_id: u64,
}

impl Layout {
    pub fn root(&self) -> Option<NodeId> {
        self.root
    }

    pub fn branch(&self, id: SplitId) -> Option<&Branch> {
        self.nodes.get(&NodeId::Split(id))?.branch.as_ref()
    }

    pub fn zoomed(&self) -> Option<ConsoleId> {
        self.zoomed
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

    pub fn move_relative(&mut self, console: ConsoleId, order: Order) -> bool {
        let consoles = self.consoles();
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
        self.zoomed = Some(target);
        true
    }

    pub fn restore(&mut self) {
        self.zoomed = None;
    }

    pub fn close(&mut self, target: ConsoleId) -> Option<Close> {
        let console = NodeId::Console(target);
        let entry = self.nodes.remove(&console)?;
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
}
