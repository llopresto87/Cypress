//! Project registration and deliberate console launch form.

mod arguments;
pub(super) mod harness;
mod launch;
#[cfg(feature = "plant-link-check")]
pub(super) mod plant_loader;
mod preferences;
mod reader_prefs;
mod registry;
#[cfg(unix)]
mod startup;
mod topology;
pub(super) use launch::{Cancellation, Job};
pub(super) use preferences::{
    start_restore, AppearanceEdit, ForgetPermit, LauncherRecord, PreferenceEdit, PreferenceResult,
    RestoreUpdate, SidebarPrefs, TerminalPrefs, Writes,
};
pub(super) use reader_prefs::ReaderPrefs;
#[cfg(unix)]
pub(crate) use registry::{exec_registered, EXEC_ARG};
pub(super) use registry::{Registration, Registry, SavedIdentity};
pub(super) use topology::{
    LayoutChanges, LayoutEdit, LayoutRevision, SavedConsole, SavedLayout, MAX_SAVED_CONSOLES,
};

use super::{theme, Action, Focus};
use accesskit::{Action as AxAction, ActionData, ActionRequest, Node, NodeId, Rect, Role};
use fltk::{
    app,
    button::Button,
    enums::{Align, CallbackTrigger, Event, Key, Shortcut},
    frame::Frame,
    group::Flex,
    input::Input,
    menu::Choice,
    output::Output,
    prelude::*,
};
use fltk_accesskit::Accessible;
use std::{
    cell::{Cell, RefCell},
    ffi::OsString,
    io,
    rc::Rc,
};

const ROW_HEIGHT: i32 = 34;
const CARD_WIDTH: i32 = 720;
/// The form strip: six rows of 34 px, the card's padding and margins, and
/// room for the feedback line.
pub(super) const HEIGHT: i32 = 6 * ROW_HEIGHT + 7 * 8 + 28 + 16 + 40;
const AX_BASE: u64 = 1 << 60;
const AX_END: u64 = 1 << 61;
const AX_SLOTS: u64 = 11;

thread_local! {
    static ARGUMENT_DROP_GUARD: RefCell<Option<(Input, ArgumentRejection)>> = const { RefCell::new(None) };
}

#[derive(Clone)]
struct ArgumentRejection {
    blocked: Rc<Cell<bool>>,
    generation: Rc<Cell<u64>>,
    feedback: Frame,
}

impl ArgumentRejection {
    fn reject(&self, message: &str) {
        reject_argument_input(&self.blocked, &self.generation);
        let mut feedback = self.feedback.clone();
        feedback.set_label(message);
        feedback.set_tooltip(message);
    }
}

fn reject_argument_input(blocked: &Cell<bool>, generation: &Cell<u64>) {
    if !blocked.replace(true) {
        advance_generation(generation);
    }
}

fn argument_field_blocks_drop(event: Event, field_in_window: bool, over_field: bool) -> bool {
    field_in_window
        && over_field
        && matches!(event, Event::DndEnter | Event::DndDrag | Event::DndRelease)
}

fn dispatch_launch_form_event(event: Event, window: app::WindowPtr) -> bool {
    // Pointer presses hide the focus rings of buttons, key presses bring them back.
    theme::note_input(event);
    if matches!(event, Event::DndEnter | Event::DndDrag | Event::DndRelease)
        && ARGUMENT_DROP_GUARD.with_borrow(|guard| {
            let Some((input, rejection)) = guard.as_ref() else {
                return false;
            };
            if !input.visible_r()
                || !input
                    .top_window()
                    .is_some_and(|owner| owner.as_widget_ptr() == window.cast())
            {
                return false;
            }
            // FLTK delivers DndRelease to its current below-mouse widget.
            let release_target_is_field = event == Event::DndRelease
                && app::belowmouse::<fltk::widget::Widget>()
                    .is_some_and(|widget| widget.as_widget_ptr() == input.as_widget_ptr());
            if !argument_field_blocks_drop(
                event,
                true,
                app::event_inside_widget(input) || release_target_is_field,
            ) {
                return false;
            }
            // Cocoa may withhold Release after a refused hover. Latch here
            // so unchanged arguments cannot be submitted after an attempted drop.
            rejection.reject(arguments::DRAG_REJECTED);
            true
        })
    {
        return false;
    }
    // FLTK provides the live window pointer for this dispatch.
    unsafe { app::handle_raw(event, window) }
}

fn is_argument_paste_shortcut(key: Key, state: Shortcut) -> bool {
    ((key == Key::from_char('v') || key == Key::from_char('V'))
        && state.intersects(Shortcut::Meta | Shortcut::Ctrl))
        || (key == Key::Insert && state.contains(Shortcut::Shift))
}

pub(super) fn ax_target(id: NodeId) -> bool {
    (AX_BASE..AX_END).contains(&id.0)
}

#[derive(Clone)]
pub(super) struct Request {
    generation: u64,
    owner_epoch: u64,
    pub(super) action: FormAction,
}

impl Request {
    fn new(generation: u64, focus: &Focus, action: FormAction) -> Option<Self> {
        focus.observe_window().then(|| Self {
            generation,
            owner_epoch: focus.ownership.epoch(),
            action,
        })
    }

    fn is_current(&self, generation: u64, focus: &Focus) -> bool {
        self.generation == generation
            && focus.observe_window()
            && self.owner_epoch == focus.ownership.epoch()
    }
}

fn handle_form_event(event: Event, send: app::Sender<Action>, focus: &Focus) -> bool {
    if matches!(event, Event::Focus | Event::Unfocus | Event::Hide) {
        focus.observe_window();
    }
    if event == Event::KeyDown && app::event_key() == Key::Escape {
        send.send(Action::CancelLaunch);
        return true;
    }
    false
}

fn escape(widget: &mut impl WidgetBase, send: app::Sender<Action>, focus: &Rc<Focus>) {
    let focus = focus.clone();
    widget.handle(move |widget, event| {
        theme::outlined::hover(widget, event);
        handle_form_event(event, send, &focus)
    });
}

#[derive(Clone)]
pub(super) enum FormAction {
    Register(String),
    /// "Browse…": choose the project folder in the system's chooser. The
    /// folder it names is then registered exactly as if it had been typed.
    Browse,
    ForgetUnavailable,
    ForgetSelected {
        project: usize,
        confirm: bool,
    },
    Launch {
        project: Option<usize>,
        executable: String,
        arguments: Result<Vec<OsString>, &'static str>,
    },
}

pub(super) struct Form {
    pub(super) panel: Flex,
    path: Input,
    browse: Button,
    add: Button,
    projects: Choice,
    executable: Input,
    arguments: Input,
    rejected_argument_paste: Rc<Cell<bool>>,
    warning: Frame,
    feedback: Frame,
    launch: Button,
    cancel: Button,
    forget: Button,
    forget_project: Button,
    forget_confirmation: Rc<Cell<Option<usize>>>,
    cwd: Output,
    menu_rows: Rc<RefCell<Vec<(usize, String)>>>,
    generation: Rc<Cell<u64>>,
    busy: bool,
    pinned: bool,
    preference_request: Option<u64>,
}

impl Form {
    pub(super) fn capacity_fixture(message: &str) {
        let (send, _) = app::channel::<Action>();
        let window = fltk::window::Window::new(0, 0, 730, 300, "Console capacity");
        let mut form = Self::new(send, Rc::new(Focus::default()));
        window.end();
        form.set_feedback(message);
        assert_eq!(form.feedback.label(), message);
        assert_eq!(form.feedback.tooltip().as_deref(), Some(message));
        assert!(!window.shown());
    }

    pub(super) fn new(send: app::Sender<Action>, focus: Rc<Focus>) -> Self {
        // Intercept argument drops before the native provider is queried.
        unsafe { app::event_dispatch(dispatch_launch_form_event) };
        let palette = theme::selected();
        // A centred card on the window surface: the strip is full width, the
        // card is CARD_WIDTH (less in a narrow window) with spacers either side.
        let mut panel = Flex::default().row();
        panel.set_frame(fltk::enums::FrameType::FlatBox);
        panel.set_color(theme::Role::Window.color());
        panel.set_margins(0, 8, 0, 8);
        panel.set_pad(0);
        let left_space = Frame::default();
        let mut card = Flex::default().column();
        card.set_frame(fltk::enums::FrameType::BorderBox);
        card.set_color(theme::Role::Sidebar.color());
        card.set_margins(16, 14, 16, 14);
        card.set_pad(8);
        panel.fixed(&card, CARD_WIDTH);
        let _ = &left_space;

        let mut registration = Flex::default().row();
        registration.set_pad(6);
        let mut path_label = Frame::default().with_label("Project folder");
        registration.fixed(&path_label, 100);
        let mut path = Input::default();
        palette.style_input(&mut path);
        path.set_tooltip("Absolute path to the project folder");
        let mut browse = Button::default().with_label("Browse\u{2026}");
        browse.set_tooltip("Choose the project folder in a folder chooser instead of typing its path");
        registration.fixed(&browse, 90);
        let mut add = Button::default().with_label("Register folder");
        registration.fixed(&add, 126);
        registration.end();

        let mut selection = Flex::default().row();
        selection.set_pad(6);
        let mut cwd_label = Frame::default().with_label("Project cwd");
        cwd_label.set_align(Align::Left | Align::Inside);
        selection.fixed(&cwd_label, 100);
        let mut projects = Choice::default();
        projects.set_tooltip("Choose a registered project");
        selection.fixed(&projects, 180);
        let mut cwd = Output::default();
        cwd.set_tooltip("Physical working directory of the selected project");
        selection.end();

        let mut command = Flex::default().row();
        command.set_pad(6);
        let mut exec_label = Frame::default().with_label("Executable");
        exec_label.set_align(Align::Left | Align::Inside);
        command.fixed(&exec_label, 100);
        let mut executable = Input::default();
        palette.style_input(&mut executable);
        executable.set_value("/bin/sh");
        executable.set_tooltip("Absolute path to an executable, without arguments");
        command.end();
        let mut argument_row = Flex::default().row();
        argument_row.set_pad(6);
        let mut argument_label = Frame::default().with_label("Arguments (JSON)");
        argument_row.fixed(&argument_label, 116);
        let mut arguments = Input::default();
        palette.style_input(&mut arguments);
        arguments.set_maximum_size(arguments::WIDGET_LIMIT);
        arguments.set_tooltip(
            "Optional. Type a JSON string array, for example [\"--flag\", \"two words\"]. Blank means no arguments. Paste is unavailable.",
        );
        let mut argument_example = Frame::default().with_label(r#"e.g. ["-l", "two words"]"#);
        argument_row.fixed(&argument_example, 155);
        argument_row.end();

        let mut warning = Frame::default().with_label(
            "Launch uses your permissions and environment. Consoles sharing a folder can overwrite files.",
        );
        warning
            .set_tooltip("The executable is not sandboxed and may run its normal startup scripts.");
        let mut feedback = Frame::default();
        let mut controls = Flex::default().row();
        controls.set_pad(6);
        let mut launch = Button::default().with_label("Launch console");
        let mut cancel = Button::default().with_label("Cancel");
        let mut forget = Button::default().with_label("Forget unavailable");
        forget.set_tooltip("Remove saved folders that are missing or have been replaced");
        forget.hide();
        let mut forget_project = Button::default().with_label("Forget selected");
        forget_project.set_tooltip("Remove the selected folder from this workspace");
        forget_project.deactivate();
        let _space = Frame::default();
        controls.fixed(&launch, 126);
        controls.fixed(&cancel, 90);
        controls.fixed(&forget, 155);
        controls.fixed(&forget_project, 126);
        controls.end();

        for button in [
            &mut browse,
            &mut add,
            &mut cancel,
            &mut forget,
            &mut forget_project,
        ] {
            palette.style_button(button);
        }
        palette.style_primary_button(&mut launch);
        projects.set_color(theme::Role::Reader.color());
        projects.set_text_color(theme::Role::Text.color());
        projects.set_text_font(theme::UI_FONT);
        cwd.set_color(theme::Role::Reader.color());
        cwd.set_text_color(theme::Role::Muted.color());
        cwd.set_text_font(theme::UI_FONT);
        for frame in [
            &mut path_label,
            &mut cwd_label,
            &mut exec_label,
            &mut argument_label,
            &mut argument_example,
            &mut warning,
            &mut feedback,
        ] {
            palette.style_frame(frame, theme::Role::Sidebar, 13);
            frame.set_align(Align::Inside | Align::Left);
        }
        argument_example.set_label_color(theme::Role::Muted.color());
        warning.set_label_color(theme::Role::Muted.color());
        warning.set_align(Align::Inside | Align::Left | Align::Wrap | Align::Clip);
        feedback.set_align(Align::Inside | Align::Left | Align::Wrap | Align::Clip);
        launch.deactivate();
        feedback.set_label("Enter an absolute project folder path to register.");
        for row in [
            &registration,
            &selection,
            &command,
            &argument_row,
            &controls,
        ] {
            card.fixed(row, ROW_HEIGHT);
        }
        card.fixed(&warning, ROW_HEIGHT);
        card.end();
        let _right_space = Frame::default();
        panel.end();
        panel.hide();
        // Rounded outlined buttons with hover and pressed fills, flat bordered
        // fields, and the cwd and choice in the same field look.
        for (button, primary) in [
            (&mut browse, false),
            (&mut add, false),
            (&mut cancel, false),
            (&mut forget, false),
            (&mut forget_project, false),
            (&mut launch, true),
        ] {
            let face = theme::outlined::Face::Label;
            theme::outlined::style(button, face);
            if primary {
                button.set_label_font(theme::UI_BOLD_FONT);
            }
        }
        projects.set_text_size(13);
        theme::outlined::style_choice(&mut projects);
        cwd.set_frame(fltk::enums::FrameType::DownBox);

        escape(&mut add, send, &focus);
        escape(&mut browse, send, &focus);
        escape(&mut projects, send, &focus);
        escape(&mut cwd, send, &focus);
        escape(&mut executable, send, &focus);
        escape(&mut launch, send, &focus);
        escape(&mut cancel, send, &focus);

        let generation = Rc::new(Cell::new(0_u64));
        let executable_generation = generation.clone();
        executable.set_trigger(CallbackTrigger::Changed);
        executable.set_callback(move |_| advance_generation(&executable_generation));
        let rejected_argument_paste = Rc::new(Cell::new(false));
        let paste_rejection = ArgumentRejection {
            blocked: rejected_argument_paste.clone(),
            generation: generation.clone(),
            feedback: feedback.clone(),
        };
        ARGUMENT_DROP_GUARD.with_borrow_mut(|guard| {
            *guard = Some((arguments.clone(), paste_rejection.clone()));
        });
        let paste_focus = focus.clone();
        let mut paste_feedback = feedback.clone();
        arguments.handle(move |input, event| {
            let keyboard_paste = matches!(event, Event::KeyDown | Event::Shortcut)
                && input.has_focus()
                && is_argument_paste_shortcut(app::event_key(), app::event_state());
            let middle_paste = event == Event::Released && app::event_button() == 2;
            if keyboard_paste || middle_paste || event == Event::Paste {
                paste_rejection.reject(arguments::PASTE_REJECTED);
                return true;
            }
            if event == Event::Push && app::event_button() == 3 {
                // The native context menu has a Paste action that bypasses
                // the key handler and requests clipboard data immediately.
                paste_feedback.set_label(arguments::PASTE_REJECTED);
                paste_feedback.set_tooltip(arguments::PASTE_REJECTED);
                return true;
            }
            handle_form_event(event, send, &paste_focus)
        });
        let arguments_generation = generation.clone();
        let edited_paste = rejected_argument_paste.clone();
        arguments.set_trigger(CallbackTrigger::Changed);
        arguments.set_callback(move |_| {
            edited_paste.set(false);
            advance_generation(&arguments_generation);
        });
        let path_value = path.clone();
        let register_generation = generation.clone();
        let register_focus = focus.clone();
        let register = move || {
            let action = FormAction::Register(path_value.value());
            if let Some(request) = Request::new(register_generation.get(), &register_focus, action)
            {
                send.send(Action::ProjectForm(request));
            }
        };
        let register_by_key = register.clone();
        add.set_callback(move |_| register());
        // Browse only asks: the chooser opens from the event loop, after this
        // callback has returned, so no state is held while it is up.
        let browse_generation = generation.clone();
        let browse_focus = focus.clone();
        browse.set_callback(move |_| {
            if let Some(request) =
                Request::new(browse_generation.get(), &browse_focus, FormAction::Browse)
            {
                send.send(Action::ProjectForm(request));
            }
        });
        let path_focus = focus.clone();
        path.handle(move |_, event| {
            if matches!(event, Event::Focus | Event::Unfocus | Event::Hide) {
                path_focus.observe_window();
            }
            if event != Event::KeyDown {
                return false;
            }
            match app::event_key() {
                Key::Enter | Key::KPEnter => register_by_key(),
                Key::Escape => send.send(Action::CancelLaunch),
                _ => return false,
            }
            true
        });
        let menu_rows = Rc::new(RefCell::new(Vec::<(usize, String)>::new()));
        let forget_confirmation = Rc::new(Cell::new(None));
        let data = menu_rows.clone();
        let choice_generation = generation.clone();
        let mut current_cwd = cwd.clone();
        let choice_confirmation = forget_confirmation.clone();
        let mut choice_forget = forget_project.clone();
        let mut choice_launch = launch.clone();
        let mut choice_feedback = feedback.clone();
        projects.set_callback(move |choice| {
            if let Some((_, path)) = menu_selection(&data.borrow(), choice.value()) {
                show_cwd(&mut current_cwd, path);
                choice_forget.activate();
                choice_launch.activate();
                if choice_confirmation.replace(None).is_some() {
                    choice_forget.set_label("Forget selected");
                    choice_feedback.set_label("Project selection changed.");
                    choice_feedback.set_tooltip("");
                }
                advance_generation(&choice_generation);
            }
        });
        let launch_rows = menu_rows.clone();
        let project_value = projects.clone();
        let executable_value = executable.clone();
        let arguments_value = arguments.clone();
        let launch_paste = rejected_argument_paste.clone();
        let forget_generation = generation.clone();
        let forget_focus = focus.clone();
        escape(&mut forget, send, &focus);
        forget.set_callback(move |_| {
            if let Some(request) = Request::new(
                forget_generation.get(),
                &forget_focus,
                FormAction::ForgetUnavailable,
            ) {
                send.send(Action::ProjectForm(request));
            }
        });
        let selected_generation = generation.clone();
        let selected_rows = menu_rows.clone();
        let selected_choice = projects.clone();
        let selected_focus = focus.clone();
        let selected_confirmation = forget_confirmation.clone();
        escape(&mut forget_project, send, &focus);
        forget_project.set_callback(move |_| {
            let Some((project, _)) =
                menu_selection(&selected_rows.borrow(), selected_choice.value()).cloned()
            else {
                return;
            };
            let action = FormAction::ForgetSelected {
                project,
                confirm: selected_confirmation.get() == Some(project),
            };
            if let Some(request) = Request::new(selected_generation.get(), &selected_focus, action)
            {
                send.send(Action::ProjectForm(request));
            }
        });
        let launch_generation = generation.clone();
        launch.set_callback(move |_| {
            let action = FormAction::Launch {
                project: menu_selection(&launch_rows.borrow(), project_value.value())
                    .map(|(id, _)| *id),
                executable: executable_value.value(),
                arguments: if launch_paste.get() {
                    Err(arguments::PASTE_REJECTED)
                } else {
                    arguments::parse(&arguments_value.value())
                },
            };
            if let Some(request) = Request::new(launch_generation.get(), &focus, action) {
                send.send(Action::ProjectForm(request));
            }
        });
        cancel.emit(send, Action::CancelLaunch);

        Self {
            panel,
            path,
            browse,
            add,
            projects,
            executable,
            arguments,
            rejected_argument_paste,
            warning,
            feedback,
            launch,
            cancel,
            forget,
            forget_project,
            forget_confirmation,
            cwd,
            menu_rows,
            generation,
            busy: false,
            pinned: false,
            preference_request: None,
        }
    }

    pub(super) fn fixture_action(&mut self, action: FormAction) {
        use std::path::Path;
        let message = match action {
            FormAction::ForgetUnavailable => return,
            FormAction::ForgetSelected { project, confirm } => {
                if confirm {
                    let _ = self.remove_project(project);
                    "Fixture folder forgotten. Project files were kept."
                } else {
                    self.arm_forget(project);
                    return;
                }
            }
            FormAction::Register(path) if Path::new(&path).is_absolute() => {
                let _ = self.show_project(0, "/tmp/fixture-project");
                "Fixture project registered."
            }
            FormAction::Register(_) => "Enter an absolute project folder path.",
            FormAction::Browse => "The folder chooser is not part of this fixture.",
            FormAction::Launch {
                project,
                executable,
                arguments,
            } => {
                if project.is_none() || !Path::new(&executable).is_absolute() {
                    "Select a project and enter an absolute executable path."
                } else if let Err(message) = arguments {
                    message
                } else if executable != "/bin/sh" {
                    "Fixture launch failed: executable unavailable."
                } else {
                    "Fixture launch confirmed; no process was started."
                }
            }
        };
        self.set_feedback(message);
    }

    pub(super) fn show_forget(&mut self, show: bool) {
        if show {
            self.forget.show();
        } else {
            self.forget.hide();
        }
        self.panel.layout();
    }

    pub(super) fn restore_project(&mut self, id: usize, path: &str) -> io::Result<()> {
        let selection = usize::try_from(self.projects.value()).ok();
        self.show_project(id, path)?;
        if let Some(row) = selection {
            self.select_row(row);
        }
        if self.busy {
            self.launch.deactivate();
        }
        Ok(())
    }

    pub(super) fn begin_preference_edit(&mut self, request: u64, message: &str) {
        self.set_feedback(message);
        self.preference_request = Some(request);
    }

    pub(super) fn matches_preference_edit(&self, request: u64) -> bool {
        self.preference_request == Some(request)
    }

    pub(super) fn mark_preferences_saved(&mut self) {
        let feedback = self.feedback.label();
        if let Some(message) = feedback.strip_suffix(" · Saving preferences…") {
            self.set_feedback(message);
        }
    }

    pub(super) fn announce_skipped_project(&mut self, skipped: usize) {
        self.show_forget(true);
        let feedback = self.feedback.label();
        if feedback == "Checking saved project folders…" || feedback.starts_with("Skipped ") {
            self.set_feedback(&format!(
                "Skipped {skipped} saved project folders whose identity could not be verified."
            ));
        }
    }

    pub(super) fn finish_restore_notice(&mut self, message: &str) {
        if self.feedback.label() == "Checking saved project folders…" {
            self.set_feedback(message);
        }
    }

    pub(super) fn set_feedback(&mut self, message: &str) {
        self.preference_request = None;
        self.feedback.set_label(message);
        self.feedback.set_tooltip(message);
    }

    pub(super) fn show_project(&mut self, id: usize, path: &str) -> io::Result<()> {
        let mut rows = self.menu_rows.borrow().clone();
        if let Some((_, previous)) = rows.iter_mut().find(|(key, _)| *key == id) {
            path.clone_into(previous);
        } else {
            rows.push((id, path.to_owned()));
        }
        self.rebuild_projects(rows, Some(id))
    }

    pub(super) fn remove_project(&mut self, id: usize) -> io::Result<()> {
        let mut rows = self.menu_rows.borrow().clone();
        rows.retain(|(key, _)| *key != id);
        self.rebuild_projects(rows, None)
    }

    fn rebuild_projects(
        &mut self,
        rows: Vec<(usize, String)>,
        selected: Option<usize>,
    ) -> io::Result<()> {
        let selected = selected.and_then(|id| rows.iter().position(|(key, _)| *key == id));
        self.disarm_forget();
        self.launch.deactivate();
        self.projects.clear();
        for (row, (key, path)) in rows.iter().enumerate() {
            // The path never enters the native menu parser, and menu indexes
            // never serve as project identities. Show the complete path in
            // the adjacent read-only field and accessibility value.
            let index = self.projects.add_choice(&project_menu_label(*key, path));
            if index != row as i32 {
                self.menu_rows.borrow_mut().clear();
                self.projects.clear();
                show_cwd(&mut self.cwd, "");
                return Err(io::Error::other(
                    "Unable to display the registered project choices",
                ));
            }
        }
        *self.menu_rows.borrow_mut() = rows;
        if let Some(selected) = selected {
            self.select_row(selected);
            if !self.busy {
                self.launch.activate();
            }
        } else {
            self.projects.set_value(-1);
            show_cwd(&mut self.cwd, "");
        }
        self.projects.redraw();
        self.set_edit_controls();
        self.invalidate();
        Ok(())
    }

    pub(super) fn pin_project(&mut self, id: usize) -> bool {
        let row = self
            .menu_rows
            .borrow()
            .iter()
            .position(|(key, _)| *key == id);
        let Some(row) = row else { return false };
        self.select_row(row);
        self.pinned = true;
        self.set_edit_controls();
        self.invalidate();
        true
    }

    pub(super) fn reset_retry_executable(&mut self) {
        self.executable.set_value("/bin/sh");
        self.arguments.set_value("");
        self.rejected_argument_paste.set(false);
        self.invalidate();
    }

    pub(super) fn clear_pin(&mut self) {
        self.pinned = false;
        self.arguments.set_value("");
        self.rejected_argument_paste.set(false);
        self.disarm_forget();
        self.set_edit_controls();
        self.invalidate();
    }

    /// Put a folder the chooser returned in the path field, as if it were typed.
    pub(super) fn set_path(&mut self, path: &str) {
        self.path.set_value(path);
        self.invalidate();
    }

    /// The request that registers whatever is in the path field, as the
    /// Register button and the Enter key send it.
    pub(super) fn register_request(&self, focus: &Focus) -> Option<Request> {
        Request::new(
            self.generation.get(),
            focus,
            FormAction::Register(self.path.value()),
        )
    }

    /// Give the keyboard back to the path field (after the chooser closes).
    pub(super) fn focus_path(&mut self) {
        let _ = self.path.take_focus();
    }

    pub(super) fn selected_project(&self) -> Option<usize> {
        menu_selection(&self.menu_rows.borrow(), self.projects.value()).map(|(id, _)| *id)
    }

    pub(super) fn arm_forget(&mut self, project: usize) {
        if self.selected_project() != Some(project) {
            return;
        }
        self.forget_confirmation.set(Some(project));
        self.forget_project.set_label("Confirm forget");
        self.set_feedback("Forget this registered folder? Its files will stay.");
        self.invalidate();
        let _ = self.forget_project.take_focus();
    }

    pub(super) fn disarm_forget(&mut self) {
        self.forget_confirmation.set(None);
        self.forget_project.set_label("Forget selected");
    }

    fn set_edit_controls(&mut self) {
        if self.busy || self.pinned {
            self.path.deactivate();
            self.browse.deactivate();
            self.add.deactivate();
            self.projects.deactivate();
            self.forget.deactivate();
            self.forget_project.deactivate();
        } else {
            self.path.activate();
            self.browse.activate();
            self.add.activate();
            self.projects.activate();
            self.forget.activate();
            if self.selected_project().is_some() {
                self.forget_project.activate();
            } else {
                self.forget_project.deactivate();
            }
        }
    }

    fn select_row(&mut self, row: usize) {
        self.projects.set_value(row as i32);
        if let Some((_, path)) = self.menu_rows.borrow().get(row) {
            show_cwd(&mut self.cwd, path);
        }
    }

    pub(super) fn invalidate(&mut self) {
        advance_generation(&self.generation);
    }

    pub(super) fn set_busy(&mut self, busy: bool) {
        if self.busy
            && !busy
            && matches!(
                self.feedback.label().as_str(),
                "Starting console…" | "Closing previous terminal…"
            )
        {
            self.set_feedback("Choose a registered folder or enter a new folder path.");
        }
        self.busy = busy;
        self.set_edit_controls();
        if busy {
            self.executable.deactivate();
            self.arguments.deactivate();
            self.launch.deactivate();
            let _ = self.cancel.take_focus();
        } else {
            self.executable.activate();
            self.arguments.activate();
            if self.selected_project().is_some() {
                self.launch.activate();
            }
        }
        self.invalidate();
    }

    pub(super) fn is_current(&self, request: &Request, focus: &Focus) -> bool {
        !self.busy && request.is_current(self.generation.get(), focus)
    }

    fn ax_node_base(&self) -> Option<u64> {
        (self.generation.get() < (AX_END - AX_BASE) / AX_SLOTS)
            .then(|| AX_BASE + self.generation.get() * AX_SLOTS)
    }

    pub(super) fn owns_widget_focus(&self) -> bool {
        self.panel.visible_r() && app::focus().is_some_and(|widget| widget.inside(&self.panel))
    }

    pub(super) fn take_focus(&mut self) {
        if self.busy {
            let _ = self.cancel.take_focus();
        } else if self.projects.value() < 0 {
            let _ = self.path.take_focus();
        } else {
            let _ = self.executable.take_focus();
        }
    }

    pub(super) fn ax_append(&self, nodes: &mut Vec<(NodeId, Node)>, focus: &mut NodeId) {
        if !self.panel.visible_r() {
            return;
        }
        let Some(base) = self.ax_node_base() else {
            return;
        };
        let current = app::focus().map(|widget| widget.as_widget_ptr());
        let mut push = |index, node, widget| {
            let id = NodeId(base + index);
            if current == Some(widget) {
                *focus = id;
            }
            nodes.push((id, node));
        };
        for (index, label, input) in [
            (0, "Project folder", &self.path),
            (2, "Executable", &self.executable),
        ] {
            let (_, mut node) = input.make_node(&[]);
            node.set_label(label);
            node.set_value(input.value());
            node.add_action(AxAction::SetValue);
            if !input.active_r() {
                node.set_disabled();
                node.remove_action(AxAction::SetValue);
                node.remove_action(AxAction::Focus);
            }
            push(index, node, input.as_widget_ptr());
        }
        for (index, button) in [
            (1, &self.add),
            (10, &self.browse),
            (3, &self.launch),
            (4, &self.cancel),
            (9, &self.forget),
        ] {
            if !button.visible_r() {
                continue;
            }
            let (_, mut node) = button.make_node(&[]);
            if !button.active_r() {
                node.set_disabled();
                node.remove_action(AxAction::Click);
                node.remove_action(AxAction::Focus);
            }
            push(index, node, button.as_widget_ptr());
        }
        for (index, frame) in [(5, &self.feedback), (6, &self.warning)] {
            let (_, mut node) = frame.make_node(&[]);
            node.remove_action(AxAction::Click);
            push(index, node, frame.as_widget_ptr());
        }
        let (_, mut node) = self.projects.make_node(&[]);
        node.set_role(Role::ComboBox);
        node.set_label("Project cwd");
        if let Some((_, path)) = menu_selection(&self.menu_rows.borrow(), self.projects.value()) {
            node.set_value(path.as_str());
            node.add_action(AxAction::SetValue);
        }
        node.remove_action(AxAction::Click);
        if !self.projects.active_r() {
            node.set_disabled();
            node.remove_action(AxAction::SetValue);
            node.remove_action(AxAction::Focus);
        }
        push(7, node, self.projects.as_widget_ptr());
        let mut node = Node::new(Role::TextInput);
        node.set_label("Physical working directory");
        node.set_value(self.cwd.value());
        node.set_read_only();
        node.add_action(AxAction::Focus);
        node.set_bounds(Rect::new(
            self.cwd.x().into(),
            self.cwd.y().into(),
            (self.cwd.x() + self.cwd.w()).into(),
            (self.cwd.y() + self.cwd.h()).into(),
        ));
        push(8, node, self.cwd.as_widget_ptr());
    }

    pub(super) fn ax_dispatch(&mut self, request: &ActionRequest) -> bool {
        let target = request.target.0;
        if !ax_target(request.target) {
            return false;
        }
        let Some(slot) = self
            .ax_node_base()
            .and_then(|base| target.checked_sub(base))
            .filter(|slot| *slot < AX_SLOTS)
        else {
            return true;
        };
        if !self.panel.visible_r()
            || self.busy && slot != 4
            || self.pinned && matches!(slot, 0 | 1 | 7 | 9 | 10)
        {
            return true;
        }
        match (slot, request.action) {
            (0, AxAction::Focus) => {
                let _ = self.path.take_focus();
            }
            (1, AxAction::Focus) => {
                let _ = self.add.take_focus();
            }
            (10, AxAction::Focus) => {
                let _ = self.browse.take_focus();
            }
            (10, AxAction::Click) => self.browse.do_callback(),
            (2, AxAction::Focus) => {
                let _ = self.executable.take_focus();
            }
            (3, AxAction::Focus) if self.launch.active_r() => {
                let _ = self.launch.take_focus();
            }
            (4, AxAction::Focus) => {
                let _ = self.cancel.take_focus();
            }
            (7, AxAction::Focus) => {
                let _ = self.projects.take_focus();
            }
            (8, AxAction::Focus) => {
                let _ = self.cwd.take_focus();
            }
            (1, AxAction::Click) => self.add.do_callback(),
            (3, AxAction::Click) if self.launch.active_r() => self.launch.do_callback(),
            (4, AxAction::Click) => self.cancel.do_callback(),
            (9, AxAction::Click) if self.forget.visible_r() => self.forget.do_callback(),
            (9, AxAction::Focus) if self.forget.visible_r() => {
                let _ = self.forget.take_focus();
            }
            (7, AxAction::SetValue) => {
                if let Some(ActionData::Value(path)) = &request.data {
                    let index = self
                        .menu_rows
                        .borrow()
                        .iter()
                        .position(|(_, item)| item == path.as_ref());
                    if let Some(index) =
                        index.filter(|index| *index as i32 != self.projects.value())
                    {
                        self.select_row(index);
                        self.invalidate();
                    }
                }
            }
            (0 | 2, AxAction::SetValue) => {
                if let Some(ActionData::Value(text)) = &request.data {
                    let input = if slot == 0 {
                        &mut self.path
                    } else {
                        &mut self.executable
                    };
                    if input.value() != text.as_ref() {
                        input.set_value(text);
                        if slot == 2 {
                            self.invalidate();
                        }
                    }
                }
            }
            _ => {}
        }
        true
    }
}

fn advance_generation(generation: &Cell<u64>) {
    generation.set(generation.get().saturating_add(1));
}

impl Drop for Form {
    fn drop(&mut self) {
        ARGUMENT_DROP_GUARD.with_borrow_mut(|guard| guard.take());
    }
}

fn show_cwd(output: &mut Output, path: &str) {
    output.set_value(path);
    output.set_tooltip(path);
}

fn menu_selection(rows: &[(usize, String)], choice: i32) -> Option<&(usize, String)> {
    rows.get(usize::try_from(choice).ok()?)
}

fn project_menu_label(id: usize, path: &str) -> String {
    let name = std::path::Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Root");
    let mut label = format!("{} · ", id + 1);
    label.extend(name.chars().take(40).map(|character| match character {
        '/' | '|' | '&' | '\\' => ' ',
        other => other,
    }));
    label
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_native_paste_routes_without_affecting_typing_or_drops_outside_form() {
        let v = Key::from_char('v');
        assert!(is_argument_paste_shortcut(v, Shortcut::Meta));
        assert!(is_argument_paste_shortcut(v, Shortcut::Ctrl));
        assert!(is_argument_paste_shortcut(Key::Insert, Shortcut::Shift));
        assert!(!is_argument_paste_shortcut(v, Shortcut::None));
        assert!(!is_argument_paste_shortcut(v, Shortcut::Shift));
        assert!(!is_argument_paste_shortcut(Key::Insert, Shortcut::None));
        for event in [Event::DndEnter, Event::DndDrag, Event::DndRelease] {
            assert!(argument_field_blocks_drop(event, true, true));
            assert!(!argument_field_blocks_drop(event, true, false));
            assert!(!argument_field_blocks_drop(event, false, true));
        }
        assert!(!argument_field_blocks_drop(Event::KeyDown, true, true));
    }

    #[test]
    fn rejected_argument_drop_invalidates_queued_launch_until_edit() {
        let rejected = Cell::new(false);
        let generation = Cell::new(1);
        let focus = Focus::default();
        let request = Request::new(
            1,
            &focus,
            FormAction::Launch {
                project: Some(0),
                executable: "/bin/sh".into(),
                arguments: Ok(vec!["old".into()]),
            },
        )
        .unwrap();
        reject_argument_input(&rejected, &generation);
        assert!(rejected.get());
        assert!(!request.is_current(generation.get(), &focus));
        reject_argument_input(&rejected, &generation);
        assert_eq!(generation.get(), 2);
    }

    #[test]
    fn a_form_request_cannot_survive_reopen_or_window_deactivation() {
        let focus = Focus::default();
        let action = FormAction::Launch {
            project: Some(0),
            executable: "/bin/sh".into(),
            arguments: Ok(Vec::new()),
        };
        let request = Request::new(3, &focus, action.clone()).unwrap();
        assert!(request.is_current(3, &focus));
        assert!(!request.is_current(4, &focus));
        focus.set_window_active(false);
        assert!(Request::new(3, &focus, action).is_none());
        focus.set_window_active(true);
        assert!(!request.is_current(3, &focus));
    }

    #[test]
    fn menu_label_cannot_split_a_path_or_alias_another_project() {
        let path = format!("/tmp/a|b&c\\d{}", "x".repeat(900));
        let first = project_menu_label(3, &path);
        let second = project_menu_label(6, &path);
        assert!(first.chars().count() < 50);
        assert!(!first.contains(['/', '|', '&', '\\']));
        assert_ne!(first, second);
        let rows = [(6, "/different".to_owned()), (3, path)];
        assert_eq!(menu_selection(&rows, 0).unwrap().0, 6);
        assert_eq!(menu_selection(&rows, 1).unwrap().0, 3);
        assert!(menu_selection(&rows, -1).is_none());
    }
}
