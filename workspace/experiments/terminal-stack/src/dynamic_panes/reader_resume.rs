use super::{reader::Context, ConsoleId, ProjectId};
use std::collections::VecDeque;

const LIMIT: usize = 32;

pub(super) struct Entry<T> {
    key: (ConsoleId, ProjectId),
    pub(super) serial: u64,
    pub(super) caption: String,
    pub(super) visit: T,
}

pub(super) struct SavedReaders<T> {
    entries: VecDeque<Entry<T>>,
    serial: u64,
}

impl<T> Default for SavedReaders<T> {
    fn default() -> Self {
        Self {
            entries: VecDeque::new(),
            serial: 0,
        }
    }
}

impl<T> SavedReaders<T> {
    pub(super) fn save(&mut self, context: Context, visit: T, caption: String) {
        self.clear_console(context.console);
        if self.entries.len() >= LIMIT {
            self.entries.pop_front();
        }
        self.serial = self.serial.wrapping_add(1);
        self.entries.push_back(Entry {
            key: (context.console, context.project),
            serial: self.serial,
            caption,
            visit,
        });
    }

    pub(super) fn get(&self, context: Context) -> Option<&Entry<T>> {
        let key = (context.console, context.project);
        self.entries.iter().find(|entry| entry.key == key)
    }

    pub(super) fn clear_console(&mut self, console: ConsoleId) {
        self.entries.retain(|entry| entry.key.0 != console);
    }

    pub(super) fn clear_project(&mut self, project: ProjectId) {
        self.entries.retain(|entry| entry.key.1 != project);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pane_layout::{Axis, Layout};

    #[test]
    fn remembers_one_visit_per_console_project_across_selection_epochs() {
        let mut layout = Layout::default();
        let alpha = layout.open_first().unwrap();
        let (second, _) = layout.split(alpha, Axis::Vertical).unwrap();
        let original = Context {
            console: alpha,
            project: ProjectId::Alpha,
            selection_epoch: 2,
        };
        let revisited = Context {
            selection_epoch: 9,
            ..original
        };
        let same_project = Context {
            console: second,
            ..original
        };
        let beta = Context {
            project: ProjectId::Beta,
            ..original
        };
        let mut saved = SavedReaders::default();
        saved.save(original, 10, "Alpha".into());
        saved.save(same_project, 20, "Same project, second console".into());
        assert_eq!(saved.get(revisited).unwrap().visit, 10);
        assert_eq!(saved.get(same_project).unwrap().visit, 20);
        assert!(saved.get(beta).is_none());
        let previously_presented = saved.get(original).unwrap().serial;
        saved.save(revisited, 30, "New document".into());
        assert_ne!(saved.get(original).unwrap().serial, previously_presented);
        saved.clear_console(alpha);
        assert!(saved.get(revisited).is_none());
        assert_eq!(saved.get(same_project).unwrap().visit, 20);
        saved.clear_project(ProjectId::Alpha);
        assert!(saved.get(same_project).is_none());
    }

    #[test]
    fn oldest_visit_is_evicted_at_the_bound() {
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let mut console = first;
        let mut saved = SavedReaders::default();
        for index in 0..=LIMIT {
            saved.save(
                Context {
                    console,
                    project: ProjectId::Alpha,
                    selection_epoch: 0,
                },
                index,
                "Document".into(),
            );
            if index < LIMIT {
                (console, _) = layout.split(console, Axis::Vertical).unwrap();
            }
        }
        assert_eq!(saved.entries.len(), LIMIT);
        assert!(saved.entries.iter().all(|entry| entry.key.0 != first));
    }
}
