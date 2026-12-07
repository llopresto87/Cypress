use std::collections::VecDeque;

use super::catalog::{CatalogView, Row};

const RETAINED_PAGES: usize = 5;

#[derive(Default)]
pub(super) struct Pages {
    retained: VecDeque<Vec<Row>>,
    selected: usize,
    first_number: usize,
    request: u64,
    phase: Phase,
}

#[derive(Default)]
enum Phase {
    #[default]
    Loading,
    Ready {
        more: bool,
        incomplete: bool,
    },
    #[cfg(feature = "plant-link-check")]
    Stale,
}

impl Pages {
    pub(super) fn request(&self) -> u64 {
        self.request
    }

    pub(super) fn accept(&mut self, rows: Vec<Row>, more: bool, incomplete: bool) {
        if self.retained.len() == RETAINED_PAGES {
            self.retained.pop_front();
            self.first_number = self.first_number.saturating_add(1);
        }
        self.retained.push_back(rows);
        self.selected = self.retained.len() - 1;
        self.phase = Phase::Ready { more, incomplete };
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn can_request(&self) -> bool {
        !matches!(self.phase, Phase::Stale)
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn stale(&mut self) {
        self.phase = Phase::Stale;
    }

    pub(super) fn turn(&mut self, amount: isize) -> bool {
        let (previous, next) = self.paging();
        if amount < 0 && previous {
            self.selected -= 1;
        } else if amount > 0 && next {
            if self.selected + 1 < self.retained.len() {
                self.selected += 1;
            } else {
                self.phase = Phase::Loading;
                self.request = self.request.wrapping_add(1);
            }
        } else {
            return false;
        }
        true
    }

    pub(super) fn paging(&self) -> (bool, bool) {
        if !matches!(self.phase, Phase::Ready { .. }) {
            return (false, false);
        }
        (
            self.selected > 0,
            self.selected + 1 < self.retained.len()
                || matches!(self.phase, Phase::Ready { more: true, .. }),
        )
    }

    /// The number of the page shown (the scan is streamed, so there is no total).
    pub(super) fn page_number(&self) -> Option<usize> {
        matches!(self.phase, Phase::Ready { .. }).then(|| {
            self.first_number
                .saturating_add(self.selected)
                .saturating_add(1)
        })
    }

    pub(super) fn next_label(&self) -> &'static str {
        if self.retained.get(self.selected).is_some_and(Vec::is_empty) {
            "Continue"
        } else {
            "Next"
        }
    }

    pub(super) fn view(&self) -> CatalogView {
        match self.phase {
            Phase::Loading => CatalogView::Loading,
            Phase::Ready { incomplete, .. } => {
                CatalogView::ready(self.retained[self.selected].clone(), incomplete)
            }
            #[cfg(feature = "plant-link-check")]
            Phase::Stale => CatalogView::Failed,
        }
    }

    pub(super) fn status(&self) -> String {
        match self.phase {
            Phase::Loading => "Scanning documents…".into(),
            #[cfg(feature = "plant-link-check")]
            Phase::Stale => "Document scan changed or could not continue. Use Refresh.".into(),
            Phase::Ready { more, incomplete } => {
                let rows = &self.retained[self.selected];
                let page = self
                    .first_number
                    .saturating_add(self.selected)
                    .saturating_add(1);
                let mut status = if rows.is_empty() && more {
                    "No documents in this batch · Continue scanning".to_owned()
                } else if rows.is_empty() && page == 1 && !incomplete {
                    "No supported documents found".to_owned()
                } else if rows.is_empty() {
                    "End of document scan".to_owned()
                } else {
                    format!("Document page {page} · {} records", rows.len())
                };
                if incomplete {
                    status.push_str("\nSome entries unavailable or outside depth limit");
                } else if !more && self.selected + 1 == self.retained.len() {
                    status.push_str("\nEnd of scan");
                }
                if self.selected == 0 && self.first_number != 0 {
                    status.push_str("\nUse Refresh to return to earlier pages");
                }
                status
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_batches_allow_continuation_and_back_cache_is_bounded() {
        let mut pages = Pages::default();
        for number in 0..RETAINED_PAGES + 2 {
            if number > 0 {
                assert!(pages.turn(1));
            }
            pages.accept(Vec::new(), true, false);
            assert_eq!(pages.next_label(), "Continue");
        }
        assert_eq!(pages.retained.len(), RETAINED_PAGES);
        assert_eq!(pages.request(), (RETAINED_PAGES + 1) as u64);
        for _ in 1..RETAINED_PAGES {
            assert!(pages.turn(-1));
        }
        assert!(!pages.turn(-1));
        assert!(pages
            .status()
            .contains("Refresh to return to earlier pages"));
        assert!(pages.turn(1));
        assert_eq!(pages.request(), (RETAINED_PAGES + 1) as u64);
    }
}
