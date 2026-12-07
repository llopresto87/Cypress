//! The document inspector's view tabs, as in the reference: `Rendered | Source |
//! Outline` with an accent underline under the active one, and a search icon at
//! the right that opens the existing Find.
//!
//! One custom-drawn widget with its own hit testing; it never takes keyboard
//! focus and performs no action itself: a click calls a link installed by the
//! reader, which maps it onto the reader's existing events (the strip is a view
//! of the reader's state, not a second state). It draws from the interface
//! tokens at draw time.
use crate::icons::{self, Icon};
use crate::theme;
use crate::theme::tokens::tokens;
use fltk::{
    app, draw,
    enums::{Align, Color, Event},
    prelude::*,
    widget::Widget,
};
use std::{cell::RefCell, rc::Rc};

pub(super) const HEIGHT: i32 = 42;
const PAD: i32 = 6;
const SEARCH: i32 = 28;
const TAB_PAD: i32 = 9;
const TAB_GAP: i32 = 6;
const UNDERLINE: i32 = 2;
const FONT_SIZE: i32 = 14;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Tab {
    Rendered,
    Source,
    Outline,
}

impl Tab {
    pub(super) const ALL: [Tab; 3] = [Tab::Rendered, Tab::Source, Tab::Outline];

    fn label(self) -> &'static str {
        match self {
            Tab::Rendered => "Rendered",
            Tab::Source => "Source",
            Tab::Outline => "Outline",
        }
    }

    fn tooltip(self) -> &'static std::ffi::CStr {
        match self {
            Tab::Rendered => c"Formatted view of the document",
            Tab::Source => c"Raw source, with byte navigation",
            Tab::Outline => c"Authored headings and table rows",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Hit {
    Tab(Tab),
    /// The authored tables of the document; present only when it has some.
    Tables,
    Search,
}

impl Hit {
    fn tooltip(self) -> &'static std::ffi::CStr {
        match self {
            Hit::Tab(tab) => tab.tooltip(),
            Hit::Tables => c"Browse the authored Markdown tables",
            Hit::Search => c"Find text in this document",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct State {
    /// The view showing now.
    pub(super) mode: Tab,
    pub(super) rendered_enabled: bool,
    pub(super) source_enabled: bool,
    pub(super) outline_enabled: bool,
    pub(super) search_enabled: bool,
    /// The document has tables: the icon exists only then.
    pub(super) tables_enabled: bool,
    /// The tables view is showing.
    pub(super) tables_active: bool,
    hover: Option<Hit>,
    pressed: Option<Hit>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mode: Tab::Rendered,
            rendered_enabled: true,
            source_enabled: false,
            outline_enabled: false,
            search_enabled: false,
            tables_enabled: false,
            tables_active: false,
            hover: None,
            pressed: None,
        }
    }
}

impl State {
    fn enabled(&self, hit: Hit) -> bool {
        match hit {
            Hit::Tab(Tab::Rendered) => self.rendered_enabled,
            Hit::Tab(Tab::Source) => self.source_enabled,
            Hit::Tab(Tab::Outline) => self.outline_enabled,
            Hit::Tables => self.tables_enabled,
            Hit::Search => self.search_enabled,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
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

#[derive(Debug)]
pub(super) struct Layout {
    pub(super) tabs: [(Tab, Rect); 3],
    pub(super) tables: Rect,
    pub(super) search: Rect,
}

/// Tab rectangles for a strip `width` wide, given the width of a label. Tabs sit
/// on the left, the search icon on the right; when the strip is too narrow the
/// tab padding and gaps shrink so nothing overlaps or leaves the strip.
pub(super) fn layout(width: i32, text_width: &dyn Fn(&str) -> i32) -> Layout {
    let search = Rect {
        x: width - PAD + 4 - SEARCH,
        y: (HEIGHT - SEARCH) / 2,
        w: SEARCH,
        h: SEARCH,
    };
    // The tables icon sits left of the search icon; its place is always kept so
    // the tabs do not move when a document has tables or not.
    let tables = Rect {
        x: search.x - 2 - SEARCH,
        ..search
    };
    let available = (tables.x - 6 - PAD).max(0);
    let labels: Vec<i32> = Tab::ALL.iter().map(|tab| text_width(tab.label())).collect();
    let needed = |pad: i32, gap: i32| labels.iter().map(|w| w + 2 * pad).sum::<i32>() + 2 * gap;
    let (pad, gap) = [(TAB_PAD, TAB_GAP), (6, 2), (3, 0), (0, 0)]
        .into_iter()
        .find(|(pad, gap)| needed(*pad, *gap) <= available)
        .unwrap_or((0, 0));
    let mut x = PAD;
    let mut tabs = [(
        Tab::Rendered,
        Rect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        },
    ); 3];
    for (index, tab) in Tab::ALL.into_iter().enumerate() {
        let w = labels[index] + 2 * pad;
        tabs[index] = (
            tab,
            Rect {
                x,
                y: 0,
                w,
                h: HEIGHT,
            },
        );
        x += w + gap;
    }
    Layout { tabs, tables, search }
}

impl Layout {
    fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        if self.search.contains(x, y) {
            return Some(Hit::Search);
        }
        if self.tables.contains(x, y) {
            return Some(Hit::Tables);
        }
        self.tabs
            .iter()
            .find(|(_, rect)| rect.contains(x, y))
            .map(|(tab, _)| Hit::Tab(*tab))
    }

    fn rect(&self, hit: Hit) -> Rect {
        match hit {
            Hit::Search => self.search,
            Hit::Tables => self.tables,
            Hit::Tab(tab) => self
                .tabs
                .iter()
                .find(|(t, _)| *t == tab)
                .map_or(self.search, |(_, r)| *r),
        }
    }
}

pub(super) struct Links {
    pub(super) activate: Box<dyn FnMut(Hit)>,
}

pub(super) struct DocTabs {
    pub(super) widget: Widget,
    pub(super) state: Rc<RefCell<State>>,
    pub(super) links: Rc<RefCell<Links>>,
}

fn colour(rgb: theme::Rgb) -> Color {
    theme::color(rgb)
}

fn measure(label: &str) -> i32 {
    draw::set_font(theme::fonts::chrome_bold_font(), FONT_SIZE);
    draw::measure(label, false).0
}

impl DocTabs {
    pub(super) fn new() -> Self {
        let state = Rc::new(RefCell::new(State::default()));
        let links = Rc::new(RefCell::new(Links {
            activate: Box::new(|_| {}),
        }));
        let mut widget = Widget::default();
        let draw_state = state.clone();
        widget.draw(move |widget| paint(widget, &draw_state.borrow()));
        let handle_state = state.clone();
        let handle_links = links.clone();
        widget
            .handle(move |widget, event| handle_event(widget, &handle_state, &handle_links, event));
        Self {
            widget,
            state,
            links,
        }
    }

    /// Update what is drawn; redraws only when something changed.
    pub(super) fn set(&mut self, update: impl FnOnce(&mut State)) {
        let before = self.state.borrow().clone();
        update(&mut self.state.borrow_mut());
        if *self.state.borrow() != before {
            self.widget.redraw();
        }
    }
}

fn handle_event(
    widget: &mut Widget,
    state: &Rc<RefCell<State>>,
    links: &Rc<RefCell<Links>>,
    event: Event,
) -> bool {
    let at = |widget: &Widget| (app::event_x() - widget.x(), app::event_y() - widget.y());
    let hit_at = |widget: &Widget, state: &State| {
        let (x, y) = at(widget);
        layout(widget.w(), &measure)
            .hit(x, y)
            .filter(|hit| state.enabled(*hit))
    };
    match event {
        Event::Enter | Event::Move | Event::Drag => {
            let next = hit_at(widget, &state.borrow());
            let rect = next.map(|hit| layout(widget.w(), &measure).rect(hit));
            // The borrow ends before FLTK is called: `Tooltip::enter_area` and
            // `redraw` can dispatch events straight back into this handler.
            let changed = {
                let mut state = state.borrow_mut();
                let changed = state.hover != next;
                state.hover = next;
                changed
            };
            if changed {
                widget.redraw();
                if let (Some(hit), Some(rect)) = (next, rect) {
                    fltk::misc::Tooltip::enter_area(
                        widget,
                        rect.x,
                        rect.y,
                        rect.w,
                        rect.h,
                        hit.tooltip(),
                    );
                }
            }
            true
        }
        Event::Leave => {
            let changed = {
                let mut state = state.borrow_mut();
                state.hover.take().is_some() | state.pressed.take().is_some()
            };
            if changed {
                widget.redraw();
            }
            true
        }
        // Consume the press so it does not fall through; never take keyboard
        // focus (`Event::Focus` is left unhandled).
        Event::Push => {
            let next = hit_at(widget, &state.borrow());
            state.borrow_mut().pressed = next;
            widget.redraw();
            true
        }
        Event::Released => {
            let released = hit_at(widget, &state.borrow());
            let pressed = state.borrow_mut().pressed.take();
            widget.redraw();
            if let (Some(pressed), Some(released)) = (pressed, released) {
                if pressed == released {
                    (links.borrow_mut().activate)(pressed);
                }
            }
            true
        }
        _ => false,
    }
}

fn paint(widget: &Widget, state: &State) {
    let t = tokens();
    let (x0, y0, w, h) = (widget.x(), widget.y(), widget.w(), widget.h());
    let lay = layout(w, &measure);
    draw::push_clip(x0, y0, w, h);
    draw::set_draw_color(colour(t.sidebar));
    draw::draw_rectf(x0, y0, w, h);
    for (tab, rect) in &lay.tabs {
        let hit = Hit::Tab(*tab);
        let active = state.mode == *tab;
        let enabled = state.enabled(hit);
        let hovered = enabled && state.hover == Some(hit);
        let ink = if active {
            t.link
        } else if !enabled {
            t.faint
        } else if hovered {
            t.text
        } else {
            t.muted
        };
        draw::set_draw_color(colour(ink));
        draw::set_font(
            if active {
                theme::fonts::chrome_bold_font()
            } else {
                theme::fonts::chrome_font()
            },
            FONT_SIZE,
        );
        draw::draw_text2(
            tab.label(),
            x0 + rect.x,
            y0,
            rect.w,
            h - UNDERLINE,
            Align::Center | Align::Inside | Align::Clip,
        );
        if active {
            draw::set_draw_color(colour(t.accent_bright));
            draw::draw_rectf(x0 + rect.x, y0 + h - UNDERLINE - 1, rect.w, UNDERLINE);
        }
    }
    for (hit, rect, icon) in [
        (Hit::Tables, lay.tables, Icon::Design),
        (Hit::Search, lay.search, Icon::Search),
    ] {
        let enabled = state.enabled(hit);
        if hit == Hit::Tables && !enabled {
            continue;
        }
        let active = hit == Hit::Tables && state.tables_active;
        let hovered = enabled && state.hover == Some(hit);
        let (rx, ry) = (x0 + rect.x, y0 + rect.y);
        if hovered || (enabled && state.pressed == Some(hit)) || active {
            draw::set_draw_color(colour(t.pane_header));
            draw::draw_rounded_rectf(rx, ry, rect.w, rect.h, 5);
        }
        icons::draw_in(
            icon,
            rx,
            ry,
            rect.w,
            rect.h,
            16,
            if !enabled {
                t.faint
            } else if active {
                t.link
            } else if hovered {
                t.text_strong
            } else {
                t.muted
            },
        );
    }
    draw::set_draw_color(colour(t.border));
    draw::draw_line(x0 + PAD, y0 + h - 1, x0 + w - PAD, y0 + h - 1);
    draw::pop_clip();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fixed-width stand-in for text measurement (8 px a character).
    fn fixed(label: &str) -> i32 {
        label.chars().count() as i32 * 8
    }

    fn no_overlap(lay: &Layout, width: i32) {
        let mut rects: Vec<Rect> = lay.tabs.iter().map(|(_, r)| *r).collect();
        rects.push(lay.tables);
        rects.push(lay.search);
        for (i, a) in rects.iter().enumerate() {
            assert!(a.x >= 0 && a.x + a.w <= width, "{a:?} outside {width}");
            for b in &rects[i + 1..] {
                assert!(
                    a.x + a.w <= b.x || b.x + b.w <= a.x,
                    "{a:?} overlaps {b:?} at {width}"
                );
            }
        }
    }

    #[test]
    fn the_tabs_and_search_never_overlap_or_leave_the_strip() {
        // The inspector is never narrower than 320 px; 240 leaves margin.
        for width in [240, 260, 320, 445, 700, 960] {
            no_overlap(&layout(width, &fixed), width);
        }
    }

    #[test]
    fn tabs_keep_their_order_and_the_search_icon_is_rightmost() {
        let lay = layout(445, &fixed);
        let order: Vec<Tab> = lay.tabs.iter().map(|(tab, _)| *tab).collect();
        assert_eq!(order, [Tab::Rendered, Tab::Source, Tab::Outline]);
        assert!(lay.tabs[0].1.x < lay.tabs[1].1.x && lay.tabs[1].1.x < lay.tabs[2].1.x);
        assert!(lay.tabs[2].1.x + lay.tabs[2].1.w <= lay.tables.x);
        assert!(lay.tables.x + lay.tables.w <= lay.search.x);
    }

    #[test]
    fn a_disabled_target_is_not_a_hit_but_still_has_a_place() {
        let lay = layout(445, &fixed);
        let state = State {
            source_enabled: false,
            ..State::default()
        };
        let (_, source) = lay.tabs[1];
        let hit = lay.hit(source.x + 2, 10);
        assert_eq!(hit, Some(Hit::Tab(Tab::Source)));
        assert!(!state.enabled(hit.unwrap()));
        assert_eq!(lay.hit(source.x + 2, HEIGHT + 5), None);
    }

    #[test]
    fn padding_shrinks_before_labels_collide() {
        let wide = layout(445, &fixed);
        let narrow = layout(250, &fixed);
        assert!(narrow.tabs[0].1.w < wide.tabs[0].1.w);
    }
}
