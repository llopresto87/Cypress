//! The workspace switcher's editor and menu: the in-place name editor over the
//! shown workspace's chip, and the menu the folded switcher opens.
//!
//! The editor follows the pane title editor (`pane_rename`): one flat input,
//! a hidden child of the window, shown over the chip with the keyboard. Enter
//! keeps the text, Escape discards it, and losing the keyboard keeps it; each
//! only sends `WorkspaceAction::RenameEnd`, and the main loop applies the text
//! through the same gates as the other workspace commands.
use super::*;
use crate::theme::tokens::tokens;
use fltk::input::Input;

/// What a switcher chip, a chord or a menu entry asks of the main loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WorkspaceAction {
    /// Show workspace N, from 0, and select this console there when given (the
    /// jump to a console needing attention).
    Show(usize, Option<ConsoleId>),
    /// Show the next or the previous workspace, wrapping.
    Step(bool),
    New,
    /// Open the name editor over the shown workspace's chip.
    Rename,
    /// The name editor ended: whether to keep the text, and whether the
    /// keyboard goes back to the selected console.
    RenameEnd(bool, bool),
    /// Close the shown workspace, after the confirmation card.
    Close,
    /// Move a console to workspace N, or to a new one.
    Move(ConsoleId, Option<usize>),
    /// The folded switcher was clicked: its menu at this window position.
    Menu(i32, i32),
}

pub(super) struct NameEditor {
    input: Input,
    /// The workspace being renamed and where the editor was put, so a switch
    /// or a bar that moved under it ends the edit.
    active: Rc<Cell<Option<(usize, (i32, i32, i32, i32))>>>,
}

impl NameEditor {
    pub(super) fn new(window: &mut fltk::window::Window, send: app::Sender<Action>) -> Self {
        let active: Rc<Cell<Option<(usize, (i32, i32, i32, i32))>>> = Rc::new(Cell::new(None));
        window.begin();
        let mut input = Input::new(0, 0, 10, 10, None);
        window.end();
        input.hide();
        input.set_frame(fltk::enums::FrameType::FlatBox);
        input.set_maximum_size(4 * registration::MAX_TITLE_CHARS as i32);
        let live = active.clone();
        let end = move |commit, refocus| {
            send.send(Action::Workspace(WorkspaceAction::RenameEnd(commit, refocus)));
        };
        input.handle(move |input, event| match event {
            Event::KeyDown => match app::event_key() {
                Key::Enter | Key::KPEnter => {
                    end(true, true);
                    true
                }
                Key::Escape => {
                    end(false, true);
                    true
                }
                Key::Tab | Key::Up | Key::Down => true,
                _ => false,
            },
            Event::Released if app::event_clicks() => {
                let len = input.value().len() as i32;
                let _ = input.set_position(len);
                let _ = input.set_mark(0);
                input.redraw();
                true
            }
            Event::Unfocus => {
                if live.get().is_some() {
                    end(true, false);
                }
                false
            }
            _ => false,
        });
        Self { input, active }
    }

    pub(super) fn is_active(&self) -> bool {
        self.active.get().is_some()
    }

    /// The workspace being renamed and the rectangle the editor covers.
    pub(super) fn target(&self) -> Option<(usize, (i32, i32, i32, i32))> {
        self.active.get()
    }

    /// Shows the editor over `rect` (window coordinates) with the name selected.
    pub(super) fn begin(&mut self, workspace: usize, rect: (i32, i32, i32, i32), name: &str) {
        let t = tokens();
        self.input.set_color(theme::color(t.input));
        self.input.set_text_color(theme::color(t.text_strong));
        self.input.set_cursor_color(theme::color(t.accent_bright));
        self.input.set_selection_color(theme::color(t.accent_border));
        self.input.set_text_font(theme::fonts::chrome_font());
        self.input.set_text_size(13);
        // Over the name only: the chip's number and rounded outline stay visible
        // around it, as the chip draws them (number at 10, name 8 after it).
        draw::set_font(theme::fonts::chrome_bold_font(), 13);
        let number_width = draw::measure(&format!("{}", workspace + 1), false).0;
        let lead = 10 + number_width + 8 - 2;
        let (y, height) = (rect.1 + 3, (rect.3 - 6).max(16));
        // At least wide enough to type a name in, kept inside the window.
        let width = (rect.2 - lead - 6).max(EDITOR_MIN_WIDTH);
        let right = self.input.window().map_or(i32::MAX, |window| window.w() - 4);
        let x = (rect.0 + lead).min(right - width).max(0);
        self.input.resize(x, y, width, height);
        self.input.set_value(name);
        self.active.set(Some((workspace, rect)));
        self.input.show();
        let _ = self.input.take_focus();
        let _ = self.input.set_position(name.len() as i32);
        let _ = self.input.set_mark(0);
        self.input.redraw();
    }

    /// Ends the edit: hides the editor and returns the workspace and the text.
    pub(super) fn finish(&mut self) -> Option<(usize, String)> {
        let (workspace, _) = self.active.replace(None)?;
        let text = self.input.value();
        self.input.hide();
        Some((workspace, text))
    }
}

const EDITOR_MIN_WIDTH: i32 = 180;

/// What the folded switcher's menu offers: every workspace (the shown one
/// marked and inert), then a new one while there is room.
pub(super) fn folded_entries(switcher: &top_bar::Switcher) -> Vec<(Option<usize>, String, bool)> {
    let mut entries: Vec<(Option<usize>, String, bool)> = switcher
        .spaces
        .iter()
        .enumerate()
        .map(|(index, (name, marked))| {
            let shown = index == switcher.current;
            (Some(index), top_bar::workspace_label(index, name, shown, *marked), !shown)
        })
        .collect();
    entries.push((None, "New workspace".to_owned(), switcher.can_add));
    entries
}

/// Shows the folded switcher's menu and returns the pick: a workspace to
/// show, or `None` inside for a new one.
pub(super) fn choose_folded(switcher: &top_bar::Switcher, x: i32, y: i32) -> Option<Option<usize>> {
    let entries = folded_entries(switcher);
    let items: Vec<menu_popup::Entry> = entries
        .iter()
        .enumerate()
        .map(|(index, (target, label, enabled))| {
            let mut entry = menu_popup::Entry::owned(label.clone(), *enabled);
            entry.hint = target.and_then(|target| top_bar::WORKSPACE_CHORDS.get(target).copied());
            entry.divider_after = index + 2 == entries.len();
            entry
        })
        .collect();
    let right = app::first_window().map(|window| window.w());
    let picked = menu_popup::popup(&items, x, y, 200, right)?;
    entries
        .get(picked)
        .filter(|(_, _, enabled)| *enabled)
        .map(|(target, _, _)| *target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folded_menu_lists_every_workspace_and_a_new_one() {
        let switcher = top_bar::Switcher {
            spaces: vec![("Main".into(), false), ("Build".into(), true)],
            current: 0,
            can_add: true,
        };
        let entries = folded_entries(&switcher);
        assert_eq!(
            entries,
            [
                (Some(0), "1  Main (shown)".to_owned(), false),
                (Some(1), "2  Build \u{b7} needs attention".to_owned(), true),
                (None, "New workspace".to_owned(), true),
            ]
        );
        let full = top_bar::Switcher { can_add: false, ..switcher };
        assert!(!folded_entries(&full).last().unwrap().2, "no room for another");
    }
}
