use super::registry::Project;
use crate::plant::Plant;
use std::{
    collections::HashSet,
    io,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

const MAX_READS: usize = 2;

pub(in crate::dynamic_panes) enum Update {
    Loading(usize),
    Busy(usize),
    Ready(usize, io::Result<Plant>),
}

#[derive(Default)]
pub(in crate::dynamic_panes) struct Loader {
    active: Vec<Active>,
    completed: HashSet<usize>,
    busy: Option<usize>,
}

struct Active {
    id: usize,
    stale: bool,
    receive: Receiver<io::Result<Plant>>,
}

impl Loader {
    pub(in crate::dynamic_panes) fn invalidate(&mut self, id: usize) {
        self.completed.remove(&id);
        for pending in &mut self.active {
            if pending.id == id {
                pending.stale = true;
            }
        }
    }

    pub(in crate::dynamic_panes) fn update(
        &mut self,
        selected: Option<(usize, &Project)>,
    ) -> Option<Update> {
        let desired = selected.map(|(id, _)| id);
        let mut outcome = None;
        self.active.retain(|pending| {
            let result = match pending.receive.try_recv() {
                Ok(result) => result,
                Err(TryRecvError::Disconnected) => {
                    Err(io::Error::other("Project inspection worker stopped"))
                }
                Err(TryRecvError::Empty) => return true,
            };
            if !pending.stale && desired == Some(pending.id) {
                outcome = Some((pending.id, result));
            }
            false
        });
        if let Some((id, result)) = outcome {
            self.completed.insert(id);
            self.busy = None;
            return Some(Update::Ready(id, result));
        }

        let (id, project) = selected?;
        if self.completed.contains(&id)
            || self
                .active
                .iter()
                .any(|pending| pending.id == id && !pending.stale)
        {
            self.busy = None;
            return None;
        }
        if self.active.len() >= MAX_READS {
            return (self.busy.replace(id) != Some(id)).then_some(Update::Busy(id));
        }
        self.busy = None;
        let worker = project.try_clone().and_then(|project| {
            let (send, receive) = mpsc::sync_channel(1);
            thread::Builder::new()
                .name("registered-project-metadata".into())
                .spawn(move || {
                    let _ = send.send(project.load_plant());
                    fltk::app::awake();
                })?;
            Ok(receive)
        });
        match worker {
            Ok(receive) => {
                self.active.push(Active {
                    id,
                    stale: false,
                    receive,
                });
                Some(Update::Loading(id))
            }
            Err(error) => {
                self.completed.insert(id);
                Some(Update::Ready(id, Err(error)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Registry;
    use super::*;
    use std::fs;

    #[test]
    fn worker_limit_is_visible_and_a_stale_result_releases_a_slot() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
        let root = scratch.working_directory(false)?;
        let mut registry = Registry::default();
        for folder in ["a", "b", "c"] {
            fs::create_dir(root.join(folder))?;
            registry.register(&root.join(folder), |_, _| Ok(()))?;
        }
        let (held_one, one) = mpsc::sync_channel(1);
        let (held_two, two) = mpsc::sync_channel(1);
        let mut loader = Loader {
            active: vec![
                Active {
                    id: 0,
                    stale: false,
                    receive: one,
                },
                Active {
                    id: 1,
                    stale: false,
                    receive: two,
                },
            ],
            ..Loader::default()
        };
        let desired = registry.get(2).map(|project| (2, project));
        assert!(matches!(loader.update(desired), Some(Update::Busy(2))));
        assert!(loader.update(desired).is_none());
        held_one
            .send(Err(io::Error::other("stale result")))
            .unwrap();
        assert!(loader.update(None).is_none());
        assert_eq!(loader.active.len(), 1);
        assert!(loader.active.iter().all(|pending| pending.id != 0));
        drop(held_two);
        for folder in ["a", "b", "c"] {
            fs::remove_dir(root.join(folder))?;
        }
        Ok(())
    }

    #[test]
    fn wrong_registered_root_is_rejected_before_plant_files_are_opened() -> io::Result<()> {
        let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
        let root = scratch.working_directory(false)?;
        let project = root.join("project");
        let original = root.join("original");
        fs::create_dir(&project)?;
        let result = (|| {
            let mut registry = Registry::default();
            registry.register(&project, |_, _| Ok(()))?;
            fs::rename(&project, &original)?;
            fs::create_dir(&project)?;
            let error = registry.get(0).unwrap().load_plant().unwrap_err();
            assert!(error.to_string().contains("replaced"));
            Ok(())
        })();
        let _ = fs::remove_dir(project);
        let _ = fs::remove_dir(original);
        result
    }
}
