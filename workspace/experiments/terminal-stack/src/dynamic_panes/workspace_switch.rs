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
    /// The switcher the top bar lays out from, and the bar to redraw: while the
    /// edit lasts the switcher's `renaming` grows the chip around the editor.
    switcher: Rc<RefCell<top_bar::Switcher>>,
    bar: fltk::widget::Widget,
}

/// Where the editor sits inside its chip `rect` (window coordinates): after the
/// number, inside the rounded outline on every side.
fn editor_rect(rect: (i32, i32, i32, i32), number_width: i32) -> (i32, i32, i32, i32) {
    let lead = 10 + number_width + 8 - 2;
    let width = (rect.2 - lead - 4).max(40);
    let inset = top_bar::BarHeight::current().editor_inset();
    (rect.0 + lead, rect.1 + inset, width, (rect.3 - 2 * inset).max(16))
}

impl NameEditor {
    pub(super) fn new(
        window: &mut fltk::window::Window,
        send: app::Sender<Action>,
        switcher: Rc<RefCell<top_bar::Switcher>>,
        bar: fltk::widget::Widget,
    ) -> Self {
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
        super::text_edit_menu::install(&mut input, move |input, event| match event {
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
        Self { input, active, switcher, bar }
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
        // Over the name only, inside the grown chip: the number and the rounded
        // outline stay visible around it.
        let (x, y, width, height) = editor_rect(rect, self.number_width(workspace));
        self.input.resize(x, y, width, height);
        self.input.set_value(name);
        self.active.set(Some((workspace, rect)));
        self.input.show();
        let _ = self.input.take_focus();
        let _ = self.input.set_position(name.len() as i32);
        let _ = self.input.set_mark(0);
        self.input.redraw();
    }

    fn number_width(&self, workspace: usize) -> i32 {
        draw::set_font(theme::fonts::chrome_bold_font(), 13);
        draw::measure(&format!("{}", workspace + 1), false).0
    }

    /// Asks the top bar to grow (or restore) the shown chip for the edit; the
    /// caller reads the chip's rectangle afterwards and passes it to `begin`.
    pub(super) fn grow_chip(&mut self, workspace: Option<usize>) {
        let changed = {
            let mut switcher = self.switcher.borrow_mut();
            let changed = switcher.renaming != workspace;
            switcher.renaming = workspace;
            changed
        };
        if changed {
            self.bar.redraw();
        }
    }

    /// The chip's width changed under the editor (the bar narrowed or widened):
    /// the editor follows the chip and the edit goes on.
    pub(super) fn fit(&mut self, rect: (i32, i32, i32, i32)) {
        let Some((workspace, _)) = self.active.get() else {
            return;
        };
        let (x, y, width, height) = editor_rect(rect, self.number_width(workspace));
        self.input.resize(x, y, width, height);
        self.active.set(Some((workspace, rect)));
        self.input.redraw();
    }

    /// Ends the edit: hides the editor and returns the workspace and the text.
    pub(super) fn finish(&mut self) -> Option<(usize, String)> {
        let (workspace, _) = self.active.replace(None)?;
        let text = self.input.value();
        self.input.hide();
        self.grow_chip(None);
        Some((workspace, text))
    }
}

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
    fn the_editor_stays_inside_its_grown_chip() {
        let fixed = |text: &str, _: i32, _: bool| text.chars().count() as i32 * 8;
        let measure = top_bar::Measure { text: &fixed };
        let lay = |renaming| {
            let switcher = top_bar::Switcher {
                spaces: vec![("Main".into(), false), ("Build".into(), false), ("Docs".into(), false)],
                current: 0,
                can_add: true,
                renaming,
            };
            top_bar::layout_with(1600, top_bar::BarHeight::Full, "3 plants", Some(&switcher), &measure)
        };
        let (still, editing) = (lay(None), lay(Some(0)));
        let (before, after) = (
            still.rect(top_bar::Item::Space(0)).unwrap(),
            editing.rect(top_bar::Item::Space(0)).unwrap(),
        );
        assert_eq!((before.x, before.y, before.h), (after.x, after.y, after.h));
        assert!(after.w > before.w, "the chip grows while renaming");
        assert_eq!(after.w, 10 + 8 + 8 + top_bar::RENAME_NAME_WIDTH + 12);
        for item in [top_bar::Item::Space(1), top_bar::Item::AddSpace, top_bar::Item::CloseSpace] {
            let (a, b) = (still.rect(item).unwrap(), editing.rect(item).unwrap());
            assert_eq!(b.x - a.x, after.w - before.w, "neighbours shift right");
        }
        let search = editing.rect(top_bar::Item::Search).unwrap();
        let close = editing.rect(top_bar::Item::CloseSpace).unwrap();
        assert!(close.x + close.w < search.x, "never into the search field");
        let (x, y, w, h) = editor_rect((after.x, after.y, after.w, after.h), 8);
        let next = editing.rect(top_bar::Item::Space(1)).unwrap();
        assert!(x >= after.x + 10 + 8 && x + w <= after.x + after.w - 4 && x + w < next.x);
        assert!(y > after.y && y + h < after.y + after.h);
        // Done editing, the chip is as it was.
        assert_eq!(lay(None).rect(top_bar::Item::Space(0)), still.rect(top_bar::Item::Space(0)));
    }

    #[test]
    fn a_tight_bar_shrinks_the_editor_instead_of_overflowing() {
        let fixed = |text: &str, _: i32, _: bool| text.chars().count() as i32 * 8;
        let measure = top_bar::Measure { text: &fixed };
        for width in 700..1100 {
            let switcher = top_bar::Switcher {
                spaces: vec![("Main".into(), false), ("Build".into(), false)],
                current: 0,
                can_add: true,
                renaming: Some(0),
            };
            let l = top_bar::layout_with(width, top_bar::BarHeight::Full, "3 plants", Some(&switcher), &measure);
            let (Some(chip), Some(search)) =
                (l.rect(top_bar::Item::Space(0)), l.rect(top_bar::Item::Search))
            else {
                continue;
            };
            let last = l.rect(top_bar::Item::CloseSpace).unwrap();
            assert!(last.x + last.w <= search.x, "width {width}");
            let (_, _, w, _) = editor_rect((chip.x, chip.y, chip.w, chip.h), 8);
            assert!(w >= 40 && chip.w >= 30 + 8 + 4 * 8, "width {width}");
        }
    }

    #[test]
    fn the_folded_menu_lists_every_workspace_and_a_new_one() {
        let switcher = top_bar::Switcher {
            spaces: vec![("Main".into(), false), ("Build".into(), true)],
            current: 0,
            can_add: true,
            renaming: None,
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
