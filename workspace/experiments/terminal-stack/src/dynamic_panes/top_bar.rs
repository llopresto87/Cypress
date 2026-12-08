//! The reference's top bar: logo, Workspace and Projects tabs, a search field,
//! the plants and consoles counter and three icon buttons.
//!
//! One custom-drawn widget with its own hit testing, so it never takes keyboard
//! focus (a click on the bar must not route keystrokes anywhere, and must not
//! disturb a launch in progress). It draws from the interface tokens at draw
//! time, so a theme change needs only a redraw. It performs no action itself:
//! a click calls the link installed by `run()`, which forwards to the existing
//! controls and their focus and ownership gates.
//!
//! Window minimise, maximise and close stay with the operating system.
use super::menu_popup;
use super::*;
use crate::icons::{self, Icon};
use crate::theme::tokens::tokens;
use fltk::{enums::Color, widget::Widget};

/// Height of the bar at 1x logical pixels. The mockups use 58 at 1920 wide.
pub(super) const TOP_BAR_HEIGHT: i32 = 58;

const PAD: i32 = 12;
const GAP: i32 = 6;
const BUTTON: i32 = 34;
const TAB_HEIGHT: i32 = 36;
const ICON: i32 = 18;
const SEARCH_MAX: i32 = 433;
const SEARCH_HEIGHT: i32 = 32;
/// Below this width the search hint text is hidden.
const HINT_BREAKPOINT: i32 = 1100;
/// Below this width the search field collapses to an icon.
const SEARCH_ICON_BREAKPOINT: i32 = 900;
/// Below this width the wordmark and the counter text are dropped.
const COMPACT_BREAKPOINT: i32 = 1000;
const MARK_WIDTH: i32 = 28;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Workspace,
    Projects,
    /// The Bookmarks panel: plain terminals reopened in folders without a plant.
    /// It is the first element to go as the bar narrows (the overflow menu
    /// keeps the way in).
    Bookmarks,
    Search,
    Theme,
    LeftSidebar,
    RightInspector,
    Settings,
    /// New console in the project of the selected console, or the Projects
    /// launcher when there is none.
    NewConsole,
    /// New plain terminal: the user's shell in the home folder, in no project.
    NewTerminal,
    /// The overflow menu: Next console, Arrange panes, Terminal references.
    More,
}

impl Item {
    /// Static text: FLTK keeps the pointer it is given for a tooltip.
    pub(super) fn tooltip(self, mac: bool) -> &'static std::ffi::CStr {
        match (self, mac) {
            (Item::Workspace, _) => c"Workspace: return to the consoles",
            (Item::Projects, _) => c"Projects: open a project in a new console",
            (Item::Bookmarks, false) => {
                c"Bookmarks: reopen a plain terminal in a folder (Ctrl+Shift+B)"
            }
            (Item::Bookmarks, true) => {
                c"Bookmarks: reopen a plain terminal in a folder (Cmd+Shift+B)"
            }
            (Item::Search, false) => c"Search in active plant (Ctrl+Shift+K)",
            (Item::Search, true) => c"Search in active plant (Cmd+Shift+K)",
            (Item::Theme, _) => match theme::Theme::current().next() {
                theme::Theme::Dark => c"Switch to the Dark interface",
                theme::Theme::Light => c"Switch to the Light interface",
                theme::Theme::HighContrast => c"Switch to the High contrast interface",
            },
            (Item::Settings, false) => c"Settings: theme, palette, text size, scrollback (Ctrl+Shift+S)",
            (Item::Settings, true) => c"Settings: theme, palette, text size, scrollback (Cmd+Shift+S)",
            (Item::LeftSidebar, _) => {
                c"Show or hide the plant navigation (Ctrl+Shift+F9)"
            }
            (Item::RightInspector, _) => c"Show or hide the document inspector",
            (Item::NewConsole, _) => {
                c"New console in this project, or Projects when none is selected (Ctrl+Shift+N)"
            }
            (Item::NewTerminal, _) => {
                c"New terminal in your home folder, in no project (Ctrl+Shift+T)"
            }
            (Item::More, _) => c"More: next console, arrange panes, terminal references",
        }
    }
}

/// The search shortcut hint. Plain Ctrl+K stays with the terminal (readline).
pub(super) fn search_shortcut_label(mac: bool) -> &'static str {
    if mac {
        "Cmd+Shift+K"
    } else {
        "Ctrl+Shift+K"
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct State {
    pub(super) plants: usize,
    pub(super) consoles: usize,
    /// The Projects tab is the active one (the launch form is open).
    pub(super) projects_open: bool,
    /// The Bookmarks panel is open.
    pub(super) bookmarks_open: bool,
    pub(super) left_open: bool,
    pub(super) right_open: bool,
    pub(super) dark: bool,
    pub(super) search_enabled: bool,
    pub(super) right_enabled: bool,
    pub(super) left_enabled: bool,
    pub(super) theme_enabled: bool,
    /// Plain terminals can be opened (a registered-mode workspace).
    pub(super) terminal_enabled: bool,
    /// The Settings panel is open.
    pub(super) settings_open: bool,
    pub(super) settings_enabled: bool,
    /// At least one entry of the overflow menu can act now.
    pub(super) more_enabled: bool,
    /// Consoles with output waiting; a badge on the overflow button when above 0.
    pub(super) attention: usize,
    hover: Option<Item>,
    pressed: Option<Item>,
}

/// The text of the counter, with singular forms.
pub(super) fn counter_text(plants: usize, consoles: usize) -> String {
    let plant = if plants == 1 { "plant" } else { "plants" };
    let console = if consoles == 1 { "console" } else { "consoles" };
    format!("{plants} {plant} · {consoles} {console}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Rect {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) w: i32,
    pub(super) h: i32,
}

impl Rect {
    fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Layout {
    pub(super) items: Vec<(Item, Rect)>,
    pub(super) mark: Option<Rect>,
    pub(super) wordmark: Option<Rect>,
    pub(super) divider_left: Option<i32>,
    pub(super) divider_right: Option<i32>,
    pub(super) counter: Option<Rect>,
    pub(super) search_hint: bool,
}

impl Layout {
    pub(super) fn rect(&self, item: Item) -> Option<Rect> {
        self.items
            .iter()
            .find(|(candidate, _)| *candidate == item)
            .map(|(_, rect)| *rect)
    }

    fn hit(&self, x: i32, y: i32) -> Option<Item> {
        self.items
            .iter()
            .find(|(_, rect)| rect.contains(x, y))
            .map(|(item, _)| *item)
    }
}

/// Text widths the layout needs. Real drawing measures with the chrome font;
/// tests use a fixed width per character.
pub(super) struct Measure<'a> {
    pub(super) text: &'a dyn Fn(&str, i32, bool) -> i32,
}

/// Pure layout for a bar `width` wide. Nothing overlaps at any width from the
/// window minimum up; elements are dropped in a fixed order as space runs out:
/// search hint, wordmark and counter text, then the search field collapses to an
/// icon.
pub(super) fn layout(width: i32, counter: &str, measure: &Measure) -> Layout {
    let height = TOP_BAR_HEIGHT;
    let mut out = Layout::default();
    let compact = width < COMPACT_BREAKPOINT;
    let mut x = PAD;
    // Logo mark, then the wordmark when there is room for it.
    out.mark = Some(Rect {
        x,
        y: (height - MARK_WIDTH) / 2,
        w: MARK_WIDTH,
        h: MARK_WIDTH,
    });
    x += MARK_WIDTH + 10;
    if !compact {
        let word = (measure.text)("CYPRESS", 19, true) + 6 * 3;
        out.wordmark = Some(Rect {
            x,
            y: 0,
            w: word,
            h: height,
        });
        x += word + 14;
    }
    out.divider_left = Some(x);
    x += 1 + 12;
    // Tabs.
    let tab_y = (height - TAB_HEIGHT) / 2;
    let workspace_w = (measure.text)("Workspace", 15, true) + 28;
    out.items.push((
        Item::Workspace,
        Rect {
            x,
            y: tab_y,
            w: workspace_w,
            h: TAB_HEIGHT,
        },
    ));
    x += workspace_w + GAP;
    let projects_w = 14 + ICON + 6 + (measure.text)("Projects", 15, false) + 8 + 12 + 12;
    out.items.push((
        Item::Projects,
        Rect {
            x,
            y: tab_y,
            w: projects_w,
            h: TAB_HEIGHT,
        },
    ));
    x += projects_w;
    let left_end = x;

    // Right cluster, from the right edge inwards.
    let mut right = width - PAD;
    let mut buttons = [
        Item::RightInspector,
        Item::LeftSidebar,
        Item::Theme,
        Item::Settings,
        Item::More,
        Item::NewTerminal,
        Item::NewConsole,
    ];
    // Reading order on screen: new console, new terminal, more, settings,
    // theme, left, right. The two creation buttons are icons only at every
    // width and sit inside the right cluster, which the counter and the search
    // field are placed around, so the pair can never overlap either.
    let mut placed = Vec::new();
    for item in buttons.iter_mut() {
        right -= BUTTON;
        placed.push((
            *item,
            Rect {
                x: right,
                y: (height - BUTTON) / 2,
                w: BUTTON,
                h: BUTTON,
            },
        ));
        right -= GAP;
    }
    placed.reverse();
    out.items.extend(placed);
    out.divider_right = Some(right + GAP / 2);
    let mut right_edge = right;
    if !compact {
        let text = (measure.text)(counter, 13, false);
        let counter_w = 12 + 8 + text;
        right_edge -= 10;
        out.counter = Some(Rect {
            x: right_edge - counter_w,
            y: 0,
            w: counter_w,
            h: height,
        });
        right_edge -= counter_w + 12;
    }
    // The Bookmarks pill sits right of Projects and is dropped first: only when
    // the search field would still keep an icon's room after it. Below that the
    // overflow menu is the way in.
    // It is judged as if the wordmark and the counter were showing, so it does
    // not come back below the width where they appear and go again above it.
    let mut left_end = left_end;
    let bookmarks_w = 8 + ICON + 6 + (measure.text)("Bookmarks", 15, false) + 14;
    let hidden_chrome = if compact {
        (measure.text)("CYPRESS", 19, true) + 6 * 3 + 14
            + (12 + 8 + (measure.text)(counter, 13, false))
            + 10
            + 12
    } else {
        0
    };
    if (right_edge - hidden_chrome - 16) - (left_end + GAP + bookmarks_w + 16) >= BUTTON {
        out.items.push((
            Item::Bookmarks,
            Rect {
                x: left_end + GAP,
                y: tab_y,
                w: bookmarks_w,
                h: TAB_HEIGHT,
            },
        ));
        left_end += GAP + bookmarks_w;
    }
    // Search sits between the tabs and the right cluster. Prefer the window
    // centre; clamp so it never touches either neighbour.
    let free_left = left_end + 16;
    let free_right = right_edge - 16;
    let available = (free_right - free_left).max(0);
    let collapsed = width < SEARCH_ICON_BREAKPOINT || available < 180;
    let search_w = if collapsed {
        BUTTON.min(available.max(BUTTON))
    } else {
        available.min(SEARCH_MAX)
    };
    if available >= BUTTON {
        let centred = width / 2 - search_w / 2;
        let sx = centred.clamp(free_left, (free_right - search_w).max(free_left));
        out.items.push((
            Item::Search,
            Rect {
                x: sx,
                y: (height - SEARCH_HEIGHT) / 2,
                w: search_w,
                h: SEARCH_HEIGHT,
            },
        ));
        out.search_hint = !collapsed && width >= HINT_BREAKPOINT && search_w >= 300;
    }
    out
}

pub(super) struct Links {
    /// Called with the item a click completed on. Installed by `run()`.
    pub(super) activate: Box<dyn FnMut(Item)>,
}

pub(super) struct TopBar {
    pub(super) widget: Widget,
    pub(super) state: Rc<RefCell<State>>,
    pub(super) links: Rc<RefCell<Links>>,
}

fn mac() -> bool {
    cfg!(target_os = "macos")
}

fn chrome_measure(text: &str, size: i32, bold: bool) -> i32 {
    draw::set_font(
        if bold {
            theme::fonts::chrome_bold_font()
        } else {
            theme::fonts::chrome_font()
        },
        size,
    );
    draw::measure(text, false).0
}

fn colour(rgb: theme::Rgb) -> Color {
    theme::color(rgb)
}

impl TopBar {
    /// Create the bar in the current group. `activate` is replaced by `run()`
    /// once the controls it forwards to exist.
    pub(super) fn new(search_enabled: bool) -> Self {
        let state = Rc::new(RefCell::new(State {
            dark: theme::Theme::current() == theme::Theme::Dark,
            search_enabled,
            ..State::default()
        }));
        let links = Rc::new(RefCell::new(Links {
            activate: Box::new(|_| {}),
        }));
        let mut widget = Widget::default();
        let draw_state = state.clone();
        widget.draw(move |widget| {
            let state = draw_state.borrow().clone();
            paint(widget, &state);
        });
        let handle_state = state.clone();
        let handle_links = links.clone();
        let mut cursor_widget = widget.clone();
        widget.handle(move |widget, event| {
            handle_event(
                widget,
                &mut cursor_widget,
                &handle_state,
                &handle_links,
                event,
            )
        });
        Self {
            widget,
            state,
            links,
        }
    }

    /// The Projects tab's rectangle in window coordinates, where the launcher
    /// anchors its left edge. `None` only if the bar is too narrow to show it.
    pub(super) fn projects_rect(&self) -> Option<Rect> {
        let layout = current_layout(self.widget.w(), &self.state.borrow());
        layout.rect(Item::Projects).map(|rect| Rect {
            x: self.widget.x() + rect.x,
            y: self.widget.y() + rect.y,
            w: rect.w,
            h: rect.h,
        })
    }

    /// Where the Bookmarks panel anchors its left edge: its pill when the bar
    /// shows one, else the Projects tab (the panels sit in the same place).
    pub(super) fn bookmarks_rect(&self) -> Option<Rect> {
        let layout = current_layout(self.widget.w(), &self.state.borrow());
        layout
            .rect(Item::Bookmarks)
            .or_else(|| layout.rect(Item::Projects))
            .map(|rect| Rect {
                x: self.widget.x() + rect.x,
                y: self.widget.y() + rect.y,
                w: rect.w,
                h: rect.h,
            })
    }

    pub(super) fn set(&mut self, update: impl FnOnce(&mut State)) {
        let before = self.state.borrow().clone();
        update(&mut self.state.borrow_mut());
        if *self.state.borrow() != before {
            self.widget.redraw();
        }
    }
}

fn current_layout(width: i32, state: &State) -> Layout {
    let counter = counter_text(state.plants, state.consoles);
    layout(
        width,
        &counter,
        &Measure {
            text: &chrome_measure,
        },
    )
}

fn handle_event(
    widget: &mut Widget,
    _cursor: &mut Widget,
    state: &Rc<RefCell<State>>,
    links: &Rc<RefCell<Links>>,
    event: Event,
) -> bool {
    let at = |widget: &Widget| (app::event_x() - widget.x(), app::event_y() - widget.y());
    let item_at = |widget: &Widget, state: &State| {
        let (x, y) = at(widget);
        current_layout(widget.w(), state)
            .hit(x, y)
            .filter(|item| enabled(*item, state))
    };
    match event {
        Event::Enter | Event::Move | Event::Drag => {
            // FLTK can deliver another event while `redraw` or the tooltip run, so
            // the state borrow ends before either is called.
            let next = item_at(widget, &state.borrow());
            let layout_rect =
                next.and_then(|item| current_layout(widget.w(), &state.borrow()).rect(item));
            let changed = {
                let mut state = state.borrow_mut();
                let changed = state.hover != next;
                if changed {
                    state.hover = next;
                }
                changed
            };
            if changed {
                widget.redraw();
                if let (Some(item), Some(rect)) = (next, layout_rect) {
                    fltk::misc::Tooltip::enter_area(
                        widget,
                        rect.x,
                        rect.y,
                        rect.w,
                        rect.h,
                        item.tooltip(mac()),
                    );
                }
            }
            true
        }
        Event::Leave => {
            let redraw = {
                let mut state = state.borrow_mut();
                state.hover.take().is_some() || state.pressed.take().is_some()
            };
            if redraw {
                widget.redraw();
            }
            true
        }
        // Consume the press so the click does not fall through, but never take
        // keyboard focus (`Event::Focus` is left unhandled).
        Event::Push => {
            let next = item_at(widget, &state.borrow());
            state.borrow_mut().pressed = next;
            widget.redraw();
            true
        }
        Event::Released => {
            let released = item_at(widget, &state.borrow());
            widget.redraw();
            finish_click(state, links, released);
            true
        }
        _ => false,
    }
}

/// A click activates an item only when the button is released on the item it
/// was pressed on. Releasing elsewhere, or after the pointer left the bar,
/// activates nothing.
fn finish_click(state: &Rc<RefCell<State>>, links: &Rc<RefCell<Links>>, released: Option<Item>) {
    let pressed = state.borrow_mut().pressed.take();
    if let (Some(pressed), Some(released)) = (pressed, released) {
        if pressed == released {
            (links.borrow_mut().activate)(pressed);
        }
    }
}

fn enabled(item: Item, state: &State) -> bool {
    match item {
        Item::Search => state.search_enabled,
        Item::RightInspector => state.right_enabled,
        Item::LeftSidebar => state.left_enabled,
        Item::Theme => state.theme_enabled,
        Item::Settings => state.settings_enabled,
        Item::More => state.more_enabled,
        Item::NewTerminal => state.terminal_enabled,
        _ => true,
    }
}

fn paint(widget: &Widget, state: &State) {
    let t = tokens();
    let (x0, y0, w, h) = (widget.x(), widget.y(), widget.w(), widget.h());
    let layout = current_layout(w, state);
    draw::push_clip(x0, y0, w, h);
    draw::set_draw_color(colour(t.header));
    draw::draw_rectf(x0, y0, w, h);
    draw::set_draw_color(colour(t.border));
    draw::draw_line(x0, y0 + h - 1, x0 + w, y0 + h - 1);

    // Logo mark: the reference's tree glyph, 2 px strokes.
    if let Some(mark) = layout.mark {
        draw::set_draw_color(colour(t.link));
        draw::set_line_style(draw::LineStyle::Solid, 2);
        let px = |dx: i32| x0 + mark.x + dx * mark.w / 28;
        let py = |dy: i32| y0 + mark.y + dy * mark.h / 28;
        // M0 25 L13 0 L26 25 / M5 18 H21 / M13 0 V30 (the reference's path,
        // translated to the mark's own box).
        draw::draw_line(px(1), py(25), px(14), py(0));
        draw::draw_line(px(14), py(0), px(27), py(25));
        draw::draw_line(px(6), py(18), px(22), py(18));
        draw::draw_line(px(14), py(0), px(14), py(28));
        draw::set_line_style(draw::LineStyle::Solid, 0);
    }
    if let Some(word) = layout.wordmark {
        draw::set_draw_color(colour(t.text_strong));
        draw::set_font(theme::fonts::chrome_bold_font(), 19);
        let mut cx = x0 + word.x;
        for glyph in "CYPRESS".chars() {
            let s = glyph.to_string();
            draw::draw_text2(&s, cx, y0, draw::measure(&s, false).0 + 4, h, Align::Left);
            cx += draw::measure(&s, false).0 + 3;
        }
    }
    for divider in [layout.divider_left, layout.divider_right]
        .into_iter()
        .flatten()
    {
        draw::set_draw_color(colour(t.border));
        draw::draw_line(x0 + divider, y0 + 16, x0 + divider, y0 + h - 16);
    }

    for (item, rect) in &layout.items {
        let Rect {
            x: rx,
            y: ry,
            w: rw,
            h: rh,
        } = *rect;
        let (rx, ry) = (x0 + rx, y0 + ry);
        let active = match item {
            Item::Workspace => !state.projects_open,
            Item::Projects => state.projects_open,
            Item::Bookmarks => state.bookmarks_open,
            Item::LeftSidebar => state.left_open,
            Item::RightInspector => state.right_open,
            Item::Settings => state.settings_open,
            _ => false,
        };
        let live = enabled(*item, state);
        let hovered = live && state.hover == Some(*item);
        let pressed = live && state.pressed == Some(*item);
        match item {
            Item::Search => {
                draw::set_draw_color(colour(t.input));
                draw::draw_rounded_rectf(rx, ry, rw, rh, 6);
                draw::set_draw_color(colour(if hovered { t.border_input } else { t.border }));
                draw::draw_rounded_rect(rx, ry, rw, rh, 6);
                let muted = colour(if live { t.muted } else { t.faint });
                let collapsed = rw < 120;
                icons::draw_in(
                    Icon::Search,
                    rx + if collapsed { 0 } else { 6 },
                    ry,
                    if collapsed { rw } else { 28 },
                    rh,
                    ICON,
                    rgb_of(muted),
                );
                if !collapsed {
                    draw::set_draw_color(muted);
                    draw::set_font(theme::fonts::chrome_font(), 14);
                    draw::draw_text2(
                        "Search in active plant",
                        rx + 36,
                        ry,
                        rw - 36 - 100,
                        rh,
                        Align::Left | Align::Inside,
                    );
                    if layout.search_hint {
                        draw::set_draw_color(colour(t.faint));
                        draw::set_font(theme::fonts::chrome_font(), 12);
                        draw::draw_text2(
                            search_shortcut_label(mac()),
                            rx,
                            ry,
                            rw - 12,
                            rh,
                            Align::Right | Align::Inside,
                        );
                    }
                }
            }
            Item::Bookmarks => {
                if active {
                    draw::set_draw_color(colour(t.accent_fill));
                    draw::draw_rounded_rectf(rx, ry, rw, rh, 5);
                } else if hovered || pressed {
                    draw::set_draw_color(colour(if pressed { t.pressed_fill } else { t.hover_fill }));
                    draw::draw_rounded_rectf(rx, ry, rw, rh, 5);
                }
                let ink = colour(if active { t.link } else { t.text });
                icons::draw_in(
                    Icon::Bookmark,
                    rx + 8,
                    ry,
                    ICON + 6,
                    rh,
                    ICON,
                    rgb_of(colour(if active { t.link } else { t.muted })),
                );
                draw::set_draw_color(ink);
                draw::set_font(theme::fonts::chrome_font(), 15);
                draw::draw_text2(
                    "Bookmarks",
                    rx + 8 + ICON + 6,
                    ry,
                    rw,
                    rh,
                    Align::Left | Align::Inside,
                );
            }
            Item::Workspace | Item::Projects => {
                if active {
                    draw::set_draw_color(colour(t.accent_fill));
                    draw::draw_rounded_rectf(rx, ry, rw, rh, 5);
                } else if hovered || pressed {
                    draw::set_draw_color(colour(if pressed { t.pressed_fill } else { t.hover_fill }));
                    draw::draw_rounded_rectf(rx, ry, rw, rh, 5);
                }
                let ink = colour(if active { t.link } else { t.text });
                draw::set_draw_color(ink);
                let bold = matches!(item, Item::Workspace) && active;
                draw::set_font(
                    if bold {
                        theme::fonts::chrome_bold_font()
                    } else {
                        theme::fonts::chrome_font()
                    },
                    15,
                );
                if matches!(item, Item::Workspace) {
                    draw::draw_text2("Workspace", rx, ry, rw, rh, Align::Center);
                } else {
                    icons::draw_in(
                        Icon::Folder,
                        rx + 8,
                        ry,
                        ICON + 6,
                        rh,
                        ICON,
                        rgb_of(colour(if active { t.link } else { t.muted })),
                    );
                    draw::draw_text2(
                        "Projects",
                        rx + 14 + ICON + 6,
                        ry,
                        rw,
                        rh,
                        Align::Left | Align::Inside,
                    );
                    icons::draw_in(
                        Icon::ChevronDown,
                        rx + rw - 12 - 12,
                        ry,
                        14,
                        rh,
                        14,
                        rgb_of(colour(if active { t.link } else { t.muted })),
                    );
                }
            }
            Item::Theme
            | Item::LeftSidebar
            | Item::RightInspector
            | Item::Settings
            | Item::NewConsole
            | Item::NewTerminal
            | Item::More => {
                if active {
                    draw::set_draw_color(colour(t.accent_fill));
                    draw::draw_rounded_rectf(rx, ry, rw, rh, 5);
                    draw::set_draw_color(colour(t.accent_border));
                    draw::draw_rounded_rect(rx, ry, rw, rh, 5);
                } else if hovered || pressed {
                    draw::set_draw_color(colour(if pressed { t.pressed_fill } else { t.hover_fill }));
                    draw::draw_rounded_rectf(rx, ry, rw, rh, 5);
                }
                let icon = match item {
                    Item::Theme => Icon::Sun,
                    Item::Settings => Icon::Gear,
                    Item::NewConsole => Icon::Plus,
                    Item::NewTerminal => Icon::Terminal,
                    Item::More => Icon::More,
                    Item::LeftSidebar => {
                        if state.left_open {
                            Icon::SidebarLeftCollapse
                        } else {
                            Icon::SidebarLeftExpand
                        }
                    }
                    _ => Icon::SidebarRight,
                };
                let ink = if !live {
                    t.faint
                } else if active {
                    t.link
                } else {
                    t.muted
                };
                icons::draw_in(icon, rx, ry, rw, rh, ICON, ink);
                // A badge when consoles have output waiting, so the overflow
                // button says so (a filled dot, not colour alone: it is a shape
                // the button otherwise lacks).
                if matches!(item, Item::More) && state.attention > 0 {
                    draw::set_draw_color(colour(t.warning));
                    draw::draw_pie(rx + rw - 12, ry + 4, 9, 9, 0.0, 360.0);
                    draw::set_draw_color(colour(t.header));
                    draw::set_line_style(draw::LineStyle::Solid, 1);
                    draw::draw_arc(rx + rw - 12, ry + 4, 9, 9, 0.0, 360.0);
                    draw::set_line_style(draw::LineStyle::Solid, 0);
                }
            }
        }
    }
    if let Some(counter) = layout.counter {
        let dot_x = x0 + counter.x + 4;
        draw::set_draw_color(colour(t.accent_bright));
        draw::draw_pie(dot_x, y0 + h / 2 - 4, 8, 8, 0.0, 360.0);
        draw::set_draw_color(colour(t.muted));
        draw::set_font(theme::fonts::chrome_font(), 13);
        draw::draw_text2(
            &counter_text(state.plants, state.consoles),
            x0 + counter.x + 12 + 8,
            y0,
            counter.w - 20,
            h,
            Align::Left | Align::Inside,
        );
    }
    draw::pop_clip();
}

fn rgb_of(color: Color) -> theme::Rgb {
    color.to_rgb()
}

/// What the overflow menu can do right now. These are the commands the retired
/// toolbar row carried that the reference gives no button of its own; each keeps
/// its keyboard shortcut and its gates, because the menu queues the same commands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct MoreAvailability {
    /// "New terminal" can act (a registered-mode workspace). "New console" is
    /// always listed and always enabled: with no project it opens Projects.
    pub(super) new_terminal: bool,
    pub(super) next_console: bool,
    /// How many other consoles have output waiting for the user (the count the
    /// retired "Next · N" button showed).
    pub(super) attention: usize,
    /// `None` when the workspace has no arrangement feature.
    pub(super) arrange: Option<bool>,
    /// `None` when the workspace has no reader to open references in.
    pub(super) references: Option<bool>,
}

impl MoreAvailability {
    /// Whether any entry can act, for the button's enabled state. New console
    /// is always available, so the menu is.
    pub(super) fn any(self) -> bool {
        self.new_console()
            || self.new_terminal
            || self.next_console
            || self.attention > 0
            || self.arrange == Some(true)
            || self.references == Some(true)
    }

    /// The "New console" entry is always enabled: it opens the Projects
    /// launcher when no project is selected.
    fn new_console(self) -> bool {
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MoreChoice {
    NewConsole,
    NewTerminal,
    /// Open the Bookmarks panel (Ctrl+Shift+B).
    Bookmarks,
    NextConsole,
    /// Jump to the next console with output waiting (Ctrl+Shift+F5).
    NextAttention,
    ArrangePanes,
    TerminalReferences,
}

thread_local! {
    /// FLTK keeps menu labels by pointer, so each distinct label is leaked once:
    /// at most 101 of them (the counts 0 to 99 and "99+").
    static ATTENTION_LABELS: RefCell<std::collections::HashMap<usize, &'static str>> =
        RefCell::new(std::collections::HashMap::new());
}

/// The attention entry's label: the count the retired "Next · N" button showed.
fn attention_label(pending: usize) -> &'static str {
    let key = pending.min(100);
    ATTENTION_LABELS.with(|labels| {
        *labels.borrow_mut().entry(key).or_insert_with(|| {
            let text = match key {
                0 => "Next console needing attention  \u{b7}  Ctrl+Shift+F5".to_owned(),
                1..=99 => {
                    format!("Next console needing attention ({key})  \u{b7}  Ctrl+Shift+F5")
                }
                _ => "Next console needing attention (99+)  \u{b7}  Ctrl+Shift+F5".to_owned(),
            };
            Box::leak(text.into_boxed_str())
        })
    })
}

/// Pure: the entries in menu order, with their enabled state.
pub(super) fn more_entries(
    availability: MoreAvailability,
) -> Vec<(MoreChoice, &'static str, bool)> {
    let mut entries = vec![
        (
            MoreChoice::NewConsole,
            "New console  \u{b7}  Ctrl+Shift+N",
            true,
        ),
        (
            MoreChoice::NewTerminal,
            "New terminal  \u{b7}  Ctrl+Shift+T",
            availability.new_terminal,
        ),
        (
            MoreChoice::Bookmarks,
            "Bookmarks  \u{b7}  Ctrl+Shift+B",
            availability.new_terminal,
        ),
        (
            MoreChoice::NextConsole,
            "Next console  \u{b7}  Ctrl+Shift+Page Down",
            availability.next_console,
        ),
        (
            MoreChoice::NextAttention,
            attention_label(availability.attention),
            availability.attention > 0,
        ),
    ];
    if let Some(enabled) = availability.arrange {
        entries.push((
            MoreChoice::ArrangePanes,
            "Arrange panes  \u{b7}  Ctrl+Shift+F6",
            enabled,
        ));
    }
    if let Some(enabled) = availability.references {
        entries.push((
            MoreChoice::TerminalReferences,
            "Terminal references  \u{b7}  Ctrl+Shift+F8",
            enabled,
        ));
    }
    entries
}

/// Shows the menu and returns the chosen entry. Blocks in FLTK's popup loop, so
/// it runs from the main loop and never from inside an event handler.
pub(super) fn choose_more(
    availability: MoreAvailability,
    x: i32,
    y: i32,
) -> Option<MoreChoice> {
    let entries = more_entries(availability);
    let items: Vec<menu_popup::Entry> = entries
        .iter()
        .map(|(_, label, enabled)| {
            // The hint after the separator dot is a right-aligned column.
            match label.split_once("  \u{b7}  ") {
                Some((text, hint)) => {
                    let mut entry = menu_popup::Entry::new(text, *enabled);
                    entry.hint = Some(hint);
                    entry
                }
                None => menu_popup::Entry::new(label, *enabled),
            }
        })
        .collect();
    let right = app::first_window().map(|window| window.w());
    let picked = menu_popup::popup(&items, x, y, 220, right)?;
    entries
        .get(picked)
        .filter(|(_, _, enabled)| *enabled)
        .map(|(choice, _, _)| *choice)
}

/// Applies a chosen entry by queueing the command its shortcut queues.
pub(super) fn apply_more(choice: MoreChoice, focus: &Rc<Focus>, send: app::Sender<Action>) {
    match choice {
        MoreChoice::NewConsole => PaneCommand::New.queue(focus, send, false),
        MoreChoice::NewTerminal => PaneCommand::NewTerminal.queue(focus, send, false),
        MoreChoice::Bookmarks => PaneCommand::Bookmarks.queue(focus, send, false),
        MoreChoice::NextConsole => {
            PaneCommand::SelectOrder(crate::pane_layout::Order::Later).queue(focus, send, false);
        }
        MoreChoice::NextAttention => PaneCommand::SelectAttention.queue(focus, send, false),
        MoreChoice::ArrangePanes => PaneCommand::ToggleArrange.queue(focus, send, false),
        MoreChoice::TerminalReferences => {
            if let Some(stamp) = focus.selected.get().and_then(|id| focus.gate_reader(id)) {
                send.send(Action::Reader(
                    stamp,
                    None,
                    None,
                    reader::Event::FindReferences,
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed(text: &str, size: i32, bold: bool) -> i32 {
        text.chars().count() as i32 * (size * 6 / 10 + i32::from(bold))
    }

    fn lay(width: i32, plants: usize, consoles: usize) -> Layout {
        layout(
            width,
            &counter_text(plants, consoles),
            &Measure { text: &fixed },
        )
    }

    fn no_overlap(layout: &Layout, width: i32) {
        let mut rects: Vec<(String, Rect)> = layout
            .items
            .iter()
            .map(|(item, rect)| (format!("{item:?}"), *rect))
            .collect();
        for (name, rect) in [
            ("mark", layout.mark),
            ("wordmark", layout.wordmark),
            ("counter", layout.counter),
        ] {
            if let Some(rect) = rect {
                rects.push((name.into(), rect));
            }
        }
        for (name, rect) in &rects {
            assert!(
                rect.x >= 0 && rect.x + rect.w <= width,
                "{name} leaves the bar at width {width}: {rect:?}"
            );
        }
        for (i, (a_name, a)) in rects.iter().enumerate() {
            for (b_name, b) in &rects[i + 1..] {
                let apart = a.x + a.w <= b.x || b.x + b.w <= a.x;
                assert!(
                    apart,
                    "{a_name} {a:?} overlaps {b_name} {b:?} at width {width}"
                );
            }
        }
    }

    #[test]
    fn nothing_overlaps_from_the_window_minimum_up() {
        for width in (730..=3440).step_by(7) {
            no_overlap(&lay(width, 12, 24), width);
        }
        for width in [730, 900, 1000, 1100, 1920, 3440] {
            let l = lay(width, 3, 4);
            for item in [
                Item::Workspace,
                Item::Projects,
                Item::Theme,
                Item::LeftSidebar,
                Item::RightInspector,
            ] {
                assert!(l.rect(item).is_some(), "{item:?} missing at width {width}");
            }
        }
    }

    #[test]
    fn narrow_widths_drop_elements_in_a_fixed_order() {
        let wide = lay(1920, 3, 4);
        assert!(wide.wordmark.is_some() && wide.counter.is_some());
        assert!(wide.search_hint, "the hint shows when wide");
        let mid = lay(1050, 3, 4);
        assert!(!mid.search_hint, "the hint goes below 1100");
        assert!(mid.wordmark.is_some(), "the wordmark survives to 1000");
        let compact = lay(950, 3, 4);
        assert!(compact.wordmark.is_none() && compact.counter.is_none());
        assert!(compact.rect(Item::Search).is_some());
        let minimum = lay(730, 3, 4);
        let search = minimum.rect(Item::Search).expect("search stays reachable");
        assert!(search.w <= BUTTON, "the field is an icon at the minimum");
    }

    #[test]
    fn search_never_exceeds_its_maximum_and_prefers_the_centre() {
        let l = lay(3440, 3, 4);
        let search = l.rect(Item::Search).unwrap();
        assert_eq!(search.w, SEARCH_MAX);
        let centre = search.x + search.w / 2;
        assert!(
            (centre - 3440 / 2).abs() <= 1,
            "centred when free: {centre}"
        );
    }

    #[test]
    fn hit_testing_matches_the_layout() {
        let l = lay(1920, 3, 4);
        for (item, rect) in &l.items {
            assert_eq!(l.hit(rect.x + rect.w / 2, rect.y + rect.h / 2), Some(*item));
        }
        assert_eq!(l.hit(0, 0), None);
    }

    fn recorded() -> (
        Rc<RefCell<State>>,
        Rc<RefCell<Links>>,
        Rc<RefCell<Vec<Item>>>,
    ) {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let seen = calls.clone();
        let links = Rc::new(RefCell::new(Links {
            activate: Box::new(move |item| seen.borrow_mut().push(item)),
        }));
        (Rc::new(RefCell::new(State::default())), links, calls)
    }

    #[test]
    fn a_click_activates_only_when_released_on_the_pressed_item() {
        let (state, links, calls) = recorded();
        state.borrow_mut().pressed = Some(Item::Theme);
        finish_click(&state, &links, Some(Item::Theme));
        assert_eq!(*calls.borrow(), [Item::Theme]);
        // Pressed on one item, released on another: nothing.
        state.borrow_mut().pressed = Some(Item::Theme);
        finish_click(&state, &links, Some(Item::Search));
        // Pressed, then released outside every item: nothing.
        state.borrow_mut().pressed = Some(Item::Projects);
        finish_click(&state, &links, None);
        // Released without a press (the press was elsewhere): nothing.
        finish_click(&state, &links, Some(Item::Workspace));
        assert_eq!(*calls.borrow(), [Item::Theme]);
        assert_eq!(state.borrow().pressed, None, "the press is always cleared");
    }

    /// The bar consumes pointer events but never takes keyboard focus, so a click
    /// cannot move the input focus off a terminal, change who owns the window, or
    /// cancel a launch in progress (the failure fixed in the launch-focus change).
    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn clicking_the_bar_never_moves_focus_or_ownership() {
        // FLTK is not safe to initialise from several display tests in one
        // process (an earlier test's windows leave state this one blocks on), so
        // the real work runs in a child copy of this test executable.
        const CHILD: &str = "CYPRESS_TOP_BAR_FOCUS_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args([
                    "--ignored",
                    "--exact",
                    "dynamic_panes::top_bar::tests::clicking_the_bar_never_moves_focus_or_ownership",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env(CHILD, "1")
                .output()
                .expect("run the focus child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "focus child failed:\n{log}");
            assert!(log.contains("top-bar-focus-ok"), "focus child did not finish:\n{log}");
            return;
        }
        let _app = app::App::default();
        let mut window = Window::new(0, 0, 640, 120, "Top bar focus");
        let mut field = fltk::input::Input::new(10, 70, 200, 24, None);
        let bar = TopBar::new(true);
        let mut widget = bar.widget.clone();
        widget.resize(0, 0, 640, TOP_BAR_HEIGHT);
        window.add(&widget);
        window.end();
        window.show();
        for _ in 0..10 {
            let _ = app::wait_for(0.02);
        }
        field.take_focus().expect("the field takes focus");
        let focus = Rc::new(Focus::default());
        focus.attach_window(&window);
        let owner_epoch = focus.ownership.epoch();
        assert!(focus.observe_window());
        let (observer, _) = (focus.clone(), ());
        let activated = Rc::new(RefCell::new(0));
        let count = activated.clone();
        bar.links.borrow_mut().activate = Box::new(move |_| {
            observer.observe_window();
            *count.borrow_mut() += 1;
        });
        let before = app::focus().map(|w| w.as_widget_ptr());
        assert_eq!(before, Some(field.as_widget_ptr()));
        for event in [Event::Enter, Event::Push, Event::Released, Event::Leave] {
            let _ = app::handle(event, &window);
        }
        assert_eq!(
            app::focus().map(|w| w.as_widget_ptr()),
            before,
            "a click on the bar must leave the keyboard focus where it was"
        );
        assert!(widget.take_focus().is_err(), "the bar never accepts focus");
        assert!(focus.observe_window());
        assert_eq!(focus.ownership.epoch(), owner_epoch);
        window.hide();
        eprintln!("top-bar-focus-ok");
    }

    #[test]
    fn the_two_creation_buttons_sit_together_and_never_meet_the_counter_or_search() {
        for width in (730..=3440).step_by(11) {
            let l = lay(width, 3, 4);
            let console = l.rect(Item::NewConsole).expect("New console at every width");
            let terminal = l.rect(Item::NewTerminal).expect("New terminal at every width");
            // Icon buttons of the same size, side by side in reading order:
            // New console, then New terminal, then the overflow button.
            assert_eq!((console.w, terminal.w), (BUTTON, BUTTON));
            assert_eq!(console.y, terminal.y);
            assert_eq!(console.x + console.w + GAP, terminal.x, "adjacent at {width}");
            let more = l.rect(Item::More).unwrap();
            assert_eq!(terminal.x + terminal.w + GAP, more.x);
            for other in [l.counter, l.rect(Item::Search)].into_iter().flatten() {
                for pair in [console, terminal] {
                    assert!(
                        other.x + other.w <= pair.x || pair.x + pair.w <= other.x,
                        "a creation button overlaps at width {width}"
                    );
                }
            }
            no_overlap(&l, width);
        }
    }

    #[test]
    fn the_creation_buttons_have_tooltips_with_their_chords() {
        let console = Item::NewConsole.tooltip(false).to_str().unwrap();
        let terminal = Item::NewTerminal.tooltip(false).to_str().unwrap();
        assert!(console.starts_with("New console") && console.contains("Ctrl+Shift+N"));
        assert!(terminal.starts_with("New terminal") && terminal.contains("Ctrl+Shift+T"));
        assert!(terminal.contains("no project"));
    }

    #[test]
    fn a_click_on_each_creation_button_activates_exactly_that_item() {
        let (state, links, calls) = recorded();
        for item in [Item::NewConsole, Item::NewTerminal] {
            state.borrow_mut().pressed = Some(item);
            finish_click(&state, &links, Some(item));
        }
        // A terminal button that is not available (a fixture) never reports a hit.
        state.borrow_mut().terminal_enabled = false;
        assert!(!enabled(Item::NewTerminal, &state.borrow()));
        assert!(enabled(Item::NewConsole, &state.borrow()));
        state.borrow_mut().terminal_enabled = true;
        assert!(enabled(Item::NewTerminal, &state.borrow()));
        assert_eq!(*calls.borrow(), [Item::NewConsole, Item::NewTerminal]);
    }

    #[test]
    fn the_overflow_menu_lists_both_creation_commands() {
        let entries = more_entries(MoreAvailability::default());
        let labels: Vec<&str> = entries.iter().map(|(_, label, _)| *label).collect();
        assert!(labels[0].starts_with("New console") && labels[0].contains("Ctrl+Shift+N"));
        assert!(labels[1].starts_with("New terminal") && labels[1].contains("Ctrl+Shift+T"));
        assert_eq!(entries[0].0, MoreChoice::NewConsole);
        assert_eq!(entries[1].0, MoreChoice::NewTerminal);
        // New console always acts (it opens Projects when nothing is selected);
        // New terminal follows the workspace mode.
        assert!(entries[0].2);
        assert!(!entries[1].2);
        let with_terminal = more_entries(MoreAvailability {
            new_terminal: true,
            ..MoreAvailability::default()
        });
        assert!(with_terminal[1].2);
        assert!(MoreAvailability::default().any());
    }

    #[test]
    fn counter_text_uses_singular_forms() {
        assert_eq!(counter_text(1, 1), "1 plant · 1 console");
        assert_eq!(counter_text(3, 4), "3 plants · 4 consoles");
        assert_eq!(counter_text(0, 0), "0 plants · 0 consoles");
    }

    #[test]
    fn the_search_hint_never_claims_plain_ctrl_k() {
        assert_eq!(search_shortcut_label(false), "Ctrl+Shift+K");
        assert_eq!(search_shortcut_label(true), "Cmd+Shift+K");
        let tip = Item::Search.tooltip(false).to_str().unwrap();
        assert!(tip.contains("Ctrl+Shift+K") && !tip.contains("Ctrl K"));
        assert!(Item::Search
            .tooltip(true)
            .to_str()
            .unwrap()
            .contains("Cmd+Shift+K"));
    }

    #[test]
    fn the_bookmarks_pill_goes_before_projects_and_never_comes_back_below_its_width() {
        for width in [730, 900] {
            let l = lay(width, 3, 4);
            assert!(l.rect(Item::Bookmarks).is_none(), "no pill at {width}");
            assert!(l.rect(Item::Projects).is_some(), "Projects stays at {width}");
            assert!(l.rect(Item::Search).is_some(), "search stays at {width}");
        }
        let wide = lay(1280, 3, 4);
        let pill = wide.rect(Item::Bookmarks).expect("a pill at 1280");
        let projects = wide.rect(Item::Projects).unwrap();
        assert!(pill.x >= projects.x + projects.w, "right of Projects");
        assert_eq!(pill.y, projects.y);
        // Once the bar is too narrow for it the pill stays gone: it never
        // flickers back as the wordmark and the counter come and go.
        let mut shown = true;
        for width in (730..=3440).rev() {
            let has = lay(width, 12, 24).rect(Item::Bookmarks).is_some();
            assert!(shown || !has, "the pill came back at {width}");
            shown = has;
            no_overlap(&lay(width, 12, 24), width);
        }
        assert!(lay(3440, 12, 24).rect(Item::Bookmarks).is_some());
    }

    #[test]
    fn bookmarks_has_its_overflow_entry_its_tooltip_and_its_click() {
        let entries = more_entries(MoreAvailability {
            new_terminal: true,
            ..MoreAvailability::default()
        });
        let at = |choice| entries.iter().position(|entry| entry.0 == choice).unwrap();
        assert!(at(MoreChoice::NewTerminal) < at(MoreChoice::Bookmarks));
        assert!(entries[at(MoreChoice::Bookmarks)].1.ends_with("Ctrl+Shift+B"));
        assert!(entries[at(MoreChoice::Bookmarks)].2);
        // A plain terminal cannot open here (no registered mode): the entry follows.
        assert!(!more_entries(MoreAvailability::default())[at(MoreChoice::Bookmarks)].2);
        assert!(Item::Bookmarks.tooltip(false).to_str().unwrap().contains("Ctrl+Shift+B"));
        assert!(Item::Bookmarks.tooltip(true).to_str().unwrap().contains("Cmd+Shift+B"));
        let l = lay(1920, 3, 4);
        let rect = l.rect(Item::Bookmarks).unwrap();
        assert_eq!(l.hit(rect.x + rect.w / 2, rect.y + rect.h / 2), Some(Item::Bookmarks));
    }
}
