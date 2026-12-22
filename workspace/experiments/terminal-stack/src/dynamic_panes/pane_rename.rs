//! The inline editor for a pane's own title text.
//!
//! One flat text input lives as a hidden child of the window. Renaming shows it
//! over the title in the pane's header (the header draws the generated number and
//! project name around it, see `pane_header::editor_pill`), gives it the
//! keyboard, and hides it again. It owns no state beyond which console it edits:
//! Enter, Escape and losing the keyboard only send `Action::RenameEnd` (a workspace
//! switch queues its command, which ends the edit keeping the text), and the
//! main loop applies the text, so every change goes through the same gates and
//! the same save path as the other pane commands.
use super::*;
use crate::theme::tokens::tokens;
use fltk::input::Input;

/// The console being edited and where its frame was, so a layout change under
/// the editor ends the edit instead of leaving it floating.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Active {
    console: ConsoleId,
    frame: (i32, i32, i32, i32),
}

pub(super) struct Renamer {
    input: Input,
    active: Rc<Cell<Option<Active>>>,
}

impl Renamer {
    /// Create the editor as the topmost child of `window`, hidden.
    pub(super) fn new(
        window: &mut fltk::window::Window,
        focus: &Rc<Focus>,
        send: app::Sender<Action>,
    ) -> Self {
        let active: Rc<Cell<Option<Active>>> = Rc::new(Cell::new(None));
        window.begin();
        let mut input = Input::new(0, 0, 10, 10, None);
        window.end();
        input.hide();
        input.set_frame(fltk::enums::FrameType::FlatBox);
        // 40 characters of up to four bytes each: the real cap is applied on
        // commit; this only bounds what a paste can put here.
        input.set_maximum_size(4 * registration::MAX_TITLE_CHARS as i32);
        let live = active.clone();
        let focus = focus.clone();
        super::text_edit_menu::install(&mut input, move |input, event| match event {
            Event::KeyDown => {
                let key = app::event_key();
                // A workspace switch types nothing: the switch ends the edit
                // keeping its text (SPEC-0002
                // WORKSPACE_CHORD_ENDS_A_TITLE_EDIT_KEEPING_ITS_TEXT).
                if let Some(command) = PaneCommand::workspace_switch(key, app::event_state(), &focus) {
                    command.queue(&focus, send, false);
                    return true;
                }
                match key {
                    Key::Enter | Key::KPEnter => {
                        send.send(Action::RenameEnd(true, true));
                        true
                    }
                    Key::Escape => {
                        send.send(Action::RenameEnd(false, true));
                        true
                    }
                    // Focus movement and vertical arrows stay in the editor.
                    Key::Tab | Key::Up | Key::Down => true,
                    _ => false,
                }
            }
            // A double-click selects the whole text.
            Event::Released if app::event_clicks() => {
                let len = input.value().len() as i32;
                let _ = input.set_position(len);
                let _ = input.set_mark(0);
                input.redraw();
                true
            }
            // Clicking elsewhere (the keyboard moves on) commits what was typed.
            Event::Unfocus => {
                if live.get().is_some() {
                    send.send(Action::RenameEnd(true, false));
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

    /// The console being edited, and whether its frame is still where the edit
    /// began.
    pub(super) fn still_valid(&self, console: ConsoleId, frame: (i32, i32, i32, i32)) -> bool {
        self.active
            .get()
            .is_none_or(|active| active.console == console && active.frame == frame)
    }

    pub(super) fn console(&self) -> Option<ConsoleId> {
        self.active.get().map(|active| active.console)
    }

    pub(super) fn frame(&self) -> Option<(i32, i32, i32, i32)> {
        self.active.get().map(|active| active.frame)
    }

    /// Show the editor over `input` (window coordinates) with `text` selected
    /// for typing, and give it the keyboard.
    pub(super) fn begin(
        &mut self,
        console: ConsoleId,
        frame: (i32, i32, i32, i32),
        input: (i32, i32, i32, i32),
        text: &str,
    ) {
        let t = tokens();
        self.input.set_color(theme::color(t.input));
        self.input.set_text_color(theme::color(t.text_strong));
        self.input.set_cursor_color(theme::color(t.accent_bright));
        self.input.set_selection_color(theme::color(t.accent_border));
        self.input.set_text_font(theme::fonts::chrome_bold_font());
        self.input.set_text_size(pane_header::BarHeight::current().editor_text());
        self.input.resize(input.0, input.1, input.2, input.3);
        self.input.set_value(text);
        self.active.set(Some(Active { console, frame }));
        self.input.show();
        let _ = self.input.take_focus();
        let len = text.len() as i32;
        let _ = self.input.set_position(len);
        let _ = self.input.set_mark(0);
        self.input.redraw();
    }

    /// End the edit: hide the editor and return what was typed and where.
    pub(super) fn finish(&mut self) -> Option<(ConsoleId, String)> {
        let active = self.active.replace(None)?;
        let text = self.input.value();
        self.input.hide();
        Some((active.console, text))
    }

}

/// Pure gate for beginning a rename: no other surface owns the input and the
/// window is the active one. The same conditions `PaneCommand::queue` applies.
pub(super) fn may_rename(
    window_active: bool,
    launching: bool,
    confirming: bool,
    review_blocks: bool,
) -> bool {
    window_active && !launching && !confirming && !review_blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rename_waits_for_every_other_input_owner() {
        assert!(may_rename(true, false, false, false));
        assert!(!may_rename(false, false, false, false), "window not active");
        assert!(!may_rename(true, true, false, false), "launch form or launcher");
        assert!(!may_rename(true, false, true, false), "a confirmation");
        assert!(!may_rename(true, false, false, true), "the review");
    }
}
