//! Byte ranges and navigation for bounded Source windows.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Window {
    pub(crate) start: u64,
    pub(crate) end: u64,
    pub(crate) total: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Move {
    Previous,
    Next,
    Byte(u64),
}

impl Window {
    pub(crate) fn boundary(self, movement: Move) -> Option<(u64, bool)> {
        match movement {
            Move::Previous if self.start > 0 => Some((self.start, true)),
            Move::Next if self.end < self.total => Some((self.end, false)),
            Move::Byte(byte) if byte < self.total => Some((byte, false)),
            _ => None,
        }
    }

    pub(crate) fn label(self) -> String {
        if self.end == 0 {
            return "Source · Empty document".into();
        }
        format!(
            "Source · bytes {}–{} of {}",
            self.start + 1,
            self.end,
            self.total
        )
    }
}

const HISTORY_LIMIT: usize = 16;

#[derive(Clone, Default)]
pub(crate) struct History {
    previous: std::collections::VecDeque<Window>,
    next: std::collections::VecDeque<Window>,
}

impl History {
    pub(crate) fn move_from(&mut self, movement: Move, current: Window) -> Option<Window> {
        fn remember(stack: &mut std::collections::VecDeque<Window>, current: Window) {
            if stack.len() == HISTORY_LIMIT {
                stack.pop_front();
            }
            stack.push_back(current);
        }
        match movement {
            Move::Previous => {
                remember(&mut self.next, current);
                self.previous
                    .pop_back()
                    .filter(|window| window.end == current.start)
            }
            Move::Next => {
                remember(&mut self.previous, current);
                self.next
                    .pop_back()
                    .filter(|window| window.start == current.end)
            }
            Move::Byte(_) => {
                self.previous.clear();
                self.next.clear();
                None
            }
        }
    }
}
