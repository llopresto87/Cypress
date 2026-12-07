use crate::pane_layout::ConsoleId;
use fltk::{button::Button, prelude::*};
use std::borrow::Cow;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Attention {
    bell: bool,
    exit: bool,
    observed_exit: bool,
}

impl Attention {
    pub(super) fn observe(&mut self, viewed: bool, bell: bool, exited: bool) {
        if viewed {
            self.bell = false;
            self.exit = false;
        } else {
            self.bell |= bell;
            self.exit |= exited && !self.observed_exit;
        }
        self.observed_exit |= exited;
    }

    pub(super) fn pending(self) -> bool {
        self.bell || self.exit
    }

    pub(super) fn header_status(self, status: &str) -> Cow<'_, str> {
        let marker = match (self.bell, self.exit) {
            (false, false) => return Cow::Borrowed(status),
            (true, false) => "Bell",
            (false, true) => "Exited",
            (true, true) => "Bell and exit",
        };
        if status.is_empty() {
            Cow::Borrowed(marker)
        } else {
            Cow::Owned(format!("{marker} · {status}"))
        }
    }
}

pub(super) fn next_marked(
    order: &[ConsoleId],
    selected: Option<ConsoleId>,
    marked: impl Fn(ConsoleId) -> bool,
) -> Option<ConsoleId> {
    let split = order
        .iter()
        .position(|id| Some(*id) == selected)
        .map_or(0, |index| index + 1);
    order[split..]
        .iter()
        .chain(&order[..split])
        .copied()
        .find(|id| Some(*id) != selected && marked(*id))
}

pub(super) fn update_next(button: &mut Button, pending: usize) {
    let (label, tooltip) = if pending == 0 {
        (
            "Next console".to_owned(),
            "Control+Shift+Page Down".to_owned(),
        )
    } else {
        (
            if pending <= 99 { format!("Next · {pending}") } else { "Next · 99+".to_owned() },
            format!("Consoles with attention: {pending}. Control+Shift+F5 jumps to the next marked console."),
        )
    };
    if button.label() != label {
        button.set_label(&label);
    }
    if button.tooltip().as_deref() != Some(tooltip.as_str()) {
        button.set_tooltip(&tooltip);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pane_layout::{Axis, Layout};

    #[test]
    fn background_bell_and_exit_coalesce_until_the_pane_is_viewed() {
        let mut attention = Attention::default();
        attention.observe(true, true, false);
        assert!(!attention.pending());
        attention.observe(false, true, false);
        attention.observe(false, true, true);
        assert_eq!(attention.header_status("Exit 7"), "Bell and exit · Exit 7");
        attention.observe(true, false, true);
        assert!(!attention.pending());
        attention.observe(false, false, true);
        assert!(!attention.pending(), "a viewed exit must not reappear");
    }

    #[test]
    fn jumps_in_layout_order_and_wraps_without_reselecting_the_current_pane() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let second = layout.split(first, Axis::Vertical).unwrap().0;
        let third = layout.split(second, Axis::Vertical).unwrap().0;
        let order = layout.consoles();
        let marked = |id| id == first || id == third;
        assert_eq!(next_marked(&order, Some(first), marked), Some(third));
        assert_eq!(next_marked(&order, Some(third), marked), Some(first));
        assert_eq!(next_marked(&order, Some(first), |id| id == first), None);
        assert_eq!(next_marked(&order, None, marked), Some(first));
    }

    #[test]
    fn real_terminal_bells_coalesce_without_entering_reply_fifo() {
        let replies = crate::EventSink::default();
        let mut term = alacritty_terminal::Term::new(
            alacritty_terminal::term::Config::default(),
            &crate::TermSize::new(8, 2),
            replies.clone(),
        );
        let mut parser = crate::session_processor();
        parser.advance(&mut term, b"\x1b]0;title\x07");
        assert!(!replies.take_bell());
        parser.advance(&mut term, &[7; 128]);
        assert!(replies.take_bell());
        assert!(!replies.take_bell());
        assert!(replies.0.lock().unwrap().events.is_empty());
        assert!(!replies.0.lock().unwrap().overflow);
    }
}
