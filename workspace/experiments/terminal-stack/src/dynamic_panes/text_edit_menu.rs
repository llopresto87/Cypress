//! Context menu for single-line FLTK inputs. Only the pressed input owns the
//! request. Neither popup dismissal nor a delayed clipboard reply may redirect
//! an edit to whichever widget happens to hold focus afterwards.
//!
//! Every production single-line input passes through `handle_input`, so it is
//! also where a field the user chose is noted for the keyboard owner
//! (SPEC-0002 §6.1 `claim`, pointer and navigation; see `take_noted_field`).
//! Each one's handler chain ends in `refuses_a_control_character`.
use super::{menu_popup, Focus};
use fltk::{app, enums::Event, input::Input, prelude::*};
use std::cell::{Cell, RefCell};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Edit {
    Cut,
    Copy,
    Paste,
    Delete,
    SelectAll,
}

fn entries(
    selected: bool,
    filled: bool,
    editable: bool,
    paste: bool,
) -> [(Edit, menu_popup::Entry); 5] {
    use Edit::*;
    let mac = cfg!(target_os = "macos");
    let mut items = [
        (Cut, menu_popup::Entry::new("Cut", editable && selected)),
        (Copy, menu_popup::Entry::new("Copy", selected)),
        (Paste, menu_popup::Entry::new("Paste", editable && paste)),
        (
            Delete,
            menu_popup::Entry::new("Delete", editable && selected),
        ),
        (SelectAll, menu_popup::Entry::new("Select All", filled)),
    ];
    for (command, entry) in &mut items {
        entry.hint = match command {
            Cut => Some(if mac { "Cmd+X" } else { "Ctrl+X" }),
            Copy => Some(if mac { "Cmd+C" } else { "Ctrl+C" }),
            Paste if paste => Some(if mac { "Cmd+V" } else { "Ctrl+V" }),
            SelectAll => Some(if mac { "Cmd+A" } else { "Ctrl+A" }),
            _ => None,
        };
        entry.divider_after = *command == Delete;
    }
    items
}

#[derive(Debug, PartialEq, Eq)]
struct Selection {
    value: String,
    start: i32,
    end: i32,
}

impl Selection {
    fn new(value: String, cursor: i32, mark: i32) -> Option<Self> {
        let (start, end) = (cursor.min(mark), cursor.max(mark));
        // FLTK reports byte indices, including for a backwards selection.
        value.get(start as usize..end as usize)?;
        Some(Self { value, start, end })
    }

    fn read(input: &Input) -> Option<Self> {
        Self::new(input.value(), input.position(), input.mark())
    }

    fn accepts(&self, text: &str, max_chars: i32) -> bool {
        !text.is_empty()
            && text.len() <= crate::terminal_paste::MAX_PASTE_BYTES
            && !text
                .chars()
                .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
            && self.value[..self.start as usize].chars().count()
                + text.chars().count()
                + self.value[self.end as usize..].chars().count()
                <= max_chars.max(0) as usize
    }
}

struct Target {
    input: Input,
    selection: Selection,
    allow_paste: bool,
}

impl Target {
    fn current(&self) -> bool {
        !self.input.was_deleted()
            && self.input.visible_r()
            && self.input.active_r()
            && self.input.has_focus()
            && Selection::read(&self.input).as_ref() == Some(&self.selection)
    }

    fn paste(mut self, text: &str) {
        if self.allow_paste
            && self.current()
            && !self.input.readonly()
            && self.selection.accepts(text, self.input.maximum_size())
        {
            // replace preserves FLTK undo and fires the field's Changed callback.
            let _ = self
                .input
                .replace(self.selection.start, self.selection.end, text);
        }
    }

    fn apply(mut self, edit: Edit) {
        if !self.current() {
            return;
        }
        let Selection {
            start,
            end,
            ref value,
        } = self.selection;
        if start != end && matches!(edit, Edit::Cut | Edit::Copy) {
            crate::terminal_paste::prepare_copy();
        }
        match edit {
            Edit::SelectAll => {
                let _ = self.input.set_position(value.len() as i32);
                let _ = self.input.set_mark(0);
                self.input.redraw();
            }
            Edit::Copy if start != end => {
                let _ = self.input.copy();
            }
            _ if self.input.readonly() => {}
            Edit::Cut | Edit::Delete if start != end => {
                if edit == Edit::Delete || self.input.copy().is_ok() {
                    let _ = self.input.replace(start, end, "");
                }
            }
            Edit::Paste if self.allow_paste => request_paste(self),
            _ => {}
        }
    }
}

thread_local! {
    static PENDING: RefCell<Option<(Target, i32, i32)>> = const { RefCell::new(None) };
    // Only while FLTK's popup has the keyboard. An inline editor would
    // otherwise commit on a temporary Unfocus and hide under the menu.
    static READ_OWNER: Cell<Option<usize>> = const { Cell::new(None) };
    static POPUP_OWNER: Cell<Option<usize>> = const { Cell::new(None) };
    // The newest field a mouse press or FLTK's navigation key reached since the
    // event loop last looked.
    static NOTED: RefCell<Option<Input>> = const { RefCell::new(None) };
}

/// The field the user chose since the loop last looked, for `run()` to claim
/// the keyboard with. FLTK's fallback focus never notes one: it delivers no
/// press and zeroes the event key while it refocuses (`fl_fix_focus`).
pub(super) fn take_noted_field() -> Option<Input> {
    NOTED.take().filter(|input| !input.was_deleted())
}

/// A press in the field, or a Focus that FLTK's own keyboard navigation
/// delivers (Tab, Shift+Tab, an arrow, with no Ctrl, Alt or Meta: `navkey()`
/// in Fl_Group.cxx).
fn chosen_by_user(event: Event) -> bool {
    use fltk::enums::{Key, Shortcut};
    match event {
        Event::Push => true,
        Event::Focus => {
            [Key::Tab, Key::Left, Key::Right, Key::Up, Key::Down].contains(&app::event_key())
                && !app::event_state().intersects(Shortcut::Ctrl | Shortcut::Alt | Shortcut::Meta)
        }
        _ => false,
    }
}

/// The last say on a key event the field and its owner both declined, before
/// FLTK's own `Fl_Input::handle_key`, which types Ctrl+I, J, L and M, with or
/// without Shift, into the field as a literal Tab, LF, FF or CR. No single-line
/// field holds one (SPEC-0002 §7.3 FIELD_INSERTS_A_CONTROL_CHARACTER), so such
/// a key is consumed. Coming last, it leaves a chord the owner binds (a panel
/// chord remapped onto one of these letters) with the owner. Every other key
/// event's C0 text is already an editing command or passed on, and the Tab and
/// Enter keys stay FLTK's: navigation, the Enter callback, the parent's
/// shortcuts.
pub(super) fn refuses_a_control_character(input: &Input, event: Event) -> bool {
    use fltk::enums::Key;
    event == Event::KeyDown
        && input.has_focus()
        && ![Key::Tab, Key::Enter, Key::KPEnter].contains(&app::event_key())
        && app::event_text().starts_with(['\t', '\n', '\x0c', '\r'])
}

/// FLTK normally handles right clicks before the Rust callback, moving
/// the caret and opening a second, native menu. Take only the events we
/// consume, leaving ordinary text editing and IME handling with FLTK.
pub(super) fn install(
    input: &mut Input,
    mut handler: impl FnMut(&mut Input, Event) -> bool + 'static,
) {
    input.super_handle_first(false);
    input.handle(move |input, event| {
        handle_input(input, event, true)
            || handler(input, event)
            || refuses_a_control_character(input, event)
    });
}

pub(super) fn handle_input(input: &mut Input, event: Event, allow_paste: bool) -> bool {
    if chosen_by_user(event) && input.active_r() && input.visible_r() {
        NOTED.replace(Some(input.clone()));
    }
    #[cfg(target_os = "linux")]
    if event == Event::KeyDown && input.has_focus() {
        use fltk::enums::{Key, Shortcut};
        let key = app::event_key();
        let state = app::event_state();
        if (state.contains(Shortcut::Ctrl)
            && [Key::from_char('c'), Key::from_char('x'), Key::Insert].contains(&key))
            || (state.contains(Shortcut::Shift) && key == Key::Delete)
        {
            crate::terminal_paste::prepare_copy();
        }
    }
    if matches!(event, Event::Unfocus | Event::Hide | Event::Deactivate) {
        let owner = input.as_widget_ptr() as usize;
        if POPUP_OWNER.get() == Some(owner) {
            if event == Event::Unfocus && app::focus().is_none() {
                return true;
            }
            POPUP_OWNER.set(None);
        }
        PENDING.with_borrow_mut(|pending| {
            if pending.as_ref().is_some_and(|(target, _, _)| {
                target.input.was_deleted() || target.input.as_widget_ptr() == input.as_widget_ptr()
            }) {
                pending.take();
            }
        });
        if READ_OWNER.get() == Some(owner) {
            READ_OWNER.set(None);
        }
        return false;
    }
    let (x, y) = match event {
        Event::Push | Event::Released
            if super::terminal_menu::secondary_click(app::event_button(), app::event_state()) =>
        {
            if event == Event::Released {
                return true;
            }
            (app::event_x(), app::event_y())
        }
        Event::KeyDown
            if input.has_focus()
                && super::terminal_menu::menu_key(app::event_key(), app::event_state()) =>
        {
            (input.x(), input.y() + input.h())
        }
        _ => return false,
    };
    if input.active_r() && input.visible_r() {
        if !input.has_focus() {
            // Avoid re-entering this input's handler via take_focus().
            app::set_focus(input);
            input.redraw();
        }
        if let Some(selection) = Selection::read(input) {
            let target = Target {
                input: input.clone(),
                selection,
                allow_paste,
            };
            PENDING.replace(Some((target, x, y)));
            app::awake();
        }
    }
    true
}

/// Run in the main loop, outside widget handlers and their borrows.
pub(super) fn show_pending(focus: &Focus) {
    let Some((mut target, x, y)) = PENDING.take() else {
        return;
    };
    if !focus.observe_window() || !target.current() {
        return;
    }
    let selection = &target.selection;
    let items = entries(
        selection.start != selection.end,
        !selection.value.is_empty(),
        !target.input.readonly(),
        target.allow_paste,
    );
    let commands = items.each_ref().map(|(command, _)| *command);
    let labels = items.map(|(_, entry)| entry);
    let right = target.input.top_window().map(|window| window.w());
    POPUP_OWNER.set(Some(target.input.as_widget_ptr() as usize));
    let picked = focus.with_popup_menu(|| menu_popup::popup(&labels, x, y, 168, right));
    if POPUP_OWNER.take().is_none() || !focus.observe_window() || target.input.was_deleted() {
        return;
    }
    if app::focus().is_none() && target.input.visible_r() && target.input.active_r() {
        let _ = target.input.take_focus();
    }
    if let Some(index) = picked.filter(|&index| labels[index].enabled) {
        target.apply(commands[index]);
    }
}

// The shared bounded clipboard read can pump FLTK on X11. A focus
// transition invalidates this request even if focus later returns to
// the same field with an identical selection.
fn request_paste(target: Target) {
    let owner = target.input.as_widget_ptr() as usize;
    READ_OWNER.set(Some(owner));
    let result = crate::terminal_paste::clipboard_text();
    if READ_OWNER.take() == Some(owner) {
        if let Ok(Some(text)) = result {
            target.paste(&text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backwards_selection_uses_utf8_offsets_and_replacement_counts_characters() {
        let value = "é🌿界";
        let selection = Selection::new(value.into(), 6, 2).unwrap();
        assert_eq!((selection.start, selection.end), (2, 6));
        assert!(selection.accepts("🟢", 3));
        assert!(!selection.accepts("🟢🟢", 3));
        for offset in [-1, 1, 3, 5, 7, 10] {
            assert!(Selection::new(value.into(), offset, 0).is_none());
        }
    }

    #[test]
    fn invalid_paste_cannot_erase_the_selected_text() {
        let selection = Selection::new("old".into(), 0, 3).unwrap();
        for text in [
            "",
            "a\0b",
            "a\nb",
            "\r",
            "\t",
            "\x1b",
            "a\u{2028}b",
            "\u{2029}",
        ] {
            assert!(!selection.accepts(text, 100));
        }
        let large = "é".repeat(crate::terminal_paste::MAX_PASTE_BYTES / 2 + 1);
        assert!(!selection.accepts(&large, i32::MAX));
        assert!(selection.accepts("café 中文", 7));
    }

    #[test]
    fn actions_follow_selection_and_arguments_never_offer_paste() {
        use Edit::*;
        let enabled = |selected, filled, editable, paste| {
            entries(selected, filled, editable, paste)
                .into_iter()
                .filter_map(|(edit, entry)| entry.enabled.then_some(edit))
                .collect::<Vec<_>>()
        };
        assert_eq!(enabled(false, false, true, true), [Paste]);
        assert_eq!(enabled(false, true, true, true), [Paste, SelectAll]);
        assert_eq!(enabled(true, true, false, true), [Copy, SelectAll]);
        assert_eq!(
            enabled(true, true, true, false),
            [Cut, Copy, Delete, SelectAll]
        );
    }
}
