//! Project registration and deliberate console launch form.

mod arguments;
mod bookmark_prefs;
#[cfg(test)]
pub(super) use bookmark_prefs::absolute_for_test;
pub(super) mod harness;
mod launch;
#[cfg(feature = "plant-link-check")]
pub(super) mod plant_loader;
mod preferences;
mod reader_prefs;
#[cfg(all(test, feature = "plant-link-check"))]
mod records_error_tests;
mod shortcut_prefs;
mod ssh_prefs;
mod registry;
#[cfg(unix)]
mod startup;
mod topology;
pub(super) use bookmark_prefs::{
    clean_name, default_name, remove as remove_bookmark, storable, upsert as upsert_bookmark,
    BookmarkEdit, BookmarkRecord, Stored,
};
pub(super) use launch::{Cancellation, Job};
pub(super) use preferences::{
    start_restore, AppearanceEdit, ForgetPermit, LauncherRecord, PreferenceEdit, PreferenceResult,
    RestoreUpdate, SidebarPrefs, TerminalPrefs, Writes,
};
pub(super) use reader_prefs::ReaderPrefs;
#[cfg(unix)]
pub(crate) use registry::{exec_registered, EXEC_ARG};
pub(super) use registry::{folder_still_there, Registration, Registry, SavedIdentity};
pub(super) use topology::{
    sanitize_title, LayoutChanges, LayoutEdit, LayoutRevision, SavedConsole, SavedLayout,
    MAX_SAVED_CONSOLES, MAX_TITLE_CHARS,
};

use super::overlay::{place_panel, Bounds, OutsidePress, Overlay};
use super::{theme, Action, Focus};
use harness::HarnessKind;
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
const TITLE_HEIGHT: i32 = 30;
const CARD_WIDTH: i32 = 720;
/// The overlay card's gap to the window's edges.
const MARGIN: i32 = 12;
/// The card: a title row, six rows of 34 px, the feedback line, the card's
/// padding between its eight rows and its margins.
pub(super) const HEIGHT: i32 = TITLE_HEIGHT + 6 * ROW_HEIGHT + 28 + 7 * 8 + 28;
const AX_BASE: u64 = 1 << 60;
const AX_END: u64 = 1 << 61;
const AX_SLOTS: u64 = 12;
/// The harness choice's entries: the platform shell, the two agents, and a
/// program named by its path.
const HARNESS_OTHER: i32 = 5;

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

/// The harness dropdown and the executable path it can stand in for. The
/// path field shows only for "Other executable…"; every other entry names a
/// program (the shell by its name) that is resolved when the console starts.
#[derive(Clone)]
struct HarnessControls {
    choice: Choice,
    input: Input,
    row: Flex,
    /// The harness kind each project path was last started with.
    stored: Rc<RefCell<Vec<(String, HarnessKind)>>>,
}

impl HarnessControls {
    fn kind(&self) -> Option<HarnessKind> {
        harness_at(self.choice.value())
    }

    /// Choose the entry for `kind` (the shell when `None`) and show or hide
    /// the path field to match.
    fn select(&mut self, entry: i32) {
        self.choice.set_value(entry);
        self.show_input(entry == HARNESS_OTHER);
    }

    fn show_input(&mut self, show: bool) {
        if show != self.input.visible() {
            if show {
                self.input.show();
            } else {
                self.input.hide();
            }
            self.row.layout();
            self.row.redraw();
        }
    }

    /// The project's stored harness, or the platform shell.
    fn select_for(&mut self, path: &str) {
        let kind = self
            .stored
            .borrow()
            .iter()
            .find(|(stored, _)| stored == path)
            .map_or(HarnessKind::Shell, |(_, kind)| *kind);
        self.select(harness_entry(kind));
    }
}

fn harness_entry(kind: HarnessKind) -> i32 {
    match kind {
        HarnessKind::Shell => 0,
        HarnessKind::ClaudeCode => 1,
        HarnessKind::OpenCode => 2,
        HarnessKind::Codex => 3,
        HarnessKind::PrimeAgent => 4,
    }
}

fn harness_at(entry: i32) -> Option<HarnessKind> {
    match entry {
        0 => Some(HarnessKind::Shell),
        1 => Some(HarnessKind::ClaudeCode),
        2 => Some(HarnessKind::OpenCode),
        3 => Some(HarnessKind::Codex),
        4 => Some(HarnessKind::PrimeAgent),
        _ => None,
    }
}

/// The dropdown's entries. The shell is named, not shown as a path.
fn harness_entries() -> [String; 6] {
    let shell = harness::user_shell();
    let name = shell
        .file_stem()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("shell");
    let name: String = name
        .chars()
        .take(24)
        .map(|ch| if matches!(ch, '/' | '|' | '&' | '\\' | '_') { ' ' } else { ch })
        .collect();
    [
        format!("Shell ({name})"),
        "Claude Code".to_owned(),
        "OpenCode".to_owned(),
        "Codex".to_owned(),
        "Prime Agent".to_owned(),
        "Other executable\u{2026}".to_owned(),
    ]
}

/// The executable a launch starts: the shell the user runs, a program found on
/// `PATH` now, or the typed path.
fn chosen_executable(kind: Option<HarnessKind>, typed: &str) -> Result<String, String> {
    match kind {
        None => Ok(typed.to_owned()),
        Some(HarnessKind::Shell) => Ok(harness::user_shell().to_string_lossy().into_owned()),
        Some(kind) => harness::resolve(kind, std::env::var_os("PATH").as_deref())
            .map(|resolved| resolved.executable.to_string_lossy().into_owned()),
    }
}

pub(super) struct Form {
    /// The card; it lives in the overlay once `attach` has run.
    pub(super) panel: Flex,
    overlay: Option<Overlay>,
    window: Cell<(i32, i32)>,
    close: Button,
    harness: HarnessControls,
    path: Input,
    browse: Button,
    add: Button,
    projects: Choice,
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
        // The card of an overlay (see `attach`): the overlay paints the rounded
        // popover surface, so the card itself paints nothing.
        let mut card = Flex::default().column();
        card.set_frame(fltk::enums::FrameType::NoBox);
        card.set_margins(16, 14, 16, 14);
        card.set_pad(8);

        let mut title_row = Flex::default().row();
        title_row.set_pad(6);
        let mut title = Frame::default().with_label("Launch console");
        let mut close = Button::default().with_label("Close");
        close.set_tooltip("Close (Esc)");
        title_row.fixed(&close, 30);
        title_row.end();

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
        let mut cwd_label = Frame::default().with_label("Project");
        cwd_label.set_align(Align::Left | Align::Inside);
        selection.fixed(&cwd_label, 100);
        let mut projects = Choice::default();
        projects.set_tooltip("Choose a registered project");
        selection.fixed(&projects, 200);
        let mut cwd = Output::default();
        cwd.set_tooltip("Physical working directory of the selected project");
        selection.end();

        let mut command = Flex::default().row();
        command.set_pad(6);
        let mut exec_label = Frame::default().with_label("Harness");
        exec_label.set_align(Align::Left | Align::Inside);
        command.fixed(&exec_label, 100);
        let mut harness_choice = Choice::default();
        harness_choice.set_tooltip("The program to start in the project folder");
        for entry in harness_entries() {
            harness_choice.add_choice(&entry);
        }
        harness_choice.set_value(harness_entry(HarnessKind::Shell));
        command.fixed(&harness_choice, 200);
        let mut executable = Input::default();
        palette.style_input(&mut executable);
        executable.set_tooltip("Absolute path to an executable, without arguments");
        executable.hide();
        command.end();
        let mut argument_row = Flex::default().row();
        argument_row.set_pad(6);
        let mut argument_label = Frame::default().with_label("Arguments");
        argument_row.fixed(&argument_label, 100);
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
        launch.set_tooltip("Start the chosen program in the project folder");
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
        for choice in [&mut projects, &mut harness_choice] {
            choice.set_color(theme::Role::Reader.color());
            choice.set_text_color(theme::Role::Text.color());
            choice.set_text_font(theme::UI_FONT);
        }
        projects.set_color(theme::Role::Reader.color());
        projects.set_text_color(theme::Role::Text.color());
        projects.set_text_font(theme::UI_FONT);
        cwd.set_color(theme::Role::Reader.color());
        cwd.set_text_color(theme::Role::Muted.color());
        cwd.set_text_font(theme::UI_FONT);
        palette.style_button(&mut close);
        for frame in [
            &mut title,
            &mut path_label,
            &mut cwd_label,
            &mut exec_label,
            &mut argument_label,
            &mut argument_example,
            &mut warning,
            &mut feedback,
        ] {
            palette.style_frame(frame, theme::Role::Popover, 13);
            frame.set_align(Align::Inside | Align::Left);
        }
        title.set_label_font(theme::UI_BOLD_FONT);
        title.set_label_size(15);
        argument_example.set_label_color(theme::Role::Muted.color());
        warning.set_label_color(theme::Role::Muted.color());
        warning.set_align(Align::Inside | Align::Left | Align::Wrap | Align::Clip);
        feedback.set_align(Align::Inside | Align::Left | Align::Wrap | Align::Clip);
        launch.deactivate();
        feedback.set_label("Enter an absolute project folder path to register.");
        card.fixed(&title_row, TITLE_HEIGHT);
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
        card.fixed(&feedback, 28);
        card.end();
        // Hidden until `attach` moves it into the overlay and `open` shows it.
        card.hide();
        let panel = card;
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
            let face = if primary {
                theme::outlined::Face::Primary
            } else {
                theme::outlined::Face::Label
            };
            theme::outlined::style_on(button, face, theme::outlined::Backdrop::Popover);
            if primary {
                button.set_label_font(theme::UI_BOLD_FONT);
            }
        }
        theme::outlined::style_on(
            &mut close,
            theme::outlined::Face::Icon(crate::icons::Icon::Close),
            theme::outlined::Backdrop::Popover,
        );
        for choice in [&mut projects, &mut harness_choice] {
            choice.set_text_size(13);
            theme::outlined::style_choice_on(choice, theme::outlined::Backdrop::Popover);
        }
        cwd.set_frame(fltk::enums::FrameType::DownBox);

        escape(&mut add, send, &focus);
        escape(&mut browse, send, &focus);
        escape(&mut projects, send, &focus);
        // FLTK's own Copy (its keys and its right-button menu) writes
        // CLIPBOARD: this handler runs first and moves the copy epoch.
        let cwd_focus = focus.clone();
        cwd.super_handle_first(false);
        cwd.handle(move |output, event| {
            if (output.has_focus() && crate::terminal_paste::is_field_copy_key(event))
                || (event == Event::Push && app::event_mouse_button() == app::MouseButton::Right)
            {
                crate::terminal_paste::prepare_copy();
            }
            theme::outlined::hover(output, event);
            handle_form_event(event, send, &cwd_focus)
        });
        let executable_focus = focus.clone();
        super::text_edit_menu::install(&mut executable, move |input, event| {
            theme::outlined::hover(input, event);
            handle_form_event(event, send, &executable_focus)
        });
        escape(&mut launch, send, &focus);
        escape(&mut cancel, send, &focus);
        escape(&mut close, send, &focus);
        escape(&mut harness_choice, send, &focus);
        close.emit(send, Action::CancelLaunch);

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
        arguments.super_handle_first(false);
        arguments.handle(move |input, event| {
            let keyboard_paste = matches!(event, Event::KeyDown | Event::Shortcut)
                && input.has_focus()
                && is_argument_paste_shortcut(app::event_key(), app::event_state());
            let middle_paste = event == Event::Released && app::event_button() == 2;
            if keyboard_paste || middle_paste || event == Event::Paste {
                paste_rejection.reject(arguments::PASTE_REJECTED);
                return true;
            }
            // Keep the other editing commands, but never request clipboard data.
            super::text_edit_menu::handle_input(input, event, false)
                || handle_form_event(event, send, &paste_focus)
                || super::text_edit_menu::refuses_a_control_character(input, event)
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
        super::text_edit_menu::install(&mut path, move |_, event| {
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
        let harness = HarnessControls {
            choice: harness_choice.clone(),
            input: executable.clone(),
            row: command.clone(),
            stored: Rc::new(RefCell::new(Vec::new())),
        };
        let mut choice_harness = harness.clone();
        let choice_confirmation = forget_confirmation.clone();
        let mut choice_forget = forget_project.clone();
        let mut choice_launch = launch.clone();
        let mut choice_feedback = feedback.clone();
        projects.set_callback(move |choice| {
            if let Some((_, path)) = menu_selection(&data.borrow(), choice.value()) {
                show_cwd(&mut current_cwd, path);
                choice_harness.select_for(path);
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
        let launch_harness = harness.clone();
        let mut launch_feedback = feedback.clone();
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
            let executable =
                match chosen_executable(launch_harness.kind(), &executable_value.value()) {
                    Ok(executable) => executable,
                    Err(message) => {
                        launch_feedback.set_label(&message);
                        launch_feedback.set_tooltip(&message);
                        return;
                    }
                };
            let action = FormAction::Launch {
                project: menu_selection(&launch_rows.borrow(), project_value.value())
                    .map(|(id, _)| *id),
                executable,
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
        let mut changed_harness = harness.clone();
        let harness_generation = generation.clone();
        harness_choice.set_callback(move |choice| {
            changed_harness.show_input(choice.value() == HARNESS_OTHER);
            advance_generation(&harness_generation);
        });

        Self {
            panel,
            overlay: None,
            window: Cell::new((0, 0)),
            close,
            harness,
            path,
            browse,
            add,
            projects,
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

    /// Move the card into an overlay over `window`'s work area: it keeps the
    /// sidebar and top bar in view, dismisses on any outside click (a Search
    /// project row included) or Escape,
    /// and is hidden until `open`. Call once, after the window is built.
    pub(super) fn attach(&mut self, window: &mut fltk::window::Window, send: app::Sender<Action>) {
        if self.overlay.is_some() {
            return;
        }
        let dismiss: Rc<dyn Fn()> = Rc::new(move || send.send(Action::CancelLaunch));
        let mut overlay = Overlay::new(window, dismiss, OutsidePress::Dismisses);
        overlay.panel.add(&self.panel);
        self.overlay = Some(overlay);
    }

    fn bounds(window: (i32, i32), top: i32, left: i32) -> (Bounds, Bounds) {
        // The card ends above the status bar, centred on the area right of the
        // sidebar.
        let above_status = (window.0, window.1 - super::status_bar::STATUS_BAR_HEIGHT);
        let width = CARD_WIDTH.min((window.0 - left - 2 * MARGIN).max(1));
        let anchor = left + (window.0 - left - width) / 2;
        let card = place_panel(above_status, anchor, top + 4, (CARD_WIDTH, HEIGHT), MARGIN);
        let area = Bounds {
            x: 0,
            y: top,
            w: window.0,
            h: (window.1 - top).max(1),
        };
        (area, card)
    }

    pub(super) fn repaint_over(&mut self, damaged: &[(i32, i32, i32, i32)]) {
        if let Some(overlay) = self.overlay.as_mut() {
            overlay.repaint_over(damaged);
        }
    }

    pub(super) fn is_open(&self) -> bool {
        self.overlay.as_ref().is_some_and(Overlay::is_open)
    }

    /// Show the card below the top bar (`top`), centred right of `left` (the
    /// sidebar's width).
    pub(super) fn open(&mut self, window: (i32, i32), top: i32, left: i32) {
        let Some(overlay) = &mut self.overlay else {
            return;
        };
        self.window.set(window);
        let (area, card) = Self::bounds(window, top, left);
        overlay.show(area, card);
        self.panel.show();
        self.panel.resize(card.x, card.y, card.w, card.h);
        self.panel.layout();
        self.panel.redraw();
    }

    /// Follow a window resize while open.
    pub(super) fn relayout(&mut self, window: (i32, i32), top: i32, left: i32) {
        if !self.is_open() || self.window.get() == window {
            return;
        }
        self.window.set(window);
        let (area, card) = Self::bounds(window, top, left);
        if let Some(overlay) = &mut self.overlay {
            overlay.place(area, card);
        }
        self.panel.resize(card.x, card.y, card.w, card.h);
        self.panel.layout();
    }

    pub(super) fn close(&mut self) {
        if let Some(overlay) = &mut self.overlay {
            overlay.hide();
        }
    }

    /// The harness each project was last started with, so the dropdown opens on
    /// it (the platform shell for a project with none).
    pub(super) fn set_stored_harnesses(&mut self, stored: Vec<(String, HarnessKind)>) {
        *self.harness.stored.borrow_mut() = stored;
        let path = menu_selection(&self.menu_rows.borrow(), self.projects.value())
            .map(|(_, path)| path.clone());
        if let Some(path) = path {
            self.harness.select_for(&path);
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
                } else if executable != harness::user_shell().to_string_lossy() {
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
        let labels = project_menu_labels(&rows);
        for row in 0..rows.len() {
            // The path never enters the native menu parser, and menu indexes
            // never serve as project identities. Show the complete path in
            // the adjacent read-only field and accessibility value.
            let index = self.projects.add_choice(&labels[row]);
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
        self.harness.select(harness_entry(HarnessKind::Shell));
        self.harness.input.set_value("");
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
            self.harness.select_for(path);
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
            self.harness.choice.deactivate();
            self.harness.input.deactivate();
            self.arguments.deactivate();
            self.launch.deactivate();
            let _ = self.cancel.take_focus();
        } else {
            self.harness.choice.activate();
            self.harness.input.activate();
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
        } else if self.harness.input.visible() {
            let _ = self.harness.input.take_focus();
        } else {
            let _ = self.harness.choice.take_focus();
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
            (2, "Executable", &self.harness.input),
        ] {
            if !input.visible_r() {
                continue;
            }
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
        let (_, mut node) = self.harness.choice.make_node(&[]);
        node.set_role(Role::ComboBox);
        node.set_label("Harness");
        node.set_value(self.harness.choice.choice().unwrap_or_default());
        node.remove_action(AxAction::Click);
        if !self.harness.choice.active_r() {
            node.set_disabled();
            node.remove_action(AxAction::Focus);
        }
        push(11, node, self.harness.choice.as_widget_ptr());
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
                let _ = self.harness.input.take_focus();
            }
            (11, AxAction::Focus) => {
                let _ = self.harness.choice.take_focus();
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
                        &mut self.harness.input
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

/// The folder as a shell prompt shows it (`~` for the home folder); the
/// tooltip keeps the complete path.
fn show_cwd(output: &mut Output, path: &str) {
    output.set_value(&super::launcher::home_abbreviated(path));
    output.set_tooltip(path);
}

fn menu_selection(rows: &[(usize, String)], choice: i32) -> Option<&(usize, String)> {
    rows.get(usize::try_from(choice).ok()?)
}

/// The choice entries: each project by its folder's name. Two projects with
/// the same folder name get their number added, so no entry stands for two.
fn project_menu_labels(rows: &[(usize, String)]) -> Vec<String> {
    let names: Vec<String> = rows
        .iter()
        .map(|(_, path)| {
            let name = std::path::Path::new(path)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("Root");
            name.chars()
                .take(40)
                .map(|character| match character {
                    '/' | '|' | '&' | '\\' => ' ',
                    other => other,
                })
                .collect()
        })
        .collect();
    rows.iter()
        .zip(&names)
        .map(|((id, _), name)| {
            if names.iter().filter(|other| *other == name).count() > 1 {
                format!("{name} \u{b7} {}", id + 1)
            } else {
                name.clone()
            }
        })
        .collect()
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
    fn the_harness_dropdown_names_the_shell_and_resolves_it_only_at_launch() {
        let entries = harness_entries();
        assert!(entries[0].starts_with("Shell (") && !entries[0].contains('/'));
        assert_eq!(entries[HARNESS_OTHER as usize], "Other executable\u{2026}");
        for kind in HarnessKind::ALL {
            assert_eq!(harness_at(harness_entry(kind)), Some(kind));
        }
        assert_eq!(harness_at(HARNESS_OTHER), None);
        // Another entry never reads the typed path; "Other" passes it through.
        assert_eq!(
            chosen_executable(Some(HarnessKind::Shell), "/typed/elsewhere").unwrap(),
            harness::user_shell().to_string_lossy()
        );
        assert_eq!(chosen_executable(None, "/typed/elsewhere").unwrap(), "/typed/elsewhere");
    }

    #[test]
    fn menu_label_cannot_split_a_path_or_alias_another_project() {
        let path = format!("/tmp/a|b&c\\d{}", "x".repeat(900));
        let rows = [(3, path.clone()), (6, path.clone())];
        let labels = project_menu_labels(&rows);
        assert!(labels[0].chars().count() < 50);
        assert!(!labels[0].contains(['/', '|', '&', '\\']));
        assert_ne!(labels[0], labels[1], "the same folder name is told apart");
        // A project alone is its folder's name, with no index prefix.
        assert_eq!(
            project_menu_labels(&[(3, "/home/someone/kiln-plant".to_owned())]),
            ["kiln-plant"]
        );
        let rows = [(6, "/different".to_owned()), (3, path)];
        assert_eq!(menu_selection(&rows, 0).unwrap().0, 6);
        assert_eq!(menu_selection(&rows, 1).unwrap().0, 3);
        assert!(menu_selection(&rows, -1).is_none());
    }
}
