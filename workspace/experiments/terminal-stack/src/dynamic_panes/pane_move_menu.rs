//! The header's layout menu (the Split button): split the console, or move it
//! beside another console, to a workspace edge, or swap it with one.
//!
//! The entries and the commands they produce are pure and tested; `choose`
//! shows the popups and blocks, so it runs from the main loop only.

use super::menu_popup;
use super::pane_controls::Command;
use super::*;
use crate::icons::Icon;
use crate::pane_layout::Edge;

/// The most panes one list offers; the rest are named in a closing note.
pub(super) const LIST_CAP: usize = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Choice {
    Split(Axis),
    /// A list of the other consoles; the pick receives the dock on this side.
    Beside(Edge),
    Workspace(Edge),
    /// A list of the other consoles; the pick trades places with this one.
    Swap,
    /// A list of the other workspaces and a new one; the console moves there.
    ToWorkspace,
}

pub(super) struct Item {
    pub(super) choice: Choice,
    pub(super) label: &'static str,
    pub(super) enabled: bool,
    pub(super) divider_after: bool,
    pub(super) icon: Option<Icon>,
}

/// The menu, in order. Everything that needs another console is off while this
/// one is alone.
pub(super) fn items(others: usize) -> Vec<Item> {
    let item = |choice, label, enabled, divider_after, icon| Item {
        choice,
        label,
        enabled,
        divider_after,
        icon,
    };
    let any = others > 0;
    vec![
        item(Choice::Split(Axis::Vertical), "Split right", true, false, Some(Icon::SplitRight)),
        item(Choice::Split(Axis::Horizontal), "Split below", true, true, Some(Icon::SplitBelow)),
        item(Choice::Beside(Edge::Below), "Move below…", any, false, None),
        item(Choice::Beside(Edge::Above), "Move above…", any, false, None),
        item(Choice::Beside(Edge::Left), "Move left of…", any, false, None),
        item(Choice::Beside(Edge::Right), "Move right of…", any, true, None),
        item(Choice::Workspace(Edge::Below), "Move to bottom edge", any, false, None),
        item(Choice::Workspace(Edge::Above), "Move to top edge", any, false, None),
        item(Choice::Workspace(Edge::Left), "Move to left edge", any, false, None),
        item(Choice::Workspace(Edge::Right), "Move to right edge", any, true, None),
        item(Choice::Swap, "Swap with…", any, false, None),
    ]
}

/// The entry that moves the console to another workspace, after the others.
/// It always acts: a lone console can go to a new workspace.
pub(super) fn workspace_item() -> Item {
    Item {
        choice: Choice::ToWorkspace,
        label: "Move to workspace\u{2026}",
        enabled: true,
        divider_after: false,
        icon: None,
    }
}

/// The targets a console can move to: every workspace but the shown one, by
/// number and name, then a new one while there is room. `None` is the new one.
pub(super) fn workspace_targets(
    spaces: &[(String, bool)],
    current: usize,
    can_add: bool,
) -> Vec<(Option<u8>, String)> {
    let mut targets: Vec<(Option<u8>, String)> = spaces
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != current)
        .map(|(index, (name, _))| (Some(index as u8), format!("{}  {name}", index + 1)))
        .collect();
    if can_add {
        targets.push((None, "New workspace".to_owned()));
    }
    targets
}

/// Shows the list of target workspaces at `(x, y)` (a second-level list when
/// `again`) and returns the move it picks.
pub(super) fn choose_workspace(
    console: ConsoleId,
    targets: &[(Option<u8>, String)],
    x: i32,
    y: i32,
    again: bool,
) -> Option<Command> {
    let right = app::first_window().map(|window| window.w());
    let list: Vec<menu_popup::Entry> = targets
        .iter()
        .map(|(_, label)| menu_popup::Entry::owned(label.clone(), true))
        .collect();
    let picked = if again {
        menu_popup::popup_again(&list, x, y, LIST_WIDTH, right)
    } else {
        menu_popup::popup(&list, x, y, LIST_WIDTH, right)
    }?;
    let (target, _) = targets.get(picked)?;
    Some(Command::MoveToWorkspace(console, *target))
}

/// The consoles a list offers (at most [`LIST_CAP`]) and how many it left out.
pub(super) fn capped<T>(mut others: Vec<T>) -> (Vec<T>, usize) {
    let left_out = others.len().saturating_sub(LIST_CAP);
    others.truncate(LIST_CAP);
    (others, left_out)
}

/// The command a choice makes, once its list (if it has one) was answered.
pub(super) fn command(console: ConsoleId, choice: Choice, picked: Option<ConsoleId>) -> Option<Command> {
    match choice {
        Choice::Split(axis) => Some(Command::Split(axis)),
        Choice::Workspace(edge) => Some(Command::MoveTo(console, MoveTarget::Workspace(edge))),
        Choice::Beside(edge) => picked
            .filter(|other| *other != console)
            .map(|other| Command::MoveTo(console, MoveTarget::Beside(other, edge))),
        Choice::Swap => picked
            .filter(|other| *other != console)
            .map(|other| Command::MoveTo(console, MoveTarget::Swap(other))),
        // Its list is of workspaces, see `choose_workspace`.
        Choice::ToWorkspace => None,
    }
}

const MENU_WIDTH: i32 = 190;
const LIST_WIDTH: i32 = 220;

/// Shows the layout menu at `(x, y)`, then the list its choice needs, and
/// returns the command to run. `others` are the other consoles by their
/// composed titles, in layout order; `targets` the workspaces the console can
/// move to (empty in a window without workspaces: no entry then).
pub(super) fn choose(
    console: ConsoleId,
    others: &[(ConsoleId, String)],
    targets: &[(Option<u8>, String)],
    x: i32,
    y: i32,
) -> Option<Command> {
    let right = app::first_window().map(|window| window.w());
    let mut menu = items(others.len());
    if !targets.is_empty() {
        if let Some(last) = menu.last_mut() {
            last.divider_after = true;
        }
        menu.push(workspace_item());
    }
    let entries: Vec<menu_popup::Entry> = menu
        .iter()
        .map(|item| {
            let mut entry = menu_popup::Entry::new(item.label, item.enabled);
            entry.divider_after = item.divider_after;
            entry.icon = item.icon;
            entry
        })
        .collect();
    let picked = menu_popup::popup(&entries, x, y, MENU_WIDTH, right)?;
    let item = menu.get(picked).filter(|item| item.enabled)?;
    if item.choice == Choice::ToWorkspace {
        return choose_workspace(console, targets, x, y, true);
    }
    if !matches!(item.choice, Choice::Beside(_) | Choice::Swap) {
        return command(console, item.choice, None);
    }
    let (shown, left_out) = capped(others.to_vec());
    let mut list: Vec<menu_popup::Entry> = shown
        .iter()
        .map(|(_, title)| menu_popup::Entry::owned(title.clone(), true))
        .collect();
    if left_out > 0 {
        let more = format!("More… ({left_out} not listed, use the layout bar)");
        list.push(menu_popup::Entry::owned(more, false));
    }
    let picked = menu_popup::popup_again(&list, x, y, LIST_WIDTH, right)?;
    let (other, _) = shown.get(picked)?;
    command(console, item.choice, Some(*other))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pane_layout::Layout;

    fn ids(count: usize) -> Vec<ConsoleId> {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let mut all = vec![first];
        while all.len() < count {
            all.push(layout.split(first, Axis::Vertical).unwrap().0);
        }
        all
    }

    #[test]
    fn the_menu_keeps_the_splits_and_adds_every_move() {
        let labels: Vec<_> = items(3).iter().map(|item| item.label).collect();
        assert_eq!(
            labels,
            [
                "Split right",
                "Split below",
                "Move below…",
                "Move above…",
                "Move left of…",
                "Move right of…",
                "Move to bottom edge",
                "Move to top edge",
                "Move to left edge",
                "Move to right edge",
                "Swap with…",
            ]
        );
        assert!(items(3).iter().all(|item| item.enabled));
        let mut seen = std::collections::HashSet::new();
        assert!(labels.iter().all(|label| seen.insert(*label)), "labels are unique");
    }

    #[test]
    fn a_lone_console_can_split_but_not_move() {
        for item in items(0) {
            let split = matches!(item.choice, Choice::Split(_));
            assert_eq!(item.enabled, split, "{}", item.label);
        }
    }

    #[test]
    fn choices_become_the_layout_moves_they_name() {
        let ids = ids(3);
        let (me, other) = (ids[0], ids[1]);
        assert_eq!(command(me, Choice::Split(Axis::Vertical), None), Some(Command::Split(Axis::Vertical)));
        assert_eq!(
            command(me, Choice::Beside(Edge::Below), Some(other)),
            Some(Command::MoveTo(me, MoveTarget::Beside(other, Edge::Below)))
        );
        assert_eq!(
            command(me, Choice::Workspace(Edge::Left), None),
            Some(Command::MoveTo(me, MoveTarget::Workspace(Edge::Left)))
        );
        assert_eq!(
            command(me, Choice::Swap, Some(other)),
            Some(Command::MoveTo(me, MoveTarget::Swap(other)))
        );
        assert_eq!(command(me, Choice::Beside(Edge::Left), None), None, "a list needs its pick");
        assert_eq!(command(me, Choice::Swap, Some(me)), None, "not onto itself");
    }

    #[test]
    fn a_list_offers_sixteen_and_counts_the_rest() {
        let (shown, left_out) = capped((0..16).collect::<Vec<_>>());
        assert_eq!((shown.len(), left_out), (16, 0));
        let (shown, left_out) = capped((0..40).collect::<Vec<_>>());
        assert_eq!((shown.len(), left_out), (16, 24));
        assert_eq!(shown[15], 15, "the first sixteen, in order");
        assert_eq!(capped(Vec::<u8>::new()), (vec![], 0));
    }

    #[test]
    fn every_move_command_waits_for_the_gates_like_other_pane_commands() {
        let ids = ids(2);
        let command = Command::MoveTo(ids[0], MoveTarget::Swap(ids[1]));
        let focus = Rc::new(Focus::default());
        let (send, receive) = app::channel::<Action>();
        command.queue(&focus, send, false);
        assert!(
            matches!(receive.recv(), Some(Action::PaneCommand(Command::MoveTo(..), _, false))),
            "with nothing in the way the move is queued"
        );
        // A launch in progress, a confirmation, a review and a carried pane each
        // hold it back; with none of them (and the window active) it goes out.
        focus.launch.set(Some(LaunchTarget::Existing(ids[0])));
        command.queue(&focus, send, false);
        assert!(receive.recv().is_none());
        focus.launch.set(None);
        focus.confirming_dialog.set(true);
        command.queue(&focus, send, false);
        assert!(receive.recv().is_none());
        focus.confirming_dialog.set(false);
        focus.review_blocks_input.set(true);
        command.queue(&focus, send, false);
        assert!(receive.recv().is_none());
        focus.review_blocks_input.set(false);
        focus.pane_drag.press(ids[0], (0, 0));
        assert_eq!(focus.pane_drag.motion((50, 50)), pane_drag::Motion::Begin(ids[0]));
        assert!(focus.pane_drag.engaged());
        command.queue(&focus, send, false);
        assert!(receive.recv().is_none(), "nothing runs while a pane is carried");
    }

    #[test]
    fn a_console_can_move_to_every_other_workspace_or_a_new_one() {
        let spaces = vec![
            ("Main".to_owned(), false),
            ("Build".to_owned(), true),
            ("Logs".to_owned(), false),
        ];
        let targets = workspace_targets(&spaces, 1, true);
        assert_eq!(
            targets,
            [
                (Some(0), "1  Main".to_owned()),
                (Some(2), "3  Logs".to_owned()),
                (None, "New workspace".to_owned()),
            ]
        );
        assert_eq!(workspace_targets(&spaces[..1], 0, false), []);
        assert_eq!(workspace_targets(&spaces[..1], 0, true), [(None, "New workspace".to_owned())]);
        let item = workspace_item();
        assert!(item.enabled, "a lone console can still go to a new workspace");
        assert_eq!(command(ids(1)[0], Choice::ToWorkspace, None), None, "its list is of workspaces");
    }
}
