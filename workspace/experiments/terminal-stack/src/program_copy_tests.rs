//! The program-copy policy of SPEC-0002 §6.6, in process, on a synthetic
//! clock: `decide` (A3, A4) and the app-wide 250 ms `RateWindow` (A7, A12).

use super::program_copy::{decide, RateWindow, Refusal};
use std::time::{Duration, Instant};

const MS: Duration = Duration::from_millis(1);

#[test]
fn decide_refuses_a_pane_not_in_use_and_text_the_paste_would_refuse() {
    let clean = ["OSC52_X", "a\r\nb\tc", "a\u{2028}b"];
    let controls = [
        ("ESC", "x\x1b[201~y"),
        ("C1 CSI", "x\u{9b}201~"),
        ("NEL", "a\u{85}b"),
        ("NUL", "A\0B"),
        ("DEL", "a\x7fb"),
        ("VT", "a\x0bb"),
    ];
    for text in clean {
        assert_eq!(decide(text, true), Ok(()), "{text:?} from the console in use was refused");
        assert_eq!(decide(text, false), Err(Refusal::NotInUse),
                   "{text:?} from a console not in use was not refused as not in use");
    }
    for (name, text) in controls {
        assert_eq!(decide(text, true), Err(Refusal::Controls),
                   "a copy holding {name} was not refused for control characters");
    }
}

#[test]
fn the_rate_window_writes_at_most_once_per_250_ms_and_lands_the_newest() {
    let t0 = Instant::now();
    let mut window = RateWindow::default();
    let mut writes: Vec<(Duration, String)> = Vec::new();
    let mut newest = String::new();
    for step in 0..100u32 {
        let at = step * 10 * MS;
        newest = format!("T{step:03}");
        if let Some((_, text)) = window.offer(t0 + at, 'C', newest.clone(), 0) {
            writes.push((at, text));
        }
    }
    let last_offer = 990 * MS;
    for step in 100..=150u32 {
        let at = step * 10 * MS;
        let deadline = window.deadline();
        match window.due(t0 + at, 0) {
            Some((_, text)) => {
                let due_at = deadline.expect("a write fell due with no deadline set") - t0;
                assert!(due_at <= at && at < due_at + 10 * MS,
                        "the write due at {due_at:?} was returned at {at:?}");
                writes.push((at, text));
            }
            None => assert!(deadline.is_none_or(|d| d - t0 > at),
                            "nothing was returned at {at:?}, past the deadline {deadline:?}"),
        }
    }
    for pair in writes.windows(2) {
        assert!(pair[1].0 - pair[0].0 >= 250 * MS,
                "writes at {:?} and {:?} are closer than 250 ms", pair[0].0, pair[1].0);
    }
    let (at, text) = writes.last().expect("nothing was written");
    assert_eq!(text, &newest, "the last write is not the newest copy");
    assert!(*at <= last_offer + 250 * MS, "the newest copy landed at {at:?}, over 250 ms after the last");
    assert_eq!(window.deadline(), None, "a deadline is still set with nothing pending");
}

#[test]
fn a_deferred_copy_keeps_its_source_and_is_dropped_once_the_copy_epoch_moves() {
    let t0 = Instant::now();
    let epoch = 7;
    let deferred = |window: &mut RateWindow<char>| {
        assert_eq!(window.offer(t0, 'C', "A".into(), epoch), Some(('C', "A".to_owned())),
                   "the first copy was not written at once");
        assert_eq!(window.offer(t0 + 50 * MS, 'C', "B".into(), epoch), None,
                   "a copy 50 ms after a write was not deferred");
        assert_eq!(window.deadline(), Some(t0 + 250 * MS), "the deferred copy's deadline");
    };

    let mut window = RateWindow::default();
    deferred(&mut window);
    assert_eq!(window.due(t0 + 250 * MS, epoch), Some(('C', "B".to_owned())),
               "the due write did not keep its source beside its text");

    let mut window = RateWindow::default();
    deferred(&mut window);
    assert_eq!(window.due(t0 + 250 * MS, epoch + 1), None, "a user copy did not cancel the deferred copy");
    assert_eq!(window.due(t0 + 500 * MS, epoch + 1), None, "a cancelled copy fell due later");
    assert_eq!(window.deadline(), None, "a cancelled copy left a deadline to arm");
}

#[test]
fn a_timeout_that_fires_early_is_added_again_for_the_held_copy() {
    let t0 = Instant::now();
    let armed = std::cell::Cell::default();
    let mut window = RateWindow::default();
    window.offer(t0, 'C', "A".into(), 0);
    window.offer(t0 + 50 * MS, 'C', "B".into(), 0);
    assert_eq!(window.wake_wait(t0 + 50 * MS, &armed), Some(200 * MS));
    assert_eq!(window.wake_wait(t0 + 60 * MS, &armed), None, "a second timeout was added");
    // The timeout fires a millisecond before the deadline: nothing is due yet.
    armed.set(false);
    assert_eq!(window.due(t0 + 249 * MS, 0), None);
    assert_eq!(window.wake_wait(t0 + 249 * MS, &armed), Some(MS), "the held copy was stranded");
}
