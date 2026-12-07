//! UI-only test of AccessKit action delivery through FLTK's blocking event loop.
use accesskit::{
    Action, ActionHandler, ActionRequest, ActivationHandler, Node, NodeId, Tree, TreeUpdate,
};
use fltk::{app, button::Button, frame::Frame, prelude::*, window::Window};
use fltk_accesskit::{Accessible, Adapter};

struct Source {
    nodes: Vec<(NodeId, Node)>,
    root: NodeId,
}
impl ActivationHandler for Source {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        Some(TreeUpdate {
            nodes: self.nodes.clone(),
            tree: Some(Tree::new(self.root)),
            focus: self.root,
        })
    }
}
enum Event {
    Action(ActionRequest),
    Changed,
}
struct Actions(app::Sender<Event>);
impl ActionHandler for Actions {
    fn do_action(&mut self, action: ActionRequest) {
        self.0.send(Event::Action(action));
        app::awake();
    }
}
fn main() {
    let app = app::App::default();
    let mut window = Window::default()
        .with_size(600, 300)
        .with_label("CYPRESS action fixture");
    let mut button = Button::new(30, 30, 200, 45, "Select Backend");
    let status = Frame::new(30, 100, 300, 45, "Application · fixture");
    let mut title = window.clone();
    let mut changed_status = status.clone();
    let (tx, rx) = app::channel::<Event>();
    let changed_tx = tx;
    button.set_callback(move |_| {
        title.set_label("Backend selected · fixture");
        changed_status.set_label("Backend · fixture");
        changed_tx.send(Event::Changed);
    });
    window.end();
    window.show();
    let (button_id, button_node) = button.make_node(&[]);
    let (status_id, status_node) = status.make_node(&[]);
    let (root_id, root_node) = window.make_node(&[button_id, status_id]);
    let mut adapter = Adapter::with_action_handler(
        &window,
        Source {
            nodes: vec![
                (button_id, button_node),
                (status_id, status_node),
                (root_id, root_node),
            ],
            root: root_id,
        },
        Actions(tx),
    );
    while app.wait() {
        while let Some(event) = rx.recv() {
            match event {
                Event::Action(action)
                    if action.target == button_id && action.action == Action::Click =>
                {
                    button.do_callback()
                }
                Event::Changed => {
                    let (button_id, button_node) = button.make_node(&[]);
                    let (status_id, status_node) = status.make_node(&[]);
                    let (_, root_node) = window.make_node(&[button_id, status_id]);
                    adapter.update_if_active(|| TreeUpdate {
                        nodes: vec![
                            (button_id, button_node),
                            (status_id, status_node),
                            (root_id, root_node),
                        ],
                        tree: None,
                        focus: root_id,
                    });
                }
                _ => {}
            }
        }
    }
}
