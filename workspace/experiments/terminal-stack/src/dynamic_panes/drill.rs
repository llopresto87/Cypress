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
//! never takes keyboard focus (`Event::Focus` stays unhandled; it only draws the
//! ring of the sidebar's keyboard session): a click on it must
//! not route keystrokes anywhere and must not disturb a launch in progress (the
//! failure fixed in commit 2a71b22). It performs no action itself: a click calls
//! the link installed by `run()`, which forwards to the existing inspector events
//! and their focus and ownership gates. No state borrow is held across a call
//! into FLTK that can deliver another event (`redraw`, the tooltip, the cursor).
use super::sidebar::{
    chrome_measure, colour, paint_card, paint_ring, spaced_label, Destination, Plant, Rect,
};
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
    /// The Resume Reader button under the card, when there is a reader to resume.
    pub(super) resume: Option<Rect>,
    /// One row per section when the destination groups more than one.
    pub(super) rows: Vec<(Section, Rect)>,
    /// Where the inspector panel starts, below the rows.
    pub(super) content_top: i32,
}

pub(super) fn layout(width: i32, destination: Destination) -> Layout {
    layout_with(width, destination, false)
}

pub(super) fn layout_with(width: i32, destination: Destination, resume: bool) -> Layout {
    let back = Rect::new(8, 8, (width - 16).max(0), 34);
    let card = Rect::new(12, 48, (width - 24).max(0), 67);
    let sections = destination.sections();
    let mut rows = Vec::new();
    let mut y = 124;
    let resume = resume.then(|| {
        let rect = Rect::new(12, y - 2, (width - 24).max(0), 28);
        y += 32;
        rect
    });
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
        resume,
        rows,
        content_top: y,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hit {
    Back,
    Section(Section),
    Resume,
}

impl Layout {
    pub(super) fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        if self.back.contains(x, y) {
            return Some(Hit::Back);
        }
        if self.resume.is_some_and(|rect| rect.contains(x, y)) {
            return Some(Hit::Resume);
        }
        self.rows
            .iter()
            .find(|(_, rect)| rect.contains(x, y))
            .map(|(section, _)| Hit::Section(*section))
    }

    /// Where the ring of the control with the keyboard goes: a page of one
    /// section has no row for it, so its title row carries the ring.
    fn ring_of(&self, hit: Hit) -> Rect {
        self.rect_of(hit).unwrap_or(self.back)
    }

    fn rect_of(&self, hit: Hit) -> Option<Rect> {
        match hit {
            Hit::Back => Some(self.back),
            Hit::Resume => self.resume,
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
    /// Resume Reader, with the serial of the reader to resume.
    Resume(u64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct State {
    pub(super) destination: Destination,
    pub(super) section: Section,
    pub(super) plant: Option<Plant>,
    /// The serial of a reader that Resume Reader would reopen.
    pub(super) resume: Option<u64>,
    /// The control the sidebar's keyboard session is on: the section, or
    /// Resume Reader.
    pub(super) keyboard: Option<Hit>,
    hover: Option<Hit>,
    pressed: Option<Hit>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            destination: Destination::Overview,
            section: Section::Overview,
            plant: None,
            resume: None,
            keyboard: None,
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

    /// Forgets the pointer: the page was hidden and shown again, so a hover or a
    /// press from before is stale (no Leave arrives for a hidden widget).
    pub(super) fn clear_pointer(&mut self) {
        self.set(|state| {
            state.hover = None;
            state.pressed = None;
        });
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
        let state = self.state.borrow();
        layout_with(self.widget.w(), state.destination, state.resume.is_some()).content_top
    }
}

/// Whether the window point (`x`, `y`) is on the shown page's Search project row.
pub(super) fn search_at(widget: &Widget, state: &State, x: i32, y: i32) -> bool {
    widget.visible_r()
        && layout_with(widget.w(), state.destination, state.resume.is_some())
            .hit(x - widget.x(), y - widget.y())
            == Some(Hit::Section(Section::Search))
}

fn handle_event(
    widget: &mut Widget,
    state: &Rc<RefCell<State>>,
    links: &Rc<RefCell<Links>>,
    event: Event,
) -> bool {
    let at = |widget: &Widget| (app::event_x() - widget.x(), app::event_y() - widget.y());
    let hit_now = |widget: &Widget, state: &State| {
        let (x, y) = at(widget);
        layout_with(widget.w(), state.destination, state.resume.is_some()).hit(x, y)
    };
    match event {
        Event::Enter | Event::Move => {
            let next = hit_now(widget, &state.borrow());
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
            let next = hit_now(widget, &state.borrow());
            let changed = {
                let mut state = state.borrow_mut();
                let changed = state.pressed != next;
                state.pressed = next;
                changed
            };
            // A press on blank space changes nothing, so it repaints nothing.
            if changed {
                widget.redraw();
            }
            true
        }
        Event::Released => {
            let released = hit_now(widget, &state.borrow());
            let pressed = state.borrow_mut().pressed.take();
            if pressed.is_some() {
                widget.redraw();
            }
            if let (Some(pressed), Some(released)) = (pressed, released) {
                if pressed == released {
                    let resume = state.borrow().resume;
                    let click = match pressed {
                        Hit::Resume => match resume {
                            Some(serial) => Click::Resume(serial),
                            None => return true,
                        },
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
    let layout = layout_with(w, state.destination, state.resume.is_some());
    // Paint the header only. The widget is as tall as the column so it can take
    // every press, but the inspector panel sits above its lower part and FLTK
    // never repaints a sibling that overlaps a damaged widget: painting the whole
    // rectangle here wiped the panel's controls whenever this widget redrew (a
    // click on a row or on blank space). The panel paints its own background.
    let h = h.min(layout.content_top);
    draw::push_clip(x0, y0, w, h);
    draw::set_draw_color(colour(t.sidebar));
    draw::draw_rectf(x0, y0, w, h);
    draw::set_draw_color(colour(t.border));
    draw::draw_line(x0 + w - 1, y0, x0 + w - 1, y0 + h);

    // Back row: a chevron and the destination in small caps.
    let back = layout.back;
    if state.hover == Some(Hit::Back) || state.pressed == Some(Hit::Back) {
        draw::set_draw_color(colour(t.hover_fill));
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

    if let Some(rect) = layout.resume {
        let hot = state.hover == Some(Hit::Resume) || state.pressed == Some(Hit::Resume);
        let (x, y) = (x0 + rect.x, y0 + rect.y);
        draw::set_draw_color(colour(if hot { t.hover_fill } else { t.sidebar }));
        draw::draw_rounded_rectf(x, y, rect.w, rect.h, 6);
        draw::set_draw_color(colour(if hot { t.border_input } else { t.border }));
        draw::draw_rounded_rect(x, y, rect.w, rect.h, 6);
        icons::draw_in(Icon::Document, x + 6, y, 24, rect.h, 16, t.link);
        draw::set_draw_color(colour(t.text));
        draw::set_font(theme::fonts::chrome_font(), 13);
        draw::draw_text2("Resume Reader", x + 34, y, rect.w - 40, rect.h, Align::Left | Align::Inside);
    }

    for (section, rect) in &layout.rows {
        let active = state.section == *section;
        let hot = state.hover == Some(Hit::Section(*section))
            || state.pressed == Some(Hit::Section(*section));
        paint_section_row(x0, y0, state.destination, *section, *rect, active, hot);
    }
    if let Some(hit) = state.keyboard {
        paint_ring(x0, y0, layout.ring_of(hit));
    }
    draw::pop_clip();
}

fn paint_section_row(
    x0: i32,
    y0: i32,
    destination: Destination,
    section: Section,
    rect: Rect,
    active: bool,
    hot: bool,
) {
    let t = tokens();
    let (x, y) = (x0 + rect.x, y0 + rect.y);
    if active {
        draw::set_draw_color(colour(t.row_selected));
        draw::draw_rounded_rectf(x, y, rect.w, rect.h, 5);
        // A bar as well as a fill: the active row is not shown by colour alone.
        draw::set_draw_color(colour(t.on_selected(t.accent_bright)));
        draw::draw_rounded_rectf(x, y, 3, rect.h, 1);
    } else if hot {
        draw::set_draw_color(colour(t.hover_fill));
        draw::draw_rounded_rectf(x, y, rect.w, rect.h, 5);
    }
    if active {
        icons::draw_in(Icon::Check, x + 8, y, 26, rect.h, 16, t.on_selected(t.link));
    }
    draw::set_draw_color(colour(if active { t.on_selected(t.text_strong) } else { t.text }));
    draw::set_font(
        if active {
            theme::fonts::chrome_bold_font()
        } else {
            theme::fonts::chrome_font()
        },
        14,
    );
    let label = destination.section_label(section);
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

/// Helpers for the display tests that press the pointer for real (through
/// `xdotool`, which the opt-in display tests already need a display for).
#[cfg(test)]
pub(super) mod support {
    use fltk::{app, prelude::*, window::Window};
    use std::process::Command;

    /// Lets FLTK deliver and paint everything that is pending.
    pub(in crate::dynamic_panes) fn pump() {
        for _ in 0..8 {
            let _ = app::wait_for(0.03);
        }
    }

    fn xdotool(args: &[&str]) {
        let status = Command::new("xdotool")
            .args(args)
            .status()
            .expect("these display tests need xdotool on the test display");
        assert!(status.success(), "xdotool {args:?}");
    }

    /// Moves the real pointer to a point of the window (window coordinates).
    pub(in crate::dynamic_panes) fn move_to(window: &Window, x: i32, y: i32) {
        let (x, y) = (
            (window.x_root() + x).to_string(),
            (window.y_root() + y).to_string(),
        );
        xdotool(&["mousemove", &x, &y]);
        pump();
    }

    /// A real press and release at a point of the window.
    pub(in crate::dynamic_panes) fn click_at(window: &Window, x: i32, y: i32) {
        move_to(window, x, y);
        xdotool(&["mousedown", "1"]);
        pump();
        xdotool(&["mouseup", "1"]);
        pump();
    }

    /// The window's pixels as drawn on the display.
    pub(in crate::dynamic_panes) fn snapshot(window: &mut Window) -> Vec<u8> {
        pump();
        fltk::draw::capture_window(window)
            .expect("capture the window")
            .to_rgb_data()
    }

    /// The first pixel that differs, for a failure message.
    pub(in crate::dynamic_panes) fn first_difference(
        before: &[u8],
        after: &[u8],
        width: i32,
    ) -> Option<(i32, i32)> {
        // The stand-in text field in the corner of the test windows holds the
        // keyboard focus and its caret blinks: it is not part of the comparison.
        let in_field = |index: usize| {
            let (x, y) = (index as i32 % width, index as i32 / width);
            x >= 290 && y < 40
        };
        if before.len() != after.len() {
            return Some((-1, -1));
        }
        before
            .chunks(3)
            .zip(after.chunks(3))
            .enumerate()
            .position(|(index, (a, b))| a != b && !in_field(index))
            .map(|index| (index as i32 % width, index as i32 / width))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resume_reader_takes_a_row_under_the_card_only_when_there_is_a_reader() {
        let plain = layout(240, Destination::Overview);
        let with = layout_with(240, Destination::Overview, true);
        assert!(plain.resume.is_none());
        let rect = with.resume.expect("a resume row");
        assert!(rect.y >= with.card.y + with.card.h);
        assert_eq!(with.content_top, plain.content_top + 32);
        assert_eq!(with.hit(rect.x + 3, rect.y + 3), Some(Hit::Resume));
        assert_eq!(plain.hit(rect.x + 3, rect.y + 3), None);
    }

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
    fn no_section_row_repeats_the_destinations_own_name() {
        for destination in Destination::ALL {
            let sections = destination.sections();
            let labels: Vec<&str> = sections
                .iter()
                .map(|section| destination.section_label(*section))
                .collect();
            // A single section is shown without a list, so only a list can repeat.
            for label in labels.iter().filter(|_| sections.len() > 1) {
                assert!(
                    !label.eq_ignore_ascii_case(destination.label()),
                    "{destination:?} repeats its own name in a row"
                );
            }
            // Rows of one page are told apart too.
            let mut unique = labels.clone();
            unique.sort_unstable();
            unique.dedup();
            assert_eq!(unique.len(), labels.len(), "{destination:?}");
            // A destination with one section shows no list at all.
            assert_eq!(
                layout(246, destination).rows.is_empty(),
                sections.len() == 1,
                "{destination:?}"
            );
        }
        assert_eq!(
            Destination::Development.section_label(Section::Development),
            "Plan files"
        );
    }

    #[test]
    fn blank_space_is_never_a_control() {
        for destination in Destination::ALL {
            let layout = layout(246, destination);
            // The plant card, the gaps and everything below the rows.
            let mut points = vec![
                (layout.card.x + 5, layout.card.y + 5),
                (
                    layout.card.x + layout.card.w / 2,
                    layout.card.y + layout.card.h - 3,
                ),
                (100, layout.content_top + 2),
                (100, layout.content_top + 300),
                (245, 600),
                (3, 3),
            ];
            for pair in layout.rows.windows(2) {
                points.push((100, pair[0].1.y + pair[0].1.h + 1));
            }
            for (x, y) in points {
                assert_eq!(layout.hit(x, y), None, "{destination:?} at {x},{y}");
            }
        }
    }

    /// Needs a display and xdotool. A press on a row that is already selected, and
    /// a press on blank space, must leave every pixel of the page and the panel
    /// above it as they were: the panel's controls and caption stay drawn whether
    /// or not the pointer is still over the row, no click is reported for blank
    /// space, and the keyboard focus never moves.
    #[test]
    #[ignore = "requires a display and xdotool: run under xvfb-run"]
    fn a_same_row_click_and_blank_clicks_leave_the_page_and_the_panel_drawn() {
        const CHILD: &str = "CYPRESS_DRILL_BLANK_CHILD";
        const NAME: &str =
            "dynamic_panes::drill::tests::a_same_row_click_and_blank_clicks_leave_the_page_and_the_panel_drawn";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args([
                    "--ignored",
                    "--exact",
                    NAME,
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env(CHILD, "1")
                .output()
                .expect("run the blank-click child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "blank-click child failed:\n{log}");
            assert!(
                log.contains("drill-blank-ok"),
                "child did not finish:\n{log}"
            );
            return;
        }
        use fltk::{
            enums::{Color, FrameType},
            frame::Frame,
            group::Group,
            input::Input,
            window::Window,
        };
        let _app = app::App::default();
        fltk::misc::Tooltip::disable();
        let mut window = Window::new(0, 0, 400, 700, "Drill blank");
        let mut field = Input::new(300, 10, 90, 24, None);
        let drill = Drill::new();
        let mut widget = drill.widget.clone();
        // The panel stand-in is created after the page, so it sits above it, as in
        // the application.
        let mut panel = Group::new(0, 0, 0, 0, None);
        panel.set_frame(FrameType::FlatBox);
        panel.set_color(Color::from_rgb(20, 60, 20));
        let mut caption = Frame::new(0, 0, 0, 0, None);
        caption.set_frame(FrameType::FlatBox);
        caption.set_color(Color::from_rgb(200, 40, 40));
        panel.end();
        window.end();
        window.show();
        let clicks: Rc<RefCell<Vec<Click>>> = Rc::new(RefCell::new(Vec::new()));
        let seen = clicks.clone();
        drill.links.borrow_mut().activate = Box::new(move |click| seen.borrow_mut().push(click));
        field.take_focus().expect("the field takes focus");
        let focused = app::focus().map(|w| w.as_widget_ptr());
        let mut drill = drill;
        for destination in [Destination::Overview, Destination::Development] {
            let section = destination.primary();
            drill.set(|state| {
                state.destination = destination;
                state.section = section;
                state.plant = Some(Plant {
                    name: "plant".into(),
                    branch: Some("main".into()),
                    graph: true,
                    root: "/tmp/plant".into(),
                });
            });
            let layout = layout(246, destination);
            widget.resize(0, 0, 246, 700);
            widget.show();
            let top = layout.content_top;
            panel.resize(0, top, 246, 700 - top);
            caption.resize(10, top + 60, 120, 20);
            window.redraw();
            support::pump();
            let (cx, cy) = (70, top + 70);
            let paint_of_caption = |window: &mut Window| {
                let data = support::snapshot(window);
                let at = ((cy * window.w() + cx) * 3) as usize;
                (data[at], data[at + 1], data[at + 2])
            };
            assert_eq!(
                paint_of_caption(&mut window),
                (200, 40, 40),
                "{destination:?}"
            );
            let mut blanks = vec![
                (layout.card.x + 10, layout.card.y + 10),
                (100, top + 2),
                (100, top + 200),
                (200, 650),
            ];
            if let Some((_, first)) = layout.rows.first() {
                blanks.push((100, first.y + first.h + 1));
            }
            support::move_to(&window, blanks[0].0, blanks[0].1);
            let before = support::snapshot(&mut window);
            for (x, y) in blanks {
                support::click_at(&window, x, y);
                let after = support::snapshot(&mut window);
                assert_eq!(
                    support::first_difference(&before, &after, window.w()),
                    None,
                    "{destination:?}: a click on blank space at {x},{y} repainted something"
                );
                assert_eq!(paint_of_caption(&mut window), (200, 40, 40));
                assert!(panel.visible() && caption.visible() && widget.visible());
            }
            assert!(clicks.borrow().is_empty(), "blank space reported a click");
            // The row that is already selected, pressed again and left again.
            if let Some((section, row)) = layout.rows.first().copied() {
                let (x, y) = (row.x + row.w / 2, row.y + row.h / 2);
                support::move_to(&window, x, y);
                let hovered = support::snapshot(&mut window);
                support::click_at(&window, x, y);
                assert_eq!(clicks.borrow().as_slice(), &[Click::Section(section)]);
                clicks.borrow_mut().clear();
                let pressed = support::snapshot(&mut window);
                assert_eq!(
                    support::first_difference(&hovered, &pressed, window.w()),
                    None,
                    "re-selecting the selected row repainted something"
                );
                assert_eq!(paint_of_caption(&mut window), (200, 40, 40));
                // The pointer leaves: the panel is still drawn.
                support::move_to(&window, 350, 600);
                assert_eq!(paint_of_caption(&mut window), (200, 40, 40));
            }
            assert_eq!(app::focus().map(|w| w.as_widget_ptr()), focused);
        }
        window.hide();
        eprintln!("drill-blank-ok");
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
