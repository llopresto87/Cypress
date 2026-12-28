//! One nonrecursive watcher for the selected project and its open document.

#[allow(unused_imports)]
use crate::plant::{Collection, FileVersion, Plant};
use std::path::PathBuf;

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Document {
    pub(super) path: PathBuf,
    pub(super) version: FileVersion,
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Target {
    pub(super) selection: u64,
    pub(super) plant_revision: u64,
    pub(super) collection: Option<Collection>,
    pub(super) document: Option<Document>,
    pub(super) image: Option<Document>,
}

/// Whether two watch targets list the same catalog: the same plant root, plant
/// revision and collection. The selected console, the open document and its
/// image are not part of it, and `plant_revision` moves on macOS only, so the
/// root is what tells two projects apart elsewhere (SPEC-0002 §6.9
/// `project_watch`).
fn same_catalog(
    (target, plant): (&Target, &Plant),
    (other, other_plant): (&Target, &Plant),
) -> bool {
    target.plant_revision == other.plant_revision
        && target.collection == other.collection
        && plant.root_path() == other_plant.root_path()
}

#[derive(Default, Debug)]
pub(super) struct Changes {
    pub(super) metadata: bool,
    pub(super) catalog: bool,
    catalog_attached: bool,
    pub(super) document: bool,
    pub(super) image: bool,
    pub(super) unavailable: bool,
    pub(super) git_unavailable: bool,
    pub(super) armed: bool,
    rearm: bool,
}

impl Changes {
    pub(super) fn refreshes_catalog(&self, collection: Option<Collection>) -> bool {
        // Reinstalling a subscription on Reader or Inspector navigation is
        // not evidence that the underlying directory changed: a retarget that
        // keeps the catalog (`same_catalog`) reports no `catalog_attached`.
        // The document cursor checks its ancestry on the next scan step, so
        // Documents is not refreshed by any attach.
        self.catalog || (self.catalog_attached && collection != Some(Collection::Documents))
    }

    /// What a retarget to the same catalog delivers under the new target: the
    /// plant's own changes. Document, image and health belong to the old
    /// subscription; the new one reports its own.
    fn carried(self) -> Self {
        Self {
            metadata: self.metadata,
            catalog: self.catalog,
            catalog_attached: self.catalog_attached,
            ..Self::default()
        }
    }
}

/// Keep even a quiet rearm available to poll. An unrelated change under
/// .git can reinstall the watches without changing HEAD or any displayed
/// state. Only skip the wake after the UI has seen a healthy subscription.
#[derive(Default)]
struct Outcomes {
    pending: Option<(u64, Changes)>,
    healthy: Option<u64>,
}

impl Outcomes {
    fn push(&mut self, generation: u64, changes: Changes) -> bool {
        let wake = self.healthy != Some(generation)
            || changes.metadata
            || changes.catalog
            || changes.catalog_attached
            || changes.document
            || changes.image
            || changes.unavailable
            || changes.git_unavailable;
        if let Some((_, existing)) = self.pending.as_mut().filter(|(id, _)| *id == generation) {
            existing.metadata |= changes.metadata;
            existing.catalog |= changes.catalog;
            existing.catalog_attached |= changes.catalog_attached;
            existing.document |= changes.document;
            existing.image |= changes.image;
            existing.unavailable |= changes.unavailable;
            if changes.armed || changes.git_unavailable {
                existing.git_unavailable = changes.git_unavailable;
            }
            existing.armed |= changes.armed;
        } else {
            self.pending = Some((generation, changes));
        }
        wake
    }

    /// Hand an unpolled outcome of the watch being replaced (`from`) to its
    /// successor (`to`) when the retarget keeps the catalog, or drop it.
    fn retarget(&mut self, from: u64, to: u64, carry: bool) {
        if self.pending.as_ref().is_some_and(|(id, _)| *id == from) {
            self.pending = self
                .pending
                .take()
                .filter(|_| carry)
                .map(|(_, changes)| (to, changes.carried()));
        }
    }

    /// The outcome of the current generation. An older one stays until the
    /// worker carries it over or drops it (`retarget`): the UI bumps the
    /// generation before the worker sees the new target.
    fn take_current(&mut self, generation: u64) -> Option<Changes> {
        if self.pending.as_ref()?.0 != generation {
            return None;
        }
        self.take().map(|(_, changes)| changes)
    }

    fn take(&mut self) -> Option<(u64, Changes)> {
        let (generation, changes) = self.pending.take()?;
        if changes.unavailable || changes.git_unavailable {
            self.healthy = None;
        } else if changes.armed {
            self.healthy = Some(generation);
        }
        Some((generation, changes))
    }
}

/// A worker's retarget to `next` as generation `generation`, replacing the
/// watch `previous` (its generation, target and plant): returns whether it
/// keeps the catalog (`same_catalog`). Then the old watch's unpolled outcome
/// and its debounced changes are delivered under the new target, and the new
/// watch reports no `catalog_attached`; otherwise both are dropped with the
/// old generation and a new watch reports the catalog attached
/// (SPEC-0002 §6.9 `project_watch`).
fn retarget(
    outcome: &std::sync::Mutex<Outcomes>,
    previous: Option<(u64, &Target, &Plant)>,
    next: Option<&(Target, Plant)>,
    generation: u64,
    dirty: &mut Changes,
) -> bool {
    let carry = previous
        .zip(next)
        .is_some_and(|((_, old, old_plant), (target, plant))| {
            same_catalog((old, old_plant), (target, plant))
        });
    if let Some((from, _, _)) = previous {
        outcome.lock().unwrap().retarget(from, generation, carry);
    }
    *dirty = if carry {
        std::mem::take(dirty).carried()
    } else {
        Changes::default()
    };
    carry
}

#[cfg(test)]
mod outcome_tests {
    use super::*;

    #[test]
    fn quiet_rearms_skip_wakes_but_changes_recovery_and_new_targets_wake() {
        let mut outcomes = Outcomes::default();
        let armed = || Changes { armed: true, ..Changes::default() };
        assert!(outcomes.push(1, armed()));
        assert!(outcomes.take().unwrap().1.armed);
        assert!(!outcomes.push(1, armed()));
        assert!(outcomes.push(1, Changes { document: true, ..Changes::default() }));
        let (_, merged) = outcomes.take().unwrap();
        assert!(merged.armed && merged.document);
        assert!(outcomes.push(1, Changes { git_unavailable: true, ..armed() }));
        assert!(outcomes.take().unwrap().1.git_unavailable);
        assert!(outcomes.push(1, armed()));
        assert!(outcomes.take().unwrap().1.armed);
        assert!(!outcomes.push(1, armed()));
        assert!(outcomes.push(2, armed()));
        assert_eq!(outcomes.take().unwrap().0, 2);
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use super::*;
    use std::{
        collections::BTreeMap,
        fs::File,
        io,
        os::fd::{AsRawFd, FromRawFd, OwnedFd},
        path::Path,
        sync::{
            atomic::{AtomicBool, Ordering},
            Arc, Mutex,
        },
        thread,
        time::{Duration, Instant},
    };

    const QUIET: Duration = Duration::from_millis(140);
    const MAX_DELAY: Duration = Duration::from_millis(700);
    const USER: libc::uintptr_t = 1;
    const BREAKS_HANDLE: u32 = libc::NOTE_DELETE | libc::NOTE_RENAME | libc::NOTE_REVOKE;
    const VNODE_FLAGS: u32 =
        BREAKS_HANDLE | libc::NOTE_WRITE | libc::NOTE_EXTEND | libc::NOTE_ATTRIB;
    const MAX_PARENT_DEPTH: usize = 16;
    const MAX_HANDLES: usize = 24;

    enum Command {
        Set(u64, Option<(Target, Plant)>),
        Stop,
    }

    struct Shared {
        queue: OwnedFd,
        command: Mutex<Option<Command>>,
        outcome: Mutex<Outcomes>,
        alive: AtomicBool,
    }

    pub(in crate::dynamic_panes) struct Sync {
        shared: Arc<Shared>,
        key: Option<Target>,
        generation: u64,
    }

    impl Sync {
        pub(in crate::dynamic_panes) fn new() -> io::Result<Self> {
            // SAFETY: kqueue returns a new owned descriptor on success.
            let descriptor = unsafe { libc::kqueue() };
            if descriptor < 0 {
                return Err(io::Error::last_os_error());
            }
            let queue = unsafe { OwnedFd::from_raw_fd(descriptor) };
            // Do not leak the watcher through a registered console's exec.
            rustix::io::fcntl_setfd(&queue, rustix::io::FdFlags::CLOEXEC)?;
            register(
                &queue,
                event(USER, libc::EVFILT_USER, libc::EV_ADD | libc::EV_CLEAR, 0),
            )?;
            let shared = Arc::new(Shared {
                queue,
                command: Mutex::new(None),
                outcome: Mutex::default(),
                alive: AtomicBool::new(true),
            });
            let worker = shared.clone();
            thread::Builder::new()
                .name("selected-project-watch".into())
                .spawn(move || {
                    worker_loop(&worker);
                    worker.alive.store(false, Ordering::Release);
                    fltk::app::awake();
                })?;
            Ok(Self {
                shared,
                key: None,
                generation: 0,
            })
        }

        pub(in crate::dynamic_panes) fn set(&mut self, next: Option<(Target, Plant)>) {
            if self.key.as_ref() == next.as_ref().map(|(key, _)| key) {
                return;
            }
            self.key = next.as_ref().map(|(key, _)| key.clone());
            self.generation = self.generation.wrapping_add(1);
            *self.shared.command.lock().unwrap() = Some(Command::Set(self.generation, next));
            if wake(&self.shared.queue).is_err() {
                publish(
                    &self.shared,
                    self.generation,
                    Changes {
                        unavailable: true,
                        ..Changes::default()
                    },
                );
            }
        }

        pub(in crate::dynamic_panes) fn failed(&self) -> bool {
            !self.shared.alive.load(Ordering::Acquire)
        }

        pub(in crate::dynamic_panes) fn poll(&self) -> Option<Changes> {
            self.key.as_ref()?;
            self.shared
                .outcome
                .lock()
                .unwrap()
                .take_current(self.generation)
        }
    }

    impl Drop for Sync {
        fn drop(&mut self) {
            *self.shared.command.lock().unwrap() = Some(Command::Stop);
            let _ = wake(&self.shared.queue);
        }
    }

    fn event(ident: libc::uintptr_t, filter: i16, flags: u16, fflags: u32) -> libc::kevent {
        libc::kevent {
            ident,
            filter,
            flags,
            fflags,
            data: 0,
            udata: std::ptr::null_mut(),
        }
    }

    fn register(queue: &OwnedFd, change: libc::kevent) -> io::Result<()> {
        // SAFETY: change is a live kevent and there is no output buffer.
        let result = unsafe {
            libc::kevent(
                queue.as_raw_fd(),
                &change,
                1,
                std::ptr::null_mut(),
                0,
                std::ptr::null(),
            )
        };
        if result < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    fn wake(queue: &OwnedFd) -> io::Result<()> {
        register(queue, event(USER, libc::EVFILT_USER, 0, libc::NOTE_TRIGGER))
    }

    fn publish(shared: &Shared, generation: u64, changes: Changes) {
        let wake = shared.outcome.lock().unwrap().push(generation, changes);
        if wake {
            crate::wake_ui();
        }
    }

    #[derive(Clone, Copy)]
    enum Kind {
        Directory { catalog: bool },
        Seed,
        GitDirectory,
        GitHead,
        Document,
        Image,
    }

    struct Installed {
        generation: u64,
        target: Target,
        plant: Plant,
        handles: Vec<(File, Kind)>,
        git_head_version: Option<FileVersion>,
    }

    fn include_ancestors(paths: &mut BTreeMap<PathBuf, bool>, path: &Path, catalog: bool) -> bool {
        if path.components().count() > MAX_PARENT_DEPTH {
            return false;
        }
        for ancestor in path.ancestors() {
            *paths.entry(ancestor.to_owned()).or_default() |= catalog;
        }
        true
    }

    impl Installed {
        fn new(
            queue: &OwnedFd,
            generation: u64,
            target: Target,
            plant: Plant,
            initial: bool,
        ) -> (Self, Changes) {
            let mut watch = Self {
                generation,
                target,
                plant,
                handles: Vec::with_capacity(MAX_HANDLES),
                git_head_version: None,
            };
            let mut changes = Changes {
                catalog_attached: initial && watch.target.collection.is_some(),
                armed: true,
                ..Changes::default()
            };
            let root = match watch.plant.watch_root() {
                Ok(root) => root,
                Err(_) => {
                    changes.metadata = true;
                    changes.unavailable = true;
                    return (watch, changes);
                }
            };
            let mut paths = BTreeMap::new();
            include_ancestors(&mut paths, Path::new("docs/graph"), false);
            include_ancestors(&mut paths, Path::new(".cypress"), false);
            if let Some(collection) = watch.target.collection {
                let path = Plant::collection_watch_path(collection);
                changes.unavailable |= !include_ancestors(&mut paths, &path, true);
            }
            let overview = watch.target.collection == Some(Collection::Index);
            if let Some(parent) = watch
                .target
                .document
                .as_ref()
                .and_then(|doc| doc.path.parent())
            {
                changes.unavailable |= !include_ancestors(&mut paths, parent, false);
            }
            if let Some(parent) = watch
                .target
                .image
                .as_ref()
                .and_then(|image| image.path.parent())
            {
                changes.image |= !include_ancestors(&mut paths, parent, false);
            }
            let catalog = paths.remove(Path::new("")).unwrap_or_default();
            watch.add(queue, root, Kind::Directory { catalog }, &mut changes);
            for (path, catalog) in paths {
                match watch.plant.watch_directory(&path) {
                    Ok(file) => watch.add(queue, file, Kind::Directory { catalog }, &mut changes),
                    // A watched ancestor will report creation of the missing component.
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(_) => changes.unavailable = true,
                }
            }
            match watch.plant.watch_seed() {
                Ok(file) => watch.add(queue, file, Kind::Seed, &mut changes),
                Err(_) => changes.unavailable = true,
            }
            if overview {
                let mut git = Changes::default();
                match watch.plant.watch_directory(Path::new(".git")) {
                    Ok(directory) => {
                        watch.add(queue, directory, Kind::GitDirectory, &mut git);
                        match watch.plant.watch_git_head() {
                            Ok((file, version)) => {
                                watch.git_head_version = Some(version);
                                watch.add(queue, file, Kind::GitHead, &mut git);
                            }
                            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                            Err(_) => git.unavailable = true,
                        }
                    }
                    // Missing .git can be created under the watched project root.
                    // A Git pointer file denotes a checkout this reader does not follow.
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                        ) => {}
                    Err(_) => git.unavailable = true,
                }
                changes.git_unavailable = git.unavailable;
            }
            if let Some(document) = &watch.target.document {
                match watch.plant.watch_document(&document.path) {
                    Ok((file, version)) => {
                        changes.document = version != document.version;
                        watch.add(queue, file, Kind::Document, &mut changes);
                    }
                    Err(_) => changes.document = true,
                }
            }
            if let Some(image) = &watch.target.image {
                match watch.plant.watch_png(&image.path) {
                    Ok((file, version)) => {
                        changes.image |= version != image.version;
                        let mut asset = Changes::default();
                        watch.add(queue, file, Kind::Image, &mut asset);
                        changes.image |= asset.unavailable;
                    }
                    Err(_) => changes.image = true,
                }
            }
            if watch.plant.watch_root().is_err() {
                watch.handles.clear();
                changes.metadata = true;
                changes.unavailable = true;
            }
            (watch, changes)
        }

        fn add(&mut self, queue: &OwnedFd, file: File, kind: Kind, changes: &mut Changes) {
            if self.handles.len() >= MAX_HANDLES
                || register(
                    queue,
                    event(
                        file.as_raw_fd() as _,
                        libc::EVFILT_VNODE,
                        libc::EV_ADD | libc::EV_CLEAR,
                        VNODE_FLAGS,
                    ),
                )
                .is_err()
            {
                changes.unavailable = true;
                return;
            }
            self.handles.push((file, kind));
        }

        fn observe(&self, observed: libc::kevent, changes: &mut Changes) -> bool {
            let descriptor = observed.ident as i32;
            let Some((_, kind)) = self
                .handles
                .iter()
                .find(|(file, _)| file.as_raw_fd() == descriptor)
            else {
                return false;
            };
            let failed = observed.flags & libc::EV_ERROR != 0;
            if matches!(kind, Kind::GitDirectory | Kind::GitHead) {
                changes.git_unavailable |= failed;
            } else {
                changes.unavailable |= failed;
            }
            match kind {
                Kind::Directory { catalog } => {
                    changes.catalog |= catalog;
                    changes.rearm = true;
                }
                Kind::Seed => changes.metadata = true,
                Kind::GitDirectory | Kind::GitHead => changes.rearm = true,
                Kind::Document | Kind::Image => {
                    changes.rearm |= observed.fflags & BREAKS_HANDLE != 0
                }
            }
            true
        }
    }

    fn is_current(plant: &Plant, doc: &Document) -> bool {
        plant
            .watch_document(&doc.path)
            .is_ok_and(|(_, current)| doc.version == current)
    }

    fn worker_loop(shared: &Shared) {
        let mut installed = None::<Installed>;
        let mut dirty = Changes::default();
        let mut debounce = None::<(Instant, Instant)>;
        loop {
            let command = shared.command.lock().unwrap().take();
            match command {
                Some(Command::Stop) => return,
                Some(Command::Set(generation, next)) => {
                    let previous = installed.take();
                    let carry = retarget(
                        &shared.outcome,
                        previous
                            .as_ref()
                            .map(|old| (old.generation, &old.target, &old.plant)),
                        next.as_ref(),
                        generation,
                        &mut dirty,
                    );
                    debounce = debounce.filter(|_| dirty.catalog || dirty.metadata);
                    if let Some((target, plant)) = next {
                        let (watch, mut changes) =
                            Installed::new(&shared.queue, generation, target, plant, !carry);
                        // The old watch is still subscribed: what changed before
                        // the new one was is queued on it, and read here.
                        if let Some(old) = previous.as_ref().filter(|_| carry) {
                            if hand_over(shared, old, &watch, &mut dirty) {
                                let now = Instant::now();
                                debounce.get_or_insert((now, now + QUIET));
                            }
                        }
                        // A HEAD the old watch saw move but had not compared yet
                        // is compared here.
                        let git_head_version = previous.and_then(|old| old.git_head_version);
                        changes.catalog |= carry && git_head_version != watch.git_head_version;
                        publish(shared, generation, changes);
                        installed = Some(watch);
                    }
                }
                None => {}
            }
            let now = Instant::now();
            let remaining = debounce.map(|(_, deadline)| deadline.saturating_duration_since(now));
            if remaining == Some(Duration::ZERO) {
                if let Some(watch) = &installed {
                    dirty.metadata |= watch.plant.watch_root().is_err();
                    dirty.document = watch
                        .target
                        .document
                        .as_ref()
                        .is_some_and(|doc| dirty.metadata || !is_current(&watch.plant, doc));
                    dirty.image |= watch.target.image.as_ref().is_some_and(|image| {
                        dirty.metadata
                            || !watch
                                .plant
                                .watch_png(&image.path)
                                .is_ok_and(|(_, version)| version == image.version)
                    });
                    let generation = watch.generation;
                    if dirty.rearm && !dirty.metadata {
                        let (updated, changes) = Installed::new(
                            &shared.queue,
                            generation,
                            watch.target.clone(),
                            watch.plant.clone(),
                            false,
                        );
                        dirty.metadata |= changes.metadata;
                        dirty.document |= changes.document;
                        dirty.image |= changes.image;
                        dirty.unavailable |= changes.unavailable;
                        dirty.catalog |= watch.git_head_version != updated.git_head_version;
                        dirty.git_unavailable = changes.git_unavailable;
                        dirty.armed |= changes.armed;
                        installed = Some(updated);
                    }
                    publish(shared, generation, std::mem::take(&mut dirty));
                }
                debounce = None;
                continue;
            }

            let timeout = remaining.map(|value| libc::timespec {
                tv_sec: value.as_secs() as _,
                tv_nsec: value.subsec_nanos() as _,
            });
            let mut events = [event(0, 0, 0, 0); MAX_HANDLES + 1];
            // SAFETY: events has the capacity passed to kevent, and timeout remains live.
            let count = unsafe {
                libc::kevent(
                    shared.queue.as_raw_fd(),
                    std::ptr::null(),
                    0,
                    events.as_mut_ptr(),
                    events.len() as i32,
                    timeout
                        .as_ref()
                        .map_or(std::ptr::null(), std::ptr::from_ref),
                )
            };
            if count < 0 {
                if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                if let Some(watch) = &installed {
                    publish(
                        shared,
                        watch.generation,
                        Changes {
                            unavailable: true,
                            ..Changes::default()
                        },
                    );
                }
                return;
            }
            // In a batch that also holds a control wake the notes are still
            // recorded: they are dequeued now, and a retarget to the same
            // catalog carries them. The command is taken at the loop's top.
            let events = &events[..count as usize];
            if let Some(watch) = &installed {
                let mut changed = false;
                for &entry in events {
                    if entry.filter == libc::EVFILT_VNODE {
                        changed |= watch.observe(entry, &mut dirty);
                    }
                }
                if changed {
                    let now = Instant::now();
                    let first = debounce.map_or(now, |(first, _)| first);
                    debounce = Some((first, (now + QUIET).min(first + MAX_DELAY)));
                }
            }
        }
    }

    /// Read what is queued for `old` and `new` without waiting, as a retarget
    /// that keeps the catalog does while both are subscribed. The catalog and
    /// metadata changes of `old` are added to `dirty`; everything of `new` is.
    /// Returns whether anything was noted.
    fn hand_over(shared: &Shared, old: &Installed, new: &Installed, dirty: &mut Changes) -> bool {
        let now = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        let mut events = [event(0, 0, 0, 0); 2 * MAX_HANDLES + 1];
        // SAFETY: events has the capacity passed to kevent, and now is live.
        let count = unsafe {
            libc::kevent(
                shared.queue.as_raw_fd(),
                std::ptr::null(),
                0,
                events.as_mut_ptr(),
                events.len() as i32,
                &now,
            )
        };
        let mut missed = Changes::default();
        let mut noted = false;
        for &entry in &events[..count.max(0) as usize] {
            if entry.filter == libc::EVFILT_VNODE {
                noted |= old.observe(entry, &mut missed);
                noted |= new.observe(entry, dirty);
            } else if entry.filter == libc::EVFILT_USER && shared.command.lock().unwrap().is_some() {
                // A newer command's wake was dequeued here: queue it again.
                if wake(&shared.queue).is_err() {
                    dirty.unavailable = true;
                }
            }
        }
        dirty.metadata |= missed.metadata;
        dirty.catalog |= missed.catalog;
        noted
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::fs;

        fn wait_for(sync: &Sync, expected: impl Fn(&Changes) -> bool) -> Changes {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                if let Some(changes) = sync.poll() {
                    if expected(&changes) {
                        return changes;
                    }
                }
                assert!(Instant::now() < deadline, "watched change did not arrive");
                thread::sleep(Duration::from_millis(10));
            }
        }

        #[test]
        fn attaching_and_retargeting_documents_preserves_cursor_until_real_change() -> io::Result<()>
        {
            let scratch =
                crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
            let root = scratch.working_directory(false)?;
            let document = PathBuf::from("docs/graph/index.md");
            fs::create_dir(root.join(".cypress"))?;
            fs::create_dir_all(root.join("docs/graph"))?;
            fs::write(root.join(".cypress/seed.json"), r#"{"seed":"cypress"}"#)?;
            fs::write(root.join(&document), "# Fixture")?;
            let plant = Plant::open(&root)?;
            let mut sync = Sync::new()?;
            let mut target = Target {
                selection: 1,
                plant_revision: 0,
                collection: Some(Collection::Documents),
                document: None,
                image: None,
            };
            let check_attach = |changes: Changes| {
                assert!(!changes.unavailable && !changes.metadata && !changes.catalog);
                assert!(!changes.refreshes_catalog(Some(Collection::Documents)));
            };
            sync.set(Some((target.clone(), plant.clone())));
            let first = wait_for(&sync, |changes| changes.armed);
            assert!(first.catalog_attached);
            assert!(first.refreshes_catalog(Some(Collection::Index)));
            check_attach(first);

            target.collection = None;
            target.document = Some(Document {
                path: document.clone(),
                version: plant.read(&document)?.version,
            });
            sync.set(Some((target.clone(), plant.clone())));
            check_attach(wait_for(&sync, |changes| changes.armed));

            target.collection = Some(Collection::Documents);
            sync.set(Some((target.clone(), plant.clone())));
            check_attach(wait_for(&sync, |changes| changes.armed));

            target.document = None;
            sync.set(Some((target, plant)));
            check_attach(wait_for(&sync, |changes| changes.armed));

            fs::write(root.join("new.md"), "# Change")?;
            let change = wait_for(&sync, |changes| changes.catalog);
            assert!(change.refreshes_catalog(Some(Collection::Documents)));
            Ok(())
        }

        #[test]
        fn a_change_made_just_before_a_retarget_to_the_same_catalog_is_not_lost() -> io::Result<()> {
            let scratch =
                crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
            let root = scratch.working_directory(false)?;
            fs::create_dir(root.join(".cypress"))?;
            fs::create_dir_all(root.join("docs/graph"))?;
            fs::write(root.join(".cypress/seed.json"), r#"{"seed":"cypress"}"#)?;
            let plant = Plant::open(&root)?;
            let mut target = Target {
                selection: 1,
                plant_revision: 0,
                collection: Some(Collection::Index),
                document: None,
                image: None,
            };
            let mut sync = Sync::new()?;
            sync.set(Some((target.clone(), plant.clone())));
            wait_for(&sync, |changes| changes.armed);
            for round in 0..20 {
                thread::sleep(Duration::from_millis(5));
                target.selection += 1;
                fs::write(root.join(format!("docs/graph/{round}.md")), "new")?;
                sync.set(Some((target.clone(), plant.clone())));
                wait_for(&sync, |changes| changes.catalog);
                // Let the change settle so the next round's is its own.
                thread::sleep(Duration::from_millis(200));
                while sync.poll().is_some() {}
            }
            Ok(())
        }

        #[test]
        fn rearms_created_collection_and_invalidates_replaced_graph_ancestor() -> io::Result<()> {
            let scratch =
                crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
            let root = scratch.working_directory(false)?;
            fs::create_dir(root.join(".cypress"))?;
            fs::create_dir_all(root.join("docs/graph"))?;
            fs::write(root.join(".cypress/seed.json"), r#"{"seed":"cypress"}"#)?;
            let plant = Plant::open(&root)?;
            let target = Target {
                selection: 1,
                plant_revision: 0,
                collection: Some(Collection::Api),
                document: None,
                image: None,
            };
            let mut sync = Sync::new()?;
            sync.set(Some((target.clone(), plant.clone())));
            assert!(!wait_for(&sync, |changes| changes.armed).unavailable);
            fs::create_dir(root.join("docs/graph/api"))?;
            let added = wait_for(&sync, |changes| changes.catalog && changes.armed);
            assert!(!added.metadata);
            fs::write(root.join("docs/graph/api/inside.md"), "new descendant")?;
            wait_for(&sync, |changes| changes.catalog && changes.armed);

            fs::rename(root.join("docs"), root.join("old-docs"))?;
            fs::create_dir_all(root.join("docs/graph"))?;
            wait_for(&sync, |changes| changes.metadata);
            let (attempt, changes) = Installed::new(&sync.shared.queue, 2, target, plant, true);
            assert!(changes.metadata && attempt.handles.is_empty());
            Ok(())
        }

        #[test]
        fn watches_head_creation_in_place_update_and_atomic_replacement_for_overview(
        ) -> io::Result<()> {
            let scratch =
                crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
            let root = scratch.working_directory(false)?;
            fs::create_dir(root.join(".cypress"))?;
            fs::create_dir_all(root.join("docs/graph"))?;
            fs::write(root.join(".cypress/seed.json"), r#"{"seed":"cypress"}"#)?;
            let plant = Plant::open(&root)?;
            let mut sync = Sync::new()?;
            let target = Target {
                selection: 1,
                plant_revision: 0,
                collection: Some(Collection::Index),
                document: None,
                image: None,
            };
            sync.set(Some((target.clone(), plant.clone())));
            assert!(!wait_for(&sync, |changes| changes.armed).unavailable);
            fs::create_dir(root.join(".git"))?;
            let head = root.join(".git/HEAD");
            fs::write(&head, "ref: refs/heads/first\n")?;
            assert!(!wait_for(&sync, |changes| changes.catalog && changes.armed).unavailable);
            fs::write(root.join(".git/unrelated"), "other Git metadata")?;
            let unrelated = wait_for(&sync, |changes| changes.armed);
            assert!(!unrelated.catalog && !unrelated.git_unavailable);
            fs::write(&head, "ref: refs/heads/second\n")?;
            assert!(!wait_for(&sync, |changes| changes.catalog).unavailable);
            let fresh = root.join(".git/new-head");
            fs::write(&fresh, "ref: refs/heads/third\n")?;
            fs::rename(&fresh, &head)?;
            assert!(!wait_for(&sync, |changes| changes.catalog && changes.armed).unavailable);
            let non_queue = OwnedFd::from(File::open(&root)?);
            let (_, failure) = Installed::new(&non_queue, 2, target, plant, true);
            assert!(
                failure.git_unavailable,
                "valid HEAD subscription failure must be surfaced"
            );
            Ok(())
        }

        #[test]
        fn watches_image_replacement_without_marking_the_document_stale() -> io::Result<()> {
            let scratch =
                crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
            let root = scratch.working_directory(false)?;
            let document = PathBuf::from("docs/graph/index.md");
            let image = PathBuf::from("docs/graph/diagram.png");
            fs::create_dir(root.join(".cypress"))?;
            fs::create_dir_all(root.join("docs/graph"))?;
            fs::write(root.join(".cypress/seed.json"), r#"{"seed":"cypress"}"#)?;
            fs::write(root.join(&document), "![diagram](diagram.png)")?;
            fs::write(root.join(&image), "asset before")?;
            let plant = Plant::open(&root)?;
            let target = Target {
                selection: 1,
                plant_revision: 0,
                collection: Some(Collection::Index),
                document: Some(Document {
                    path: document.clone(),
                    version: plant.read(&document)?.version,
                }),
                image: Some(Document {
                    path: image.clone(),
                    version: plant.watch_png(&image)?.1,
                }),
            };
            let mut sync = Sync::new()?;
            sync.set(Some((target, plant)));
            let armed = wait_for(&sync, |changes| changes.armed);
            assert!(!armed.document && !armed.image);
            fs::write(root.join("new"), "asset replacement")?;
            fs::rename(root.join("new"), root.join(&image))?;
            let changed = wait_for(&sync, |changes| changes.image);
            assert!(!changed.document && !changed.metadata);
            fs::write(root.join(&image), "asset changed again")?;
            fs::write(root.join(&document), "# Changed document")?;
            let combined = wait_for(&sync, |changes| changes.image && changes.document);
            assert!(!combined.metadata);
            Ok(())
        }

        #[test]
        fn watches_atomic_replace_and_drops_inactive_project_events() -> io::Result<()> {
            let scratch =
                crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir())?;
            let a = scratch.working_directory(false)?;
            let b = scratch.working_directory(true)?;
            let path = PathBuf::from("docs/graph/record.md");
            let build = |root: &Path| -> io::Result<Plant> {
                fs::create_dir(root.join(".cypress"))?;
                fs::create_dir_all(root.join("docs/graph"))?;
                fs::write(root.join(".cypress/seed.json"), r#"{"seed":"cypress"}"#)?;
                fs::write(root.join(&path), "before")?;
                Plant::open(root)
            };
            let first = build(&a)?;
            let second = build(&b)?;
            let target = |selection, plant: &Plant| -> io::Result<Target> {
                Ok(Target {
                    selection,
                    plant_revision: 0,
                    collection: Some(Collection::Index),
                    image: None,
                    document: Some(Document {
                        path: path.clone(),
                        version: plant.read(&path)?.version,
                    }),
                })
            };
            let mut sync = Sync::new()?;
            sync.set(Some((target(1, &first)?, first)));
            let armed = wait_for(&sync, |changes| changes.armed);
            assert!(!armed.document && !armed.unavailable);
            fs::write(a.join("new"), "atomic replacement")?;
            fs::rename(a.join("new"), a.join(&path))?;
            let changed = wait_for(&sync, |changes| changes.document);
            assert!(!changed.metadata);
            sync.set(Some((target(2, &second)?, second)));
            wait_for(&sync, |changes| changes.armed);
            fs::write(a.join(&path), "inactive")?;
            thread::sleep(QUIET + Duration::from_millis(50));
            assert!(sync.poll().is_none());
            fs::remove_file(b.join(&path))?;
            wait_for(&sync, |changes| changes.document);
            Ok(())
        }
    }
}

#[cfg(any(target_os = "linux", windows))]
mod portable;

#[cfg(target_os = "macos")]
pub(super) use macos::Sync;
#[cfg(any(target_os = "linux", windows))]
pub(super) use portable::Sync;
