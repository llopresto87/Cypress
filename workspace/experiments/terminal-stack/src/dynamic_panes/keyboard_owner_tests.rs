//! The end-of-turn keyboard owner of SPEC-0002 §6.1, in process: pure `Focus`,
//! no display. `run()` applies what `Focus::end_turn` returns; these tests pin
//! the decision itself.

use super::{Focus, KeyboardOwner};
use crate::pane_layout::{ConsoleId, Layout};

fn selected_console() -> (Focus, ConsoleId) {
    let id = Layout::default().open_first().expect("a first console");
    let focus = Focus::default();
    focus.select(id);
    (focus, id)
}

#[derive(Clone, Copy)]
enum Want {
    Unchanged,
    Surface,
    SelectedConsole,
    EmptyCard,
}

#[test]
fn end_turn_gives_the_keyboard_to_the_first_matching_owner() {
    use Want::*;
    // (case, window inactive, modal dialog, surface claimed, console shown, stale stamp, owner)
    let rows = [
        ("an inactive window keeps its focus", true, false, false, true, false, Unchanged),
        ("an inactive window outranks a surface claim", true, false, true, true, false, Unchanged),
        ("a system dialog keeps its focus", false, true, true, true, false, Unchanged),
        ("a claimed surface keeps the keyboard", false, false, true, true, false, Surface),
        ("a claimed surface outranks the empty card", false, false, true, false, false, Surface),
        ("no claim: the selected console takes it", false, false, false, true, false, SelectedConsole),
        ("a stamp made stale by an epoch move does not matter", false, false, false, true, true, SelectedConsole),
        ("no console shown: the empty card takes it", false, false, false, false, false, EmptyCard),
        ("no console shown after an epoch move: the empty card", false, false, false, false, true, EmptyCard),
    ];
    let mut wrong = Vec::new();
    for (case, inactive, modal, claimed, shown, stale, want) in rows {
        let (focus, id) = selected_console();
        if stale {
            focus.advance_owner();
        }
        focus.window_inactive.set(inactive);
        focus.modal_dialog.set(modal);
        let expected = match want {
            Unchanged => KeyboardOwner::Unchanged,
            Surface => KeyboardOwner::Surface,
            SelectedConsole => KeyboardOwner::Console(id),
            EmptyCard => KeyboardOwner::EmptyCard,
        };
        let got = focus.end_turn(claimed, shown);
        if got != expected {
            wrong.push(format!("{case}: {got:?}, expected {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "end_turn picked the wrong owner:\n{}", wrong.join("\n"));
}

#[test]
fn an_undispatched_reader_gate_is_cleared_in_the_same_turn() {
    let (focus, id) = selected_console();
    assert!(focus.gate_reader(id).is_some(), "the gate applies to the selected console");
    assert!(focus.reader_blocks_input.get());
    // The gated request is never dispatched (no project, nothing to open).
    let owner = focus.end_turn(false, true);
    assert!(
        !focus.reader_blocks_input.get(),
        "the gate still blocks input after the turn that set it and sent nothing"
    );
    assert_eq!(owner, KeyboardOwner::Console(id));
}
