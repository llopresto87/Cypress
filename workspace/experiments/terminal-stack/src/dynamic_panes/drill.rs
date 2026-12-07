//! The sidebar's drill-in page: what the left sidebar shows once a destination is
//! chosen. The sidebar IS the inspector, so the destination's sections and records
//! appear in this same column and not in a second panel beside it.
//!
//! The page has two parts. This widget draws the top: a Back row naming the
//! destination, the plant card and, when the destination groups several sections,
//! one selectable row per section. The inspector panel (the existing records
//! list, paging, query controls and details) is placed directly under it by
//! `run()`. The widget sits over the sidebar's column, or over the terminals'
//! left edge when the sidebar is the icon rail, so choosing a destination never
//! resizes a terminal.
//!
//! Like the sidebar it is one custom-drawn widget with its own hit testing and it
//! never takes keyboard focus (`Event::Focus` stays unhandled): a click on it must
//! not route keystrokes anywhere and must not disturb a launch in progress (the
//! failure fixed in commit 2a71b22). It performs no action itself: a click calls
//! the link installed by `run()`, which forwards to the existing inspector events
//! and their focus and ownership gates. No state borrow is held across a call
//! into FLTK that can deliver another event (`redraw`, the tooltip, the cursor).
use super::sidebar::{chrome_measure, colour, paint_card, spaced_label, Destination, Plant, Rect};
use crate::theme::tokens::tokens;
use fltk::{
    app, draw,
    enums::{Align, Event},
    prelude::*,
    widget::Widget,
};
use std::{cell::RefCell, rc::Rc};

use super::inspector::Section;
use crate::icons::{self, Icon};
use crate::theme;

const ROW_HEIGHT: i32 = 32;
const ROW_PITCH: i32 = 34;

/// What the page draws and hit-tests, in the widget's own coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Layout {
    pub(super) back: Rect,
    pub(super) card: Rect,
    /// One row per section when the destination groups more than one.
    pub(super) rows: Vec<(Section, Rect)>,
    /// Where the inspector panel starts, below the rows.
    pub(super) content_top: i32,
}

pub(super) fn layout(width: i32, destination: Destination) -> Layout {
    let back = Rect::new(8, 8, (width - 16).max(0), 34);
    let card = Rect::new(12, 48, (width - 24).max(0), 67);
    let sections = destination.sections();
    let mut rows = Vec::new();
    let mut y = 124;
    if sections.len() > 1 {
        for section in sections {
            rows.push((*section, Rect::new(8, y, (width - 16).max(0), ROW_HEIGHT)));
            y += ROW_PITCH;
        }
        y += 4;
    }
    Layout {
        back,
        card,
        rows,
        content_top: y,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hit {
    Back,
    Section(Section),
}

impl Layout {
    pub(super) fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        if self.back.contains(x, y) {
            return Some(Hit::Back);
        }
        self.rows
            .iter()
            .find(|(_, rect)| rect.contains(x, y))
            .map(|(section, _)| Hit::Section(*section))
    }

    #[cfg(test)]
    fn rect_of(&self, hit: Hit) -> Option<Rect> {
        match hit {
            Hit::Back => Some(self.back),
            Hit::Section(section) => self
                .rows
                .iter()
                .find(|(candidate, _)| *candidate == section)
                .map(|(_, rect)| *rect),
        }
    }
}

/// What a click completed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Click {
    Back,
    Section(Section),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct State {
    pub(super) destination: Destination,
    pub(super) section: Section,
    pub(super) plant: Option<Plant>,
    hover: Option<Hit>,
    pressed: Option<Hit>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            destination: Destination::Overview,
            section: Section::Overview,
            plant: None,
            hover: None,
            pressed: None,
        }
    }
}

pub(super) struct Links {
    /// Called with what a click completed on. Installed by `run()`.
    pub(super) activate: Box<dyn FnMut(Click)>,
}

pub(super) struct Drill {
    pub(super) widget: Widget,
    pub(super) state: Rc<RefCell<State>>,
    pub(super) links: Rc<RefCell<Links>>,
}

impl Drill {
    /// Creates the page widget. It has no parent yet: `run()` adds it to the
    /// window so it can sit over the sidebar and the terminals.
    pub(super) fn new() -> Self {
        let state = Rc::new(RefCell::new(State::default()));
        let links = Rc::new(RefCell::new(Links {
            activate: Box::new(|_| {}),
        }));
        let mut widget = Widget::new(0, 0, 0, 0, None);
        let draw_state = state.clone();
        widget.draw(move |widget| {
            let state = draw_state.borrow().clone();
            paint(widget, &state);
        });
        let handle_state = state.clone();
        let handle_links = links.clone();
        widget
            .handle(move |widget, event| handle_event(widget, &handle_state, &handle_links, event));
        widget.hide();
        Self {
            widget,
            state,
            links,
        }
    }

    pub(super) fn set(&mut self, update: impl FnOnce(&mut State)) {
        let before = self.state.borrow().clone();
        update(&mut self.state.borrow_mut());
        if *self.state.borrow() != before {
            self.widget.redraw();
        }
    }

    /// Where the inspector panel starts, relative to the top of the page.
    pub(super) fn content_top(&self) -> i32 {
        layout(self.widget.w(), self.state.borrow().destination).content_top
    }
}

fn handle_event(
    widget: &mut Widget,
    state: &Rc<RefCell<State>>,
    links: &Rc<RefCell<Links>>,
    event: Event,
) -> bool {
    let at = |widget: &Widget| (app::event_x() - widget.x(), app::event_y() - widget.y());
    let hit_now = |widget: &Widget, destination: Destination| {
        let (x, y) = at(widget);
        layout(widget.w(), destination).hit(x, y)
    };
    match event {
        Event::Enter | Event::Move => {
            let destination = state.borrow().destination;
            let next = hit_now(widget, destination);
            let changed = {
                let mut state = state.borrow_mut();
                let changed = state.hover != next;
                state.hover = next;
                changed
            };
            if changed {
                widget.redraw();
            }
            true
        }
        Event::Leave => {
            let redraw = {
                let mut state = state.borrow_mut();
                let hovered = state.hover.take().is_some();
                let pressed = state.pressed.take().is_some();
                hovered || pressed
            };
            if redraw {
                widget.redraw();
            }
            true
        }
        // Consume every press on the page so it does not fall through to a
        // terminal beneath it, but never take keyboard focus.
        Event::Push => {
            let destination = state.borrow().destination;
            let next = hit_now(widget, destination);
            state.borrow_mut().pressed = next;
            widget.redraw();
            true
        }
        Event::Released => {
            let destination = state.borrow().destination;
            let released = hit_now(widget, destination);
            let pressed = state.borrow_mut().pressed.take();
            widget.redraw();
            if let (Some(pressed), Some(released)) = (pressed, released) {
                if pressed == released {
                    let click = match pressed {
                        Hit::Back => Click::Back,
                        Hit::Section(section) => Click::Section(section),
                    };
                    (links.borrow_mut().activate)(click);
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
    let layout = layout(w, state.destination);
    draw::push_clip(x0, y0, w, h);
    draw::set_draw_color(colour(t.sidebar));
    draw::draw_rectf(x0, y0, w, h);
    draw::set_draw_color(colour(t.border));
    draw::draw_line(x0 + w - 1, y0, x0 + w - 1, y0 + h);

    // Back row: a chevron and the destination in small caps.
    let back = layout.back;
    if state.hover == Some(Hit::Back) || state.pressed == Some(Hit::Back) {
        draw::set_draw_color(colour(t.pane_header));
        draw::draw_rounded_rectf(x0 + back.x, y0 + back.y, back.w, back.h, 5);
    }
    let cx = x0 + back.x + 14;
    let cy = y0 + back.y + back.h / 2;
    draw::set_draw_color(colour(t.muted));
    draw::draw_line(cx + 3, cy - 6, cx - 3, cy);
    draw::draw_line(cx - 3, cy, cx + 3, cy + 6);
    draw::draw_line(cx + 4, cy - 6, cx - 2, cy);
    draw::draw_line(cx - 2, cy, cx + 4, cy + 6);
    spaced_label(
        &state.destination.label().to_uppercase(),
        x0 + back.x + 30,
        y0 + back.y,
        back.h,
        colour(t.muted),
    );

    paint_card(x0, y0, layout.card, &state.plant, false);

    for (section, rect) in &layout.rows {
        let active = state.section == *section;
        let hot = state.hover == Some(Hit::Section(*section))
            || state.pressed == Some(Hit::Section(*section));
        paint_section_row(x0, y0, *section, *rect, active, hot);
    }
    draw::pop_clip();
}

fn paint_section_row(x0: i32, y0: i32, section: Section, rect: Rect, active: bool, hot: bool) {
    let t = tokens();
    let (x, y) = (x0 + rect.x, y0 + rect.y);
    if active {
        draw::set_draw_color(colour(t.row_selected));
        draw::draw_rounded_rectf(x, y, rect.w, rect.h, 5);
        // A bar as well as a fill: the active row is not shown by colour alone.
        draw::set_draw_color(colour(t.accent_bright));
        draw::draw_rounded_rectf(x, y, 3, rect.h, 1);
    } else if hot {
        draw::set_draw_color(colour(t.pane_header));
        draw::draw_rounded_rectf(x, y, rect.w, rect.h, 5);
    }
    if active {
        icons::draw_in(Icon::Check, x + 8, y, 26, rect.h, 16, t.link);
    }
    draw::set_draw_color(colour(if active { t.text_strong } else { t.text }));
    draw::set_font(
        if active {
            theme::fonts::chrome_bold_font()
        } else {
            theme::fonts::chrome_font()
        },
        14,
    );
    let label = section.label();
    // The label never runs past the row.
    let room = rect.w - 46;
    let shown = if chrome_measure(label, 14, active) <= room {
        label.to_owned()
    } else {
        super::sidebar::ellipsise_middle(label, &|text| chrome_measure(text, 14, active) <= room)
    };
    draw::draw_text2(
        &shown,
        x + 41,
        y,
        rect.w - 46,
        rect.h,
        Align::Left | Align::Inside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_destination_with_several_sections_lists_them_all_in_order() {
        let layout = layout(246, Destination::Development);
        let sections: Vec<Section> = layout.rows.iter().map(|(section, _)| *section).collect();
        assert_eq!(sections, Destination::Development.sections());
        // Rows stack without overlapping and the panel starts below the last.
        for pair in layout.rows.windows(2) {
            assert!(pair[0].1.y + pair[0].1.h <= pair[1].1.y);
        }
        let last = layout.rows.last().unwrap().1;
        assert!(layout.content_top >= last.y + last.h);
    }

    #[test]
    fn a_single_section_destination_shows_no_redundant_row() {
        for destination in [
            Destination::Overview,
            Destination::Specifications,
            Destination::Decisions,
            Destination::Design,
            Destination::KnowledgeGraph,
            Destination::Runbooks,
        ] {
            let layout = layout(246, destination);
            assert!(layout.rows.is_empty(), "{destination:?}");
            assert_eq!(layout.content_top, 124);
        }
    }

    #[test]
    fn every_section_of_every_destination_has_exactly_one_row_somewhere() {
        let mut seen = Vec::new();
        for destination in Destination::ALL {
            let sections = destination.sections();
            if sections.len() > 1 {
                for (section, _) in layout(246, destination).rows {
                    seen.push(section);
                }
            } else {
                seen.push(sections[0]);
            }
        }
        for destination in Destination::ALL {
            for section in destination.sections() {
                assert_eq!(
                    seen.iter()
                        .filter(|candidate| *candidate == section)
                        .count(),
                    1,
                    "{section:?}"
                );
            }
        }
    }

    #[test]
    fn clicks_land_on_the_back_row_and_the_section_rows_only() {
        let layout = layout(246, Destination::Verification);
        let (x, y) = (layout.back.x + 5, layout.back.y + 5);
        assert_eq!(layout.hit(x, y), Some(Hit::Back));
        for (section, rect) in &layout.rows {
            assert_eq!(
                layout.hit(rect.x + rect.w / 2, rect.y + rect.h / 2),
                Some(Hit::Section(*section))
            );
        }
        // The plant card and the gap between rows are not controls.
        assert_eq!(layout.hit(layout.card.x + 5, layout.card.y + 5), None);
        let gap = layout.rows[0].1.y + layout.rows[0].1.h + 1;
        assert_eq!(layout.hit(100, gap), None);
        assert!(layout.rect_of(Hit::Back).is_some());
    }

    /// Needs a display. Pointer events over the page must leave the keyboard focus
    /// where it was, never accept focus themselves and never move the ownership
    /// epoch (the failure behind the launch bug fixed in commit 2a71b22).
    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn the_page_never_moves_focus_or_ownership() {
        // FLTK is not safe to initialise from several display tests in one
        // process, so the real work runs in a child copy of this test executable.
        const CHILD: &str = "CYPRESS_DRILL_FOCUS_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args([
                    "--ignored",
                    "--exact",
                    "dynamic_panes::drill::tests::the_page_never_moves_focus_or_ownership",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env(CHILD, "1")
                .output()
                .expect("run the focus child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "focus child failed:\n{log}");
            assert!(
                log.contains("drill-focus-ok"),
                "focus child did not finish:\n{log}"
            );
            return;
        }
        use crate::dynamic_panes::Focus;
        let _app = app::App::default();
        let mut window = fltk::window::Window::new(0, 0, 640, 420, "Drill focus");
        let mut field = fltk::input::Input::new(300, 10, 200, 24, None);
        let drill = Drill::new();
        let mut widget = drill.widget.clone();
        window.add(&widget);
        window.end();
        widget.resize(0, 0, 246, 420);
        widget.show();
        window.show();
        for _ in 0..10 {
            let _ = app::wait_for(0.02);
        }
        field.take_focus().expect("the field takes focus");
        let focus = Rc::new(Focus::default());
        focus.attach_window(&window);
        let owner_epoch = focus.ownership.epoch();
        assert!(focus.observe_window());
        let observer = focus.clone();
        drill.links.borrow_mut().activate = Box::new(move |_| {
            observer.observe_window();
        });
        let before = app::focus().map(|w| w.as_widget_ptr());
        assert_eq!(before, Some(field.as_widget_ptr()));
        for event in [
            Event::Enter,
            Event::Move,
            Event::Push,
            Event::Released,
            Event::Leave,
        ] {
            let _ = app::handle(event, &window);
        }
        assert_eq!(
            app::focus().map(|w| w.as_widget_ptr()),
            before,
            "a click on the page must leave the keyboard focus where it was"
        );
        assert!(widget.take_focus().is_err(), "the page never accepts focus");
        assert!(focus.observe_window());
        assert_eq!(focus.ownership.epoch(), owner_epoch);
        window.hide();
        eprintln!("drill-focus-ok");
    }

    #[test]
    fn the_search_shortcut_is_command_shift_k_and_leaves_plain_k_alone() {
        use crate::dynamic_panes::search_shortcut;
        use fltk::enums::{Key, Shortcut};
        let command = if cfg!(target_os = "macos") {
            Shortcut::Meta
        } else {
            Shortcut::Ctrl
        };
        assert!(search_shortcut(
            Key::from_char('k'),
            command | Shortcut::Shift
        ));
        assert!(search_shortcut(
            Key::from_char('K'),
            command | Shortcut::Shift
        ));
        // Plain Ctrl+K (readline's kill-line) and Shift+K must reach the terminal.
        assert!(!search_shortcut(Key::from_char('k'), command));
        assert!(!search_shortcut(Key::from_char('k'), Shortcut::Shift));
        assert!(!search_shortcut(
            Key::from_char('j'),
            command | Shortcut::Shift
        ));
        assert!(!search_shortcut(
            Key::from_char('k'),
            command | Shortcut::Shift | Shortcut::Alt
        ));
    }

    #[test]
    fn the_page_fits_the_narrowest_sidebar() {
        let layout = layout(200, Destination::Development);
        assert!(layout.back.x + layout.back.w <= 200);
        assert!(layout.card.x + layout.card.w <= 200);
        for (_, rect) in &layout.rows {
            assert!(rect.x + rect.w <= 200);
        }
    }
}
