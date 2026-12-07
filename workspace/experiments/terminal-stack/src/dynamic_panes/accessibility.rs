//! AccessKit projection of controls and pane metadata in the dynamic terminal trial.
use super::{
    inspector::{Inspector, NODE_BASE},
    reader::Reader,
    registration::Form,
    terminal_review::{self, Review},
    Action as WorkspaceAction, Bounds, ConsoleId, Focus, FocusStamp, Ownership, Pane,
};
use accesskit::{
    Action, ActionHandler, ActionRequest, ActivationHandler, Node, NodeId, Rect, Role, Tree,
    TreeUpdate,
};
use fltk::{app, button::Button, frame::Frame, prelude::*, window::Window};
use fltk_accesskit::Accessible;
#[cfg(not(target_os = "macos"))]
use fltk_accesskit::Adapter;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos::Adapter;

const BUTTON_COUNT: usize = 19;
const THEME_INDEX: u64 = 11;
const SMALLER_TEXT_INDEX: u64 = 12;
const LARGER_TEXT_INDEX: u64 = 13;
const START_BUTTON_INDEX: usize = 9;
const REVIEW_BUTTON_INDEX: usize = 10;
const LIFECYCLE_BUTTON_START: u64 = (1 << 59) + (1 << 58);
const LIFECYCLE_BUTTON_END: u64 = 1 << 60;
const LABEL_COUNT: usize = 5;
const ROOT_ID: NodeId = NodeId((BUTTON_COUNT + LABEL_COUNT) as u64);
const REFERENCES_ID: NodeId = NodeId(ROOT_ID.0 + 1);
const INSPECTOR_ID: NodeId = NodeId(ROOT_ID.0 + 2);

pub(super) fn appearance_target(target: NodeId) -> bool {
    (THEME_INDEX..=LARGER_TEXT_INDEX).contains(&target.0)
}

pub(super) fn inspector_target(target: NodeId) -> bool {
    target == INSPECTOR_ID || (NODE_BASE..super::reader::ax::READER_ID_START).contains(&target.0)
}

fn scoped_pane_control(index: usize) -> bool {
    matches!(index, 0..=4 | 8..=10 | 14..=18)
}

fn pane_control_id(epoch: u64, index: usize) -> Option<NodeId> {
    let offset = epoch.checked_mul(32)?.checked_add(index as u64)?;
    LIFECYCLE_BUTTON_START
        .checked_add(offset)
        .filter(|&id| id < LIFECYCLE_BUTTON_END)
        .map(NodeId)
}

fn lifecycle_button_index(target: NodeId) -> Option<usize> {
    if !(LIFECYCLE_BUTTON_START..LIFECYCLE_BUTTON_END).contains(&target.0) {
        return None;
    }
    let index = ((target.0 - LIFECYCLE_BUTTON_START) % 32) as usize;
    scoped_pane_control(index).then_some(index)
}

pub(super) fn pane_control_intent(request: &ActionRequest) -> bool {
    request.action == Action::Click
        && lifecycle_button_index(request.target)
            .is_some_and(|index| !matches!(index, START_BUTTON_INDEX | REVIEW_BUTTON_INDEX))
}

fn console_node_id(id: ConsoleId) -> Option<NodeId> {
    id.serial()
        .checked_add(INSPECTOR_ID.0 + 1)
        .filter(|&id| id < terminal_review::NODE_START)
        .map(NodeId)
}

pub(super) fn requested_console(
    request: &ActionRequest,
    panes: &HashMap<ConsoleId, Pane>,
) -> Option<ConsoleId> {
    if request.action != Action::Focus
        || request.target.0 <= INSPECTOR_ID.0
        || request.target.0 >= terminal_review::NODE_START
    {
        return None;
    }
    panes
        .keys()
        .copied()
        .find(|&id| console_node_id(id) == Some(request.target))
}

struct PublishedTree {
    update: TreeUpdate,
    lifecycle: Option<FocusStamp>,
}

impl PublishedTree {
    fn supports(&self, request: &ActionRequest) -> bool {
        self.update
            .nodes
            .iter()
            .any(|(id, node)| *id == request.target && node.supports_action(request.action))
    }

    fn lifecycle_for(&self, request: &ActionRequest, index: usize) -> Option<FocusStamp> {
        self.lifecycle.filter(|&stamp| {
            pane_control_id(stamp.ownership_epoch, index) == Some(request.target)
                && self.supports(request)
        })
    }
}

struct Source(Arc<Mutex<PublishedTree>>);

impl ActivationHandler for Source {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        Some(self.0.lock().unwrap().update.clone())
    }
}

struct Actions {
    send: app::Sender<WorkspaceAction>,
    snapshot: Arc<Mutex<PublishedTree>>,
    ownership: Arc<Ownership>,
}

impl ActionHandler for Actions {
    fn do_action(&mut self, request: ActionRequest) {
        if let Some(index) = lifecycle_button_index(request.target) {
            if !matches!(index, START_BUTTON_INDEX | REVIEW_BUTTON_INDEX) {
                if self.snapshot.lock().unwrap().supports(&request) {
                    let epoch = (request.target.0 - LIFECYCLE_BUTTON_START) / 32;
                    if request.action == Action::Click {
                        self.ownership.begin_navigation_action();
                    }
                    self.send
                        .send(WorkspaceAction::Accessibility(request, Some(epoch)));
                }
                return;
            }
            let stamp = {
                let snapshot = self.snapshot.lock().unwrap();
                let stamp = snapshot.lifecycle_for(&request, index);
                if let Some(stamp) = stamp.filter(|_| request.action == Action::Click) {
                    if index == REVIEW_BUTTON_INDEX {
                        self.ownership.begin_review_action(stamp);
                    }
                }
                stamp
            };
            if let Some(stamp) = stamp {
                match (index, request.action) {
                    (REVIEW_BUTTON_INDEX, action) => {
                        self.send.send(WorkspaceAction::ReviewButton(stamp, action))
                    }
                    (START_BUTTON_INDEX, Action::Click) => {
                        self.send.send(WorkspaceAction::StartExisting(stamp))
                    }
                    (START_BUTTON_INDEX, Action::Focus) => {
                        self.send.send(WorkspaceAction::FocusStartExisting(stamp))
                    }
                    (_, _) => self.send.send(WorkspaceAction::Accessibility(
                        request,
                        Some(stamp.ownership_epoch),
                    )),
                }
            }
            return;
        }
        let gated = if inspector_target(request.target) || appearance_target(request.target) {
            self.snapshot
                .lock()
                .unwrap()
                .update
                .nodes
                .iter()
                .any(|(id, node)| *id == request.target && node.supports_action(request.action))
                .then(|| self.ownership.begin_navigation_action())
        } else if terminal_review::is_target(request.target)
            || super::registration::ax_target(request.target)
        {
            Some(self.ownership.epoch())
        } else {
            None
        };
        self.send
            .send(WorkspaceAction::Accessibility(request, gated));
    }
}

pub(super) struct WorkspaceAccessibility {
    adapter: Adapter,
    snapshot: Arc<Mutex<PublishedTree>>,
    window: Window,
    buttons: [Button; BUTTON_COUNT],
    labels: [Frame; LABEL_COUNT],
    references: Option<Button>,
    inspector: Option<Button>,
    review_key: Option<terminal_review::AxKey>,
}

impl WorkspaceAccessibility {
    pub(super) fn attach(
        window: &Window,
        buttons: [&Button; BUTTON_COUNT],
        labels: [&Frame; LABEL_COUNT],
        references: Option<&Button>,
        inspector: Option<&Button>,
        ownership: Arc<Ownership>,
        actions: app::Sender<WorkspaceAction>,
    ) -> Self {
        let buttons = buttons.map(Clone::clone);
        let labels = labels.map(Clone::clone);
        let snapshot = Arc::new(Mutex::new(PublishedTree {
            update: tree(
                window,
                &buttons,
                &labels,
                references,
                inspector,
                &HashMap::new(),
                &Focus::default(),
                None,
                None,
                None,
                None,
            ),
            lifecycle: None,
        }));
        let adapter = Adapter::with_action_handler(
            window,
            Source(snapshot.clone()),
            Actions {
                send: actions,
                snapshot: snapshot.clone(),
                ownership,
            },
        );
        Self {
            adapter,
            snapshot,
            window: window.clone(),
            buttons,
            labels,
            references: references.cloned(),
            inspector: inspector.cloned(),
            review_key: None,
        }
    }

    pub(super) fn dispatch(&mut self, request: ActionRequest) {
        let button = if request.target == INSPECTOR_ID {
            self.inspector.as_mut()
        } else if request.target == REFERENCES_ID {
            self.references.as_mut()
        } else {
            lifecycle_button_index(request.target)
                .or_else(|| usize::try_from(request.target.0).ok())
                .and_then(|index| self.buttons.get_mut(index))
        };
        let Some(button) = button.filter(|button| button.visible_r() && button.active_r()) else {
            return;
        };
        match request.action {
            Action::Click => {
                if appearance_target(request.target) {
                    let _ = button.take_focus();
                }
                button.do_callback();
            }
            Action::Focus => {
                let _ = button.take_focus();
            }
            _ => {}
        }
    }

    pub(super) fn refresh(
        &mut self,
        panes: &HashMap<ConsoleId, Pane>,
        focus: &Focus,
        reader: Option<&Reader>,
        project_inspector: Option<&Inspector>,
        registration: Option<&Form>,
        review: Option<&Review>,
    ) {
        let review_key = review.and_then(Review::ax_key);
        if review_key.is_none() || self.review_key != review_key {
            self.review_key = review_key;
            self.refresh_tree(
                panes,
                focus,
                reader,
                project_inspector,
                registration,
                review,
            );
        }
        #[cfg(target_os = "macos")]
        self.adapter.refresh_host_focus();
    }

    fn refresh_tree(
        &mut self,
        panes: &HashMap<ConsoleId, Pane>,
        focus: &Focus,
        reader: Option<&Reader>,
        project_inspector: Option<&Inspector>,
        registration: Option<&Form>,
        review: Option<&Review>,
    ) {
        let lifecycle_stamp = focus.selected.get().map(|console| FocusStamp {
            console,
            ownership_epoch: focus.ownership.epoch(),
        });
        let mut current = tree(
            &self.window,
            &self.buttons,
            &self.labels,
            self.references.as_ref(),
            self.inspector.as_ref(),
            panes,
            focus,
            reader,
            project_inspector,
            registration,
            review,
        );
        {
            // A client may first activate accessibility after the UI changes.
            let mut snapshot = self.snapshot.lock().unwrap();
            snapshot.lifecycle = lifecycle_stamp;
            if snapshot.update == current {
                return;
            }
            snapshot.update = current.clone();
        }
        current.tree = None;
        self.adapter.update_if_active(|| current);
    }
}

fn tree(
    window: &Window,
    buttons: &[Button; BUTTON_COUNT],
    labels: &[Frame; LABEL_COUNT],
    references: Option<&Button>,
    inspector: Option<&Button>,
    panes: &HashMap<ConsoleId, Pane>,
    focus: &Focus,
    reader: Option<&Reader>,
    project_inspector: Option<&Inspector>,
    registration: Option<&Form>,
    review: Option<&Review>,
) -> TreeUpdate {
    let native_focus = app::focus().map(|widget| widget.as_widget_ptr());
    let mut tree_focus = ROOT_ID;
    let mut nodes = Vec::new();
    let buttons = buttons
        .iter()
        .enumerate()
        .filter_map(|(index, button)| {
            if scoped_pane_control(index) {
                Some((pane_control_id(focus.ownership.epoch(), index)?, button))
            } else {
                Some((NodeId(index as u64), button))
            }
        })
        .chain(references.map(|button| (REFERENCES_ID, button)))
        .chain(inspector.map(|button| (INSPECTOR_ID, button)));
    for (id, button) in buttons.filter(|(_, button)| button.visible_r()) {
        let (_, mut node) = button.make_node(&[]);
        match id.0 {
            THEME_INDEX => node.set_description(
                "Switch between Dark and Light themes. Control Shift F10 focuses this control.",
            ),
            SMALLER_TEXT_INDEX => node.set_label("Decrease terminal text size"),
            LARGER_TEXT_INDEX => node.set_label("Increase terminal text size"),
            _ => {}
        }
        if !button.active_r() {
            node.set_disabled();
            node.remove_action(Action::Click);
            node.remove_action(Action::Focus);
        } else if native_focus == Some(button.as_widget_ptr()) {
            tree_focus = id;
        }
        nodes.push((id, node));
    }
    for (index, label) in labels
        .iter()
        .enumerate()
        .filter(|(_, label)| label.visible_r() && !label.label().is_empty())
    {
        let (_, mut node) = label.make_node(&[]);
        node.remove_action(Action::Click);
        if index == 2 {
            node.set_label(format!("Terminal text size: {}", label.label()));
        } else if index == 0 {
            if let Some(details) = label.tooltip() {
                node.set_label(details);
            }
        }
        nodes.push((NodeId((BUTTON_COUNT + index) as u64), node));
    }
    if focus.launch.get().is_none() {
        let mut visible_panes: Vec<_> = panes
            .iter()
            .filter(|(_, pane)| pane.frame.visible_r() && pane.frame.active_r())
            .collect();
        visible_panes.sort_unstable_by_key(|(&id, _)| id);
        for (&id, pane) in visible_panes {
            let Some(node_id) = console_node_id(id) else {
                continue;
            };
            let owns_focus = focus.accepts_input(id)
                || (pane.session.is_none() && focus.selected.get() == Some(id));
            if owns_focus && native_focus == Some(pane.frame.as_widget_ptr()) {
                tree_focus = node_id;
            }
            nodes.push((
                node_id,
                terminal_node(pane, focus.selected.get() == Some(id)),
            ));
        }
    }
    if let Some(registration) = registration {
        registration.ax_append(&mut nodes, &mut tree_focus);
    }
    let mut children: Vec<_> = nodes.iter().map(|(id, _)| *id).collect();
    if let Some(inspector) = project_inspector {
        if let Some(group) = inspector.ax_append(&mut nodes, &mut tree_focus) {
            children.push(group);
        }
    }
    if let Some(reader) = reader {
        if let Some(document) = reader.ax_append(&mut nodes, &mut tree_focus) {
            children.push(document);
        }
    }
    if let Some(review) = review {
        if let Some(group) = review.ax_append(&mut nodes, &mut tree_focus) {
            children.push(group);
        }
    }
    let (_, mut root) = window.make_node(&children);
    root.remove_action(Action::Click);
    nodes.push((ROOT_ID, root));
    TreeUpdate {
        nodes,
        tree: Some(Tree::new(ROOT_ID)),
        focus: tree_focus,
    }
}

fn terminal_node(pane: &Pane, selected: bool) -> Node {
    let Bounds { x, y, w, h } = Bounds::of(&pane.frame);
    let mut node = Node::new(if pane.session.is_some() {
        Role::Terminal
    } else {
        Role::Group
    });
    node.set_label(pane.title.as_str());
    node.set_bounds(Rect::new(
        x.into(),
        y.into(),
        f64::from(x) + f64::from(w),
        f64::from(y) + f64::from(h),
    ));
    node.add_action(Action::Focus);
    node.set_selected(selected);
    let status = pane.status();
    match (selected, status.is_empty()) {
        (true, true) => node.set_description("Selected console"),
        (true, false) => node.set_description(format!("Selected console · {status}")),
        (false, false) => node.set_description(status),
        (false, true) => {}
    }
    node
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pane_layout::{Axis, Layout};

    #[test]
    fn review_click_cannot_move_from_published_console_to_current_selection() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, Axis::Vertical).unwrap();
        let focus = Focus::default();
        let publish = |console| {
            let stamp = FocusStamp {
                console,
                ownership_epoch: focus.ownership.epoch(),
            };
            let id = pane_control_id(stamp.ownership_epoch, REVIEW_BUTTON_INDEX).unwrap();
            let mut node = Node::new(Role::Button);
            node.add_action(Action::Click);
            let request = ActionRequest {
                target: id,
                action: Action::Click,
                data: None,
            };
            (
                PublishedTree {
                    update: TreeUpdate {
                        nodes: vec![(id, node)],
                        tree: None,
                        focus: id,
                    },
                    lifecycle: Some(stamp),
                },
                request,
            )
        };
        focus.select(first);
        let (previous, stale_request) = publish(first);
        focus.select(second);
        let old_stamp = previous
            .lifecycle_for(&stale_request, REVIEW_BUTTON_INDEX)
            .expect("old publication");
        focus.ownership.begin_review_action(old_stamp);
        assert!(!focus.ownership.review_blocks_input());
        focus.request_review_at(old_stamp);
        focus.ownership.end_review_action(old_stamp);
        assert!(focus.take_ready_review(true).is_none());
        let (current, new_request) = publish(second);
        assert!(current
            .lifecycle_for(&stale_request, REVIEW_BUTTON_INDEX)
            .is_none());
        let stamp = current
            .lifecycle_for(&new_request, REVIEW_BUTTON_INDEX)
            .unwrap();
        focus.ownership.begin_review_action(stamp);
        assert!(focus.ownership.review_blocks_input());
        focus.request_review_at(stamp);
        focus.ownership.end_review_action(stamp);
        assert!(!focus.ownership.review_blocks_input());
        assert_eq!(focus.take_ready_review(true).unwrap().console, second);
    }

    #[test]
    fn pane_ids_remain_disjoint_and_are_not_reused_after_close() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let (second, _) = layout.split(first, Axis::Vertical).unwrap();
        let first_node = console_node_id(first).unwrap();
        let second_node = console_node_id(second).unwrap();
        assert!(first_node.0 > ROOT_ID.0);
        assert!(second_node.0 > ROOT_ID.0);
        assert_ne!(first_node, second_node);

        assert!(layout.zoom(first));
        layout.restore();
        assert_eq!(console_node_id(first), Some(first_node));
        assert_eq!(console_node_id(second), Some(second_node));

        layout.close(second).unwrap();
        let (replacement, _) = layout.split(first, Axis::Vertical).unwrap();
        assert_ne!(console_node_id(replacement), Some(second_node));
    }
}
