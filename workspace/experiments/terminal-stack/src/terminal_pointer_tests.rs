//! The pointer routing of `terminal_pointer`, in process: clicks, drags, Shift
//! gestures, references and the program's mouse reports (SPEC-0002 §6.7).
//! A separate `*_tests.rs` file so spec-lint credits its tests (§6.10).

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
