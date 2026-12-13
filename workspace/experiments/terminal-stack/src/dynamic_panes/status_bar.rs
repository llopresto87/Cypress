//! The reference's status bar, also the dock of minimized terminals: branch,
//! the active project's name, one chip per minimized terminal, and the selected
//! console's plant, number and state.
//!
//! It shows only what the workspace already knows: the recorded HEAD branch the
//! inspector read (never a Git run), and the selected console's status. Notices
//! and wrapped status text keep their existing homes in the toolbar and footer
//! rows; nothing is shown here that could hide one.
//!
//! The dock sits between the project name and the console state. Every chip is
//! a minimized terminal whose session keeps running; clicking it restores the
//! terminal to its own place. When the chips do not fit, the rest collapse into
//! a `+N` chip whose menu restores any of them. All of the geometry is pure
//! (`dock_layout`, `geometry`) so the paint pass, the pointer and the tests
//! agree on where everything is.
use super::*;
use super::pane_header::Rect;
use crate::icons::{self, Icon};
use crate::theme::tokens::tokens;
use fltk::widget::Widget;

/// Height of the bar at 1x logical pixels (34 in the 1920 mockups).
pub(super) const STATUS_BAR_HEIGHT: i32 = 34;

const CHOOSE_NOTE: &str = "Open a project from Projects or start a New terminal";

/// A minimized terminal's chip, from the pane's own state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ChipState {
    Running,
    Stopped,
    Exited,
}

impl ChipState {
    pub(super) fn word(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Stopped => "Stopped",
            Self::Exited => "Exited",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Chip {
    pub(super) id: ConsoleId,
    /// The console's composed header title (`01  fix login Project`, `Terminal`).
    pub(super) title: String,
    pub(super) state: ChipState,
    /// Output or attention arrived since the terminal was minimized.
    pub(super) activity: bool,
}

impl Chip {
    /// The tooltip and the accessible text: the full title and the state.
    pub(super) fn tip(&self) -> String {
        let activity = if self.activity { " · New output" } else { "" };
        format!("{} · {}{activity}. Click to restore.", self.title, self.state.word())
    }
}

/// What a click on the dock asks for.
#[derive(Clone, Debug)]
pub(super) enum DockClick {
    Restore(ConsoleId),
    /// Bring every minimized terminal back (the empty card's button, the `+N`
    /// menu).
    RestoreAll,
    /// The chip's menu (right-click, Menu key) at this window position.
    Menu(ConsoleId, i32, i32),
    /// The `+N` chip's menu at this window position.
    Overflow(i32, i32),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct State {
    /// The recorded HEAD branch of the selected plant, if the inspector has read it.
    pub(super) branch: Option<String>,
    /// `<plant> / <NN> · <state>` for the selected console, if one is selected.
    pub(super) console: Option<String>,
    /// The name of the active project of the selected console; a plain terminal
    /// keeps the last one. None before any project was selected.
    pub(super) project: Option<String>,
    /// No console is open: the dock area asks for one (the retired toolbar's
    /// hint to open a project or start a terminal).
    pub(super) choose_console: bool,
    /// The pointer is on a reference in a program that owns the mouse: the
    /// middle says how to open it.
    pub(super) shift_click_hint: bool,
    /// The minimized terminals, in minimize order.
    pub(super) dock: Vec<Chip>,
}

/// `Application / 01 · Connected`, or `Application / 01 fix login · Connected`
/// with the user's own title text.
pub(super) fn console_text(plant: &str, number: Option<u32>, custom: &str, state: &str) -> String {
    let custom = if custom.is_empty() { String::new() } else { format!(" {custom}") };
    match number {
        Some(number) => format!("{plant} / {number:02}{custom} · {state}"),
        None if custom.is_empty() => format!("{plant} · {state}"),
        None => format!("{plant} /{custom} · {state}"),
    }
}

/// A plain terminal has no number and no plant: `Terminal · Connected`, or its
/// own title text in place of the word.
pub(super) fn terminal_text(custom: &str, state: &str) -> String {
    format!("{} · {state}", if custom.is_empty() { "Terminal" } else { custom })
}

/// The console number out of a pane title such as `Console 3` or
/// `... · Console 3`.
pub(super) fn console_number(title: &str) -> Option<u32> {
    let tail = title
        .rsplit("Console ")
        .next()
        .filter(|_| title.contains("Console "))?;
    let digits: String = tail.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

// ---- Pure geometry -------------------------------------------------------

/// Chip height, and the gap between chips.
pub(super) const CHIP_H: i32 = 24;
pub(super) const CHIP_GAP: i32 = 6;
/// The narrowest and the widest a chip is drawn.
pub(super) const CHIP_MIN: i32 = 96;
pub(super) const CHIP_MAX: i32 = 210;
/// Width of the `+N` chip.
pub(super) const OVERFLOW_W: i32 = 46;
const CHIP_PAD: i32 = 8;
const DOT: i32 = 8;
const DOT_GAP: i32 = 6;
const CHIP_ICON: i32 = 14;
const CHIP_FONT: i32 = 12;
/// Left of the chip's text, from the chip's left edge.
const TEXT_OFFSET: i32 = CHIP_PAD + DOT + DOT_GAP + CHIP_ICON + DOT_GAP;
/// What a chip needs besides its text.
const CHIP_CHROME: i32 = TEXT_OFFSET + CHIP_PAD;
/// The least middle room the project name leaves the dock: one chip.
const MIN_DOCK_ROOM: i32 = CHIP_MIN;
/// The narrowest the project name is drawn; narrower and it disappears.
const MIN_PROJECT_W: i32 = 56;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct DockLayout {
    /// The chips that fit, left to right, relative to the bar's left edge.
    pub(super) chips: Vec<Rect>,
    /// The `+N` chip and how many chips it stands for.
    pub(super) overflow: Option<(Rect, usize)>,
}

/// Pure: where the chips go inside `room` (bar-relative x and width, the bar's
/// height), given each chip's measured text width. Chips are as wide as their
/// text up to [`CHIP_MAX`]; when they do not all fit they shrink together down
/// to [`CHIP_MIN`], and past that the rest collapse into a `+N` chip.
pub(super) fn dock_layout(room_x: i32, room_w: i32, bar_h: i32, texts: &[i32]) -> DockLayout {
    let mut layout = DockLayout { chips: Vec::new(), overflow: None };
    if texts.is_empty() || room_w <= 0 {
        return layout;
    }
    let natural: Vec<i32> = texts
        .iter()
        .map(|text| (text + CHIP_CHROME).clamp(CHIP_MIN, CHIP_MAX))
        .collect();
    let span = |widths: &[i32]| widths.iter().sum::<i32>() + CHIP_GAP * (widths.len() as i32 - 1).max(0);
    let n = natural.len();
    let (shown, widths) = if span(&natural) <= room_w {
        (n, natural)
    } else if n as i32 * CHIP_MIN + (n as i32 - 1) * CHIP_GAP <= room_w {
        (n, capped(&natural, room_w))
    } else {
        // `k` chips at the minimum width plus the `+N` chip.
        let k = ((room_w - OVERFLOW_W + CHIP_GAP) / (CHIP_MIN + CHIP_GAP)).clamp(0, n as i32) as usize;
        let room = room_w - OVERFLOW_W - if k > 0 { CHIP_GAP } else { 0 };
        (k, if k > 0 { capped(&natural[..k], room) } else { Vec::new() })
    };
    let y = (bar_h - CHIP_H) / 2;
    let mut x = room_x;
    for width in widths.iter().take(shown) {
        layout.chips.push(Rect { x, y, w: *width, h: CHIP_H });
        x += width + CHIP_GAP;
    }
    if shown < n && room_w >= OVERFLOW_W {
        layout.overflow = Some((Rect { x, y, w: OVERFLOW_W, h: CHIP_H }, n - shown));
    }
    layout
}

/// The widths shrunk to one common cap so that they and their gaps fit `room`.
fn capped(natural: &[i32], room: i32) -> Vec<i32> {
    let total = |cap: i32| natural.iter().map(|w| (*w).min(cap)).sum::<i32>()
        + CHIP_GAP * (natural.len() as i32 - 1).max(0);
    let (mut low, mut high) = (CHIP_MIN, CHIP_MAX);
    while low < high {
        let middle = (low + high + 1) / 2;
        if total(middle) <= room {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    natural.iter().map(|w| (*w).min(low)).collect()
}

/// Where the pieces of the bar go, bar-relative.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Geometry {
    /// The project name's x and width, when it is drawn.
    pub(super) project_x: Option<i32>,
    pub(super) project_w: i32,
    /// The middle's left edge and width: the dock's room.
    pub(super) dock_x: i32,
    pub(super) dock_w: i32,
    /// The right-hand console text's width after the cap.
    pub(super) right_w: i32,
}

/// Pure: the bar's pieces for a bar `w` wide. `left_end` is where the branch
/// ends. The console text is capped at two fifths of the bar so it can never
/// push the dock out; the project name takes what is left, never the room of
/// one chip, and disappears below [`MIN_PROJECT_W`].
pub(super) fn geometry(
    w: i32,
    left_end: i32,
    project_w: i32,
    right_text_w: i32,
    chips: bool,
) -> Geometry {
    let right_w = right_text_w.min(w * 2 / 5);
    let dock_right = w - if right_w > 0 { right_w + 12 } else { 0 } - 12;
    let room = dock_right - left_end - 16 - if chips { MIN_DOCK_ROOM } else { 0 };
    let shown_w = project_w.min(room);
    let keep = project_w > 0 && shown_w >= MIN_PROJECT_W.min(project_w);
    let dock_x = if keep { left_end + shown_w + 16 } else { left_end };
    Geometry {
        project_x: keep.then_some(left_end),
        project_w: if keep { shown_w } else { 0 },
        dock_x,
        dock_w: (dock_right - dock_x).max(0),
        right_w,
    }
}

/// What the pointer is over in the dock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Hit {
    Chip(usize),
    Overflow,
}

pub(super) fn hit(layout: &DockLayout, x: i32, y: i32) -> Option<Hit> {
    if let Some(index) = layout.chips.iter().position(|rect| rect.contains(x, y)) {
        return Some(Hit::Chip(index));
    }
    layout
        .overflow
        .filter(|(rect, _)| rect.contains(x, y))
        .map(|_| Hit::Overflow)
}

/// Makes a title safe as a popup-menu label: FLTK reads `/` as a submenu, `&` as
/// a shortcut mark, `@` and a leading `_` as formatting.
pub(super) fn menu_label(text: &str) -> String {
    let mut out: String = text
        .chars()
        .map(|c| match c {
            '/' => '\u{2215}',
            '&' => '+',
            '@' => '\u{ff20}',
            '\\' => '\u{ff3c}',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    if out.starts_with('_') {
        out.replace_range(..1, "\u{2017}");
    }
    out
}

/// A tooltip string that outlives the bar's repaint: FLTK keeps the pointer
/// while the tip shows. One entry per distinct text, so the set stays small.
fn static_tip(text: &str) -> &'static std::ffi::CStr {
    thread_local! {
        static TIPS: RefCell<HashMap<String, &'static std::ffi::CStr>> = RefCell::new(HashMap::new());
    }
    TIPS.with(|tips| {
        let mut tips = tips.borrow_mut();
        if let Some(tip) = tips.get(text) {
            return *tip;
        }
        if tips.len() > 256 {
            // Bounded: a very long session does not grow it forever. Dropped
            // entries stay leaked; they are a few bytes each.
            tips.clear();
        }
        let clean: String = text.chars().filter(|c| *c != '\0').collect();
        let tip: &'static std::ffi::CStr = Box::leak(
            std::ffi::CString::new(clean).unwrap_or_default().into_boxed_c_str(),
        );
        tips.insert(text.to_owned(), tip);
        tip
    })
}

// ---- The widget ----------------------------------------------------------

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Pointer {
    hover: Option<Hit>,
    pressed: Option<Hit>,
    /// The chip the keyboard is on while the bar has focus.
    focus: Option<usize>,
    project_hover: bool,
}

pub(super) struct StatusBar {
    pub(super) widget: Widget,
    state: Rc<RefCell<Rc<State>>>,
}

fn measure(text: &str, size: i32) -> i32 {
    draw::set_font(theme::fonts::chrome_font(), size);
    draw::measure(text, false).0
}

/// The bar's geometry for `state` at width `w`, measured with the real fonts.
fn layout_for(w: i32, h: i32, state: &State) -> (Geometry, DockLayout) {
    let size = 13;
    let branch = state.branch.as_deref().unwrap_or_default();
    let left_end = 12 + if branch.is_empty() { 0 } else { 20 + measure(branch, size) + 18 };
    let right_text = state.console.as_deref().map_or(0, |text| measure(text, size) + 12);
    let project = state.project.as_deref().map_or(0, |name| measure(name, size) + 2);
    let geometry = geometry(w, left_end, project, right_text, !state.dock.is_empty());
    let texts: Vec<i32> = state
        .dock
        .iter()
        .map(|chip| measure(&chip.title, CHIP_FONT))
        .collect();
    let dock = dock_layout(geometry.dock_x, geometry.dock_w, h, &texts);
    (geometry, dock)
}

impl StatusBar {
    pub(super) fn new(send: app::Sender<Action>) -> Self {
        // Keep a snapshot across toolkit callbacks without cloning every dock
        // chip and label on each pointer event or paint.
        let state = Rc::new(RefCell::new(Rc::new(State::default())));
        let pointer = Rc::new(Cell::new(Pointer::default()));
        let mut widget = Widget::default();
        let (draw_state, draw_pointer) = (state.clone(), pointer.clone());
        widget.draw(move |widget| {
            let snapshot = draw_state.borrow().clone();
            paint(widget, &snapshot, draw_pointer.get());
        });
        let (handle_state, handle_pointer) = (state.clone(), pointer);
        widget.handle(move |widget, event| {
            // X11 sends NoEvent to every widget once per window flush.
            if !handles_event(event, handle_pointer.get()) {
                return false;
            }
            let snapshot = handle_state.borrow().clone();
            handle(widget, event, &snapshot, &handle_pointer, send)
        });
        Self { widget, state }
    }

    pub(super) fn set(&mut self, next: State) {
        if **self.state.borrow() != next {
            *self.state.borrow_mut() = Rc::new(next);
            self.widget.redraw();
        }
    }
}

fn handles_event(event: Event, pointer: Pointer) -> bool {
    match event {
        Event::Push | Event::Enter | Event::Move | Event::Drag | Event::Leave
        | Event::Focus | Event::Unfocus => true,
        Event::Released => pointer.pressed.is_some(),
        Event::KeyDown => pointer.focus.is_some(),
        _ => false,
    }
}

/// Chip rectangles and the project name's rectangle in window coordinates.
fn handle(
    widget: &mut Widget,
    event: Event,
    state: &State,
    pointer: &Rc<Cell<Pointer>>,
    send: app::Sender<Action>,
) -> bool {
    let (x0, y0) = (widget.x(), widget.y());
    let (layout_geometry, dock) = layout_for(widget.w(), widget.h(), state);
    let (ex, ey) = (app::event_x() - x0, app::event_y() - y0);
    let over = hit(&dock, ex, ey).filter(|_| !state.shift_click_hint);
    let chip_menu_at = |index: usize| {
        let rect = dock.chips[index];
        (x0 + rect.x, y0 + rect.y)
    };
    let set_pointer = |widget: &mut Widget, next: Pointer| {
        if pointer.replace(next) != next {
            widget.redraw();
        }
    };
    match event {
        Event::Push if over.is_some() => {
            let mut p = pointer.get();
            if app::event_button() == 3 {
                if let Some(Hit::Chip(index)) = over {
                    if let Some(chip) = state.dock.get(index) {
                        let (x, y) = chip_menu_at(index);
                        send.send(Action::Dock(DockClick::Menu(chip.id, x, y)));
                    }
                }
                return true;
            }
            p.pressed = over;
            set_pointer(widget, p);
            true
        }
        Event::Released => {
            let mut p = pointer.get();
            let pressed = p.pressed.take();
            set_pointer(widget, p);
            match pressed.filter(|pressed| over == Some(*pressed)) {
                Some(Hit::Chip(index)) => {
                    if let Some(chip) = state.dock.get(index) {
                        send.send(Action::Dock(DockClick::Restore(chip.id)));
                    }
                    true
                }
                Some(Hit::Overflow) => {
                    if let Some((rect, _)) = dock.overflow {
                        send.send(Action::Dock(DockClick::Overflow(x0 + rect.x, y0 + rect.y)));
                    }
                    true
                }
                None => pressed.is_some(),
            }
        }
        Event::Enter | Event::Move | Event::Drag => {
            let mut p = pointer.get();
            let product_rect = layout_geometry.project_x.map(|x| Rect {
                x,
                y: 0,
                w: layout_geometry.project_w,
                h: widget.h(),
            });
            let product = product_rect.is_some_and(|rect| rect.contains(ex, ey));
            let changed = p.hover != over || p.project_hover != product;
            p.hover = over;
            p.project_hover = product;
            set_pointer(widget, p);
            if changed {
                match (over, product_rect.filter(|_| product)) {
                    (Some(Hit::Chip(index)), _) => {
                        if let (Some(chip), Some(rect)) = (state.dock.get(index), dock.chips.get(index)) {
                            fltk::misc::Tooltip::enter_area(
                                widget,
                                rect.x,
                                rect.y,
                                rect.w,
                                rect.h,
                                static_tip(&chip.tip()),
                            );
                        }
                    }
                    (Some(Hit::Overflow), _) => {
                        if let Some((rect, count)) = dock.overflow {
                            let tip = format!("{count} more minimized. Click to choose one to restore.");
                            fltk::misc::Tooltip::enter_area(
                                widget,
                                rect.x,
                                rect.y,
                                rect.w,
                                rect.h,
                                static_tip(&tip),
                            );
                        }
                    }
                    (None, Some(rect)) => {
                        if let Some(name) = state.project.as_deref() {
                            fltk::misc::Tooltip::enter_area(
                                widget,
                                rect.x,
                                rect.y,
                                rect.w,
                                rect.h,
                                static_tip(name),
                            );
                        }
                    }
                    (None, None) => fltk::misc::Tooltip::enter_area(widget, 0, 0, 1, 1, c""),
                }
            }
            true
        }
        Event::Leave => {
            let mut p = pointer.get();
            p.hover = None;
            p.pressed = None;
            p.project_hover = false;
            set_pointer(widget, p);
            true
        }
        // The bar takes the keyboard only when there is a chip to act on.
        Event::Focus if !state.dock.is_empty() => {
            let mut p = pointer.get();
            p.focus = Some(p.focus.unwrap_or(0).min(state.dock.len() - 1).min(dock.chips.len().saturating_sub(1)));
            set_pointer(widget, p);
            true
        }
        Event::Unfocus => {
            let mut p = pointer.get();
            p.focus = None;
            set_pointer(widget, p);
            true
        }
        Event::KeyDown => {
            let Some(index) = pointer.get().focus else {
                return false;
            };
            let key = app::event_key();
            let shown = dock.chips.len();
            let mut move_to = |next: usize| {
                let mut p = pointer.get();
                p.focus = Some(next);
                set_pointer(widget, p);
                true
            };
            if key == Key::Enter || key == Key::KPEnter || key == Key::from_char(' ') {
                if let Some(chip) = state.dock.get(index) {
                    send.send(Action::Dock(DockClick::Restore(chip.id)));
                }
                true
            } else if key == Key::Left && index > 0 {
                move_to(index - 1)
            } else if key == Key::Right && index + 1 < shown {
                move_to(index + 1)
            } else if key == Key::Menu
                || (key == Key::F10 && app::is_event_shift())
            {
                if index < shown {
                    if let Some(chip) = state.dock.get(index) {
                        let (x, y) = chip_menu_at(index);
                        send.send(Action::Dock(DockClick::Menu(chip.id, x, y)));
                    }
                }
                true
            } else {
                false
            }
        }
        _ => false,
    }
}

/// The colour of the console's state word (after the last ` · `): the link
/// green while connected, the warning tone while it is starting or waiting and
/// the danger tone once it stopped, exited or failed.
fn state_ink(text: &str, t: &crate::theme::Tokens) -> theme::Rgb {
    match text.rsplit(" · ").next().map(str::to_ascii_lowercase).as_deref() {
        Some("connected") => t.link,
        Some(state)
            if state.starts_with("exited")
                || state.starts_with("stopped")
                || state.starts_with("failed")
                || state.contains("unavailable") =>
        {
            t.danger
        }
        Some(_) => t.warning,
        None => t.link,
    }
}

fn paint_chip(
    x0: i32,
    y0: i32,
    rect: Rect,
    chip: &State,
    index: usize,
    pointer: Pointer,
    t: &crate::theme::Tokens,
) {
    use crate::theme::outlined::{colours, Look};
    let item = &chip.dock[index];
    let hovered = pointer.hover == Some(Hit::Chip(index));
    let pressed = hovered && pointer.pressed == Some(Hit::Chip(index));
    let look = if pressed {
        Look::Pressed
    } else if hovered {
        Look::Hover
    } else {
        Look::Normal
    };
    let paint = colours(t, look);
    let (x, y, w, h) = (x0 + rect.x, y0 + rect.y, rect.w, rect.h);
    draw::set_draw_color(theme::color(paint.fill));
    draw::draw_rounded_rectf(x, y, w, h, 5);
    draw::set_draw_color(theme::color(paint.line));
    draw::draw_rounded_rect(x, y, w, h, 5);
    if pointer.focus == Some(index) && theme::focus_ring_visible() {
        draw::set_draw_color(theme::color(t.accent_bright));
        draw::draw_rounded_rect(x, y, w, h, 5);
        draw::draw_rounded_rect(x + 1, y + 1, w - 2, h - 2, 4);
    }
    // The dot: a filled green dot while it runs, a grey ring when stopped, a
    // filled red dot when it exited or failed.
    let (dx, dy) = (x + CHIP_PAD, y + (h - DOT) / 2);
    match item.state {
        ChipState::Running => {
            draw::set_draw_color(theme::color(t.accent_bright));
            draw::draw_pie(dx, dy, DOT + 1, DOT + 1, 0.0, 360.0);
        }
        ChipState::Stopped => {
            draw::set_draw_color(theme::color(t.muted));
            draw::draw_arc(dx, dy, DOT + 1, DOT + 1, 0.0, 360.0);
        }
        ChipState::Exited => {
            draw::set_draw_color(theme::color(t.danger));
            draw::draw_pie(dx, dy, DOT + 1, DOT + 1, 0.0, 360.0);
        }
    }
    icons::draw_in(
        Icon::Terminal,
        x + CHIP_PAD + DOT + DOT_GAP,
        y,
        CHIP_ICON,
        h,
        CHIP_ICON,
        if hovered { t.text_strong } else { t.muted },
    );
    let text_x = x + TEXT_OFFSET;
    let text_w = (w - TEXT_OFFSET - CHIP_PAD).max(0);
    draw::set_font(theme::fonts::chrome_font(), CHIP_FONT);
    draw::set_draw_color(theme::color(if hovered { t.text_strong } else { t.text }));
    let shown = super::reader::fit_heading(&item.title, text_w, |value| {
        draw::measure(value, false).0
    });
    draw::draw_text2(&shown, text_x, y, text_w, h, Align::Left | Align::Inside | Align::Clip);
    if item.activity {
        // The activity dot, over the chip's top-right corner.
        draw::set_draw_color(theme::color(t.status_bar));
        draw::draw_pie(x + w - 11, y - 2, 11, 11, 0.0, 360.0);
        draw::set_draw_color(theme::color(t.warning));
        draw::draw_pie(x + w - 9, y, 7, 7, 0.0, 360.0);
    }
}

fn paint(widget: &Widget, state: &State, pointer: Pointer) {
    let t = tokens();
    let (x0, y0, w, h) = (widget.x(), widget.y(), widget.w(), widget.h());
    draw::push_clip(x0, y0, w, h);
    draw::set_draw_color(theme::color(t.status_bar));
    draw::draw_rectf(x0, y0, w, h);
    draw::set_draw_color(theme::color(t.accent_border));
    draw::draw_line(x0, y0, x0 + w, y0);
    let size = 13;
    let mut x = x0 + 12;
    let branch = state.branch.as_deref().unwrap_or_default();
    if !branch.is_empty() {
        icons::draw_in(Icon::Branch, x - 4, y0, 22, h, 15, t.link);
        x += 20;
        draw::set_draw_color(theme::color(t.link));
        draw::set_font(theme::fonts::chrome_font(), size);
        draw::draw_text2(branch, x, y0, measure(branch, size) + 2, h, Align::Left);
    }
    let (geometry, dock) = layout_for(w, h, state);
    if let (Some(project_x), Some(name)) = (geometry.project_x, state.project.as_deref()) {
        draw::set_font(theme::fonts::chrome_font(), size);
        draw::set_draw_color(theme::color(if pointer.project_hover { t.text } else { t.muted }));
        let shown = super::reader::fit_heading(name, geometry.project_w, |value| measure(value, size));
        draw::draw_text2(&shown, x0 + project_x, y0, geometry.project_w, h, Align::Left);
    }
    // The middle: a hint while a reference awaits Shift+click, otherwise the
    // dock; with no console and no chip, the note that asks for one.
    let note = if state.shift_click_hint {
        Some(crate::terminal_links::SHIFT_CLICK_HINT)
    } else if state.dock.is_empty() && state.choose_console {
        Some(CHOOSE_NOTE)
    } else {
        None
    };
    if let Some(note) = note {
        draw::set_font(theme::fonts::chrome_font(), size);
        draw::set_draw_color(theme::color(t.muted));
        let width = measure(note, size);
        if width <= geometry.dock_w {
            draw::draw_text2(
                note,
                x0 + geometry.dock_x + (geometry.dock_w - width) / 2,
                y0,
                width + 2,
                h,
                Align::Left,
            );
        }
    } else {
        draw::push_clip(x0 + geometry.dock_x, y0, geometry.dock_w, h);
        for (index, rect) in dock.chips.iter().enumerate() {
            paint_chip(x0, y0, *rect, state, index, pointer, &t);
        }
        if let Some((rect, count)) = dock.overflow {
            use crate::theme::outlined::{colours, Look};
            let hovered = pointer.hover == Some(Hit::Overflow);
            let look = match (hovered, pointer.pressed == Some(Hit::Overflow)) {
                (true, true) => Look::Pressed,
                (true, false) => Look::Hover,
                _ => Look::Normal,
            };
            let paint = colours(&t, look);
            let (x, y) = (x0 + rect.x, y0 + rect.y);
            draw::set_draw_color(theme::color(paint.fill));
            draw::draw_rounded_rectf(x, y, rect.w, rect.h, 5);
            draw::set_draw_color(theme::color(paint.line));
            draw::draw_rounded_rect(x, y, rect.w, rect.h, 5);
            draw::set_font(theme::fonts::chrome_font(), CHIP_FONT);
            draw::set_draw_color(theme::color(paint.ink));
            draw::draw_text2(&format!("+{count}"), x, y, rect.w, rect.h, Align::Center);
            // A hidden chip with new output keeps its dot on the `+N` chip.
            if state.dock[dock.chips.len()..].iter().any(|chip| chip.activity) {
                draw::set_draw_color(theme::color(t.status_bar));
                draw::draw_pie(x + rect.w - 11, y - 2, 11, 11, 0.0, 360.0);
                draw::set_draw_color(theme::color(t.warning));
                draw::draw_pie(x + rect.w - 9, y, 7, 7, 0.0, 360.0);
            }
        }
        draw::pop_clip();
    }
    if let Some(text) = state.console.as_deref() {
        draw::set_draw_color(theme::color(state_ink(text, &t)));
        draw::set_font(theme::fonts::chrome_font(), size);
        let width = geometry.right_w;
        let shown = super::reader::fit_heading(text, width - 12, |value| measure(value, size));
        draw::draw_text2(
            &shown,
            x0 + w - width - 6,
            y0,
            width,
            h,
            Align::Right | Align::Inside,
        );
    }
    draw::pop_clip();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unrelated_events_skip_dock_layout_and_active_interactions_still_reach_it() {
        let mut pointer = Pointer::default();
        for event in [Event::NoEvent, Event::KeyUp, Event::KeyDown, Event::Released] {
            assert!(!handles_event(event, pointer));
        }
        pointer.pressed = Some(Hit::Chip(0));
        pointer.focus = Some(0);
        for event in [Event::Released, Event::Leave, Event::KeyDown, Event::Unfocus] {
            assert!(handles_event(event, pointer));
        }
    }

    #[test]
    fn console_text_matches_the_reference_form() {
        assert_eq!(
            console_text("Application", Some(1), "", "Connected"),
            "Application / 01 · Connected"
        );
        assert_eq!(
            console_text("API service", Some(12), "", "Exited"),
            "API service / 12 · Exited"
        );
        assert_eq!(console_text("Plant", None, "", "Stopped"), "Plant · Stopped");
        assert_eq!(
            console_text("Application", Some(1), "fix login", "Connected"),
            "Application / 01 fix login · Connected"
        );
        assert_eq!(terminal_text("", "Connected"), "Terminal · Connected");
        assert_eq!(terminal_text("build box", "Stopped"), "build box · Stopped");
    }

    #[test]
    fn console_numbers_come_from_the_pane_title() {
        assert_eq!(console_number("Console 3"), Some(3));
        assert_eq!(console_number("alpha · Console 12"), Some(12));
        assert_eq!(console_number("no number here"), None);
        assert_eq!(console_number("Console x"), None);
    }

    fn texts(widths: &[i32]) -> Vec<i32> {
        widths.to_vec()
    }

    #[test]
    fn chips_are_as_wide_as_their_text_within_the_limits_and_keep_minimize_order() {
        let layout = dock_layout(100, 900, 34, &texts(&[10, 80, 900]));
        let widths: Vec<i32> = layout.chips.iter().map(|rect| rect.w).collect();
        assert_eq!(widths, [CHIP_MIN, 80 + CHIP_CHROME, CHIP_MAX]);
        assert!(layout.overflow.is_none());
        assert_eq!(layout.chips[0].x, 100);
        for pair in layout.chips.windows(2) {
            assert_eq!(pair[1].x, pair[0].x + pair[0].w + CHIP_GAP, "in order, evenly spaced");
        }
        assert!(layout.chips.iter().all(|rect| rect.h == CHIP_H && rect.y == (34 - CHIP_H) / 2));
    }

    #[test]
    fn chips_shrink_together_before_anything_overflows() {
        let long = texts(&[300, 300, 300]);
        let room = 3 * 130 + 2 * CHIP_GAP;
        let layout = dock_layout(0, room, 34, &long);
        assert!(layout.overflow.is_none());
        let widths: Vec<i32> = layout.chips.iter().map(|rect| rect.w).collect();
        assert!(widths.iter().all(|w| (CHIP_MIN..=CHIP_MAX).contains(w)));
        assert_eq!(widths[0], widths[1]);
        let end = layout.chips.last().map(|rect| rect.x + rect.w).unwrap();
        assert!(end <= room, "inside the room");
    }

    #[test]
    fn many_chips_collapse_into_a_counted_overflow_chip_that_stays_inside_the_room() {
        for room in [OVERFLOW_W, 150, 285, 500, 900] {
            let layout = dock_layout(40, room, 34, &texts(&[200; 9]));
            let shown = layout.chips.len();
            match layout.overflow {
                Some((rect, count)) => {
                    assert_eq!(shown + count, 9, "room {room}");
                    assert!(rect.x + rect.w <= 40 + room, "overflow inside the room {room}");
                    assert!(layout.chips.iter().all(|c| c.x + c.w < rect.x));
                }
                None => assert_eq!(shown, 9),
            }
            for chip in &layout.chips {
                assert!(chip.x >= 40 && chip.x + chip.w <= 40 + room, "room {room}");
                assert!(chip.w >= CHIP_MIN);
            }
        }
        // Too narrow for even the counted chip: nothing is drawn outside the room.
        let layout = dock_layout(40, OVERFLOW_W - 1, 34, &texts(&[200; 3]));
        assert!(layout.chips.is_empty() && layout.overflow.is_none());
        assert_eq!(dock_layout(0, 500, 34, &[]).chips.len(), 0);
    }

    #[test]
    fn hit_testing_finds_each_chip_and_the_overflow_chip() {
        let layout = dock_layout(0, 400, 34, &texts(&[200; 6]));
        for (index, rect) in layout.chips.iter().enumerate() {
            assert_eq!(hit(&layout, rect.x + 1, rect.y + 1), Some(Hit::Chip(index)));
        }
        let (rect, _) = layout.overflow.expect("overflow");
        assert_eq!(hit(&layout, rect.x + 1, rect.y + 1), Some(Hit::Overflow));
        assert_eq!(hit(&layout, rect.x + 1, 0), None, "above the chips");
        let first = layout.chips[0];
        assert_eq!(hit(&layout, first.x + first.w, first.y + 1), None, "the gap");
    }

    #[test]
    fn the_dock_never_overlaps_the_project_or_the_console_state() {
        for w in [730, 900, 1280, 1920] {
            for (left_end, right) in [(12, 0), (90, 190), (140, 600), (90, 2000)] {
                for chips in [false, true] {
                    let g = geometry(w, left_end, 125, right, chips);
                    if let Some(x) = g.project_x {
                        assert!(x + g.project_w <= g.dock_x, "name before the dock at {w}");
                        assert!(g.project_w <= 125);
                    }
                    assert!(g.dock_x >= left_end);
                    assert!(g.dock_x + g.dock_w <= w - g.right_w, "dock before the state at {w}");
                    assert!(g.right_w <= w * 2 / 5, "the state is capped at {w}");
                    if chips && g.project_x.is_some() {
                        assert!(g.dock_w >= MIN_DOCK_ROOM, "one chip keeps its room at {w}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_project_name_shrinks_then_gives_way_to_the_dock() {
        let roomy = geometry(1280, 90, 125, 190, true);
        assert_eq!((roomy.project_x, roomy.project_w), (Some(90), 125));
        // Tight: the name is cut so one chip of room stays for the dock.
        let tight = geometry(500, 90, 300, 190, true);
        assert_eq!(tight.project_x, Some(90));
        assert!(tight.project_w < 300 && tight.dock_w >= MIN_DOCK_ROOM);
        // Short of room, it vanishes and the dock starts at the branch.
        let gone = geometry(400, 90, 300, 190, true);
        assert_eq!((gone.project_x, gone.dock_x), (None, 90));
        // No name, no gap.
        assert_eq!(geometry(1280, 90, 0, 190, true).dock_x, 90);
        // With no chip the name may take the whole middle.
        assert!(geometry(500, 90, 300, 190, false).project_w > tight.project_w);
    }

    #[test]
    fn popup_labels_cannot_open_submenus_or_formatting() {
        assert_eq!(menu_label("01  a/b & c"), "01  a\u{2215}b + c");
        assert!(!menu_label("@x\\y").contains(['@', '\\']));
        assert!(!menu_label("_x").starts_with('_'));
        assert_eq!(menu_label("a\nb"), "a b");
    }

    #[test]
    fn a_chip_tooltip_names_the_title_the_state_and_new_output() {
        let chip = |activity| Chip {
            id: crate::pane_layout::Layout::default().open_first().unwrap(),
            title: "01  fix login Alpha".into(),
            state: ChipState::Exited,
            activity,
        };
        assert_eq!(chip(false).tip(), "01  fix login Alpha · Exited. Click to restore.");
        assert!(chip(true).tip().contains("New output"));
    }
}
