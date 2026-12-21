//! Routes a pane's pointer gesture to its terminal program or its local selection.

use crate::{
    hit_test::LinkPress,
    terminal_input::Modifiers,
    terminal_mouse::{self, Button, MouseEvent, WheelDirection},
    terminal_selection::{self, CellPosition, Viewport},
};
use alacritty_terminal::{
    event::EventListener,
    grid::{Dimensions, Scroll},
    index::Point,
    term::{Term, TermMode},
};
use fltk::{
    app,
    enums::{Event, Shortcut},
};

#[derive(Default)]
pub struct Pointer {
    gesture: Option<Gesture>,
    link: LinkPress,
    hover: Option<Point>,
    /// The recognized reference under the pointer, for the hover highlight.
    /// Display state only: it never feeds a click, which is decided again from
    /// the grid at press and release.
    link_hover: Option<crate::hit_test::LinkSpan>,
    /// The program owns the mouse: a click on the reference under the pointer
    /// opens it and is also the program's, and Shift+click opens it alone. The
    /// status bar says so.
    link_under_tracking: bool,
    /// Where the current gesture's button went down. Motion that stays within
    /// `CLICK_SLOP` of it is the hand resting on a click, not a drag; the first
    /// motion beyond it clears this and the gesture is a drag from then on.
    press_at: Option<(i32, i32)>,
    /// The press armed `link` for the explicit gesture (Shift+click under mouse
    /// tracking) rather than the plain click. The release opens by what the
    /// press was, so the instant a modifier or FLTK's own click flag changes
    /// between press and release cannot change the outcome.
    armed_explicit: bool,
    /// The press was a Shift+click on a reference over an existing selection:
    /// the release opens it and the selection stays as it was.
    armed_over_selection: bool,
    /// The press was a Shift press over an existing selection, at this cell. It
    /// extends the selection only as a click; the first motion past
    /// `CLICK_SLOP` makes it a drag, which starts a new selection here
    /// (SPEC-0002 §6.7 `shift_drag`).
    shift_press: Option<CellPosition>,
    /// A local drag is held past the top or bottom edge of the grid, at this
    /// pointer position: the pane's repeating tick scrolls the view toward
    /// that edge and extends the selection (SPEC-0002 §6.7 `autoscroll`).
    autoscroll: Option<(i32, i32)>,
}

/// How far (in pixels, per axis) the pointer may stray between press and release
/// and still be a click. The same tolerance `LinkPress::release` applies.
const CLICK_SLOP: u32 = 3;

enum Gesture {
    Local,
    Suppressed(Button),
    Terminal {
        button: Button,
        mode: TermMode,
        last: Point,
        modifiers: Modifiers,
        /// The press was a plain left click on a reference (its own `link`
        /// press is armed): the release may open it besides reporting.
        on_link: bool,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    None,
    Redraw,
    Report(Vec<u8>),
    Release(Vec<u8>),
    /// A plain click on a reference while the program owns the mouse: the
    /// release report goes to the program and the reference opens as well.
    ReleaseOpen(Vec<u8>, String),
    Open(String),
    /// A local drag is held past the top or bottom edge: the selection was
    /// extended to the edge, and the pane keeps calling
    /// [`Pointer::autoscroll`] until it reports the drag is no longer there.
    Autoscroll,
    /// A middle press with no mouse tracking: paste the primary selection
    /// (SPEC-0002 MIDDLE_CLICK_PASTES_PRIMARY). Under tracking the middle
    /// button stays the program's.
    PastePrimary,
}

impl Action {
    /// The gesture opens a reference. The click is then the reference's, so it
    /// must not also hide the document inspector it just opened or revealed.
    pub(crate) fn opens_reference(&self) -> bool {
        matches!(self, Action::Open(_) | Action::ReleaseOpen(..))
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Input {
    pub(crate) event: Event,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) button: Option<Button>,
    modifiers: Modifiers,
    single_click: bool,
    /// FLTK's count of the clicks that followed the first in quick
    /// succession: 1 on a double-click, 2 on a triple-click.
    repeat: i32,
    local_only: bool,
    display_offset: Option<usize>,
    wheel_x: i32,
    wheel_y: i32,
}

impl Pointer {
    /// A reporting program owns unshifted clicks, including right-clicks.
    /// Never change gesture owner midway through a drag.
    pub(crate) fn allows_menu<T>(&self, term: &Term<T>, stopped: bool, state: Shortcut) -> bool {
        self.gesture.is_none()
            && (stopped
                || state.contains(Shortcut::Shift)
                || !mouse_mode(term).intersects(TermMode::MOUSE_MODE))
    }

    /// `input` is the left release that ends a local gesture: a selection's
    /// end (SPEC-0002 §6.7 `selection_end`), read before `route` takes it.
    pub(crate) fn ends_local_gesture(&self, input: Input) -> bool {
        input.event == Event::Released
            && input.button == Some(Button::Left)
            && matches!(self.gesture, Some(Gesture::Local))
    }

    pub fn cancel(&mut self) {
        self.gesture = None;
        self.press_at = None;
        self.shift_press = None;
        self.autoscroll = None;
        self.link.cancel();
        self.hover = None;
        self.link_hover = None;
    }

    pub fn leave(&mut self) {
        self.link.cancel();
        self.hover = None;
        self.link_hover = None;
    }

    /// The reference to highlight under the pointer, if any. A plain click
    /// opens it in every terminal, so the highlight is the same everywhere.
    pub fn link_hover(&self) -> Option<crate::hit_test::LinkSpan> {
        self.link_hover
    }

    /// The recognized reference under the pointer: the hand cursor follows it.
    pub fn link_pointed(&self) -> Option<crate::hit_test::LinkSpan> {
        self.link_hover
    }

    /// The pointer is on a reference while the running program has mouse
    /// tracking on: the status bar explains that the click also reaches the
    /// program and that Shift+click does not.
    pub fn link_under_tracking(&self) -> bool {
        self.link_hover.is_some() && self.link_under_tracking
    }

    fn set_link_hover(&mut self, hover: Option<crate::hit_test::LinkSpan>, reporting: bool) {
        self.link_hover = hover;
        self.link_under_tracking = reporting;
    }

    pub fn release_on_focus_loss<T>(&mut self, term: &Term<T>) -> Option<Vec<u8>> {
        let gesture = self.gesture.take();
        self.cancel();
        let Some(Gesture::Terminal {
            button,
            mode,
            last,
            modifiers,
            ..
        }) = gesture
        else {
            return None;
        };
        if mode != mouse_mode(term) {
            return None;
        }
        terminal_mouse::encode(mode, last, MouseEvent::Release(button), modifiers)
    }
}

impl Input {
    pub(crate) fn matches_viewport<T>(self, term: &Term<T>) -> bool {
        self.display_offset
            .is_none_or(|offset| offset == term.grid().display_offset())
    }

    pub(crate) fn for_stopped_terminal(self) -> Self {
        Self {
            local_only: true,
            ..self
        }
    }

    pub(crate) fn with_event(self, event: Event) -> Self {
        Self { event, ..self }
    }

    pub(crate) fn outside_viewport(self) -> Self {
        Self {
            x: i32::MIN,
            y: i32::MIN,
            single_click: false,
            ..self
        }
    }

    pub(crate) fn capture(event: Event, display_offset: usize) -> Self {
        let state = app::event_state();
        let button = match app::event_button() {
            1 => Some(Button::Left),
            2 => Some(Button::Middle),
            3 => Some(Button::Right),
            _ => None,
        };
        Self {
            event,
            x: app::event_x(),
            y: app::event_y(),
            button,
            modifiers: Modifiers {
                shift: state.contains(Shortcut::Shift),
                alt: state.contains(Shortcut::Alt),
                control: state.contains(Shortcut::Ctrl),
                meta: state.contains(Shortcut::Meta),
            },
            local_only: false,
            display_offset: Some(display_offset),
            single_click: !app::event_clicks() && (event == Event::Push || app::event_is_click()),
            repeat: app::event_clicks_num(),
            wheel_x: app::event_dx_value(),
            wheel_y: app::event_dy_value(),
        }
    }
}

/// The recognized reference under a cell, for the hover highlight and the hand
/// cursor. Display state only: a click decides again from the grid.
fn link_under<T: EventListener>(
    term: &Term<T>,
    position: Option<CellPosition>,
    reporting: bool,
    identifier: &impl Fn(&Term<T>, CellPosition, bool) -> Option<String>,
) -> Option<crate::hit_test::LinkSpan> {
    // The lookup is the explicit one while a program owns the mouse: the
    // reference is marked and shows its hint even though a plain click is the
    // program's. Opening is decided again, with Shift, at press and release.
    position.and_then(|position| {
        identifier(term, position, reporting).and_then(|token| {
            crate::hit_test::candidate_at(
                term,
                position.point.line.0,
                position.point.column.0,
                term.columns(),
            )
            // The piece the identifier named: the whole token, or the
            // slash-separated part of it the click path would open.
            .and_then(|candidate| {
                candidate.accepted_at(position.point.column.0, |text| text == token)
            })
            // Its piece on the row under the pointer, when it wraps.
            .and_then(|candidate| {
                candidate.segment_at(position.point.line.0, position.point.column.0)
            })
        })
    })
}

impl Pointer {
    /// Hover only: update the reference under the pointer without routing the
    /// event. It never reports to the program, never starts or ends a gesture
    /// and never selects, so it is safe for a pane that does not hold the
    /// keyboard, the selection or the reader's attention. A program that owns
    /// the mouse gets the hand and the hint at once and the highlight only
    /// while Shift (the activation gesture) is held, exactly as in `route`.
    pub(crate) fn hover_only<T: EventListener>(
        &mut self,
        term: &Term<T>,
        viewport: Viewport,
        input: Input,
        identifier: impl Fn(&Term<T>, CellPosition, bool) -> Option<String>,
    ) {
        if self.gesture.is_some() || !input.matches_viewport(term) {
            self.link_hover = None;
            return;
        }
        let reporting = !input.local_only && mouse_mode(term).intersects(TermMode::MOUSE_MODE);
        let position = viewport.position(term, input.x, input.y);
        let hover = link_under(term, position, reporting, &identifier);
        self.set_link_hover(hover, reporting);
    }

    pub(crate) fn route<T: EventListener>(
        &mut self,
        term: &mut Term<T>,
        viewport: Viewport,
        input: Input,
        // Returns the reference under a cell, if the caller's own acceptance
        // allows it. The flag is true for the explicit activation gesture
        // (Shift+click while the program has mouse tracking on), where the
        // program's ownership of the plain click must not block the lookup.
        identifier: impl Fn(&Term<T>, CellPosition, bool) -> Option<String>,
    ) -> Action {
        let mode = if input.local_only {
            TermMode::empty()
        } else {
            mouse_mode(term)
        };
        let reporting = mode.intersects(TermMode::MOUSE_MODE);
        if let Some(Gesture::Terminal {
            button,
            mode: original,
            ..
        }) = &self.gesture
        {
            if *original != mode {
                self.gesture = Some(Gesture::Suppressed(*button));
                self.hover = None;
            }
        }
        let position = viewport.position(term, input.x, input.y);
        let viewport_matches = input.matches_viewport(term);
        let plain_click =
            viewport_matches && input.single_click && input.modifiers == Modifiers::default();
        // While a program owns the mouse, its plain click is the program's.
        // A reference opens only on the deliberate gesture: Shift alone.
        let shift_only = input.modifiers
            == Modifiers {
                shift: true,
                ..Modifiers::default()
            };
        let explicit_click = reporting && viewport_matches && input.single_click && shift_only;
        let report = |event, point| {
            terminal_mouse::encode(mode, point, event, input.modifiers)
                .map_or(Action::None, Action::Report)
        };
        match input.event {
            Event::Push => {
                if self.gesture.is_some() || !viewport_matches {
                    return Action::None;
                }
                let (Some(position), Some(button)) = (position, input.button) else {
                    return Action::None;
                };
                if reporting && !input.modifiers.shift {
                    let action = report(MouseEvent::Press(button), position.point);
                    if matches!(action, Action::Report(_)) {
                        // A plain left click on a reference is also an open:
                        // arm it here, decide again at the release.
                        let candidate = if plain_click
                            && button == Button::Left
                            && term.renderable_content().selection.is_none()
                        {
                            identifier(term, position, true)
                        } else {
                            None
                        };
                        let on_link = candidate.is_some();
                        self.link.begin(input.x, input.y, candidate);
                        self.press_at = Some((input.x, input.y));
                        self.armed_explicit = false;
                        self.gesture = Some(Gesture::Terminal {
                            button,
                            mode,
                            last: position.point,
                            modifiers: input.modifiers,
                            on_link,
                        });
                        self.hover = Some(position.point);
                    }
                    return action;
                }
                if button == Button::Middle && !reporting {
                    return Action::PastePrimary;
                }
                if button != Button::Left {
                    return Action::None;
                }
                let had_selection = term.renderable_content().selection.is_some();
                // Shift+click with a selection extends it from its original
                // anchor (SPEC-0002 §6.7 `shift_click`), unless the cell is a
                // reference: that click keeps opening it, as the guide says,
                // and leaves the selection as it was. A Shift press that
                // becomes a drag starts a new selection instead (`Event::Drag`).
                let extend = had_selection && input.single_click && shift_only;
                self.shift_press = extend.then_some(position);
                let candidate = if extend
                    || (!had_selection && ((!reporting && plain_click) || explicit_click))
                {
                    identifier(term, position, explicit_click)
                } else {
                    None
                };
                self.armed_over_selection = extend && candidate.is_some();
                self.link.begin(input.x, input.y, candidate);
                self.press_at = Some((input.x, input.y));
                self.armed_explicit = explicit_click;
                self.gesture = Some(Gesture::Local);
                // On Push, single_click is false only for repeated clicks.
                // A tracked, unshifted press already returned to the program.
                if self.armed_over_selection {
                    return Action::None;
                }
                if extend {
                    terminal_selection::update(term, position);
                } else if input.single_click {
                    terminal_selection::begin(term, position);
                } else if input.repeat >= 2 {
                    terminal_selection::begin_line(term, position);
                } else {
                    terminal_selection::begin_word(term, position);
                }
                Action::Redraw
            }
            Event::Drag => {
                // A Wayland compositor reports pointer motion at sub-pixel
                // resolution, and FLTK turns each report into a drag even when
                // the integer position did not change. A click with a resting
                // hand is a stream of such drags, so a drag counts only once it
                // leaves the click slop around the press.
                if let Some((press_x, press_y)) = self.press_at {
                    if viewport_matches
                        && input.x.abs_diff(press_x) <= CLICK_SLOP
                        && input.y.abs_diff(press_y) <= CLICK_SLOP
                    {
                        return Action::None;
                    }
                    self.press_at = None;
                }
                self.link.cancel();
                self.link_hover = None;
                if !viewport_matches {
                    return Action::None;
                }
                match self.gesture.as_mut() {
                    Some(Gesture::Local) => {
                        // A Shift press over a selection that leaves the slop
                        // was a drag, not the click that extends: the selection
                        // starts again at the pressed cell, and a reference
                        // under it no longer opens.
                        if let Some(pressed) = self.shift_press.take() {
                            terminal_selection::begin(term, pressed);
                            self.armed_over_selection = false;
                        }
                        if let Some(position) = viewport.clamped_position(term, input.x, input.y) {
                            terminal_selection::update(term, position);
                            // Past the top or bottom edge of a primary screen
                            // the view scrolls toward it while the drag is held.
                            self.autoscroll = (viewport.past_edge(term, input.y) != 0
                                && !term.mode().contains(TermMode::ALT_SCREEN))
                            .then_some((input.x, input.y));
                            return if self.autoscroll.is_some() {
                                Action::Autoscroll
                            } else {
                                Action::Redraw
                            };
                        }
                    }
                    Some(Gesture::Terminal {
                        button,
                        last,
                        modifiers,
                        ..
                    }) => {
                        if let Some(position) = position.filter(|position| position.point != *last)
                        {
                            let action = report(MouseEvent::Motion(Some(*button)), position.point);
                            if matches!(
                                report(MouseEvent::Release(*button), position.point),
                                Action::Report(_)
                            ) {
                                *last = position.point;
                                *modifiers = input.modifiers;
                            }
                            return action;
                        }
                    }
                    _ => {}
                }
                Action::None
            }
            Event::Released => {
                let gesture = match &self.gesture {
                    Some(Gesture::Terminal { button, .. } | Gesture::Suppressed(button))
                        if input.button != Some(*button) =>
                    {
                        return Action::None
                    }
                    Some(Gesture::Local) if input.button != Some(Button::Left) => {
                        return Action::None
                    }
                    _ => self.gesture.take(),
                };
                self.press_at = None;
                self.shift_press = None;
                self.autoscroll = None;
                // Whether this release opens is decided by the press (armed with
                // the reference and the kind of click), the slop and the grid
                // under the pointer: not by FLTK's click flag or the modifier
                // state at the release, which differ between X11 and Wayland.
                let explicit_armed = std::mem::take(&mut self.armed_explicit);
                let over_selection = std::mem::take(&mut self.armed_over_selection);
                match gesture {
                    Some(Gesture::Local) => {
                        let candidate = if viewport_matches
                            && (over_selection || term.renderable_content().selection.is_none())
                        {
                            position.and_then(|position| identifier(term, position, explicit_armed))
                        } else {
                            None
                        };
                        if let Some(candidate) = candidate {
                            if self.link.release(input.x, input.y, Some(&candidate)) {
                                return Action::Open(candidate);
                            }
                        }
                        self.link.cancel();
                    }
                    Some(Gesture::Terminal {
                        button,
                        mode,
                        last,
                        on_link,
                        ..
                    }) => {
                        if mode != mouse_mode(term) {
                            self.link.cancel();
                            return Action::None;
                        }
                        let open = if on_link && viewport_matches && button == Button::Left {
                            position
                                .and_then(|position| identifier(term, position, true))
                                .filter(|token| self.link.release(input.x, input.y, Some(token)))
                        } else {
                            None
                        };
                        self.link.cancel();
                        let release = position
                            .filter(|_| viewport_matches)
                            .and_then(|position| {
                                terminal_mouse::encode(
                                    mode,
                                    position.point,
                                    MouseEvent::Release(button),
                                    input.modifiers,
                                )
                            })
                            .or_else(|| {
                                terminal_mouse::encode(
                                    mode,
                                    last,
                                    MouseEvent::Release(button),
                                    input.modifiers,
                                )
                            });
                        return match (release, open) {
                            (Some(bytes), Some(token)) => Action::ReleaseOpen(bytes, token),
                            (Some(bytes), None) => Action::Release(bytes),
                            (None, Some(token)) => Action::Open(token),
                            (None, None) => Action::None,
                        };
                    }
                    _ => {}
                }
                Action::None
            }
            Event::Move if self.gesture.is_none() && viewport_matches => {
                let point = position.map(|position| position.point);
                // The reference under the pointer follows it in every terminal.
                // For a program that owns the mouse the highlight waits for
                // Shift (the activation gesture) while the hand and the hint
                // show at once. It is display state; the click is decided
                // again at press and release.
                let hover = link_under(term, position, reporting, &identifier);
                self.set_link_hover(hover, reporting);
                if point == self.hover {
                    return Action::None;
                }
                let action = point.map_or(Action::None, |point| {
                    report(MouseEvent::Motion(None), point)
                });
                self.hover = if matches!(action, Action::Report(_)) {
                    point
                } else {
                    None
                };
                action
            }
            Event::MouseWheel if self.gesture.is_none() && position.is_some() => {
                self.link.cancel();
                self.hover = None;
                self.link_hover = None;
                if reporting && !input.modifiers.shift {
                    if !viewport_matches {
                        return Action::None;
                    }
                    // One bounded input chunk per event, including diagonal trackpad motion.
                    let Some(position) = position else {
                        return Action::None;
                    };
                    let mut bytes = Vec::new();
                    for (steps, negative, positive) in [
                        (input.wheel_y, WheelDirection::Up, WheelDirection::Down),
                        (input.wheel_x, WheelDirection::Left, WheelDirection::Right),
                    ] {
                        let direction = if steps < 0 { negative } else { positive };
                        if let Action::Report(sequence) =
                            report(MouseEvent::Wheel(direction), position.point)
                        {
                            for _ in 0..steps.unsigned_abs().min(32) {
                                bytes.extend_from_slice(&sequence);
                            }
                        }
                    }
                    if !bytes.is_empty() {
                        return Action::Report(bytes);
                    }
                } else if !input.local_only
                    && term
                        .mode()
                        .contains(TermMode::ALT_SCREEN | TermMode::ALTERNATE_SCROLL)
                    && !input.modifiers.shift
                {
                    if !viewport_matches {
                        return Action::None;
                    }
                    // The pinned Alacritty frontend uses application cursor
                    // sequences for alternate scroll, independently of DECCKM.
                    let mut bytes = Vec::new();
                    for (steps, negative, positive) in
                        [(input.wheel_y, b'A', b'B'), (input.wheel_x, b'D', b'C')]
                    {
                        let final_byte = if steps < 0 { negative } else { positive };
                        for _ in 0..steps.unsigned_abs().min(32) {
                            bytes.extend_from_slice(&[27, b'O', final_byte]);
                        }
                    }
                    if !bytes.is_empty() {
                        return Action::Report(bytes);
                    }
                } else if !term.mode().contains(TermMode::ALT_SCREEN) && input.wheel_y != 0 {
                    terminal_selection::scroll(term, Scroll::Delta(-input.wheel_y.clamp(-32, 32)));
                    return Action::Redraw;
                }
                Action::None
            }
            _ => Action::None,
        }
    }
}

impl Pointer {
    /// One tick of a drag held past the grid's top or bottom edge: scroll the
    /// view one line toward that edge and extend the selection to the row now
    /// under the edge. Returns whether the drag is still held there; the pane's
    /// repeating tick stops once it is not (a release, a cancel, a drag back
    /// inside, a switch to the alternate screen).
    pub(crate) fn autoscroll<T: EventListener>(
        &mut self,
        term: &mut Term<T>,
        viewport: Viewport,
    ) -> bool {
        let Some((x, y)) = self.autoscroll else {
            return false;
        };
        let direction = viewport.past_edge(term, y);
        if !matches!(self.gesture, Some(Gesture::Local))
            || direction == 0
            || term.mode().contains(TermMode::ALT_SCREEN)
        {
            self.autoscroll = None;
            return false;
        }
        terminal_selection::scroll(term, Scroll::Delta(-direction));
        if let Some(position) = viewport.clamped_position(term, x, y) {
            terminal_selection::update(term, position);
        }
        true
    }
}

fn mouse_mode<T>(term: &Term<T>) -> TermMode {
    *term.mode() & (TermMode::MOUSE_MODE | TermMode::SGR_MOUSE | TermMode::UTF8_MOUSE)
}

pub(crate) fn offscreen_viewport_fixture() {
    use fltk::{frame::Frame, prelude::*, window::Window};

    let window = Window::new(0, 0, 400, 180, "Terminal pointer viewport");
    let frame = Frame::new(10, 10, 360, 68, "");
    let mut status = Frame::new(10, 96, 360, 28, "");
    window.end();
    let size = crate::TermSize::new(40, 4);
    let mut term = Term::new(
        alacritty_terminal::term::Config::default(),
        &size,
        crate::EventSink::default(),
    );
    let viewport = Viewport::new(frame.x(), frame.y(), frame.w(), frame.h(), 9, 17);
    let mut parser = crate::session_processor();
    for row in 0..12 {
        parser.advance(&mut term, format!("Historical row {row:02}\r\n").as_bytes());
    }
    let input = |event, x, display_offset| Input {
        event,
        x,
        y: 18,
        button: Some(Button::Left),
        modifiers: Modifiers::default(),
        single_click: true,
        repeat: 0,
        local_only: false,
        display_offset: Some(display_offset),
        wheel_x: 0,
        wheel_y: -3,
    };
    terminal_selection::scroll(&mut term, Scroll::Top);
    let historical = term.grid().display_offset();
    assert!(historical > 0);
    let mut pointer = Pointer::default();
    let stale_push = input(Event::Push, 12, historical);
    terminal_selection::scroll(&mut term, Scroll::Bottom);
    assert_eq!(
        pointer.route(&mut term, viewport, stale_push, |_, _, _| None),
        Action::None
    );
    assert!(term.selection.is_none());

    terminal_selection::scroll(&mut term, Scroll::Top);
    for (event, x) in [(Event::Push, 12), (Event::Drag, 95)] {
        assert_eq!(
            pointer.route(
                &mut term,
                viewport,
                input(event, x, historical),
                |_, _, _| { None }
            ),
            Action::Redraw
        );
    }
    let selected = terminal_selection::copy_text(&term).unwrap().unwrap();
    terminal_selection::scroll(&mut term, Scroll::Bottom);
    assert_eq!(
        pointer.route(
            &mut term,
            viewport,
            input(Event::Drag, 135, historical),
            |_, _, _| None
        ),
        Action::None
    );
    assert_eq!(
        pointer.route(
            &mut term,
            viewport,
            input(Event::Released, 135, historical),
            |_, _, _| None
        ),
        Action::None
    );
    assert_eq!(
        terminal_selection::copy_text(&term).unwrap(),
        Some(selected)
    );
    term.selection = None;

    parser.advance(&mut term, b"\x1b[?1003h\x1b[?1006h");
    let stale_hover = pointer.route(
        &mut term,
        viewport,
        input(Event::Move, 12, historical),
        |_, _, _| None,
    );
    let stale_wheel = pointer.route(
        &mut term,
        viewport,
        input(Event::MouseWheel, 12, historical),
        |_, _, _| None,
    );
    assert_eq!(stale_hover, Action::None);
    assert_eq!(stale_wheel, Action::None);

    assert_eq!(
        pointer.route(&mut term, viewport, input(Event::Push, 12, 0), |_, _, _| {
            None
        }),
        Action::Report(b"\x1b[<0;1;1M".to_vec())
    );
    terminal_selection::scroll(&mut term, Scroll::Top);
    assert_eq!(
        pointer.route(
            &mut term,
            viewport,
            input(Event::Released, 95, 0),
            |_, _, _| None
        ),
        Action::Release(b"\x1b[<0;1;1m".to_vec())
    );

    parser.advance(&mut term, b"\x1b[?1003l");
    terminal_selection::scroll(&mut term, Scroll::Bottom);
    assert_eq!(
        pointer.route(
            &mut term,
            viewport,
            input(Event::MouseWheel, 12, historical),
            |_, _, _| None
        ),
        Action::Redraw
    );
    assert_eq!(term.grid().display_offset(), 3);
    parser.advance(&mut term, b"\x1b[?1049h\x1b[?1007h");
    assert_eq!(
        pointer.route(
            &mut term,
            viewport,
            input(Event::MouseWheel, 12, historical),
            |_, _, _| None
        ),
        Action::None
    );
    status.set_label("Stale pointer coordinates ignored");
    assert!(status.label().contains("ignored"));
    println!("Offscreen terminal pointer viewport fixture passed");
    assert!(!window.shown());
}

#[cfg(test)]
#[path = "terminal_pointer_tests.rs"]
mod terminal_pointer_tests;
