//! AccessKit projection of controls and pane metadata in the dynamic terminal trial.
use super::{
    inspector::{Inspector, NODE_BASE},
    reader::Reader,
    registration::Form,
    terminal_review::{self, Review},
    Action as WorkspaceAction, Bounds, ConsoleId, Focus, Ownership, Pane,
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

// The controls this tree still publishes as buttons: the synthetic project
// chooser (cancel, alpha, beta) and the Arrange panel. The retired toolbar and
// footer controls are gone; the new chrome (top bar, pane headers and menus,
// sidebar, Settings) gets its accessibility in the gated accessibility phase.
const BUTTON_COUNT: usize = 7;
const LIFECYCLE_BUTTON_START: u64 = (1 << 59) + (1 << 58);
const LIFECYCLE_BUTTON_END: u64 = 1 << 60;
const LABEL_COUNT: usize = 2;
const ROOT_ID: NodeId = NodeId((BUTTON_COUNT + LABEL_COUNT) as u64);

pub(super) fn inspector_target(target: NodeId) -> bool {
    (NODE_BASE..super::reader::ax::READER_ID_START).contains(&target.0)
}

fn scoped_pane_control(index: usize) -> bool {
    // The Arrange panel's buttons.
    matches!(index, 3..=6)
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
    request.action == Action::Click && lifecycle_button_index(request.target).is_some()
}

fn console_node_id(id: ConsoleId) -> Option<NodeId> {
    id.serial()
        .checked_add(ROOT_ID.0 + 1)
        .filter(|&id| id < terminal_review::NODE_START)
        .map(NodeId)
}

pub(super) fn requested_console(
    request: &ActionRequest,
    panes: &HashMap<ConsoleId, Pane>,
) -> Option<ConsoleId> {
    if request.action != Action::Focus
        || request.target.0 <= ROOT_ID.0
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
}

impl PublishedTree {
    fn supports(&self, request: &ActionRequest) -> bool {
        self.update
            .nodes
            .iter()
            .any(|(id, node)| *id == request.target && node.supports_action(request.action))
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
        if lifecycle_button_index(request.target).is_some() {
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
        let gated = if inspector_target(request.target) {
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
    review_key: Option<terminal_review::AxKey>,
}

impl WorkspaceAccessibility {
    pub(super) fn attach(
        window: &Window,
        buttons: [&Button; BUTTON_COUNT],
        labels: [&Frame; LABEL_COUNT],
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
                &HashMap::new(),
                &Focus::default(),
                None,
                None,
                None,
                None,
            ),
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
            review_key: None,
        }
    }

    pub(super) fn dispatch(&mut self, request: ActionRequest) {
        let button = lifecycle_button_index(request.target)
            .or_else(|| usize::try_from(request.target.0).ok())
            .and_then(|index| self.buttons.get_mut(index));
        let Some(button) = button.filter(|button| button.visible_r() && button.active_r()) else {
            return;
        };
        match request.action {
            Action::Click => button.do_callback(),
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
        let mut current = tree(
            &self.window,
            &self.buttons,
            &self.labels,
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
        });
    for (id, button) in buttons.filter(|(_, button)| button.visible_r()) {
        let (_, mut node) = button.make_node(&[]);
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
    node.set_label(pane.display_title());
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
