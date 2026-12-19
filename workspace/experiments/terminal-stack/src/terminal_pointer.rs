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
mod tests {
    use super::*;
    use crate::{hit_test, ClipboardPaste, Session};
    use alacritty_terminal::{
        event::VoidListener,
        term::{test::TermSize, Config},
        vte::ansi::Processor,
    };

    fn pointer_event(event: Event, x: i32, y: i32) -> Input {
        Input {
            event,
            x,
            y,
            button: Some(Button::Left),
            modifiers: Modifiers::default(),
            single_click: true,
            repeat: 0,
            local_only: false,
            display_offset: None,
            wheel_x: 0,
            wheel_y: 0,
        }
    }

    fn route<T: EventListener>(pointer: &mut Pointer, term: &mut Term<T>, input: Input) -> Action {
        let viewport = Viewport::new(100, 200, 720, 408, 9, 17);
        pointer.route(term, viewport, input, |term, position, explicit| {
            let (line, column) = (position.point.line.0, position.point.column.0);
            if explicit {
                hit_test::candidate_at(term, line, column, 80)
            } else {
                hit_test::link_candidate_at(term, line, column, 80)
            }
            .map(|candidate| candidate.text)
        })
    }

    fn with_modifiers(mut input: Input, shift: bool) -> Input {
        input.modifiers = Modifiers {
            shift,
            ..Modifiers::default()
        };
        input
    }

    // Row 0 ends with a hard break, so "ADR-034" at columns 1..8 is a complete
    // token. The viewport puts column 1 at x 109 and row 0 at y 202.
    fn screen_with_reference() -> (Term<VoidListener>, Pointer) {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b" ADR-034 \r\n$ ");
        (term, Pointer::default())
    }

    #[test]
    fn hover_marks_the_reference_under_a_plain_pointer() {
        let (mut term, mut pointer) = screen_with_reference();
        route(
            &mut pointer,
            &mut term,
            pointer_event(Event::Move, 109, 202),
        );
        let span = pointer.link_hover().expect("hover on ADR-034");
        assert_eq!((span.line, span.start, span.end), (0, 1, 8));
        // Off the token: the highlight goes away.
        route(
            &mut pointer,
            &mut term,
            pointer_event(Event::Move, 300, 202),
        );
        assert!(pointer.link_hover().is_none());
        // Leaving the pane clears it.
        route(
            &mut pointer,
            &mut term,
            pointer_event(Event::Move, 109, 202),
        );
        assert!(pointer.link_hover().is_some());
        pointer.leave();
        assert!(pointer.link_hover().is_none());
    }

    fn hover<T: EventListener>(pointer: &mut Pointer, term: &Term<T>, input: Input) {
        let viewport = Viewport::new(100, 200, 720, 408, 9, 17);
        pointer.hover_only(term, viewport, input, |term, position, explicit| {
            let (line, column) = (position.point.line.0, position.point.column.0);
            if explicit {
                hit_test::candidate_at(term, line, column, 80)
            } else {
                hit_test::link_candidate_at(term, line, column, 80)
            }
            .map(|candidate| candidate.text)
        });
    }

    #[test]
    fn hover_only_marks_a_reference_without_routing_anything() {
        // This is what an unfocused or unselected pane uses: the highlight and
        // the hand follow the pointer, and nothing else happens.
        let (term, mut pointer) = screen_with_reference();
        hover(&mut pointer, &term, pointer_event(Event::Move, 109, 202));
        let span = pointer.link_hover().expect("hover on ADR-034");
        assert_eq!((span.line, span.start, span.end), (0, 1, 8));
        // It started no gesture: a press afterwards is still a fresh press.
        assert!(pointer.gesture.is_none());
        hover(&mut pointer, &term, pointer_event(Event::Move, 300, 202));
        assert!(pointer.link_hover().is_none());
    }

    #[test]
    fn hover_only_marks_a_reference_under_a_program_that_owns_the_mouse() {
        let (mut term, mut pointer) = screen_with_reference();
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"\x1b[?1003h\x1b[?1006h");
        hover(&mut pointer, &term, pointer_event(Event::Move, 109, 202));
        assert!(pointer.link_hover().is_some());
        assert!(pointer.link_under_tracking());
    }

    #[test]
    fn hover_only_never_disturbs_a_press_in_progress() {
        let (mut term, mut pointer) = screen_with_reference();
        route(
            &mut pointer,
            &mut term,
            pointer_event(Event::Push, 109, 202),
        );
        assert!(pointer.gesture.is_some());
        hover(&mut pointer, &term, pointer_event(Event::Move, 109, 202));
        // The gesture is still the pane's own and no hover is shown during it.
        assert!(pointer.gesture.is_some());
        assert!(pointer.link_hover().is_none());
    }

    #[test]
    fn a_program_that_owns_the_mouse_has_its_reference_highlighted_pointed_and_hinted() {
        // A plain click opens it, so it is marked exactly as in a plain shell,
        // and the hint says the click also reaches the program.
        let (mut term, mut pointer) = screen_with_reference();
        let mut parser: Processor = Processor::new();
        parser.advance(
            &mut term,
            b"\x1b[?1049h\x1b[?1000h\x1b[?1006h\x1b[H ADR-034 ",
        );
        for hover_only in [false, true] {
            pointer.leave();
            let plain = pointer_event(Event::Move, 109, 202);
            if hover_only {
                hover(&mut pointer, &term, plain);
            } else {
                route(&mut pointer, &mut term, plain);
            }
            let span = pointer.link_pointed().expect("pointed at ADR-034");
            assert_eq!((span.line, span.start, span.end), (0, 1, 8));
            assert!(pointer.link_under_tracking(), "hint under tracking");
            assert_eq!(pointer.link_hover(), pointer.link_pointed());
            // Off the reference nothing is pointed at and no hint is owed.
            let off = pointer_event(Event::Move, 400, 202);
            if hover_only {
                hover(&mut pointer, &term, off);
            } else {
                route(&mut pointer, &mut term, off);
            }
            assert!(pointer.link_pointed().is_none());
            assert!(!pointer.link_under_tracking());
        }
    }

    #[test]
    fn a_slash_form_hovers_and_opens_only_the_part_the_recognizer_accepts() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(
            &mut term,
            b"\x1b[?1000h\x1b[?1006h (Increment behind SPEC-0004/0008)\r\n$ ",
        );
        let accept = |text: &str| text.starts_with("SPEC-") && !text.contains('/');
        let identifier = |term: &Term<VoidListener>, position: CellPosition, explicit: bool| {
            let (line, column) = (position.point.line.0, position.point.column.0);
            let found = if explicit {
                hit_test::candidate_at(term, line, column, 80)
            } else {
                hit_test::link_candidate_at(term, line, column, 80)
            };
            found
                .and_then(|candidate| candidate.accepted_at(column, accept))
                .map(|candidate| candidate.text)
        };
        let viewport = Viewport::new(100, 200, 720, 408, 9, 17);
        let mut pointer = Pointer::default();
        // SPEC-0004 starts at column 19: x = 100 + 19 * 9 + 2.
        let on_part = pointer_event(Event::Move, 100 + 19 * 9 + 2, 202);
        pointer.route(&mut term, viewport, on_part, identifier);
        let span = pointer
            .link_pointed()
            .expect("the accepted part is pointed at");
        assert_eq!((span.start, span.end), (19, 28));
        // The refused remainder after the slash is not a reference.
        let on_rest = pointer_event(Event::Move, 100 + 30 * 9 + 2, 202);
        pointer.route(&mut term, viewport, on_rest, identifier);
        assert!(pointer.link_pointed().is_none());
        // Shift+click on the part opens exactly it.
        let mut press = with_modifiers(pointer_event(Event::Push, 100 + 19 * 9 + 2, 202), true);
        pointer.route(&mut term, viewport, press, identifier);
        press.event = Event::Released;
        assert_eq!(
            pointer.route(&mut term, viewport, press, identifier),
            Action::Open("SPEC-0004".into())
        );
    }

    #[test]
    fn a_plain_shell_needs_no_hint() {
        let (mut term, mut pointer) = screen_with_reference();
        route(
            &mut pointer,
            &mut term,
            pointer_event(Event::Move, 109, 202),
        );
        assert!(pointer.link_hover().is_some());
        assert!(pointer.link_pointed().is_some());
        assert!(!pointer.link_under_tracking());
    }

    #[test]
    fn ctrl_click_is_not_an_activation_alias_because_the_program_receives_it() {
        // Ctrl is bit 16 of the xterm button code, so the program is told
        // about Ctrl+click and keeps it; only Shift (which xterm itself
        // reserves for the terminal's own selection) opens a reference.
        let (mut term, mut pointer) = screen_with_reference();
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"\x1b[?1000h\x1b[?1006h");
        let mut ctrl = pointer_event(Event::Push, 109, 202);
        ctrl.modifiers.control = true;
        assert!(matches!(
            route(&mut pointer, &mut term, ctrl),
            Action::Report(_)
        ));
        ctrl.event = Event::Released;
        assert!(!matches!(
            route(&mut pointer, &mut term, ctrl),
            Action::Open(_)
        ));
    }

    fn tracking_screen() -> (Term<VoidListener>, Pointer) {
        let (mut term, pointer) = screen_with_reference();
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"\x1b[?1000h\x1b[?1006h");
        (term, pointer)
    }

    #[test]
    fn plain_click_on_a_reference_under_tracking_opens_it_and_still_reaches_the_program() {
        let (mut term, mut pointer) = tracking_screen();
        // The press is the program's mouse report.
        assert!(matches!(
            route(&mut pointer, &mut term, pointer_event(Event::Push, 109, 202)),
            Action::Report(_)
        ));
        // The release is reported too, and the reference opens as well.
        match route(&mut pointer, &mut term, pointer_event(Event::Released, 109, 202)) {
            Action::ReleaseOpen(bytes, token) => {
                assert!(!bytes.is_empty());
                assert_eq!(token, "ADR-034");
            }
            other => panic!("expected release and open, got {other:?}"),
        }
        // A second click behaves the same: nothing is left armed or stuck.
        assert!(matches!(
            route(&mut pointer, &mut term, pointer_event(Event::Push, 109, 202)),
            Action::Report(_)
        ));
        assert!(matches!(
            route(&mut pointer, &mut term, pointer_event(Event::Released, 109, 202)),
            Action::ReleaseOpen(..)
        ));
    }

    #[test]
    fn shift_click_under_tracking_opens_without_telling_the_program() {
        let (mut term, mut pointer) = tracking_screen();
        let push = route(
            &mut pointer,
            &mut term,
            with_modifiers(pointer_event(Event::Push, 109, 202), true),
        );
        assert!(!matches!(push, Action::Report(_)), "{push:?}");
        assert_eq!(
            route(
                &mut pointer,
                &mut term,
                with_modifiers(pointer_event(Event::Released, 109, 202), true)
            ),
            Action::Open("ADR-034".into())
        );
    }

    /// `route` for a console whose links are the printed project paths (here:
    /// anything under `src/`), accepted the way the pane accepts them: the whole
    /// token, position suffix included.
    fn route_paths<T: EventListener>(pointer: &mut Pointer, term: &mut Term<T>, input: Input) -> Action {
        let viewport = Viewport::new(100, 200, 720, 408, 9, 17);
        let paths = |text: &str| text.starts_with("src/");
        pointer.route(term, viewport, input, |term, position, explicit| {
            let (line, column) = (position.point.line.0, position.point.column.0);
            if explicit {
                hit_test::candidate_at(term, line, column, 80)
            } else {
                hit_test::link_candidate_at(term, line, column, 80)
            }
            .and_then(|candidate| candidate.accepted_at(column, paths))
            .map(|candidate| candidate.text)
        })
    }

    #[test]
    fn a_printed_path_opens_like_a_reference_under_mouse_tracking() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b" src/lib.rs:12, \r\n$ \x1b[?1000h\x1b[?1006h");
        let mut pointer = Pointer::default();
        // A plain click: the program gets the press and the release, and the
        // path opens at its line (the `,` is not part of it).
        assert!(matches!(
            route_paths(&mut pointer, &mut term, pointer_event(Event::Push, 109, 202)),
            Action::Report(_)
        ));
        match route_paths(&mut pointer, &mut term, pointer_event(Event::Released, 109, 202)) {
            Action::ReleaseOpen(bytes, token) => {
                assert!(!bytes.is_empty());
                assert_eq!(token, "src/lib.rs:12");
            }
            other => panic!("expected release and open, got {other:?}"),
        }
        // Shift+click opens alone: nothing reaches the program.
        let push = route_paths(
            &mut pointer,
            &mut term,
            with_modifiers(pointer_event(Event::Push, 109, 202), true),
        );
        assert!(!matches!(push, Action::Report(_)), "{push:?}");
        assert_eq!(
            route_paths(
                &mut pointer,
                &mut term,
                with_modifiers(pointer_event(Event::Released, 109, 202), true)
            ),
            Action::Open("src/lib.rs:12".into())
        );
        // A click on the prose beside the path is the program's alone.
        assert!(matches!(
            route_paths(&mut pointer, &mut term, pointer_event(Event::Push, 109 + 9 * 14, 202)),
            Action::Report(_)
        ));
        assert!(matches!(
            route_paths(&mut pointer, &mut term, pointer_event(Event::Released, 109 + 9 * 14, 202)),
            Action::Release(_)
        ));
    }

    #[test]
    fn a_printed_path_opens_on_a_plain_click_without_tracking() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b" src/lib.rs \r\n$ ");
        let mut pointer = Pointer::default();
        route_paths(&mut pointer, &mut term, pointer_event(Event::Push, 118, 202));
        assert_eq!(
            route_paths(&mut pointer, &mut term, pointer_event(Event::Released, 118, 202)),
            Action::Open("src/lib.rs".into())
        );
    }

    #[test]
    fn a_drag_that_starts_on_a_reference_reports_but_does_not_open() {
        let (mut term, mut pointer) = tracking_screen();
        assert!(matches!(
            route(&mut pointer, &mut term, pointer_event(Event::Push, 109, 202)),
            Action::Report(_)
        ));
        route(&mut pointer, &mut term, pointer_event(Event::Drag, 200, 202));
        // Released well away from the press: only the release report.
        assert!(matches!(
            route(&mut pointer, &mut term, pointer_event(Event::Released, 200, 202)),
            Action::Release(_)
        ));
        // Released back on the reference after leaving it: still a drag.
        route(&mut pointer, &mut term, pointer_event(Event::Push, 109, 202));
        route(&mut pointer, &mut term, pointer_event(Event::Drag, 250, 202));
        assert!(matches!(
            route(&mut pointer, &mut term, pointer_event(Event::Released, 109, 202)),
            Action::Release(_)
        ));
    }

    // What a Wayland compositor delivers for one click of a resting hand: the
    // pointer moves at sub-pixel resolution, so FLTK sends drags at the same
    // integer position (or one pixel off), and for a slow click it reports no
    // click at the release. None of that may change what the click does.
    fn jittery_click(
        pointer: &mut Pointer,
        term: &mut Term<VoidListener>,
        press: Input,
        jitter: &[(i32, i32)],
        mut release: Input,
    ) -> Action {
        route(pointer, term, press);
        for (dx, dy) in jitter {
            let mut drag = pointer_event(Event::Drag, press.x + dx, press.y + dy);
            drag.modifiers = press.modifiers;
            assert_eq!(route(pointer, term, drag), Action::None);
        }
        release.event = Event::Released;
        route(pointer, term, release)
    }

    #[test]
    fn sub_pixel_drags_around_a_plain_click_do_not_stop_it_opening_in_a_shell() {
        let (mut term, mut pointer) = screen_with_reference();
        let jitter = [(0, 0), (0, 0), (1, 0), (0, 1), (-1, 1), (0, 0)];
        let mut release = pointer_event(Event::Released, 109, 202);
        // Wayland: a click held past FLTK's click time is no longer "a click",
        // and no Move preceded the press.
        release.single_click = false;
        let action = jittery_click(
            &mut pointer,
            &mut term,
            pointer_event(Event::Push, 109, 202),
            &jitter,
            release,
        );
        assert_eq!(action, Action::Open("ADR-034".into()));
        assert!(action.opens_reference());
        assert!(term.renderable_content().selection.is_none());
    }

    #[test]
    fn sub_pixel_drags_around_a_plain_click_do_not_stop_it_opening_under_tracking() {
        let (mut term, mut pointer) = tracking_screen();
        let jitter = [(0, 0), (0, 0), (1, 0), (0, 0), (0, -1)];
        for release_clicks in [true, false] {
            let mut release = pointer_event(Event::Released, 109, 202);
            release.single_click = release_clicks;
            match jittery_click(
                &mut pointer,
                &mut term,
                pointer_event(Event::Push, 109, 202),
                &jitter,
                release,
            ) {
                Action::ReleaseOpen(bytes, token) => {
                    assert!(!bytes.is_empty(), "the program still gets its release");
                    assert_eq!(token, "ADR-034");
                }
                other => panic!("expected release and open, got {other:?}"),
            }
        }
    }

    #[test]
    fn shift_click_opens_alone_whatever_the_shift_timing_at_the_release() {
        // Shift may be let go just before the button on one compositor, or
        // sampled late on another: the press says what the click was.
        for shift_at_release in [true, false] {
            let (mut term, mut pointer) = tracking_screen();
            let press = with_modifiers(pointer_event(Event::Push, 109, 202), true);
            assert!(!matches!(
                route(&mut pointer, &mut term, press),
                Action::Report(_)
            ));
            let mut release = with_modifiers(
                pointer_event(Event::Released, 109, 202),
                shift_at_release,
            );
            release.single_click = false;
            assert_eq!(
                route(&mut pointer, &mut term, release),
                Action::Open("ADR-034".into()),
                "shift at release: {shift_at_release}"
            );
        }
    }

    #[test]
    fn a_stationary_click_with_no_preceding_move_opens_in_every_mode() {
        // The first event of a click may be the press itself (no Move first).
        let (mut term, mut pointer) = screen_with_reference();
        route(&mut pointer, &mut term, pointer_event(Event::Push, 109, 202));
        assert_eq!(
            route(&mut pointer, &mut term, pointer_event(Event::Released, 109, 202)),
            Action::Open("ADR-034".into())
        );
        let (mut term, mut pointer) = tracking_screen();
        route(&mut pointer, &mut term, pointer_event(Event::Push, 109, 202));
        assert!(matches!(
            route(&mut pointer, &mut term, pointer_event(Event::Released, 109, 202)),
            Action::ReleaseOpen(..)
        ));
    }

    #[test]
    fn a_drag_past_the_slop_is_still_a_drag_and_never_comes_back_to_a_click() {
        for tracking in [false, true] {
            let (mut term, mut pointer) = if tracking {
                tracking_screen()
            } else {
                screen_with_reference()
            };
            route(&mut pointer, &mut term, pointer_event(Event::Push, 109, 202));
            // Within the slop: nothing. Past it: the drag begins.
            route(&mut pointer, &mut term, pointer_event(Event::Drag, 111, 202));
            route(&mut pointer, &mut term, pointer_event(Event::Drag, 140, 202));
            // Returning to the press point does not undo the drag.
            route(&mut pointer, &mut term, pointer_event(Event::Drag, 109, 202));
            let action = route(
                &mut pointer,
                &mut term,
                pointer_event(Event::Released, 109, 202),
            );
            assert!(!action.opens_reference(), "tracking {tracking}: {action:?}");
        }
    }

    #[test]
    fn a_jittery_click_off_a_reference_selects_nothing_so_it_may_hide_the_inspector() {
        // The release of a plain terminal click notes it for the hide-the-
        // inspector preference only while nothing is selected.
        let (mut term, mut pointer) = screen_with_reference();
        let release = pointer_event(Event::Released, 400, 202);
        let action = jittery_click(
            &mut pointer,
            &mut term,
            pointer_event(Event::Push, 400, 202),
            &[(0, 0), (1, 0), (0, 0), (0, 1)],
            release,
        );
        assert!(!action.opens_reference());
        assert!(term.renderable_content().selection.is_none());
    }

    #[test]
    fn a_click_off_a_reference_or_with_another_button_only_reports() {
        let (mut term, mut pointer) = tracking_screen();
        assert!(matches!(
            route(&mut pointer, &mut term, pointer_event(Event::Push, 400, 202)),
            Action::Report(_)
        ));
        assert!(matches!(
            route(&mut pointer, &mut term, pointer_event(Event::Released, 400, 202)),
            Action::Release(_)
        ));
        for button in [Button::Right, Button::Middle] {
            let mut push = pointer_event(Event::Push, 109, 202);
            push.button = Some(button);
            assert!(matches!(
                route(&mut pointer, &mut term, push),
                Action::Report(_)
            ));
            let mut release = pointer_event(Event::Released, 109, 202);
            release.button = Some(button);
            assert!(matches!(
                route(&mut pointer, &mut term, release),
                Action::Release(_)
            ));
        }
    }

    #[test]
    fn an_opening_click_is_never_a_hide_click_but_every_other_release_is() {
        // The inspector-hiding preference notes a plain terminal click on
        // release unless the click opened a reference: in a plain shell, under
        // tracking, with Shift, so the open is not undone in the same gesture.
        let (mut term, mut pointer) = screen_with_reference();
        route(&mut pointer, &mut term, pointer_event(Event::Push, 109, 202));
        assert!(route(&mut pointer, &mut term, pointer_event(Event::Released, 109, 202))
            .opens_reference());
        let (mut term, mut pointer) = tracking_screen();
        route(&mut pointer, &mut term, pointer_event(Event::Push, 109, 202));
        assert!(route(&mut pointer, &mut term, pointer_event(Event::Released, 109, 202))
            .opens_reference());
        route(&mut pointer, &mut term, with_modifiers(pointer_event(Event::Push, 109, 202), true));
        assert!(route(
            &mut pointer,
            &mut term,
            with_modifiers(pointer_event(Event::Released, 109, 202), true)
        )
        .opens_reference());
        // Off a reference the release does not open, so it may hide.
        route(&mut pointer, &mut term, pointer_event(Event::Push, 400, 202));
        assert!(!route(&mut pointer, &mut term, pointer_event(Event::Released, 400, 202))
            .opens_reference());
    }

    #[test]
    fn a_program_that_drops_mouse_tracking_mid_click_opens_nothing_and_sticks_nothing() {
        let (mut term, mut pointer) = tracking_screen();
        route(&mut pointer, &mut term, pointer_event(Event::Push, 109, 202));
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"\x1b[?1000l");
        assert!(!route(&mut pointer, &mut term, pointer_event(Event::Released, 109, 202))
            .opens_reference());
        // The next click is a fresh, plain-shell click on the reference.
        route(&mut pointer, &mut term, pointer_event(Event::Push, 109, 202));
        assert!(route(&mut pointer, &mut term, pointer_event(Event::Released, 109, 202))
            .opens_reference());
    }

    #[test]
    fn the_wheel_over_a_reference_is_unchanged_under_tracking() {
        let (mut term, mut pointer) = tracking_screen();
        let mut wheel = pointer_event(Event::MouseWheel, 109, 202);
        wheel.wheel_y = 1;
        assert!(matches!(
            route(&mut pointer, &mut term, wheel),
            Action::Report(_)
        ));
    }

    #[test]
    fn shift_click_with_other_modifiers_or_off_a_reference_opens_nothing() {
        let (mut term, mut pointer) = screen_with_reference();
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"\x1b[?1000h\x1b[?1006h");
        let mut chord = with_modifiers(pointer_event(Event::Push, 109, 202), true);
        chord.modifiers.control = true;
        route(&mut pointer, &mut term, chord);
        chord.event = Event::Released;
        assert!(!matches!(
            route(&mut pointer, &mut term, chord),
            Action::Open(_)
        ));
        // Shift+click on plain text, not a reference.
        route(
            &mut pointer,
            &mut term,
            with_modifiers(pointer_event(Event::Push, 400, 202), true),
        );
        assert!(!matches!(
            route(
                &mut pointer,
                &mut term,
                with_modifiers(pointer_event(Event::Released, 400, 202), true)
            ),
            Action::Open(_)
        ));
    }

    /// Row 0 holds the printed path " src/lib.rs ", the one reference
    /// `route_paths` accepts; rows 1 to 23 read ROW0001 to ROW0023, plain text.
    /// `tracking` turns on button-event mouse tracking (SGR).
    fn screen_of_rows(tracking: bool) -> (Term<VoidListener>, Pointer) {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let rows: Vec<String> = (1..24).map(|row| format!("ROW{row:04}")).collect();
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, format!(" src/lib.rs \r\n{}", rows.join("\r\n")).as_bytes());
        if tracking {
            parser.advance(&mut term, b"\x1b[?1002h\x1b[?1006h");
        }
        (term, Pointer::default())
    }

    /// A Shift-held left press at `from`, one drag to `to`, the release there,
    /// through `route_paths`; the actions the three events returned.
    fn shift_drag(
        pointer: &mut Pointer,
        term: &mut Term<VoidListener>,
        from: (i32, i32),
        to: (i32, i32),
    ) -> Vec<Action> {
        [(Event::Push, from), (Event::Drag, to), (Event::Released, to)]
            .into_iter()
            .map(|(event, (x, y))| {
                route_paths(pointer, term, with_modifiers(pointer_event(event, x, y), true))
            })
            .collect()
    }

    /// The left and the right half of a cell (cells are 9 x 17 from (100, 200)).
    fn cell_left(column: i32, row: i32) -> (i32, i32) {
        (100 + column * 9 + 1, 200 + row * 17 + 8)
    }

    fn cell_right(column: i32, row: i32) -> (i32, i32) {
        (100 + column * 9 + 8, 200 + row * 17 + 8)
    }

    #[test]
    fn a_shift_drag_over_a_selection_under_tracking_starts_a_new_selection() {
        // SPEC-0002 SHIFT_DRAG_STARTS_A_NEW_SELECTION: a Shift press that
        // leaves the click slop is a drag, so it selects anew; under tracking
        // it is the only local selection gesture. Measured: ROW0003-4 selected,
        // then a Shift+drag over ROW0020-21 copied ROW0003 to ROW0021.
        for tracking in [true, false] {
            let (mut term, mut pointer) = screen_of_rows(tracking);
            shift_drag(&mut pointer, &mut term, cell_left(0, 3), cell_right(6, 4));
            assert_eq!(
                terminal_selection::copy_text(&term),
                Ok(Some("ROW0003\nROW0004".into())),
                "tracking {tracking}: the first selection"
            );
            let actions = shift_drag(&mut pointer, &mut term, cell_left(0, 20), cell_right(6, 21));
            assert_eq!(
                terminal_selection::copy_text(&term),
                Ok(Some("ROW0020\nROW0021".into())),
                "tracking {tracking}: the Shift+drag must replace the selection, not extend it"
            );
            assert!(
                !actions.iter().any(|action| matches!(action, Action::Report(_) | Action::Release(_))),
                "tracking {tracking}: the program was told of a local gesture: {actions:?}"
            );
        }
    }

    #[test]
    fn a_shift_click_on_a_reference_over_a_selection_opens_it_and_keeps_the_selection() {
        // SPEC-0002 SHIFT_CLICK_EXTENDS_THE_SELECTION (AC-23): a Shift click on
        // a reference opens it alone and the selection stays as it was.
        for tracking in [true, false] {
            let (mut term, mut pointer) = screen_of_rows(tracking);
            shift_drag(&mut pointer, &mut term, cell_left(0, 3), cell_right(6, 4));
            let selected = terminal_selection::copy_text(&term);
            assert_eq!(selected, Ok(Some("ROW0003\nROW0004".into())));
            let on_path = |event| with_modifiers(pointer_event(event, 118, 202), true);
            route_paths(&mut pointer, &mut term, on_path(Event::Push));
            assert_eq!(
                route_paths(&mut pointer, &mut term, on_path(Event::Released)),
                Action::Open("src/lib.rs".into()),
                "tracking {tracking}"
            );
            assert_eq!(terminal_selection::copy_text(&term), selected, "tracking {tracking}");
        }
    }

    #[test]
    fn dragging_to_select_clears_the_hover_and_never_opens() {
        let (mut term, mut pointer) = screen_with_reference();
        route(
            &mut pointer,
            &mut term,
            pointer_event(Event::Move, 109, 202),
        );
        assert!(pointer.link_hover().is_some());
        route(
            &mut pointer,
            &mut term,
            pointer_event(Event::Push, 109, 202),
        );
        route(
            &mut pointer,
            &mut term,
            pointer_event(Event::Drag, 160, 202),
        );
        assert!(pointer.link_hover().is_none());
        assert!(!matches!(
            route(
                &mut pointer,
                &mut term,
                pointer_event(Event::Released, 160, 202)
            ),
            Action::Open(_)
        ));
    }

    #[test]
    fn queued_click_resolves_before_fresh_terminal_output() {
        use std::{cell::RefCell, rc::Rc};

        let term = Rc::new(RefCell::new(Term::new(
            Config::default(),
            &TermSize::new(80, 24),
            VoidListener,
        )));
        let pointer = Rc::new(RefCell::new(Pointer::default()));
        let mut parser: Processor = Processor::new();
        parser.advance(&mut *term.borrow_mut(), b" ADR-034 ");
        let opened = Rc::new(RefCell::new(None));
        let paste = ClipboardPaste::default();
        let queue_state = Rc::new(crate::PointerQueue::default());
        assert!(paste.request(0));

        for event in [Event::Push, Event::Released] {
            let input = pointer_event(event, 109, 202);
            let (term, pointer, opened) = (term.clone(), pointer.clone(), opened.clone());
            assert!(paste.queue_pointer_action(&queue_state, input, move || {
                if let Action::Open(token) =
                    route(&mut pointer.borrow_mut(), &mut term.borrow_mut(), input)
                {
                    *opened.borrow_mut() = Some(token);
                }
            }));
        }
        let output_ready = paste.drain(|input| match input {
            crate::ClipboardInput::Paste(0, _) => {}
            crate::ClipboardInput::Viewport { run, .. } => run(),
            _ => panic!("unexpected clipboard operation"),
        });
        assert!(output_ready);
        parser.advance(&mut *term.borrow_mut(), b"\r ADR-035 ");
        assert_eq!(opened.borrow().as_deref(), Some("ADR-034"));
        assert_eq!(
            hit_test::link_candidate_at(&term.borrow(), 0, 1, 80)
                .unwrap()
                .text,
            "ADR-035",
        );
    }

    #[test]
    fn unmatched_ups_leave_release_reserve_for_the_held_button() {
        use std::{cell::Cell, rc::Rc};

        let paste = ClipboardPaste::default();
        let queue_state = Rc::new(crate::PointerQueue::default());
        let press = pointer_event(Event::Push, 109, 202);
        assert!(paste.queue_pointer_action(&queue_state, press, || {}));
        for _ in 0..crate::MAX_INPUT_CHUNKS {
            assert!(paste.request(0));
        }

        let mut wrong = pointer_event(Event::Released, 109, 202);
        wrong.button = Some(Button::Right);
        for _ in 0..crate::MAX_INPUT_WITH_RELEASES {
            assert!(
                paste.queue_pointer_action(&queue_state, wrong, || panic!("unmatched release ran"))
            );
        }
        let released = Rc::new(Cell::new(false));
        let completed = released.clone();
        let release = pointer_event(Event::Released, 109, 202);
        assert!(paste.queue_pointer_action(&queue_state, release, move || completed.set(true)));
        assert!(paste.drain(|input| match input {
            crate::ClipboardInput::Paste(0, _) => assert!(!released.get()),
            crate::ClipboardInput::Viewport { run, .. } => run(),
            _ => panic!("unexpected clipboard operation"),
        }));
        assert!(released.get());
    }

    #[test]
    fn ignored_queued_right_press_does_not_consume_left_release() {
        use std::{cell::RefCell, rc::Rc};

        let term = Rc::new(RefCell::new(Term::new(
            Config::default(),
            &TermSize::new(80, 24),
            VoidListener,
        )));
        let pointer = Rc::new(RefCell::new(Pointer::default()));
        let mut parser: Processor = Processor::new();
        parser.advance(&mut *term.borrow_mut(), b" ADR-034 ");
        let actions = Rc::new(RefCell::new(Vec::new()));
        let paste = ClipboardPaste::default();
        let state = Rc::new(crate::PointerQueue::default());
        assert!(paste.request(0));

        let mut right = pointer_event(Event::Push, 109, 202);
        right.button = Some(Button::Right);
        for input in [
            right,
            pointer_event(Event::Push, 109, 202),
            pointer_event(Event::Released, 109, 202),
        ] {
            let (term, pointer, actions) = (term.clone(), pointer.clone(), actions.clone());
            assert!(paste.queue_pointer_action(&state, input, move || {
                actions.borrow_mut().push(route(
                    &mut pointer.borrow_mut(),
                    &mut term.borrow_mut(),
                    input,
                ));
            }));
        }
        assert!(paste.drain(|input| match input {
            crate::ClipboardInput::Paste(0, _) => {}
            crate::ClipboardInput::Viewport { run, .. } => run(),
            _ => panic!("unexpected clipboard operation"),
        }));
        assert_eq!(
            *actions.borrow(),
            [Action::None, Action::Redraw, Action::Open("ADR-034".into())]
        );
        assert!(pointer.borrow().gesture.is_none());
    }

    #[test]
    fn click_from_scrollback_cannot_open_an_identifier_revealed_by_paste() {
        use std::{cell::RefCell, rc::Rc};

        let term = Rc::new(RefCell::new(Term::new(
            Config::default(),
            &TermSize::new(80, 24),
            VoidListener,
        )));
        let pointer = Rc::new(RefCell::new(Pointer::default()));
        let mut parser: Processor = Processor::new();
        parser.advance(&mut *term.borrow_mut(), b" ADR-034 \r\n ADR-035 ");
        for _ in 0..23 {
            parser.advance(&mut *term.borrow_mut(), b"\r\nrow");
        }
        terminal_selection::scroll(&mut term.borrow_mut(), Scroll::Delta(1));
        assert_eq!(term.borrow().grid().display_offset(), 1);
        assert_eq!(
            hit_test::link_candidate_at(&term.borrow(), -1, 1, 80)
                .unwrap()
                .text,
            "ADR-034"
        );

        let paste = ClipboardPaste::default();
        let state = Rc::new(crate::PointerQueue::default());
        assert!(paste.request(0));
        for event in [Event::Push, Event::Released] {
            let mut input = pointer_event(event, 109, 202);
            input.display_offset = Some(term.borrow().grid().display_offset());
            let (term, pointer) = (term.clone(), pointer.clone());
            assert!(paste.queue_pointer_action(&state, input, move || {
                assert_eq!(
                    route(&mut pointer.borrow_mut(), &mut term.borrow_mut(), input),
                    Action::None
                );
            }));
        }
        assert!(paste.drain(|input| match input {
            crate::ClipboardInput::Paste(0, _) => {
                terminal_selection::scroll(&mut term.borrow_mut(), Scroll::Bottom);
            }
            crate::ClipboardInput::Viewport { run, .. } => run(),
            _ => panic!("unexpected clipboard operation"),
        }));
        assert_eq!(
            hit_test::link_candidate_at(&term.borrow(), 0, 1, 80)
                .unwrap()
                .text,
            "ADR-035"
        );
        assert!(term.borrow().selection.is_none());
        assert!(pointer.borrow().gesture.is_none());
    }

    #[test]
    fn stale_viewport_cannot_start_terminal_press_but_can_release_held_button() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        for _ in 0..30 {
            parser.advance(&mut term, b"row\r\n");
        }
        parser.advance(&mut term, b"\x1b[?1002h\x1b[?1006h");
        terminal_selection::scroll(&mut term, Scroll::Delta(1));
        let mut press = pointer_event(Event::Push, 109, 202);
        press.display_offset = Some(term.grid().display_offset());

        // A preceding paste can return to live before the native press replays.
        terminal_selection::scroll(&mut term, Scroll::Bottom);
        let mut pointer = Pointer::default();
        assert_eq!(route(&mut pointer, &mut term, press), Action::None);
        assert!(pointer.gesture.is_none());
        assert_eq!(
            route(&mut pointer, &mut term, press.with_event(Event::Released)),
            Action::None,
        );

        press.display_offset = Some(term.grid().display_offset());
        assert_eq!(
            route(&mut pointer, &mut term, press),
            Action::Report(b"\x1b[<0;2;1M".to_vec()),
        );
        let mut release = pointer_event(Event::Released, 145, 202);
        release.display_offset = press.display_offset;
        terminal_selection::scroll(&mut term, Scroll::Delta(1));
        assert_eq!(
            route(&mut pointer, &mut term, release),
            Action::Release(b"\x1b[<0;2;1m".to_vec()),
        );
        assert!(pointer.gesture.is_none());
    }

    #[test]
    fn held_mouse_drag_from_old_viewport_preserves_last_reportable_point() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        for _ in 0..30 {
            parser.advance(&mut term, b"row\r\n");
        }
        parser.advance(&mut term, b"\x1b[?1002h\x1b[?1006h");

        let mut pointer = Pointer::default();
        assert_eq!(
            route(
                &mut pointer,
                &mut term,
                pointer_event(Event::Push, 109, 202)
            ),
            Action::Report(b"\x1b[<0;2;1M".to_vec()),
        );
        assert_eq!(
            route(
                &mut pointer,
                &mut term,
                pointer_event(Event::Drag, 127, 202)
            ),
            Action::Report(b"\x1b[<32;4;1M".to_vec()),
        );

        terminal_selection::scroll(&mut term, Scroll::Delta(1));
        let mut stale_drag = pointer_event(Event::Drag, 145, 202);
        stale_drag.display_offset = Some(term.grid().display_offset());
        // A preceding paste can return to live before the native drag replays.
        terminal_selection::scroll(&mut term, Scroll::Bottom);
        assert_eq!(route(&mut pointer, &mut term, stale_drag), Action::None);
        assert_eq!(
            route(
                &mut pointer,
                &mut term,
                stale_drag.with_event(Event::Released)
            ),
            Action::Release(b"\x1b[<0;4;1m".to_vec()),
        );
        assert!(pointer.gesture.is_none());
    }

    #[test]
    fn click_opens_identifier_and_drag_selects_even_when_started_on_identifier() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b" ADR-034 ");
        let mut pointer = Pointer::default();
        let press = || pointer_event(Event::Push, 109, 202);
        let release = || pointer_event(Event::Released, 109, 202);

        assert_eq!(route(&mut pointer, &mut term, press()), Action::Redraw);
        assert_eq!(
            route(&mut pointer, &mut term, release()),
            Action::Open("ADR-034".into())
        );
        assert_eq!(route(&mut pointer, &mut term, press()), Action::Redraw);
        assert_eq!(
            route(
                &mut pointer,
                &mut term,
                pointer_event(Event::Drag, 170, 202)
            ),
            Action::Redraw
        );
        assert_eq!(route(&mut pointer, &mut term, release()), Action::None);
        assert_eq!(
            terminal_selection::copy_text(&term).unwrap().as_deref(),
            Some("ADR-034")
        );
        assert_eq!(route(&mut pointer, &mut term, press()), Action::Redraw);
        assert_eq!(route(&mut pointer, &mut term, release()), Action::None);
        assert_eq!(terminal_selection::copy_text(&term), Ok(None));
    }

    #[test]
    fn double_click_selects_the_local_word_but_never_steals_a_tracked_click() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"one daisy two");
        let mut pointer = Pointer::default();
        let mut press = pointer_event(Event::Push, 151, 202);
        press.single_click = false;
        route(&mut pointer, &mut term, press);
        route(&mut pointer, &mut term, press.with_event(Event::Released));
        assert_eq!(terminal_selection::copy_text(&term), Ok(Some("daisy".into())));
        term.selection = None;
        parser.advance(&mut term, b"\x1b[?1002h\x1b[?1006h");
        assert!(matches!(route(&mut pointer, &mut term, press), Action::Report(_)));
        assert!(term.selection.is_none());
    }

    #[test]
    fn menu_respects_mouse_reporting_and_existing_drags() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut pointer = Pointer::default();
        assert!(pointer.allows_menu(&term, false, Shortcut::None));
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"\x1b[?1002h\x1b[?1006h");
        assert!(!pointer.allows_menu(&term, false, Shortcut::None));
        assert!(pointer.allows_menu(&term, false, Shortcut::Shift));
        assert!(pointer.allows_menu(&term, true, Shortcut::None));
        route(&mut pointer, &mut term, pointer_event(Event::Push, 109, 202));
        assert!(!pointer.allows_menu(&term, false, Shortcut::Shift));
    }

    #[test]
    fn gesture_owner_stays_fixed_and_mode_change_cancels_reports() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b" ADR-034 \x1b[?1002h\x1b[?1006h");
        let mut pointer = Pointer::default();

        assert_eq!(
            route(
                &mut pointer,
                &mut term,
                pointer_event(Event::Push, 109, 190)
            ),
            Action::None
        );
        assert_eq!(
            route(
                &mut pointer,
                &mut term,
                pointer_event(Event::Released, 109, 202)
            ),
            Action::None
        );
        let mut shifted = pointer_event(Event::Push, 109, 202);
        shifted.modifiers.shift = true;
        assert_eq!(route(&mut pointer, &mut term, shifted), Action::Redraw);
        assert_eq!(
            route(
                &mut pointer,
                &mut term,
                pointer_event(Event::Drag, 170, 202)
            ),
            Action::Redraw
        );
        assert_eq!(
            route(
                &mut pointer,
                &mut term,
                pointer_event(Event::Released, 170, 202)
            ),
            Action::None
        );
        assert_eq!(
            terminal_selection::copy_text(&term).unwrap().as_deref(),
            Some("ADR-034")
        );

        let press = || pointer_event(Event::Push, 109, 202);
        let release = || pointer_event(Event::Released, 170, 202);
        assert_eq!(
            route(&mut pointer, &mut term, press()),
            Action::Report(b"\x1b[<0;2;1M".to_vec())
        );
        pointer.cancel();
        assert_eq!(route(&mut pointer, &mut term, release()), Action::None);
        assert!(matches!(
            route(&mut pointer, &mut term, press()),
            Action::Report(_)
        ));
        parser.advance(&mut term, b"\x1b[?1006l");
        assert_eq!(
            route(
                &mut pointer,
                &mut term,
                pointer_event(Event::Drag, 170, 202)
            ),
            Action::None
        );
        parser.advance(&mut term, b"\x1b[?1006h");
        assert_eq!(route(&mut pointer, &mut term, release()), Action::None);
    }

    #[test]
    fn focus_loss_releases_once_at_last_reportable_cell_in_unchanged_mode() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"\x1b[?1002h\x1b[?1006h");
        let mut pointer = Pointer::default();
        let press = || pointer_event(Event::Push, 109, 202);
        let up = || pointer_event(Event::Released, 127, 202);

        assert!(matches!(
            route(&mut pointer, &mut term, press()),
            Action::Report(_)
        ));
        let mut drag = pointer_event(Event::Drag, 127, 202);
        drag.modifiers.alt = true;
        assert_eq!(
            route(&mut pointer, &mut term, drag),
            Action::Report(b"\x1b[<40;4;1M".to_vec())
        );
        assert_eq!(
            pointer.release_on_focus_loss(&term).as_deref(),
            Some(b"\x1b[<8;4;1m".as_slice())
        );
        assert_eq!(pointer.release_on_focus_loss(&term), None);
        assert_eq!(route(&mut pointer, &mut term, up()), Action::None);

        assert!(matches!(
            route(&mut pointer, &mut term, press()),
            Action::Report(_)
        ));
        parser.advance(&mut term, b"\x1b[?1006l");
        assert_eq!(pointer.release_on_focus_loss(&term), None);
        assert_eq!(route(&mut pointer, &mut term, up()), Action::None);

        parser.advance(&mut term, b"\x1b[?1006h");
        assert!(matches!(
            route(&mut pointer, &mut term, press()),
            Action::Report(_)
        ));
        assert_eq!(
            route(&mut pointer, &mut term, up()),
            Action::Release(b"\x1b[<0;4;1m".to_vec())
        );

        let mut shifted = press();
        shifted.modifiers.shift = true;
        assert_eq!(route(&mut pointer, &mut term, shifted), Action::Redraw);
        assert_eq!(pointer.release_on_focus_loss(&term), None);
    }

    #[test]
    fn stopped_grid_uses_local_clicks_even_with_mouse_reporting_enabled() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"\x1b[?1000h");
        let mut pointer = Pointer::default();
        for event in [Event::Push, Event::Released] {
            let input = pointer_event(event, 102, 202).for_stopped_terminal();
            let result = route(&mut pointer, &mut term, input);
            assert!(!matches!(result, Action::Report(_) | Action::Release(_)));
        }
    }

    #[test]
    fn wheel_scrolls_local_history_and_active_mouse_mode_bounds_reports() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        for _ in 0..50 {
            parser.advance(&mut term, b"line\r\n");
        }
        let mut pointer = Pointer::default();
        let mut wheel = pointer_event(Event::MouseWheel, 102, 202);
        wheel.wheel_y = -10;
        assert_eq!(route(&mut pointer, &mut term, wheel), Action::Redraw);
        assert_eq!(term.grid().display_offset(), 10);
        terminal_selection::scroll(&mut term, Scroll::Bottom);
        parser.advance(&mut term, b"\x1b[?1003h\x1b[?1006h");
        let mut wheel = pointer_event(Event::MouseWheel, 102, 202);
        wheel.wheel_y = -10;
        wheel.modifiers.shift = true;
        assert_eq!(route(&mut pointer, &mut term, wheel), Action::Redraw);
        assert_eq!(term.grid().display_offset(), 10);
        terminal_selection::scroll(&mut term, Scroll::Bottom);
        let mut wheel = pointer_event(Event::MouseWheel, 102, 202);
        wheel.wheel_y = i32::MIN;
        wheel.wheel_x = i32::MAX;
        let mut expected = b"\x1b[<64;1;1M".repeat(32);
        expected.extend(b"\x1b[<67;1;1M".repeat(32));
        assert_eq!(
            route(&mut pointer, &mut term, wheel),
            Action::Report(expected)
        );
        assert_eq!(term.grid().display_offset(), 0);
        let hover = || pointer_event(Event::Move, 102, 202);
        assert_eq!(
            route(&mut pointer, &mut term, hover()),
            Action::Report(b"\x1b[<35;1;1M".to_vec())
        );
        assert_eq!(route(&mut pointer, &mut term, hover()), Action::None);
    }

    #[test]
    fn alternate_scroll_is_bounded_and_defers_to_actual_mouse_tracking() {
        let mut term = Term::new(Config::default(), &TermSize::new(80, 24), VoidListener);
        let mut parser: Processor = Processor::new();
        let mut pointer = Pointer::default();
        parser.advance(&mut term, b"\x1b[?1049h\x1b[?1007h");
        let wheel = || {
            let mut input = pointer_event(Event::MouseWheel, 102, 202);
            input.wheel_y = i32::MIN;
            input
        };
        assert_eq!(
            route(&mut pointer, &mut term, wheel()),
            Action::Report(b"\x1bOA".repeat(32))
        );
        let mut shifted = wheel();
        shifted.modifiers.shift = true;
        assert_eq!(route(&mut pointer, &mut term, shifted), Action::None);
        parser.advance(&mut term, b"\x1b[?1000h\x1b[?1006h");
        assert_eq!(
            route(&mut pointer, &mut term, wheel()),
            Action::Report(b"\x1b[<64;1;1M".repeat(32))
        );
        parser.advance(&mut term, b"\x1b[?1000l\x1b[?1007l");
        assert_eq!(route(&mut pointer, &mut term, wheel()), Action::None);
    }

    #[test]
    #[ignore = "requires a disposable PTY"]
    fn session_writer_reserves_fifo_capacity_for_mouse_release() {
        use crate::{Session, MAX_INPUT_CHUNKS};
        use portable_pty::CommandBuilder;
        use std::sync::mpsc;

        let mut command = CommandBuilder::new("/bin/sleep");
        command.arg("10");
        let mut session = Session::open_command(command).unwrap();
        let (writer, reader) = mpsc::sync_channel(1);
        writer.try_send(b"older in-flight input".to_vec()).unwrap();
        session.writer = Some(writer);
        for index in 0..MAX_INPUT_CHUNKS {
            session.write(&[index as u8]).unwrap();
        }
        assert!(session.write(b"ordinary overflow").is_err());
        assert!(!session.write_mouse_release(b"mouse release"));
        assert_eq!(reader.try_recv().unwrap(), b"older in-flight input");
        for index in 0..MAX_INPUT_CHUNKS {
            session.flush_input();
            assert_eq!(reader.try_recv().unwrap(), [index as u8]);
        }
        session.flush_input();
        assert_eq!(reader.try_recv().unwrap(), b"mouse release");
        drop(reader);
        assert!(session.write_mouse_release(b"closed"));
        assert_eq!(
            session.input_notice.as_deref(),
            Some("Terminal mouse release could not be sent: input is closed")
        );
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn full_screen_keys_and_wheel_share_ordered_input_with_injected_paste() {
        use crate::terminal_input::{self, Key as TerminalKey};
        use fltk::enums::Key;
        use portable_pty::CommandBuilder;
        use std::{
            thread,
            time::{Duration, Instant},
        };

        let mut command = CommandBuilder::new("/bin/sh");
        command.args([
            "-c",
            r#"stty raw -echo || exit
                i=0
                while [ "$i" -lt 50 ]; do printf 'history\r\n'; i=$((i + 1)); done
                printf 'PRIMARY_READY\r\n'
                primary=$(dd bs=1 count=3 2>/dev/null)
                [ "$primary" = ppk ] || exit 3
                printf '\033[?1049h\033[?1h\033=\033[?1007h\033[?2004h'
                received=$(dd bs=1 count=33 2>/dev/null | od -An -v -tx1 | tr -d ' \n')
                printf '\033[?1049l\r\nINPUT=%s\r\n' "$received""#,
        ]);
        let mut session = Session::open_command(command).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        fn wait_for(
            session: &mut Session,
            deadline: Instant,
            predicate: impl Fn(&Session) -> bool,
        ) {
            while !predicate(session) {
                assert!(
                    Instant::now() < deadline,
                    "synthetic PTY did not acknowledge input"
                );
                session.receive();
                thread::sleep(Duration::from_millis(5));
            }
        }
        wait_for(&mut session, deadline, |session| {
            session.rows().join("\n").contains("PRIMARY_READY")
        });
        let page = session
            .scrollback_key(Key::PageUp, Shortcut::Shift)
            .unwrap();
        let page_down = session
            .scrollback_key(Key::PageDown, Shortcut::Shift)
            .unwrap();
        assert_eq!(page_down, -page);

        let session = std::rc::Rc::new(std::cell::RefCell::new(session));
        let paste = ClipboardPaste::default();
        for (delta, expected) in [(page_down, 0), (page, page as usize)] {
            {
                let mut session = session.borrow_mut();
                assert!(session.scrollback(crate::Scroll::Delta(page)));
                session.scrollback(crate::Scroll::Delta(page));
                assert!(session.term.grid().display_offset() > page as usize);
                assert!(paste.request(0));
                assert!(!paste.scroll(0, &mut session, delta));
            }
            if delta > 0 {
                let pointer = std::rc::Rc::new(std::cell::RefCell::new(Pointer::default()));
                for event in [
                    pointer_event(Event::Push, 100, 202),
                    pointer_event(Event::Drag, 172, 202),
                ] {
                    let session = session.clone();
                    let pointer = pointer.clone();
                    assert!(paste.viewport_action(
                        move || {
                            let mut session = session.borrow_mut();
                            assert_eq!(session.term.grid().display_offset(), expected);
                            assert_eq!(
                                route(&mut pointer.borrow_mut(), &mut session.term, event),
                                Action::Redraw
                            );
                        },
                        false
                    ));
                }
                paste.request_copy(0, &mut session.borrow_mut());
            }
            let mut copied = None;
            paste.drain(|input| match input {
                crate::ClipboardInput::Paste(0, _) => {
                    session
                        .borrow_mut()
                        .paste_clipboard(Ok(Some("p".into())), 0);
                }
                crate::ClipboardInput::Scroll(0, delta) => {
                    session.borrow_mut().scrollback(delta);
                }
                crate::ClipboardInput::Viewport { run, .. } => run(),
                crate::ClipboardInput::CopySelection(0) => {
                    copied = terminal_selection::copy_text(&session.borrow().term).unwrap();
                }
                _ => panic!("unexpected viewport operation"),
            });
            assert_eq!(session.borrow().term.grid().display_offset(), expected);
            if delta > 0 {
                assert!(copied
                    .as_deref()
                    .is_some_and(|text| text.contains("history")));
            }
        }
        let shared_session = session;
        let mut session = shared_session.borrow_mut();
        assert!(paste.write_key(0, &mut session, b"k".to_vec()));
        assert_eq!(session.term.grid().display_offset(), 0);

        let modes = TermMode::ALT_SCREEN
            | TermMode::APP_KEYPAD
            | TermMode::APP_CURSOR
            | TermMode::BRACKETED_PASTE;
        wait_for(&mut session, deadline, |session| {
            session.term.mode().contains(modes)
        });
        assert_eq!(session.scrollback_key(Key::PageUp, Shortcut::Shift), None);
        let mode = *session.term.mode();
        assert!(paste.request(0));
        for key in [TerminalKey::Keypad('2'), TerminalKey::Up] {
            let bytes = terminal_input::encode(key, Modifiers::default(), "", mode).unwrap();
            assert!(!paste.write_key(0, &mut session, bytes));
        }
        let mut wheel = pointer_event(Event::MouseWheel, 102, 202);
        wheel.wheel_y = -2;
        wheel.wheel_x = 1;
        let wheel_session = shared_session.clone();
        assert!(paste.viewport_action(
            move || {
                let mut session = wheel_session.borrow_mut();
                let Action::Report(bytes) =
                    route(&mut Pointer::default(), &mut session.term, wheel)
                else {
                    panic!("alternate screen did not produce bounded wheel cursor codes");
                };
                session.write(&bytes).unwrap();
            },
            false
        ));
        let ctrl = Modifiers {
            control: true,
            ..Modifiers::default()
        };
        let bytes = terminal_input::encode(TerminalKey::Character('/'), ctrl, "", mode).unwrap();
        assert!(!paste.write_key(0, &mut session, bytes));
        drop(session);
        paste.drain(|input| match input {
            crate::ClipboardInput::Paste(0, _) => {
                assert!(shared_session
                    .borrow_mut()
                    .paste_clipboard(Ok(Some("PASTE".into())), 0));
            }
            crate::ClipboardInput::Key(0, bytes) => {
                shared_session.borrow_mut().write(&bytes).unwrap()
            }
            crate::ClipboardInput::Viewport { run, .. } => run(),
            _ => panic!("unexpected clipboard operation"),
        });
        let mut session = shared_session.borrow_mut();
        let expected = b"\x1b[200~PASTE\x1b[201~\x1bOr\x1bOA\x1bOA\x1bOA\x1bOC\x1f";
        let expected = expected
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        wait_for(&mut session, deadline, |session| {
            session
                .rows()
                .join("\n")
                .contains(&format!("INPUT={expected}"))
        });
        assert!(!session.term.mode().contains(TermMode::ALT_SCREEN));
    }

    #[test]
    #[ignore = "requires PTY access outside the macOS build sandbox"]
    fn synthetic_pty_receives_exact_mouse_bytes_and_copy_uses_injected_destination() {
        use portable_pty::CommandBuilder;
        use std::{
            thread,
            time::{Duration, Instant},
        };

        let mut command = CommandBuilder::new("/bin/sh");
        command.args([
            "-c",
            r#"stty raw -echo && printf ' ADR-034 \033[?1002h\033[?1006h' &&
                received=$(dd bs=1 count=44 2>/dev/null | od -An -v -tx1 | tr -d ' \n') &&
                printf '\r\nREPORT=%s\r\n' "$received""#,
        ]);
        let mut session = Session::open_command(command).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !session
            .term
            .mode()
            .contains(TermMode::SGR_MOUSE | TermMode::MOUSE_DRAG)
        {
            assert!(
                Instant::now() < deadline,
                "synthetic PTY did not enable mouse tracking"
            );
            session.receive();
            thread::sleep(Duration::from_millis(5));
        }

        let shared_session = std::rc::Rc::new(std::cell::RefCell::new(session));
        let shared_pointer = std::rc::Rc::new(std::cell::RefCell::new(Pointer::default()));
        let paste = ClipboardPaste::default();
        assert!(paste.request(0));
        let mut wheel = pointer_event(Event::MouseWheel, 127, 202);
        wheel.wheel_y = 1;
        for input in [
            wheel,
            pointer_event(Event::Push, 109, 202),
            pointer_event(Event::Drag, 127, 202),
        ] {
            let session = shared_session.clone();
            let pointer = shared_pointer.clone();
            assert!(paste.viewport_action(
                move || {
                    let mut session = session.borrow_mut();
                    let Action::Report(bytes) =
                        route(&mut pointer.borrow_mut(), &mut session.term, input)
                    else {
                        panic!("mouse event did not produce a report");
                    };
                    session.write(&bytes).unwrap();
                },
                false
            ));
        }
        assert!(paste.push(crate::ClipboardInput::Key(1, b"new pane".to_vec())));
        assert!(!paste.write_key(0, &mut shared_session.borrow_mut(), b"!".to_vec()));
        let release_session = shared_session.clone();
        let release_pointer = shared_pointer.clone();
        assert!(paste.viewport_action(
            move || {
                let mut session = release_session.borrow_mut();
                let Action::Release(bytes) = route(
                    &mut release_pointer.borrow_mut(),
                    &mut session.term,
                    pointer_event(Event::Released, 127, 202),
                ) else {
                    panic!("expected matching release");
                };
                assert!(!session.write_mouse_release(&bytes));
            },
            true
        ));
        paste.drain(|input| match input {
            crate::ClipboardInput::Paste(0, _) => {
                assert!(shared_session
                    .borrow_mut()
                    .paste_clipboard(Ok(Some("PASTE".into())), 0));
            }
            crate::ClipboardInput::Key(0, bytes) => {
                shared_session.borrow_mut().write(&bytes).unwrap()
            }
            crate::ClipboardInput::Key(1, bytes) => assert_eq!(bytes, b"new pane"),
            crate::ClipboardInput::Viewport { run, .. } => run(),
            _ => panic!("unexpected clipboard operation"),
        });
        let mut session = shared_session.borrow_mut();
        let mut pointer = shared_pointer.borrow_mut();
        let expected = b"PASTE\x1b[<65;4;1M\x1b[<0;2;1M\x1b[<32;4;1M!\x1b[<0;4;1m";
        let expected = expected
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        while !session
            .rows()
            .join("")
            .contains(&format!("REPORT={expected}"))
        {
            assert!(
                Instant::now() < deadline,
                "synthetic PTY did not receive expected mouse bytes"
            );
            session.receive();
            thread::sleep(Duration::from_millis(5));
        }

        let mut press = pointer_event(Event::Push, 109, 202);
        press.modifiers.shift = true;
        assert_eq!(
            route(&mut pointer, &mut session.term, press),
            Action::Redraw
        );
        assert_eq!(
            route(
                &mut pointer,
                &mut session.term,
                pointer_event(Event::Drag, 170, 202)
            ),
            Action::Redraw
        );
        let selection = crate::terminal_selection::copy_text(&session.term);
        let copied = session.finish_copy(selection);
        assert_eq!(copied.as_deref(), Some("ADR-034"));

        pointer.cancel();
        assert!(matches!(
            route(
                &mut pointer,
                &mut session.term,
                pointer_event(Event::Push, 109, 202)
            ),
            Action::Report(_)
        ));
        for _ in 0..crate::MAX_INPUT_CHUNKS {
            assert!(paste.request(1));
        }
        assert!(!paste.request(1));
        assert!(!paste.finish_pointer(0, &mut session, &mut pointer));
        assert!(paste.push(crate::ClipboardInput::Release(2, b"second pane".to_vec())));
        let mut release_destinations = Vec::new();
        paste.drain(|input| {
            if let crate::ClipboardInput::Release(id, _) = input {
                release_destinations.push(id);
            } else {
                assert!(release_destinations.is_empty());
            }
        });
        assert_eq!(release_destinations, [0, 2]);
        assert!(!paste.finish_pointer(0, &mut session, &mut pointer));
    }
}
