//! Commands and visible controls for the retained pane layout.

use super::{theme, Action, Focus};
use crate::pane_layout::{Axis, ConsoleId, Direction, MoveTarget, Order};
use fltk::{
    app,
    button::Button,
    enums::{Align, Event, Key, Shortcut},
    frame::Frame,
    group::Flex,
    prelude::*,
};
use std::rc::Rc;

pub(super) const ARRANGE_HEIGHT: i32 = 34;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Command {
    /// New console in the project of the selected console (Ctrl+Shift+N); the
    /// Projects launcher when there is none.
    New,
    /// New plain terminal in the home folder, in no project (Ctrl+Shift+T).
    NewTerminal,
    /// Open the Projects launcher (Ctrl+Shift+P).
    Projects,
    /// Open the Bookmarks panel (Ctrl+Shift+B).
    Bookmarks,
    /// Open the Settings panel (Ctrl+Shift+S).
    Settings,
    /// Open the selected console's menu (Ctrl+Shift+M): Start or Retry, Stop,
    /// Review, Clear history, Retry resize, Return to live, Close. The same menu
    /// the pane header's "..." button opens, so it has a keyboard path.
    PaneMenu,
    /// Rename the selected console: edit its title text in the header
    /// (Ctrl+Shift+R, F2 where no program takes the key, the pane menu's Rename).
    Rename,
    /// Move the keyboard into the sidebar's destination list (Ctrl+Shift+E).
    /// Ctrl+Shift+F9 still collapses or expands the sidebar.
    Sidebar,
    Split(Axis),
    Zoom,
    /// Minimize the selected console to the dock in the status bar
    /// (Ctrl+Shift+D). Its session keeps running.
    Minimize,
    Close,
    SelectOrder(Order),
    SelectAttention,
    SelectDirection(Direction),
    Move(Order),
    /// Move a console beside another, to a workspace edge, or swap two (a drop
    /// or a pick in the header's layout menu).
    MoveTo(ConsoleId, MoveTarget),
    ToggleArrange,
    /// The workspace switcher: show, step, add, rename or close a workspace.
    Workspace(WorkspaceCommand),
    /// Move a console to workspace N (from 0), or to a new one (`None`).
    MoveToWorkspace(ConsoleId, Option<u8>),
}

/// What a workspace chord, a switcher chip or a menu entry asks for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum WorkspaceCommand {
    /// Show workspace N, from 0 (Ctrl+Shift+1 to 9).
    Show(u8),
    /// The next workspace, wrapping (Ctrl+Shift+.).
    Next,
    /// The previous workspace, wrapping (Ctrl+Shift+,).
    Previous,
    New,
    /// Edit the shown workspace's name.
    Rename,
    /// Close the shown workspace, with confirmation.
    Close,
}

impl Command {
    pub(super) fn from_shortcut(
        key: Key,
        state: Shortcut,
        arrangement_enabled: bool,
        arranging: bool,
    ) -> Option<Self> {
        let modifiers = Shortcut::Ctrl | Shortcut::Shift | Shortcut::Alt | Shortcut::Meta;
        if state & modifiers != Shortcut::Ctrl | Shortcut::Shift {
            return None;
        }
        // FLTK's to_char truncates X11 keysyms to one byte. A non-ASCII
        // key like Page Down would otherwise alias the V split shortcut.
        let letter = match key.bits() {
            32..=126 => (key.bits() as u8 as char).to_ascii_lowercase(),
            _ => '\0',
        };
        Some(match (key, letter) {
            (_, 'n') => Self::New,
            (_, 't') => Self::NewTerminal,
            (_, 'p') => Self::Projects,
            (_, 'b') => Self::Bookmarks,
            (_, 's') => Self::Settings,
            (_, 'm') => Self::PaneMenu,
            (_, 'r') => Self::Rename,
            (_, 'e') => Self::Sidebar,
            (_, 'h') => Self::Split(Axis::Horizontal),
            (_, 'v') => Self::Split(Axis::Vertical),
            (_, 'z') => Self::Zoom,
            (_, 'd') => Self::Minimize,
            (_, 'w') => Self::Close,
            (Key::Left, _) => Self::SelectDirection(Direction::Left),
            (Key::Right, _) => Self::SelectDirection(Direction::Right),
            (Key::Up, _) => Self::SelectDirection(Direction::Up),
            (Key::Down, _) => Self::SelectDirection(Direction::Down),
            (Key::PageUp, _) => Self::SelectOrder(Order::Earlier),
            (Key::PageDown, _) => Self::SelectOrder(Order::Later),
            (Key::F5, _) => Self::SelectAttention,
            (Key::F6, _) if arrangement_enabled => Self::ToggleArrange,
            // Workspaces. X11 reports the unshifted key; the US shifted
            // symbols are accepted too for a backend that reports those.
            (_, digit @ '1'..='9') => Self::Workspace(WorkspaceCommand::Show(digit as u8 - b'1')),
            (_, symbol @ ('!' | '@' | '#' | '$' | '%' | '^' | '&' | '*' | '(')) => {
                let index = "!@#$%^&*(".find(symbol).unwrap_or(0) as u8;
                Self::Workspace(WorkspaceCommand::Show(index))
            }
            (_, '.' | '>') => Self::Workspace(WorkspaceCommand::Next),
            (_, ',' | '<') => Self::Workspace(WorkspaceCommand::Previous),
            (_, '[' | '{') if arrangement_enabled && arranging => Self::Move(Order::Earlier),
            (_, ']' | '}') if arrangement_enabled && arranging => Self::Move(Order::Later),
            _ => return None,
        })
    }

    pub(super) fn available(self, focus: &Focus) -> bool {
        self != Self::SelectAttention || focus.attention_available.get()
    }

    pub(super) fn queue(self, focus: &Focus, send: app::Sender<Action>, from_terminal: bool) {
        if focus.observe_window()
            && focus.launch.get().is_none()
            && !focus.confirming_dialog.get()
            && !focus.review_blocks_input.get()
            && !focus.pane_drag.engaged()
        {
            let epoch = focus.ownership.begin_navigation_action();
            send.send(Action::PaneCommand(self, epoch, from_terminal));
        }
    }

    pub(super) fn bind(self, button: &mut Button, focus: &Rc<Focus>, send: app::Sender<Action>) {
        let focus = focus.clone();
        button.set_callback(move |_| self.queue(&focus, send, false));
    }
}

pub(super) struct Arrange {
    pub(super) panel: Flex,
    pub(super) position: Frame,
    pub(super) previous: Button,
    pub(super) earlier: Button,
    pub(super) later: Button,
    pub(super) done: Button,
}

impl Arrange {
    pub(super) fn new(focus: &Rc<Focus>, send: app::Sender<Action>) -> Self {
        let palette = theme::selected();
        let mut panel = Flex::default().row();
        panel.set_frame(fltk::enums::FrameType::FlatBox);
        panel.set_color(theme::Role::Header.color());
        panel.set_margins(4, 2, 4, 2);
        panel.set_pad(4);
        let mut position = Frame::default();
        palette.style_frame(&mut position, theme::Role::Header, 12);
        position.set_align(Align::Left | Align::Inside);
        let mut previous = Button::default().with_label("Previous console");
        let mut earlier = Button::default().with_label("Move earlier");
        let mut later = Button::default().with_label("Move later");
        let mut done = Button::default().with_label("Done arranging");
        for (button, width) in [
            (&mut previous, 128),
            (&mut earlier, 116),
            (&mut later, 116),
            (&mut done, 122),
        ] {
            palette.style_button(button);
            panel.fixed(button, width);
        }
        palette.style_primary_button(&mut done);
        previous.set_tooltip("Ctrl+Shift+Page Up");
        earlier.set_tooltip("Ctrl+Shift+[");
        later.set_tooltip("Ctrl+Shift+]");
        done.set_tooltip("Escape or Ctrl+Shift+F6");
        Command::SelectOrder(Order::Earlier).bind(&mut previous, focus, send);
        Command::Move(Order::Earlier).bind(&mut earlier, focus, send);
        Command::Move(Order::Later).bind(&mut later, focus, send);
        Command::ToggleArrange.bind(&mut done, focus, send);
        for button in [&mut previous, &mut earlier, &mut later, &mut done] {
            let focus = focus.clone();
            button.handle(move |_, event| {
                if event == Event::KeyDown && app::event_key() == Key::Escape {
                    Command::ToggleArrange.queue(&focus, send, false);
                    return true;
                }
                false
            });
        }
        panel.end();
        panel.hide();
        Self {
            panel,
            position,
            previous,
            earlier,
            later,
            done,
        }
    }

    pub(super) fn update(&mut self, position: Option<usize>, count: usize) {
        let label = match position {
            Some(index) => format!("Console {} of {count}", index + 1),
            None => "No console selected".into(),
        };
        if self.position.label() != label {
            self.position.set_label(&label);
        }
        for (button, enabled) in [
            (&mut self.previous, count > 1),
            (
                &mut self.earlier,
                position
                    .and_then(|index| Order::Earlier.adjacent_index(index, count))
                    .is_some(),
            ),
            (
                &mut self.later,
                position
                    .and_then(|index| Order::Later.adjacent_index(index, count))
                    .is_some(),
            ),
        ] {
            if enabled && !button.active() {
                button.activate();
            } else if !enabled && button.active() {
                if button.has_focus() {
                    let _ = self.done.take_focus();
                }
                button.deactivate();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pane header's "..." menu holds Start or Retry, Stop, Review, Clear
    /// history, Retry resize, Return to live and Close, so it needs a keyboard
    /// path. Ctrl+Shift+M opens it; plain M and other modifier mixes stay with
    /// the terminal, and no other command uses the key.
    #[test]
    fn control_shift_r_renames_and_plain_r_or_f2_stay_with_the_terminal() {
        let chord = Shortcut::Ctrl | Shortcut::Shift;
        assert_eq!(
            Command::from_shortcut(Key::from_char('r'), chord, false, false),
            Some(Command::Rename)
        );
        assert_eq!(Command::from_shortcut(Key::from_char('r'), Shortcut::Ctrl, false, false), None);
        assert_eq!(Command::from_shortcut(Key::F2, Shortcut::None, false, false), None);
    }

    /// Minimize is Ctrl+Shift+D, the chord next to Zoom's family that no other
    /// command used; Ctrl+Shift+M keeps opening the pane menu.
    #[test]
    fn control_shift_d_minimizes_and_control_shift_m_still_opens_the_pane_menu() {
        let chord = Shortcut::Ctrl | Shortcut::Shift;
        for letter in ['d', 'D'] {
            assert_eq!(
                Command::from_shortcut(Key::from_char(letter), chord, false, false),
                Some(Command::Minimize)
            );
        }
        assert_eq!(
            Command::from_shortcut(Key::from_char('m'), chord, false, false),
            Some(Command::PaneMenu)
        );
        for state in [
            Shortcut::None,
            Shortcut::Ctrl,
            Shortcut::Shift,
            Shortcut::Ctrl | Shortcut::Shift | Shortcut::Alt,
            Shortcut::Meta | Shortcut::Shift,
        ] {
            assert_eq!(
                Command::from_shortcut(Key::from_char('d'), state, true, false),
                None,
                "{state:?} must reach the terminal"
            );
        }
    }

    #[test]
    fn control_shift_m_opens_the_pane_menu_and_nothing_else_does() {
        let chord = Shortcut::Ctrl | Shortcut::Shift;
        for arrangement in [false, true] {
            assert_eq!(
                Command::from_shortcut(Key::from_char('m'), chord, arrangement, false),
                Some(Command::PaneMenu)
            );
            assert_eq!(
                Command::from_shortcut(Key::from_char('M'), chord, arrangement, false),
                Some(Command::PaneMenu),
                "the shifted letter is the same chord"
            );
        }
        for state in [
            Shortcut::None,
            Shortcut::Ctrl,
            Shortcut::Shift,
            Shortcut::Ctrl | Shortcut::Shift | Shortcut::Alt,
        ] {
            assert_eq!(
                Command::from_shortcut(Key::from_char('m'), state, true, false),
                None,
                "{state:?} must reach the terminal"
            );
        }
        // Every letter chord still maps to exactly one command.
        let letters: Vec<(char, Option<Command>)> = ('a'..='z')
            .map(|c| (c, Command::from_shortcut(Key::from_char(c), chord, true, false)))
            .filter(|(_, command)| command.is_some())
            .collect();
        let mut seen: Vec<Command> = Vec::new();
        for (letter, command) in letters {
            let command = command.unwrap();
            assert!(!seen.contains(&command), "{letter} duplicates {command:?}");
            seen.push(command);
        }
    }

    /// The two creation chords: Ctrl+Shift+N keeps its place (a console in
    /// the project of the selected console) and Ctrl+Shift+T is the new one
    /// (a plain terminal). Neither leaks to the terminal without the full chord.
    #[test]
    fn control_shift_n_and_t_are_new_console_and_new_terminal() {
        let chord = Shortcut::Ctrl | Shortcut::Shift;
        for arrangement in [false, true] {
            assert_eq!(
                Command::from_shortcut(Key::from_char('n'), chord, arrangement, false),
                Some(Command::New)
            );
            assert_eq!(
                Command::from_shortcut(Key::from_char('T'), chord, arrangement, false),
                Some(Command::NewTerminal)
            );
        }
        for state in [
            Shortcut::None,
            Shortcut::Ctrl,
            Shortcut::Shift,
            Shortcut::Ctrl | Shortcut::Alt,
            Shortcut::Ctrl | Shortcut::Shift | Shortcut::Alt,
        ] {
            assert_eq!(
                Command::from_shortcut(Key::from_char('t'), state, true, false),
                None,
                "{state:?} must reach the terminal"
            );
        }
    }

    /// Ctrl+Shift+B opens Bookmarks, and only with the whole chord.
    #[test]
    fn control_shift_b_is_bookmarks_and_needs_the_whole_chord() {
        let chord = Shortcut::Ctrl | Shortcut::Shift;
        for key in ['b', 'B'] {
            assert_eq!(
                Command::from_shortcut(Key::from_char(key), chord, false, false),
                Some(Command::Bookmarks)
            );
        }
        for state in [
            Shortcut::None,
            Shortcut::Ctrl,
            Shortcut::Shift,
            Shortcut::Ctrl | Shortcut::Alt,
            Shortcut::Ctrl | Shortcut::Shift | Shortcut::Alt,
            Shortcut::Meta | Shortcut::Shift,
        ] {
            assert_eq!(
                Command::from_shortcut(Key::from_char('b'), state, true, false),
                None,
                "{state:?} must reach the terminal"
            );
        }
    }

    #[test]
    fn unavailable_arrangement_leaves_the_function_key_to_the_terminal() {
        let chord = Shortcut::Ctrl | Shortcut::Shift;
        assert_eq!(Command::from_shortcut(Key::F6, chord, false, false), None);
        assert_eq!(
            Command::from_shortcut(Key::F6, chord, true, false),
            Some(Command::ToggleArrange)
        );
    }

    #[test]
    fn exact_workspace_chords_preserve_plain_terminal_keys_and_other_modifiers() {
        let control_shift = Shortcut::Ctrl | Shortcut::Shift;
        assert_eq!(
            Command::from_shortcut(Key::PageDown, control_shift, true, false),
            Some(Command::SelectOrder(Order::Later))
        );
        assert_eq!(
            Command::from_shortcut(Key::End, control_shift, true, false),
            None
        );
        assert_eq!(
            Command::from_shortcut(Key::from_char('w'), control_shift, true, false),
            Some(Command::Close)
        );
        assert_eq!(
            Command::from_shortcut(Key::from_char('w'), Shortcut::Ctrl, true, false),
            None
        );
        assert_eq!(
            Command::from_shortcut(Key::from_char('v'), Shortcut::Meta, true, false),
            None
        );
        assert_eq!(
            Command::from_shortcut(Key::Left, control_shift | Shortcut::Alt, true, false),
            None
        );
        assert_eq!(
            Command::from_shortcut(Key::PageUp, Shortcut::Shift, true, false),
            None
        );
        assert_eq!(
            Command::from_shortcut(Key::from_char('['), control_shift, true, false),
            None
        );
        assert_eq!(
            Command::from_shortcut(Key::from_char('['), control_shift, true, true),
            Some(Command::Move(Order::Earlier))
        );
    }

    /// Ctrl+Shift+1 to 9 show a workspace and Ctrl+Shift+. and , step through
    /// them; only the whole chord, and no chord the table already had moves.
    #[test]
    fn workspace_chords_are_the_digits_and_the_angle_keys() {
        let chord = Shortcut::Ctrl | Shortcut::Shift;
        for (index, digit) in ('1'..='9').enumerate() {
            assert_eq!(
                Command::from_shortcut(Key::from_char(digit), chord, true, false),
                Some(Command::Workspace(WorkspaceCommand::Show(index as u8)))
            );
        }
        assert_eq!(
            Command::from_shortcut(Key::from_char('@'), chord, true, false),
            Some(Command::Workspace(WorkspaceCommand::Show(1))),
            "a backend that reports the shifted symbol"
        );
        assert_eq!(Command::from_shortcut(Key::from_char('0'), chord, true, false), None);
        assert_eq!(
            Command::from_shortcut(Key::from_char('.'), chord, true, false),
            Some(Command::Workspace(WorkspaceCommand::Next))
        );
        assert_eq!(
            Command::from_shortcut(Key::from_char(','), chord, false, false),
            Some(Command::Workspace(WorkspaceCommand::Previous))
        );
        for state in [Shortcut::Ctrl, Shortcut::Shift, chord | Shortcut::Alt, Shortcut::None] {
            assert_eq!(Command::from_shortcut(Key::from_char('1'), state, true, false), None, "{state:?}");
        }
        // The pane chords keep their meaning.
        assert_eq!(
            Command::from_shortcut(Key::Left, chord, true, false),
            Some(Command::SelectDirection(Direction::Left))
        );
        assert_eq!(
            Command::from_shortcut(Key::from_char('['), chord, true, true),
            Some(Command::Move(Order::Earlier))
        );
    }
}
