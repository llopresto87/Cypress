//! The Settings panel's Shortcuts page: every registry row grouped under its
//! heading, its chord drawn as keycaps, an "edited" mark when the user changed
//! it, and per row Reset (back to the default) and Clear (no chord, the key goes
//! to the terminal). A click on a row, or Enter on it, starts the recorder: the
//! next chord pressed becomes the row's shortcut if the rules allow it, and the
//! reason is shown under the row if they do not. While the recorder listens it
//! takes every key (Escape cancels), so nothing reaches a terminal or runs a
//! command; that is why Reset and Clear are buttons, not keys.
//!
//! Same model as the rest of the panel: rows, geometry, hit testing and stops
//! are plain functions of the state; the edit itself goes to `run()` as an
//! [`Event::Shortcut`], which applies it to the live table and saves it.
use super::*;
use crate::dynamic_panes::shortcuts::{self, Binding, Edit, Group, Spec, Table, Target, SPECS};

pub(super) const GROUP_H: i32 = 34;
pub(super) const SHORTCUT_H: i32 = 40;

const MAC: bool = cfg!(target_os = "macos");

/// Which page the panel shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Page {
    General,
    Shortcuts,
    About,
}

impl Page {
    pub(super) const ALL: [Page; 3] = [Page::General, Page::Shortcuts, Page::About];

    fn title(self) -> &'static str {
        match self {
            Page::General => "General",
            Page::Shortcuts => "Shortcuts",
            Page::About => "About",
        }
    }

    pub(super) fn subtitle(self) -> &'static str {
        match self {
            Page::General => "Interface theme and terminal palette are separate settings.",
            Page::Shortcuts => {
                "A shortcut never takes a key a terminal program needs."
            }
            Page::About => "The version and platform to quote in a bug report.",
        }
    }
}

/// The page tabs in the header, left of the close button, panel-local.
pub(super) fn tab_rects(w: i32) -> [(Page, R); 3] {
    let right = close_rect(w).x - 10;
    let (tab_w, h, y) = (84, 28, 14);
    [
        (Page::General, R { x: right - 3 * tab_w - 8, y, w: tab_w, h }),
        (Page::Shortcuts, R { x: right - 2 * tab_w - 4, y, w: tab_w, h }),
        (Page::About, R { x: right - tab_w, y, w: tab_w, h }),
    ]
}

pub(super) fn tab_hit(w: i32, x: i32, y: i32) -> Option<Hit> {
    tab_rects(w)
        .into_iter()
        .find(|(_, rect)| rect.contains(x, y))
        .map(|(page, _)| Hit::Page(page))
}

/// The rows of the Shortcuts page. A note (a refused chord, a save failure)
/// sits under the row it is about.
pub(super) fn rows(note_under: Option<&'static str>, has_note: bool) -> Vec<Row> {
    let mut items = Vec::new();
    let mut placed = false;
    for group in Group::ALL {
        items.push(Item::ShortcutGroup(group));
        for (index, spec) in SPECS.iter().enumerate().filter(|(_, spec)| spec.group == group) {
            items.push(Item::Shortcut(index));
            if has_note && note_under == Some(spec.id) {
                items.push(Item::Message(Scope::Shortcuts));
                placed = true;
            }
        }
    }
    items.push(Item::Gap);
    if has_note && !placed {
        items.push(Item::Message(Scope::Shortcuts));
    }
    items.push(Item::ShortcutResetAll);
    for _ in 0..3 {
        items.push(Item::Gap);
    }
    let mut top = 0;
    items
        .into_iter()
        .map(|item| {
            let row = Row { item, top, h: item.height() };
            top += row.h;
            row
        })
        .collect()
}

/// A shortcut row's parts: the keycaps, Reset and Clear, right aligned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Parts {
    pub(super) label: R,
    pub(super) chord: R,
    pub(super) reset: R,
    pub(super) clear: R,
}

pub(super) fn parts(row: R) -> Parts {
    let cy = row.y + row.h / 2;
    let clear = R { x: row.x + row.w - 52, y: cy - 13, w: 52, h: 26 };
    let reset = R { x: clear.x - 4 - 52, ..clear };
    let chord = R { x: reset.x - 8 - 180, y: cy - 13, w: 180, h: 26 };
    let label = R { x: row.x + 8, y: row.y, w: chord.x - row.x - 16, h: row.h };
    Parts { label, chord, reset, clear }
}

pub(super) fn reset_all_rect(row: R) -> R {
    R { x: row.x + 8, y: row.y + (row.h - 32) / 2, w: 200, h: 32 }
}

fn spec_at(index: usize) -> &'static Spec {
    &SPECS[index]
}

fn can_clear(table: &Table, spec: &Spec) -> bool {
    shortcuts::customizable(spec) && table.binding(spec).is_some()
}

pub(super) fn hit(item: Item, rect: R, x: i32, y: i32) -> Option<Hit> {
    match item {
        Item::Shortcut(index) => {
            let spec = spec_at(index);
            let table = shortcuts::live();
            let geo = parts(rect);
            if geo.clear.contains(x, y) && can_clear(&table, spec) {
                Some(Hit::ShortcutClear(index))
            } else if geo.reset.contains(x, y) && table.is_overridden(spec.id) {
                Some(Hit::ShortcutReset(index))
            } else if shortcuts::customizable(spec) {
                Some(Hit::ShortcutRow(index))
            } else {
                None
            }
        }
        Item::ShortcutResetAll => reset_all_rect(rect)
            .contains(x, y)
            .then_some(Hit::ShortcutResetAll),
        _ => None,
    }
}

pub(super) fn push_stops(item: Item, out: &mut Vec<Stop>) {
    match item {
        Item::Shortcut(index) => {
            let spec = spec_at(index);
            if !shortcuts::customizable(spec) {
                return;
            }
            let table = shortcuts::live();
            out.push(Stop::Shortcut(index));
            if table.is_overridden(spec.id) {
                out.push(Stop::ShortcutReset(index));
            }
            if can_clear(&table, spec) {
                out.push(Stop::ShortcutClear(index));
            }
        }
        Item::ShortcutResetAll => out.push(Stop::ShortcutResetAll),
        _ => {}
    }
}

pub(super) fn stop_rect(item: Item, rect: R, stop: Stop) -> Option<R> {
    match (item, stop) {
        (Item::Shortcut(index), Stop::Shortcut(wanted)) if index == wanted => Some(R {
            x: rect.x,
            y: rect.y + 3,
            w: rect.w,
            h: rect.h - 6,
        }),
        (Item::Shortcut(index), Stop::ShortcutReset(wanted)) if index == wanted => {
            Some(parts(rect).reset)
        }
        (Item::Shortcut(index), Stop::ShortcutClear(wanted)) if index == wanted => {
            Some(parts(rect).clear)
        }
        (Item::ShortcutResetAll, Stop::ShortcutResetAll) => Some(reset_all_rect(rect)),
        _ => None,
    }
}

/// The hit a keyboard stop operates.
pub(super) fn stop_hit(stop: Stop) -> Option<Hit> {
    Some(match stop {
        Stop::Page(page) => Hit::Page(page),
        Stop::Shortcut(index) => Hit::ShortcutRow(index),
        Stop::ShortcutReset(index) => Hit::ShortcutReset(index),
        Stop::ShortcutClear(index) => Hit::ShortcutClear(index),
        Stop::ShortcutResetAll => Hit::ShortcutResetAll,
        _ => return None,
    })
}

pub(super) fn tooltip(hit: Hit) -> Option<&'static std::ffi::CStr> {
    match hit {
        Hit::Page(Page::General) => Some(c"Theme, palette, text size, scrollback and behaviour"),
        Hit::Page(Page::Shortcuts) => Some(c"Keyboard shortcuts: change, clear or reset them"),
        Hit::Page(Page::About) => Some(c"Version, platform, author and repository"),
        Hit::ShortcutRow(_) => Some(c"Click, or press Enter, then press the new shortcut. Escape cancels"),
        Hit::ShortcutReset(_) => Some(c"Back to the default shortcut"),
        Hit::ShortcutClear(_) => Some(c"No shortcut: the key goes to the terminal"),
        Hit::ShortcutResetAll => Some(c"Put every shortcut back to its default (asks first)"),
        _ => None,
    }
}

// --- Painting ----------------------------------------------------------------

pub(super) fn paint_tabs(w: i32, ox: i32, oy: i32, state: &State) {
    let t = tokens();
    let tabs = tab_rects(w);
    let whole = R {
        x: tabs[0].1.x - 2,
        y: tabs[0].1.y - 2,
        w: tabs[2].1.x + tabs[2].1.w - tabs[0].1.x + 4,
        h: tabs[0].1.h + 4,
    };
    fill_round(whole, ox, oy, 7, t.input, Some(t.border));
    for (page, rect) in tabs {
        let chosen = state.page == page;
        let hover = state.hover == Some(Hit::Page(page));
        if chosen {
            fill_round(rect, ox, oy, 6, t.highlight_fill, None);
        } else if hover {
            fill_round(rect, ox, oy, 6, t.hover_fill, None);
        }
        let ink = if chosen { t.text_strong } else if hover { t.text } else { t.muted };
        text(page.title(), rect, ox, oy, 13, chosen, ink, Align::Center | Align::Inside);
        if state.focus == Some(Stop::Page(page)) {
            paint_focus_ring(rect, ox, oy);
        }
    }
}

pub(super) fn paint_row(item: Item, rect: R, ox: i32, oy: i32, state: &State) {
    let t = tokens();
    match item {
        Item::ShortcutGroup(group) => {
            spaced_label(&group.title().to_uppercase(), ox + rect.x + 2, oy + rect.y + 12, 16, t.muted);
        }
        Item::Shortcut(index) => paint_shortcut(index, rect, ox, oy, state),
        Item::ShortcutResetAll => {
            let button = reset_all_rect(rect);
            let hot = state.hover == Some(Hit::ShortcutResetAll);
            fill_round(button, ox, oy, 6, if hot { RESET_FILL_HOT } else { RESET_FILL }, Some(RESET_INK));
            text("Reset all shortcuts", button, ox, oy, 13, true, RESET_INK, Align::Center | Align::Inside);
        }
        _ => {}
    }
}

fn paint_button(rect: R, ox: i32, oy: i32, label: &str, hover: bool) {
    let t = tokens();
    fill_round(rect, ox, oy, 5, if hover { t.hover_fill } else { t.input }, Some(t.border));
    text(label, rect, ox, oy, 12, false, if hover { t.text_strong } else { t.text }, Align::Center | Align::Inside);
}

/// The keycaps of `caps`, right aligned in `area`.
fn paint_caps(caps: &[String], area: R, ox: i32, oy: i32) {
    let t = tokens();
    draw::set_font(theme::fonts::chrome_bold_font(), 12);
    let mut right = area.x + area.w;
    for cap in caps.iter().rev() {
        let width = (draw::width(cap) as i32 + 14).max(24);
        let rect = R { x: right - width, y: area.y + 1, w: width, h: area.h - 2 };
        if rect.x < area.x {
            break;
        }
        fill_round(rect, ox, oy, 5, t.input, Some(t.border));
        text(cap, rect, ox, oy, 12, true, t.text_strong, Align::Center | Align::Inside);
        right = rect.x - 4;
    }
}

fn paint_shortcut(index: usize, rect: R, ox: i32, oy: i32, state: &State) {
    let t = tokens();
    let spec = spec_at(index);
    let table = shortcuts::live();
    let geo = parts(rect);
    let editable = shortcuts::customizable(spec);
    let recording = state.recording == Some(spec.id);
    if editable && (state.hover == Some(Hit::ShortcutRow(index)) || recording) {
        fill_round(R { x: rect.x, y: rect.y + 3, w: rect.w, h: rect.h - 6 }, ox, oy, 7, t.highlight_fill, None);
    }
    text(spec.label, geo.label, ox, oy, 13, false, if editable { t.text } else { t.muted }, Align::Left | Align::Inside | Align::Clip);
    if table.is_overridden(spec.id) {
        // "edited": a small outlined tag at the label's end, text as well as colour.
        draw::set_font(theme::fonts::chrome_font(), 13);
        let end = geo.label.x + (draw::width(spec.label) as i32).min(geo.label.w - 56) + 8;
        let tag = R { x: end, y: rect.y + rect.h / 2 - 9, w: 46, h: 18 };
        fill_round(tag, ox, oy, 9, t.popover, Some(t.accent_border));
        text("edited", tag, ox, oy, 10, false, t.text, Align::Center | Align::Inside);
    }
    if recording {
        let field = R { x: geo.chord.x - geo.reset.w, w: geo.chord.w + geo.reset.w, ..geo.chord };
        fill_round(field, ox, oy, 5, t.input, Some(t.accent_border));
        draw::set_draw_color(colour(t.accent_border));
        draw::set_line_style(draw::LineStyle::Solid, 2);
        draw::draw_rounded_rect(ox + field.x, oy + field.y, field.w, field.h, 5);
        draw::set_line_style(draw::LineStyle::Solid, 0);
        text("Press a shortcut · Escape cancels", field, ox, oy, 12, true, t.text_strong, Align::Center | Align::Inside);
    } else {
        match (spec.target, table.binding(spec)) {
            (Target::Digits, _) => {
                let mut caps = spec.default.map_or_else(Vec::new, |binding| binding.caps(MAC));
                if let Some(last) = caps.last_mut() {
                    *last = "1\u{2013}9".to_owned();
                }
                paint_caps(&caps, geo.chord, ox, oy);
            }
            (_, Some(binding)) => paint_caps(&binding.caps(MAC), geo.chord, ox, oy),
            (_, None) => text("None", geo.chord, ox, oy, 12, false, t.faint, Align::Right | Align::Inside),
        }
    }
    if !editable {
        text("fixed", R { x: geo.reset.x, w: geo.reset.w + 4 + geo.clear.w, ..geo.clear }, ox, oy, 11, false, t.faint, Align::Center | Align::Inside);
        return;
    }
    if table.is_overridden(spec.id) && !recording {
        paint_button(geo.reset, ox, oy, "Reset", state.hover == Some(Hit::ShortcutReset(index)));
    }
    if can_clear(&table, spec) {
        paint_button(geo.clear, ox, oy, "Clear", state.hover == Some(Hit::ShortcutClear(index)));
    }
}

// --- Behaviour ---------------------------------------------------------------

impl Shared {
    pub(super) fn show_page(&self, canvas: &Widget, page: Page) {
        self.stop_recording();
        let mut state = self.state.borrow_mut();
        if state.page != page {
            state.page = page;
            state.scroll = 0;
            state.hover = None;
            if state.message.as_ref().is_some_and(|m| m.scope == Scope::Shortcuts) {
                state.message = None;
            }
        }
        if !matches!(state.focus, Some(Stop::Page(_)) | None) {
            state.focus = Some(Stop::Page(page));
        }
        drop(state);
        canvas.clone().redraw();
    }

    pub(super) fn start_recording(&self, index: usize) {
        let spec = spec_at(index);
        let mut state = self.state.borrow_mut();
        state.recording = Some(spec.id);
        state.note_under = Some(spec.id);
        if state.message.as_ref().is_some_and(|m| m.scope == Scope::Shortcuts) {
            state.message = None;
        }
        shortcuts::set_recording(true);
    }

    pub(super) fn stop_recording(&self) {
        self.state.borrow_mut().recording = None;
        shortcuts::set_recording(false);
    }

    fn note(&self, text: String) {
        self.state.borrow_mut().message = Some(Message { scope: Scope::Shortcuts, applied: false, text });
    }

    /// Ask `run()` for an edit of the row at `index`; the note, if any, goes
    /// under that row.
    pub(super) fn edit_row(&self, index: usize, edit: Edit) {
        self.stop_recording();
        self.state.borrow_mut().note_under = Some(spec_at(index).id);
        self.emit(Event::Shortcut(edit));
    }

    /// A key while the recorder listens. Every key is taken: Escape cancels,
    /// a modifier alone waits for the key, an allowed chord is sent as the row's
    /// new shortcut, and a refused one leaves the reason under the row and keeps
    /// listening.
    pub(super) fn record_key(&self, key: Key, state: Shortcut) {
        let Some(id) = self.state.borrow().recording else { return };
        let modifiers = Shortcut::Ctrl | Shortcut::Shift | Shortcut::Alt | Shortcut::Meta;
        if key == Key::Escape && !state.intersects(modifiers) {
            self.stop_recording();
        } else if [
            Key::ShiftL, Key::ShiftR, Key::ControlL, Key::ControlR, Key::MetaL, Key::MetaR,
            Key::AltL, Key::AltR, Key::CapsLock,
        ]
        .contains(&key)
        {
            return;
        } else {
            match Binding::from_event(key, state) {
                None => self.note(shortcuts::Reason::Unsupported.message(Binding::ctrl_shift(Key::from_char('?')), MAC)),
                Some(binding) => match shortcuts::validate(binding, id, &shortcuts::live()) {
                    Ok(()) => {
                        self.stop_recording();
                        self.state.borrow_mut().message = None;
                        self.emit(Event::Shortcut(Edit::Set(id, binding)));
                    }
                    Err(reason) => self.note(reason.message(binding, MAC)),
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page_state() -> State {
        let mut state = State::new();
        state.page = Page::Shortcuts;
        state
    }

    #[test]
    fn every_registry_row_is_listed_once_under_its_group() {
        let state = page_state();
        let rows = state.rows();
        for (index, spec) in SPECS.iter().enumerate() {
            let at: Vec<usize> = rows.iter().enumerate().filter(|(_, row)| row.item == Item::Shortcut(index)).map(|(at, _)| at).collect();
            assert_eq!(at.len(), 1, "{}", spec.id);
            let heading = rows[..at[0]].iter().rev().find_map(|row| match row.item {
                Item::ShortcutGroup(group) => Some(group),
                _ => None,
            });
            assert_eq!(heading, Some(spec.group), "{}", spec.id);
        }
        for pair in rows.windows(2) {
            assert_eq!(pair[0].top + pair[0].h, pair[1].top);
        }
        // The General page is unchanged by the Shortcuts page.
        assert_eq!(State::new().rows(), super::super::rows(false, None));
    }

    #[test]
    fn a_note_sits_under_the_row_it_is_about() {
        let rows = rows(Some("console.close"), true);
        let close = SPECS.iter().position(|spec| spec.id == "console.close").unwrap();
        let at = rows.iter().position(|row| row.item == Item::Shortcut(close)).unwrap();
        assert_eq!(rows[at + 1].item, Item::Message(Scope::Shortcuts));
        assert_eq!(rows.iter().filter(|row| row.item == Item::Message(Scope::Shortcuts)).count(), 1);
        assert!(!super::rows(Some("console.close"), false).iter().any(|row| row.item == Item::Message(Scope::Shortcuts)));
    }

    #[test]
    fn rows_buttons_and_tabs_are_hit_and_have_keyboard_stops() {
        std::thread::spawn(|| {
            let (w, h) = (PANEL_W, 4000);
            let mut state = page_state();
            let close = SPECS.iter().position(|spec| spec.id == "console.close").unwrap();
            let find = |state: &State, item: Item| {
                state.rows().into_iter().find(|row| row.item == item).map(|row| row_rect(row, w, 0)).unwrap()
            };
            let centre = |r: R| (r.x + r.w / 2, r.y + r.h / 2);
            let row = find(&state, Item::Shortcut(close));
            let geo = parts(row);
            let (x, y) = centre(geo.label);
            assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::ShortcutRow(close)));
            let (x, y) = centre(geo.clear);
            assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::ShortcutClear(close)));
            // No Reset until the row is edited.
            let (x, y) = centre(geo.reset);
            assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::ShortcutRow(close)));
            assert!(!stops(&state).contains(&Stop::ShortcutReset(close)));
            shortcuts::apply(Edit::Set("console.close", Binding::ctrl_shift(Key::from_char('j')))).unwrap();
            assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::ShortcutReset(close)));
            let list = stops(&state);
            for stop in [Stop::Page(Page::General), Stop::Page(Page::Shortcuts), Stop::Shortcut(close), Stop::ShortcutReset(close), Stop::ShortcutClear(close), Stop::ShortcutResetAll] {
                assert!(list.contains(&stop), "{stop:?}");
            }
            // A fixed row is listed but neither clicked nor stopped on.
            let find_row = SPECS.iter().position(|spec| spec.id == "terminal.find").unwrap();
            let (x, y) = centre(parts(find(&state, Item::Shortcut(find_row))).label);
            assert_eq!(hit_test(&state, w, h, x, y), None);
            assert!(!list.iter().any(|stop| matches!(stop, Stop::Shortcut(i) if *i == find_row)));
            // The tabs, on both pages.
            for page in Page::ALL {
                state.page = page;
                for (tab, rect) in tab_rects(w) {
                    let (x, y) = centre(rect);
                    assert_eq!(hit_test(&state, w, h, x, y), Some(Hit::Page(tab)));
                }
            }
            let reset_all = reset_all_rect(find(&page_state(), Item::ShortcutResetAll));
            let (x, y) = centre(reset_all);
            assert_eq!(hit_test(&page_state(), w, h, x, y), Some(Hit::ShortcutResetAll));
        })
        .join()
        .unwrap();
    }

    /// The recorder takes every key: Escape cancels, a modifier alone waits, a
    /// refused chord leaves its reason and keeps listening, an allowed one is
    /// sent once and ends the recording. No key is a command meanwhile.
    #[test]
    fn the_recorder_refuses_with_a_reason_and_sends_an_allowed_chord() {
        std::thread::spawn(|| {
            let (send, receive) = app::channel::<Action>();
            let shared = Shared { state: RefCell::new(page_state()), send, editor: RefCell::new(None) };
            let close = SPECS.iter().position(|spec| spec.id == "console.close").unwrap();
            let ctrl_shift = Shortcut::Ctrl | Shortcut::Shift;
            shared.start_recording(close);
            assert!(shortcuts::recording());
            assert_eq!(shortcuts::resolve(Key::from_char('w'), ctrl_shift, shortcuts::Context::default()), None);
            shared.record_key(Key::ShiftL, Shortcut::Shift);
            shared.record_key(Key::from_char('c'), Shortcut::Ctrl);
            assert!(receive.recv().is_none());
            let note = shared.state.borrow().message.clone().expect("a reason");
            assert!(note.text.contains("control code"), "{}", note.text);
            assert!(shortcuts::recording(), "still listening");
            shared.record_key(Key::from_char('z'), ctrl_shift);
            assert!(shared.state.borrow().message.as_ref().unwrap().text.contains("Zoom console"));
            shared.record_key(Key::from_char('j'), ctrl_shift);
            match receive.recv() {
                Some(Action::Settings(Event::Shortcut(Edit::Set("console.close", binding)))) => {
                    assert_eq!(binding, Binding::ctrl_shift(Key::from_char('j')));
                }
                _ => panic!("expected the new chord"),
            }
            assert!(!shortcuts::recording());
            assert!(shared.state.borrow().message.is_none());
            // Escape only cancels.
            shared.start_recording(close);
            shared.record_key(Key::Escape, Shortcut::None);
            assert!(!shortcuts::recording());
            assert!(receive.recv().is_none());
        })
        .join()
        .unwrap();
    }

    #[test]
    fn nothing_in_a_shortcut_row_overlaps() {
        for width in [PANEL_W - 60, PANEL_W, PANEL_W + 100] {
            let row = R { x: PAD, y: 100, w: width - 2 * PAD, h: SHORTCUT_H };
            let geo = parts(row);
            assert!(geo.label.x + geo.label.w <= geo.chord.x);
            assert!(geo.chord.x + geo.chord.w <= geo.reset.x);
            assert!(geo.reset.x + geo.reset.w <= geo.clear.x);
            assert!(geo.clear.x + geo.clear.w <= row.x + row.w);
            assert!(geo.label.w >= if width >= PANEL_W { 200 } else { 140 }, "{width}");
        }
        let tabs = tab_rects(PANEL_W);
        assert!(tabs[2].1.x + tabs[2].1.w <= close_rect(PANEL_W).x);
        assert!(tabs[0].1.x > 160, "clear of the title");
        assert!(tabs[0].1.y + tabs[0].1.h <= 44, "clear of the subtitle line");
    }
}
