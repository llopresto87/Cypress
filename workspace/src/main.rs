//! UI definition fixture with an optional read-only plant source preview. No processes are launched.
mod document_search;
mod identifier;
mod markdown_tables;
mod plant;
mod shortcut_guard;
struct WorkerPermit(Arc<AtomicBool>);
impl Drop for WorkerPermit {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
use iced::widget::{
    button, column, container, pane_grid, responsive, row, scrollable, text, text_input, Space,
};
use iced::{keyboard, Color, Element, Fill, Font, Length, Subscription, Task, Theme};
use pane_grid::{Axis, Pane, PaneGrid};
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

fn main() -> iced::Result {
    iced::application("CYPRESS Workspace — UI fixture", App::update, App::view)
        .theme(|app| workspace_theme(app.light))
        .scale_factor(|app| app.ui_scale as f64 / 100.0)
        .subscription(App::subscription)
        .window_size(iced::Size::new(1440.0, 900.0))
        .run()
}

#[derive(Clone)]
struct Console {
    project: usize,
    title: &'static str,
    state: FixtureSession,
    fixture_input: String,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum FixtureSession {
    Running,
    LaunchFailed,
    Exited,
}
const PROJECTS: [(&str, &str, &str); 3] = [
    ("Application", "main", "9.2.1"),
    ("Backend", "feature/api", "9.1.0"),
    ("Cypress", "main", "8.9.0"),
];
const NAV: [&str; 10] = [
    "Overview",
    "Specifications",
    "Development",
    "Decisions",
    "Design",
    "Verification",
    "Knowledge graph",
    "Architecture",
    "Runbooks",
    "All documents",
];
const FIXTURE_DOCUMENTS: [(&str, &str, &str); 6] = [
    ("Workspace contracts", "docs/graph/specs/SPEC-0042.md", "# Workspace contracts\n\nStatus: draft (fixture)\n\n## Functional contract\nThe active inspector follows the selected console's associated project.\n\n- Selection updates context.\n- Other sessions remain independent.\n\n## Acceptance\n\n| Criterion | Evidence |\n| --- | --- |\n| Context follows selection | Not established |\n\n> Source records are authoritative.\n\n```text\nSPEC-0042 / SELECTED_CONSOLE_SETS_CONTEXT\n```\n\nRelated: [Project identity decision](../decisions/adr-001.md)."),
    ("Development plan", "docs/graph/plans/grill.md", "# Development plan\n\n## Increment 01 — Interface\nState: in progress (fixture).\n\n## Increment 02 — Terminals\nState: held. Depends on increment 01.\n\n| Record | Authored note |\n| --- | --- |\n| Interface | Reader and navigation |\n| Terminals | Console selection |\n| Documents | Source inspection |\n| Specifications | Contract references |\n| Decisions | Project identity |\n| Design | Layout notes |\n| Verification | Evidence references |\n| Knowledge graph | Relationships |\n| Architecture | Boundaries |\n| Runbooks | Operational notes |\n\n| Reference | Source |\n| --- | --- |\n| Record 01 | Project identity |\n"),
    ("Project identity decision", "docs/graph/decisions/adr-001.md", "# ADR-001: Explicit project identity\n\nStatus: proposed (fixture).\n\nEach console has an explicit association with one project."),
    ("Workspace knowledge node", "docs/graph/nodes/workspace.md", "# Workspace node\n\nKind: feature\n\nRequires: project identity\nPeers: terminal session\n\nAll references are simulated."),
    ("Unrecognized document", "docs/graph/notes/legacy.md", "# Legacy note\n\nThis fixture has incomplete metadata. The shared reader still presents its source.\n\n```text\nraw content remains available\n```"),
    ("Project documentation", "docs/README.md", "# Project documentation\n\nThis simulated project document sits outside the knowledge graph."),
];
const TABLE_ROWS_PER_PAGE: usize = 8;

#[derive(Debug)]
struct TableSnapshot {
    source: String,
    tables: markdown_tables::Tables,
}

#[derive(Default)]
enum TableMode {
    #[default]
    Source,
    Loading,
    Failed(String),
    Ready {
        snapshot: Arc<TableSnapshot>,
        table: usize,
        page: usize,
    },
}

impl TableSnapshot {
    fn extract(source: String, cancelled: &AtomicBool) -> std::io::Result<Self> {
        let tables = markdown_tables::extract(&source, cancelled)?;
        Ok(Self { source, tables })
    }

    fn read(
        plant: &plant::Plant,
        preview: &plant::Preview,
        cancelled: &AtomicBool,
    ) -> std::io::Result<Self> {
        use std::io::{Error, ErrorKind};
        let mut source = String::new();
        let truncated = loop {
            if cancelled.load(Ordering::Acquire) {
                return Err(Error::new(
                    ErrorKind::Interrupted,
                    "Table loading cancelled",
                ));
            }
            let offset = source.len() as u64;
            let segment =
                plant.read_segment(&preview.path, offset, Some(false), Some(preview.version))?;
            if segment.lossy {
                if segment.end > markdown_tables::MAX_SOURCE_BYTES as u64 {
                    // A boundary-crossing segment may lose byte alignment
                    // after UTF-8 replacement. Keep the exact prefix only.
                    break true;
                }
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "Table extraction requires UTF-8. Raw source remains available.",
                ));
            }
            if segment.start != offset || (segment.end < segment.total && segment.end <= offset) {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "Document source read did not advance",
                ));
            }
            source.push_str(&segment.text);
            if segment.end == segment.total {
                break false;
            }
            if source.len() >= markdown_tables::MAX_SOURCE_BYTES {
                break true;
            }
        };
        let tables = if truncated {
            markdown_tables::extract_prefix(&source, cancelled)?
        } else {
            markdown_tables::extract(&source, cancelled)?
        };
        plant.read_segment(&preview.path, 0, None, Some(preview.version))?;
        Ok(Self { source, tables })
    }
}

#[derive(Default)]
struct ProjectSearch {
    generation: u64,
    running: Option<(u64, Arc<AtomicBool>)>,
    opening: bool,
    outcome: Option<Result<document_search::ProjectMatches, String>>,
    notice: Option<String>,
}

impl ProjectSearch {
    fn invalidate(&mut self) {
        self.cancel();
        self.generation = self.generation.wrapping_add(1);
        self.outcome = None;
        self.notice = None;
    }

    fn cancel(&self) {
        if let Some((_, cancel)) = &self.running {
            cancel.store(true, Ordering::Release);
        }
    }

    fn finish(&mut self, generation: u64) -> bool {
        if self.running.as_ref().map(|(active, _)| *active) != Some(generation) {
            return false;
        }
        self.running = None;
        self.opening = false;
        self.generation == generation
    }
}

impl Drop for ProjectSearch {
    fn drop(&mut self) {
        self.cancel();
    }
}

struct App {
    panes: pane_grid::State<Console>,
    selected: Pane,
    navigation: [usize; 3],
    document: bool,
    sidebar: bool,
    compact_sidebar: bool,
    search: bool,
    query: String,
    registration: bool,
    path: String,
    light: bool,
    notice: String,
    reader_source: [bool; 3],
    reader_find: [String; 3],
    fixture_find_index: [usize; 3],
    fixture_find_open: [bool; 3],
    reader_section: [&'static str; 3],
    launch: bool,
    launch_project: usize,
    launch_program: &'static str,
    custom_program: String,
    empty: bool,
    nav_keyboard: bool,
    nav_cursor: usize,
    ui_scale: u16,
    selected_document: [Option<usize>; 3],
    pending_close: Option<Pane>,
    retry_target: Option<Pane>,
    terminal_focus: Option<Pane>,
    live_plant: Option<plant::Plant>,
    live_project_search: ProjectSearch,
    live_catalog: Option<plant::Catalog>,
    live_collection_loading: bool,
    live_collection_generation: u64,
    live_collection_cancel: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    live_collection_pending: Option<usize>,
    live_collection_running_generation: Option<u64>,
    live_preview: Option<plant::Preview>,
    live_error: Option<String>,
    live_filter: String,
    live_page: usize,
    live_identifier: String,
    live_identifier_results: Option<identifier::Results>,
    live_identifier_searching: bool,
    live_find_query: String,
    live_find_results: Option<document_search::Matches>,
    live_find_source: Option<(PathBuf, plant::FileVersion)>,
    live_find_index: Option<usize>,
    live_find_generation: u64,
    live_find_cancel: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    live_find_in_flight: std::sync::Arc<std::sync::atomic::AtomicBool>,
    table_mode: TableMode,
    table_generation: u64,
    table_cancel: Option<Arc<AtomicBool>>,
    table_in_flight: Arc<AtomicBool>,
}
#[derive(Debug, Clone)]
enum Msg {
    Select(Pane),
    Split(Axis),
    Close(Pane),
    Resize(pane_grid::ResizeEvent),
    Drag(pane_grid::DragEvent),
    Zoom(Pane),
    Restore,
    Navigate(usize),
    Document(bool),
    Sidebar,
    CompactSidebar,
    Search,
    Query(String),
    Register,
    Path(String),
    RegisterSubmit,
    Dismiss,
    Theme,
    FocusAdjacent(pane_grid::Direction),
    ReaderSource,
    ReaderFind(String),
    FixtureFindNext,
    ReaderSection(&'static str),
    RegistrationExample(&'static str),
    OpenSearchResult(usize),
    LiveProjectSearchStart,
    LiveProjectSearchDone(u64, Result<document_search::ProjectMatches, String>),
    LiveProjectSearchOpen(u64, usize),
    LiveProjectSearchOpened(u64, Result<plant::Preview, String>),
    LaunchDialog,
    LaunchProject(usize),
    LaunchProgram(&'static str),
    LaunchFixture(bool),
    CustomProgram(String),
    PreviewEmpty,
    ToggleKeyboardNav,
    MoveKeyboardNav(i8),
    ActivateKeyboardNav,
    Scale(i16),
    OpenFixtureDocument(usize),
    FollowFixtureDocumentLink,
    FixtureTerminalIdentifier(Pane),
    OpenSelectedFixtureIdentifier,
    DocumentList,
    CycleLaunchProject(i8),
    CycleLaunchProgram(i8),
    ConfirmClose,
    CloseSelected,
    ToggleZoom,
    Retry(Pane),
    SimulateExit(Pane),
    FixtureExternalLink,
    FixtureInput(Pane, String),
    FixtureInputSubmit(Pane),
    FocusSelected,
    OpenLiveDocument(usize),
    LiveBack,
    SourceMove(i8),
    LiveFilter(String),
    LivePage(i8),
    LiveRefresh,
    LiveCollectionDone(u64, Result<plant::Catalog, String>),
    LiveIdentifierText(String),
    LiveIdentifierStart,
    LiveIdentifierDone(String, Result<identifier::Results, String>),
    LiveIdentifierOpen(usize),
    LiveFindText(String),
    LiveFindStart,
    LiveFindDone(u64, Result<document_search::Matches, String>),
    LiveFindNext,
    LiveFindOpened(u64, usize, Result<plant::Preview, String>),
    TableToggle,
    TableDone(u64, Result<Arc<TableSnapshot>, String>),
    TableSelect(i8),
    TablePage(i8),
}
impl Default for App {
    fn default() -> Self {
        let mut args = std::env::args_os();
        let requested_plant = args
            .find(|arg| arg == "--read-only-plant")
            .and_then(|_| args.next());
        let (live_plant, live_error) = match requested_plant {
            Some(path) => match plant::Plant::open(std::path::Path::new(&path)) {
                Ok(plant) => (Some(plant), None),
                Err(error) => (
                    None,
                    Some(format!("Unable to open read-only plant: {error}")),
                ),
            },
            None => (None, None),
        };
        let (mut panes, first) = pane_grid::State::new(Console {
            project: 0,
            title: "Shell",
            state: FixtureSession::Running,
            fixture_input: String::new(),
        });
        let (second, _) = panes
            .split(
                Axis::Vertical,
                first,
                Console {
                    project: 1,
                    title: "OpenCode",
                    state: FixtureSession::Running,
                    fixture_input: String::new(),
                },
            )
            .unwrap();
        panes.split(
            Axis::Horizontal,
            first,
            Console {
                project: 2,
                title: "Claude Code",
                state: FixtureSession::Running,
                fixture_input: String::new(),
            },
        );
        panes.split(
            Axis::Horizontal,
            second,
            Console {
                project: 0,
                title: "Shell",
                state: FixtureSession::Running,
                fixture_input: String::new(),
            },
        );
        Self {
            panes,
            selected: first,
            navigation: [0; 3],
            document: false,
            sidebar: true,
            compact_sidebar: false,
            search: false,
            query: String::new(),
            registration: false,
            path: String::new(),
            light: false,
            notice: live_error.clone().unwrap_or_default(),
            reader_source: [false; 3],
            reader_find: std::array::from_fn(|_| String::new()),
            fixture_find_index: [0; 3],
            fixture_find_open: [false; 3],
            reader_section: ["Summary"; 3],
            launch: false,
            launch_project: 0,
            launch_program: "Shell",
            custom_program: String::new(),
            empty: false,
            nav_keyboard: false,
            nav_cursor: 0,
            ui_scale: 100,
            selected_document: [None; 3],
            pending_close: None,
            retry_target: None,
            terminal_focus: None,
            live_plant,
            live_project_search: ProjectSearch::default(),
            live_catalog: None,
            live_collection_loading: false,
            live_collection_generation: 0,
            live_collection_cancel: None,
            live_collection_pending: None,
            live_collection_running_generation: None,
            live_preview: None,
            live_error,
            live_filter: String::new(),
            live_page: 0,
            live_identifier: String::new(),
            live_identifier_results: None,
            live_identifier_searching: false,
            live_find_query: String::new(),
            live_find_results: None,
            live_find_source: None,
            live_find_index: None,
            live_find_generation: 0,
            live_find_cancel: None,
            live_find_in_flight: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            table_mode: TableMode::Source,
            table_generation: 0,
            table_cancel: None,
            table_in_flight: Arc::new(AtomicBool::new(false)),
        }
    }
}
impl App {
    fn can_search_records(&self) -> bool {
        !self.empty && (self.live_plant.is_none() || self.project() == 0)
    }

    fn live_search_open(&self) -> bool {
        self.search && !self.empty && self.project() == 0 && self.live_plant.is_some()
    }

    fn live_find_is_current(&self) -> bool {
        self.document
            && !self.empty
            && self.project() == 0
            && !self.live_search_open()
            && self.live_preview.as_ref().is_some_and(|preview| {
                self.live_find_source.as_ref().is_some_and(|(path, version)| {
                    preview.path == *path && preview.version == *version
                })
            })
    }

    fn start_project_search(&mut self) -> Task<Msg> {
        if !self.live_search_open()
            || self.query.is_empty()
            || self.live_project_search.running.is_some()
        {
            return Task::none();
        }
        if let Err(error) = document_search::validate_query(&self.query) {
            self.live_project_search.notice = Some(error.to_string());
            return Task::none();
        }
        let Some(plant) = self.live_plant.clone() else {
            return Task::none();
        };
        let query = self.query.clone();
        self.live_project_search.invalidate();
        let generation = self.live_project_search.generation;
        let cancel = Arc::new(AtomicBool::new(false));
        self.live_project_search.running = Some((generation, cancel.clone()));
        Task::perform(
            async move {
                document_search::find_project(&plant, &query, &cancel)
                    .map_err(|error| error.to_string())
            },
            move |result| Msg::LiveProjectSearchDone(generation, result),
        )
    }

    fn open_project_search_result(&mut self, generation: u64, index: usize) -> Task<Msg> {
        if !self.live_search_open()
            || self.live_project_search.generation != generation
            || self.live_project_search.running.is_some()
        {
            return Task::none();
        }
        if let Err(error) = document_search::validate_query(&self.query) {
            self.live_project_search.notice = Some(error.to_string());
            return Task::none();
        }
        let (Some(plant), Some(Ok(matches))) = (
            &self.live_plant,
            &self.live_project_search.outcome,
        ) else {
            return Task::none();
        };
        let Some(hit) = matches.hits.get(index).cloned() else {
            return Task::none();
        };
        let plant = plant.clone();
        let query = self.query.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        self.live_project_search.running = Some((generation, cancel.clone()));
        self.live_project_search.opening = true;
        self.live_project_search.notice = None;
        Task::perform(
            async move {
                if cancel.load(Ordering::Acquire) {
                    return Err("Source open cancelled".into());
                }
                document_search::read_match(&plant, &hit.path, hit.offset, hit.version, &query)
                    .map_err(|error| {
                        let path = hit.path.to_string_lossy().replace(char::is_control, " ");
                        format!("{path} · Byte {} · {error}", hit.offset)
                    })
            },
            move |result| Msg::LiveProjectSearchOpened(generation, result),
        )
    }

    fn finish_project_search_open(&mut self, result: Result<plant::Preview, String>) -> Task<Msg> {
        match result {
            Ok(preview) => {
                self.cancel_live_find();
                self.live_find_query.clear();
                self.reset_table_mode();
                self.live_preview = Some(preview);
                self.live_error = None;
                self.live_project_search.invalidate();
                self.search = false;
                self.document = true;
                self.compact_sidebar = false;
                self.nav_keyboard = false;
                scrollable::snap_to(
                    scrollable::Id::new("live-reader"),
                    scrollable::RelativeOffset::START,
                )
            }
            Err(error) => {
                self.live_project_search.notice = Some(format!("Unable to open source location: {error}"));
                Task::none()
            }
        }
    }

    fn reset_table_mode(&mut self) {
        if let Some(cancelled) = self.table_cancel.take() {
            cancelled.store(true, Ordering::Release);
        }
        self.table_generation = self.table_generation.wrapping_add(1);
        self.table_mode = TableMode::Source;
    }
    fn table_view_open(&self) -> bool {
        !matches!(self.table_mode, TableMode::Source)
    }
    fn fixture_table_document(&self) -> Option<usize> {
        let project = self.project();
        (self.navigation[project] == 9 && !(project == 0 && self.live_plant.is_some()))
            .then_some(self.selected_document[project])
            .flatten()
    }
    fn toggle_tables(&mut self) -> Task<Msg> {
        if !self.document
            || self.empty
            || self.launch
            || self.registration
            || self.search
            || self.pending_close.is_some()
        {
            return Task::none();
        }
        let live = self.project() == 0 && self.live_plant.is_some();
        let fixture = self.fixture_table_document();
        if (live && self.live_preview.is_none()) || (!live && fixture.is_none()) {
            return Task::none();
        }
        self.terminal_focus = None;
        let reader = if live {
            "live-reader"
        } else {
            "fixture-reader"
        };
        let scroll = scrollable::snap_to(
            scrollable::Id::new(reader),
            scrollable::RelativeOffset::START,
        );
        if self.table_view_open() {
            self.reset_table_mode();
            if !live {
                self.reader_source[self.project()] = true;
            }
            let find = if live {
                "live-reader-find"
            } else {
                "fixture-reader-find"
            };
            return Task::batch([scroll, iced::widget::text_input::focus(find)]);
        }
        self.table_mode = TableMode::Loading;
        let generation = self.table_generation;
        let load = if live {
            self.cancel_live_find();
            self.live_error = None;
            let (Some(plant), Some(preview)) = (self.live_plant.clone(), self.live_preview.clone())
            else {
                return Task::none();
            };
            if self
                .table_in_flight
                .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                .is_err()
            {
                self.table_mode = TableMode::Failed(
                    "Previous table loading is stopping. Reopen Tables to retry.".into(),
                );
                return scroll;
            }
            let cancelled = Arc::new(AtomicBool::new(false));
            self.table_cancel = Some(cancelled.clone());
            let permit = WorkerPermit(self.table_in_flight.clone());
            Task::perform(
                async move {
                    let _permit = permit;
                    TableSnapshot::read(&plant, &preview, &cancelled)
                        .map(Arc::new)
                        .map_err(|error| error.to_string())
                },
                move |result| Msg::TableDone(generation, result),
            )
        } else {
            self.fixture_find_open[self.project()] = false;
            Task::done(Msg::TableDone(
                generation,
                TableSnapshot::extract(
                    FIXTURE_DOCUMENTS[fixture.unwrap()].2.to_owned(),
                    &AtomicBool::new(false),
                )
                .map(Arc::new)
                .map_err(|error| error.to_string()),
            ))
        };
        Task::batch([scroll, load])
    }
    fn stop_live_find_job(&mut self) {
        if let Some(cancel) = self.live_find_cancel.take() {
            cancel.store(true, Ordering::Release);
        }
        self.live_find_generation = self.live_find_generation.wrapping_add(1);
    }

    fn cancel_live_find(&mut self) {
        self.stop_live_find_job();
        self.live_find_results = None;
        self.live_find_source = None;
        self.live_find_index = None;
    }

    fn reserve_live_find_worker(&mut self) -> Option<WorkerPermit> {
        if self.live_find_cancel.is_some()
            || self.live_find_in_flight
                .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                .is_err()
        {
            self.live_error = Some("Previous document search is still running.".into());
            return None;
        }
        Some(WorkerPermit(self.live_find_in_flight.clone()))
    }

    fn open_next_live_match(&mut self) -> Task<Msg> {
        if !self.live_find_is_current()
            || self.search
            || self.registration
            || self.launch
            || self.pending_close.is_some()
            || self.table_view_open()
        {
            return Task::none();
        }
        let (Some(plant), Some((path, version)), Some(results)) = (
            &self.live_plant,
            &self.live_find_source,
            &self.live_find_results,
        ) else {
            return Task::none();
        };
        if results.offsets.is_empty() {
            return Task::none();
        }
        if let Err(error) = document_search::validate_query(&self.live_find_query) {
            self.live_error = Some(error.to_string());
            return Task::none();
        }
        let index = self.live_find_index.map_or(0, |index| (index + 1) % results.offsets.len());
        let offset = results.offsets[index];
        let (plant, path, version) = (plant.clone(), path.clone(), *version);
        let Some(permit) = self.reserve_live_find_worker() else {
            return Task::none();
        };
        self.stop_live_find_job();
        let generation = self.live_find_generation;
        let cancel = Arc::new(AtomicBool::new(false));
        self.live_find_cancel = Some(cancel.clone());
        self.terminal_focus = None;
        self.live_error = None;
        let query = self.live_find_query.clone();
        Task::perform(
            async move {
                let _permit = permit;
                if cancel.load(Ordering::Acquire) {
                    return Err("Source open cancelled".into());
                }
                document_search::read_match(&plant, &path, offset, version, &query)
                    .map_err(|error| error.to_string())
            },
            move |result| Msg::LiveFindOpened(generation, index, result),
        )
    }
    fn cancel_live_collection(&mut self) {
        self.live_collection_generation = self.live_collection_generation.wrapping_add(1);
        self.live_collection_pending = None;
        self.live_collection_loading = false;
        if let Some(cancel) = &self.live_collection_cancel {
            cancel.store(true, std::sync::atomic::Ordering::Release);
        }
    }
    fn start_collection_worker(&mut self, section: usize) -> Task<Msg> {
        let Some(plant) = self.live_plant.clone() else {
            return Task::none();
        };
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.live_collection_cancel = Some(cancel.clone());
        let generation = self.live_collection_generation;
        self.live_collection_running_generation = Some(generation);
        Task::perform(
            async move {
                plant
                    .list_cancellable(section, &cancel)
                    .map_err(|error| error.to_string())
            },
            move |result| Msg::LiveCollectionDone(generation, result),
        )
    }
    fn request_live_collection(&mut self, section: usize) -> Task<Msg> {
        if self.project() != 0 || self.live_plant.is_none() {
            return Task::none();
        }
        self.live_collection_generation = self.live_collection_generation.wrapping_add(1);
        self.live_preview = None;
        self.live_catalog = None;
        self.live_filter.clear();
        self.live_page = 0;
        self.live_error = None;
        self.live_collection_loading = true;
        if let Some(cancel) = &self.live_collection_cancel {
            cancel.store(true, std::sync::atomic::Ordering::Release);
            self.live_collection_pending = Some(section);
            Task::none()
        } else {
            self.start_collection_worker(section)
        }
    }
    fn project(&self) -> usize {
        self.panes
            .get(self.selected)
            .map(|p| p.project)
            .unwrap_or(0)
    }
    fn update(&mut self, msg: Msg) -> Task<Msg> {
        let previous_project = self.project();
        let reader_was_open = self.document;
        let live_search_was_open = self.live_search_open();
        match msg {
            Msg::LiveProjectSearchStart => return self.start_project_search(),
            Msg::LiveProjectSearchOpen(generation, index) => {
                return self.open_project_search_result(generation, index);
            }
            Msg::LiveProjectSearchDone(generation, outcome) => {
                if self.live_project_search.finish(generation) && live_search_was_open {
                    self.live_project_search.outcome = Some(outcome);
                }
                return Task::none();
            }
            Msg::LiveProjectSearchOpened(generation, result) => {
                if self.live_project_search.finish(generation) && live_search_was_open {
                    return self.finish_project_search_open(result);
                }
                return Task::none();
            }
            Msg::LiveFindNext => return self.open_next_live_match(),
            Msg::LiveFindOpened(generation, index, outcome) => {
                if self.live_find_generation == generation {
                    self.live_find_cancel = None;
                    if self.live_find_is_current() {
                        match outcome {
                            Ok(preview) => {
                                self.live_preview = Some(preview);
                                self.live_find_index = Some(index);
                                self.live_error = None;
                                return scrollable::snap_to(
                                    scrollable::Id::new("live-reader"),
                                    scrollable::RelativeOffset::START,
                                );
                            }
                            Err(error) => {
                                self.live_error = Some(format!("Unable to open match: {error}"));
                            }
                        }
                    }
                }
                return Task::none();
            }
            _ => {}
        }
        if matches!(msg, Msg::TableToggle) {
            return self.toggle_tables();
        }
        if let Msg::LiveCollectionDone(generation, outcome) = &msg {
            if self.live_collection_running_generation != Some(*generation) {
                return Task::none();
            }
            self.live_collection_cancel = None;
            self.live_collection_running_generation = None;
            if *generation == self.live_collection_generation {
                self.live_collection_loading = false;
                match outcome {
                    Ok(catalog) => {
                        self.live_catalog = Some(catalog.clone());
                        self.live_error = None;
                    }
                    Err(error) => {
                        self.live_catalog = None;
                        self.live_error = Some(format!("Unable to read collection: {error}"));
                    }
                }
            }
            return self
                .live_collection_pending
                .take()
                .map(|section| self.start_collection_worker(section))
                .unwrap_or_else(Task::none);
        }
        if matches!(msg, Msg::LiveFindStart) {
            if self.project() != 0
                || self.search
                || self.registration
                || self.launch
                || self.pending_close.is_some()
                || self.table_view_open()
                || self.live_find_query.is_empty()
            {
                return Task::none();
            }
            if let Err(error) = document_search::validate_query(&self.live_find_query) {
                self.live_error = Some(error.to_string());
                return Task::none();
            }
            if let (Some(plant), Some(preview)) = (&self.live_plant, &self.live_preview) {
                let plant = plant.clone();
                let path = preview.path.clone();
                let version = preview.version;
                let Some(permit) = self.reserve_live_find_worker() else {
                    return Task::none();
                };
                self.cancel_live_find();
                self.terminal_focus = None;
                self.live_error = None;
                let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                self.live_find_cancel = Some(cancel.clone());
                self.live_find_source = Some((path.clone(), version));
                let query = self.live_find_query.clone();
                let generation = self.live_find_generation;
                return Task::perform(
                    async move {
                        let _permit = permit;
                        document_search::find(&plant, &path, version, &query, &cancel)
                        .map_err(|error| error.to_string())
                    },
                    move |result| Msg::LiveFindDone(generation, result),
                );
            }
            return Task::none();
        }
        if matches!(msg, Msg::LiveIdentifierStart) {
            if self.live_identifier_searching
                || self.project() != 0
                || self.search
                || self.registration
                || self.launch
                || self.pending_close.is_some()
            {
                return Task::none();
            }
            if let Some(plant) = self.live_plant.clone() {
                let query = self.live_identifier.trim().to_owned();
                self.terminal_focus = None;
                self.live_identifier_searching = true;
                self.live_identifier_results = None;
                self.live_error = None;
                return Task::perform(
                    async move {
                        let outcome =
                            identifier::find(&plant, &query).map_err(|error| error.to_string());
                        (query, outcome)
                    },
                    |(query, outcome)| Msg::LiveIdentifierDone(query, outcome),
                );
            }
            return Task::none();
        }
        let reset_reader = matches!(
            &msg,
            Msg::OpenLiveDocument(_)
                | Msg::LiveIdentifierOpen(_)
                | Msg::SourceMove(_)
                | Msg::LiveBack
        );
        let reset_table_scroll =
            self.table_view_open() && matches!(&msg, Msg::TableSelect(_) | Msg::TablePage(_));
        let reset_table_columns = self.table_view_open() && matches!(&msg, Msg::TableSelect(_));
        let move_keyboard_cursor = matches!(&msg, Msg::ToggleKeyboardNav | Msg::MoveKeyboardNav(_));
        let controls_enabled = !self.empty
            && !self.launch
            && !self.registration
            && !self.search
            && self.pending_close.is_none();
        let reset_fixture_reader = controls_enabled
            && matches!(&msg, Msg::FollowFixtureDocumentLink)
            && self.fixture_document_link_available();
        let collection_request = if controls_enabled && self.live_plant.is_some() {
            match &msg {
                Msg::Navigate(section) if self.project() == 0 => Some(*section),
                Msg::LiveRefresh if self.project() == 0 => Some(self.navigation[0]),
                Msg::ActivateKeyboardNav if self.project() == 0 => Some(self.nav_cursor),
                _ => None,
            }
        } else {
            None
        };
        let focus = match &msg {
            Msg::Register => Some("project-path".to_owned()),
            Msg::Search if !self.search && self.can_search_records() => Some("global-search".to_owned()),
            Msg::LaunchProgram("Custom") if self.launch => Some("custom-program".to_owned()),
            Msg::Select(pane)
                if !self.empty
                    && !self.launch
                    && !self.registration
                    && !self.search
                    && self.pending_close.is_none()
                    && self
                        .panes
                        .get(*pane)
                        .is_some_and(|c| c.state == FixtureSession::Running) =>
            {
                Some(format!("fixture-input-{pane:?}"))
            }
            Msg::FocusSelected
                if !self.empty
                    && !self.launch
                    && !self.registration
                    && !self.search
                    && self.pending_close.is_none()
                    && self
                        .panes
                        .get(self.selected)
                        .is_some_and(|c| c.state == FixtureSession::Running) =>
            {
                Some(format!("fixture-input-{:?}", self.selected))
            }
            Msg::CycleLaunchProgram(delta)
                if self.launch
                    && ((self.launch_program == "OpenCode" && *delta == 1)
                        || (self.launch_program == "Shell" && *delta == -1)) =>
            {
                Some("custom-program".to_owned())
            }
            _ => None,
        };
        if matches!(
            &msg,
            Msg::Select(_)
                | Msg::FocusAdjacent(_)
                | Msg::Navigate(_)
                | Msg::ActivateKeyboardNav
                | Msg::ConfirmClose
                | Msg::PreviewEmpty
                | Msg::Search
                | Msg::OpenLiveDocument(_)
                | Msg::LiveIdentifierOpen(_)
                | Msg::LiveBack
                | Msg::LiveRefresh
                | Msg::Document(false)
        ) {
            self.cancel_live_find();
            self.live_find_query.clear();
        }
        if controls_enabled && matches!(&msg, Msg::Document(false)) {
            self.cancel_live_collection();
        }
        self.apply(msg);
        if live_search_was_open && !self.live_search_open() {
            self.live_project_search.invalidate();
        }
        let changed_project = self.project() != previous_project;
        if self.table_view_open() && (changed_project || (reader_was_open && !self.document)) {
            self.reset_table_mode();
        }
        let collection_project_changed = controls_enabled && changed_project;
        if collection_project_changed && self.project() != 0 {
            self.cancel_live_collection();
        }
        let collection_request = collection_request.or_else(|| {
            (collection_project_changed && self.project() == 0 && self.document)
                .then_some(self.navigation[0])
        });
        let collection_task = collection_request
            .map(|section| self.request_live_collection(section))
            .unwrap_or_else(Task::none);
        let focus_task = focus
            .map(iced::widget::text_input::focus)
            .unwrap_or_else(Task::none);
        let scroll_task = if reset_fixture_reader
            || (reset_table_scroll && self.fixture_table_document().is_some())
        {
            scrollable::snap_to(
                scrollable::Id::new("fixture-reader"),
                scrollable::RelativeOffset::START,
            )
        } else if reset_reader || reset_table_scroll {
            scrollable::snap_to(
                scrollable::Id::new("live-reader"),
                scrollable::RelativeOffset::START,
            )
        } else {
            Task::none()
        };
        let table_scroll = if reset_table_columns {
            scrollable::snap_to(
                scrollable::Id::new("authored-table-columns"),
                scrollable::RelativeOffset::START,
            )
        } else {
            Task::none()
        };
        let sidebar_scroll = if controls_enabled && move_keyboard_cursor && self.nav_keyboard {
            scrollable::snap_to(
                scrollable::Id::new("engineering-navigation"),
                scrollable::RelativeOffset {
                    x: 0.0,
                    y: self.nav_cursor as f32 / (NAV.len() - 1) as f32,
                },
            )
        } else {
            Task::none()
        };
        Task::batch([
            focus_task,
            scroll_task,
            table_scroll,
            collection_task,
            sidebar_scroll,
        ])
    }
    fn apply(&mut self, msg: Msg) {
        if self.empty
            && matches!(
                msg,
                Msg::Select(_)
                    | Msg::Split(_)
                    | Msg::Close(_)
                    | Msg::Resize(_)
                    | Msg::Drag(_)
                    | Msg::Zoom(_)
                    | Msg::Restore
                    | Msg::FocusAdjacent(_)
                    | Msg::CloseSelected
                    | Msg::ToggleZoom
                    | Msg::Retry(_)
                    | Msg::SimulateExit(_)
                    | Msg::FixtureInput(_, _)
                    | Msg::FixtureInputSubmit(_)
                    | Msg::FocusSelected
                    | Msg::OpenSelectedFixtureIdentifier
                    | Msg::ToggleKeyboardNav
            )
        {
            return;
        }
        // Fixture dialogs must not rearrange or select consoles behind the dialog.
        if (self.launch || self.registration || self.search || self.pending_close.is_some())
            && matches!(
                msg,
                Msg::Select(_)
                    | Msg::Split(_)
                    | Msg::Close(_)
                    | Msg::Resize(_)
                    | Msg::Drag(_)
                    | Msg::Zoom(_)
                    | Msg::Restore
                    | Msg::Navigate(_)
                    | Msg::Sidebar
                    | Msg::CompactSidebar
                    | Msg::FocusAdjacent(_)
                    | Msg::ToggleKeyboardNav
                    | Msg::MoveKeyboardNav(_)
                    | Msg::ActivateKeyboardNav
                    | Msg::ReaderFind(_)
                    | Msg::FixtureFindNext
                    | Msg::ReaderSource
                    | Msg::ReaderSection(_)
                    | Msg::OpenFixtureDocument(_)
                    | Msg::FollowFixtureDocumentLink
                    | Msg::FixtureTerminalIdentifier(_)
                    | Msg::OpenSelectedFixtureIdentifier
                    | Msg::DocumentList
                    | Msg::OpenLiveDocument(_)
                    | Msg::SourceMove(_)
                    | Msg::LiveBack
                    | Msg::LiveFilter(_)
                    | Msg::LivePage(_)
                    | Msg::LiveRefresh
                    | Msg::LiveIdentifierText(_)
                    | Msg::LiveIdentifierStart
                    | Msg::LiveIdentifierOpen(_)
                    | Msg::LiveFindText(_)
                    | Msg::LiveFindStart
                    | Msg::LiveFindNext
                    | Msg::TableSelect(_)
                    | Msg::TablePage(_)
                    | Msg::CloseSelected
                    | Msg::ToggleZoom
                    | Msg::Search
                    | Msg::Register
                    | Msg::LaunchDialog
                    | Msg::Retry(_)
                    | Msg::SimulateExit(_)
                    | Msg::FixtureInput(_, _)
                    | Msg::FixtureInputSubmit(_)
                    | Msg::FocusSelected
            )
        {
            return;
        }
        if matches!(
            msg,
            Msg::Navigate(_)
                | Msg::ActivateKeyboardNav
                | Msg::Document(false)
                | Msg::DocumentList
                | Msg::OpenFixtureDocument(_)
                | Msg::FollowFixtureDocumentLink
                | Msg::OpenSearchResult(_)
                | Msg::ReaderSource
                | Msg::OpenSelectedFixtureIdentifier
                | Msg::OpenLiveDocument(_)
                | Msg::LiveIdentifierOpen(_)
                | Msg::SourceMove(_)
                | Msg::LiveBack
                | Msg::LiveFindNext
                | Msg::LiveRefresh
        ) {
            self.reset_table_mode();
        }
        if matches!(
            msg,
            Msg::Navigate(_)
                | Msg::Document(_)
                | Msg::FixtureTerminalIdentifier(_)
                | Msg::OpenSelectedFixtureIdentifier
                | Msg::FixtureFindNext
                | Msg::LiveIdentifierText(_)
                | Msg::LiveIdentifierOpen(_)
                | Msg::LiveFindText(_)
                | Msg::LiveFindNext
                | Msg::OpenLiveDocument(_)
                | Msg::SourceMove(_)
                | Msg::LiveBack
                | Msg::Sidebar
                | Msg::CompactSidebar
                | Msg::Search
                | Msg::Register
                | Msg::LaunchDialog
                | Msg::Close(_)
                | Msg::CloseSelected
                | Msg::Split(_)
                | Msg::Zoom(_)
                | Msg::Restore
                | Msg::ToggleZoom
                | Msg::ToggleKeyboardNav
                | Msg::FocusAdjacent(_)
                | Msg::Drag(pane_grid::DragEvent::Dropped { .. })
        ) {
            self.terminal_focus = None;
        }
        match msg {
            Msg::Select(p) => {
                self.selected = p;
                self.terminal_focus = self
                    .panes
                    .get(p)
                    .filter(|c| c.state == FixtureSession::Running)
                    .map(|_| p);
            }
            Msg::FocusSelected => {
                self.terminal_focus = self
                    .panes
                    .get(self.selected)
                    .filter(|c| c.state == FixtureSession::Running)
                    .map(|_| self.selected);
            }
            Msg::FixtureInput(pane, input) => {
                if self.terminal_focus == Some(pane) && self.selected == pane {
                    if let Some(console) = self.panes.get_mut(pane) {
                        console.fixture_input = input;
                    }
                }
            }
            Msg::FixtureInputSubmit(pane) => {
                if self.terminal_focus == Some(pane) && self.selected == pane {
                    self.notice = "Fixture input only: nothing was executed.".into();
                }
            }
            Msg::Split(axis) => {
                let project = self.project();
                if let Some((p, _)) = self.panes.split(
                    axis,
                    self.selected,
                    Console {
                        project,
                        title: "Shell",
                        state: FixtureSession::Running,
                        fixture_input: String::new(),
                    },
                ) {
                    self.selected = p;
                }
            }
            Msg::Close(p) => {
                if self.panes.get(p).is_some() {
                    self.pending_close = Some(p);
                }
            }
            Msg::CloseSelected => self.pending_close = Some(self.selected),
            Msg::ConfirmClose => {
                if let Some(p) = self.pending_close.take() {
                    if self.panes.len() == 1 {
                        self.empty = true;
                        self.document = false;
                    } else if let Some((_, sibling)) = self.panes.close(p) {
                        if self.selected == p {
                            self.selected = sibling;
                        }
                    }
                }
            }
            Msg::ToggleZoom => {
                if self.panes.maximized().is_some() {
                    self.panes.restore();
                } else {
                    self.panes.maximize(self.selected);
                }
            }
            Msg::Resize(e) => self.panes.resize(e.split, e.ratio),
            Msg::Drag(pane_grid::DragEvent::Dropped { pane, target }) => {
                self.panes.drop(pane, target)
            }
            Msg::Drag(_) => {}
            Msg::Zoom(p) => self.panes.maximize(p),
            Msg::Restore => self.panes.restore(),
            Msg::Navigate(n) => {
                self.fixture_find_open[self.project()] = false;
                self.navigation[self.project()] = n;
                self.document = true;
                self.reader_section[self.project()] = "Summary";
                self.compact_sidebar = false;
                self.nav_keyboard = false;
            }
            Msg::Document(v) => {
                self.document = v;
                self.compact_sidebar = false;
                self.nav_keyboard = false;
            }
            Msg::Sidebar => {
                self.sidebar = !(self.sidebar || self.nav_keyboard);
                self.nav_keyboard = false;
            }
            Msg::CompactSidebar => {
                self.compact_sidebar = !(self.compact_sidebar || self.nav_keyboard);
                self.nav_keyboard = false;
            }
            Msg::Search if !self.can_search_records() => {}
            Msg::Search => {
                self.search = !self.search;
                self.registration = false;
                self.launch = false;
                self.pending_close = None;
            }
            Msg::Query(s) => {
                if self.live_search_open() {
                    if s.len() > document_search::MAX_QUERY_BYTES {
                        self.live_project_search.notice =
                            document_search::validate_query(&s).err().map(|error| error.to_string());
                        return;
                    }
                    if self.query != s {
                        self.live_project_search.invalidate();
                    }
                }
                self.query = s;
            }
            Msg::LiveProjectSearchStart
            | Msg::LiveProjectSearchDone(..)
            | Msg::LiveProjectSearchOpen(..)
            | Msg::LiveProjectSearchOpened(..) => {}
            Msg::Register => {
                self.registration = true;
                self.search = false;
                self.launch = false;
            }
            Msg::Path(s) => self.path = s,
            Msg::RegisterSubmit => {
                self.notice = "Fixture only: no directory was registered or inspected.".into();
                self.registration = false;
            }
            Msg::Dismiss => {
                self.notice.clear();
                self.registration = false;
                self.search = false;
                self.launch = false;
                self.pending_close = None;
                self.retry_target = None;
            }
            Msg::Theme => self.light = !self.light,
            Msg::ReaderSource => {
                let project = self.project();
                self.fixture_find_open[project] = false;
                self.reader_source[project] = !self.reader_source[project];
            }
            Msg::ReaderFind(s) => {
                let project = self.project();
                self.reader_find[project] = s;
                self.fixture_find_index[project] = 0;
                self.fixture_find_open[project] = false;
            }
            Msg::FixtureFindNext => {
                let project = self.project();
                if self.fixture_find_open[project] {
                    self.fixture_find_index[project] =
                        self.fixture_find_index[project].saturating_add(1);
                }
                self.fixture_find_open[project] = true;
            }
            Msg::ReaderSection(section) => {
                let project = self.project();
                self.reader_section[project] = section;
                self.reader_source[project] = false;
                self.fixture_find_open[project] = false;
            }
            Msg::FixtureTerminalIdentifier(_) | Msg::OpenSelectedFixtureIdentifier => {
                let pane = match msg {
                    Msg::FixtureTerminalIdentifier(pane) => pane,
                    _ => self.selected,
                };
                if let Some(console) = self.panes.get(pane) {
                    let project = console.project;
                    // A fixture identifier must not be presented as a real plant record.
                    if self.live_plant.is_some() && project == 0 {
                        self.notice =
                            "Simulated identifier only; real terminal links are not implemented."
                                .into();
                    } else {
                        self.selected = pane;
                        self.navigation[project] = 9;
                        self.selected_document[project] = Some(2);
                        self.reader_section[project] = "Summary";
                        self.reader_source[project] = false;
                        self.reader_find[project].clear();
                        self.fixture_find_index[project] = 0;
                        self.fixture_find_open[project] = false;
                        self.document = true;
                        self.compact_sidebar = false;
                        self.nav_keyboard = false;
                    }
                }
            }
            Msg::OpenFixtureDocument(index) => {
                self.open_fixture_document(index);
            }
            Msg::FollowFixtureDocumentLink => {
                if self.fixture_document_link_available() {
                    self.terminal_focus = None;
                    self.open_fixture_document(2);
                }
            }
            Msg::DocumentList => {
                let project = self.project();
                self.selected_document[project] = None;
                self.reader_source[project] = false;
                self.fixture_find_open[project] = false;
            }
            Msg::OpenLiveDocument(index) => {
                if self.project() == 0 {
                    if let (Some(plant), Some(path)) = (
                        &self.live_plant,
                        self.live_catalog.as_ref().and_then(|c| c.paths.get(index)),
                    ) {
                        match plant.read(path) {
                            Ok(preview) => {
                                self.live_preview = Some(preview);
                                self.live_error = None;
                            }
                            Err(error) => {
                                self.live_preview = None;
                                self.live_error = Some(format!("Unable to read document: {error}"));
                            }
                        }
                    }
                }
            }
            Msg::SourceMove(direction) => {
                if let (Some(plant), Some(current)) = (&self.live_plant, &self.live_preview) {
                    let boundary = if direction < 0 {
                        current.start
                    } else {
                        current.end
                    };
                    if (direction < 0 && boundary > 0)
                        || (direction > 0 && boundary < current.total)
                    {
                        match plant.read_segment(
                            &current.path,
                            boundary,
                            Some(direction < 0),
                            Some(current.version),
                        ) {
                            Ok(preview) => {
                                if self.live_find_cancel.is_some() {
                                    self.stop_live_find_job();
                                }
                                self.live_preview = Some(preview);
                                self.live_error = None;
                            }
                            Err(error) => {
                                self.live_error =
                                    Some(format!("Source navigation failed: {error}"));
                            }
                        }
                    }
                }
            }
            Msg::LiveBack => {
                self.live_preview = None;
                self.live_error = None;
            }
            Msg::LiveFilter(value) => {
                self.live_filter = value;
                self.live_page = 0;
            }
            Msg::LivePage(delta) => {
                self.live_page = self.live_page.saturating_add_signed(delta as isize);
            }
            Msg::LiveRefresh | Msg::LiveCollectionDone(_, _) => {}
            Msg::LiveIdentifierText(value) => {
                self.live_identifier = value;
                self.live_identifier_results = None;
            }
            Msg::LiveIdentifierStart => {}
            Msg::LiveFindText(value) => {
                if value.len() > document_search::MAX_QUERY_BYTES {
                    self.live_error =
                        document_search::validate_query(&value).err().map(|error| error.to_string());
                    return;
                }
                self.cancel_live_find();
                self.live_find_query = value;
            }
            Msg::LiveFindStart => {}
            Msg::TableToggle => {}
            Msg::TableDone(generation, outcome) => {
                if generation == self.table_generation
                    && matches!(self.table_mode, TableMode::Loading)
                {
                    self.table_cancel = None;
                    self.table_mode = match outcome {
                        Ok(snapshot) => TableMode::Ready {
                            snapshot,
                            table: 0,
                            page: 0,
                        },
                        Err(error) => TableMode::Failed(error),
                    };
                }
            }
            Msg::TableSelect(delta) => {
                if let TableMode::Ready {
                    snapshot,
                    table,
                    page,
                } = &mut self.table_mode
                {
                    let next = table
                        .saturating_add_signed(delta.into())
                        .min(snapshot.tables.tables.len().saturating_sub(1));
                    if next != *table {
                        *table = next;
                        *page = 0;
                    }
                }
            }
            Msg::TablePage(delta) => {
                if let TableMode::Ready {
                    snapshot,
                    table,
                    page,
                } = &mut self.table_mode
                {
                    if let Some(selected) = snapshot.tables.tables.get(*table) {
                        *page = page.saturating_add_signed(delta.into()).min(
                            selected
                                .rows
                                .len()
                                .div_ceil(TABLE_ROWS_PER_PAGE)
                                .saturating_sub(1),
                        );
                    }
                }
            }
            Msg::LiveFindDone(generation, outcome) => {
                if generation == self.live_find_generation {
                    self.live_find_cancel = None;
                    if !self.live_find_is_current() {
                        return;
                    }
                    match outcome {
                        Ok(results) => self.live_find_results = Some(results),
                        Err(error) => {
                            self.live_error = Some(format!("Document search failed: {error}"))
                        }
                    }
                }
            }
            Msg::LiveFindNext | Msg::LiveFindOpened(..) => {}
            Msg::LiveIdentifierDone(query, outcome) => {
                self.live_identifier_searching = false;
                if query == self.live_identifier.trim() {
                    match outcome {
                        Ok(results) => {
                            self.live_identifier_results = Some(results);
                            self.live_error = None;
                        }
                        Err(error) => {
                            self.live_error = Some(format!("Identifier lookup failed: {error}"));
                        }
                    }
                }
            }
            Msg::LiveIdentifierOpen(index) => {
                if self.project() == 0 {
                    if let (Some(plant), Some(hit)) = (
                        &self.live_plant,
                        self.live_identifier_results
                            .as_ref()
                            .and_then(|results| results.hits.get(index)),
                    ) {
                        match plant.read_segment(&hit.path, hit.offset, None, Some(hit.version)) {
                            Ok(preview) => {
                                self.live_preview = Some(preview);
                                self.live_error = None;
                            }
                            Err(error) => {
                                self.live_error =
                                    Some(format!("Unable to open source location: {error}"));
                            }
                        }
                    }
                }
            }
            Msg::RegistrationExample(s) => self.notice = format!("SIMULATED: {s}"),
            Msg::FixtureExternalLink => {
                self.notice = "Fixture link: external navigation is not performed.".into()
            }
            Msg::OpenSearchResult(index) => {
                if !self.live_search_open() && index < FIXTURE_DOCUMENTS.len() {
                    let project = self.project();
                    self.search = false;
                    self.document = true;
                    self.compact_sidebar = false;
                    self.nav_keyboard = false;
                    self.reader_find[project] = self.query.trim().to_owned();
                    self.reader_source[project] = false;
                    if index == 0 {
                        self.navigation[project] = 1;
                        self.reader_section[project] =
                            if self.query.to_lowercase().contains("console") {
                                "Functional contracts"
                            } else {
                                "Summary"
                            };
                    } else {
                        self.navigation[project] = 9;
                        self.selected_document[project] = Some(index);
                    }
                }
            }
            Msg::LaunchDialog => {
                self.launch_project = self.project();
                self.launch = true;
                self.registration = false;
                self.search = false;
                self.nav_keyboard = false;
                self.retry_target = None;
            }
            Msg::LaunchProject(project) => {
                if self.retry_target.is_none() {
                    self.launch_project = project;
                }
            }
            Msg::LaunchProgram(program) => self.launch_program = program,
            Msg::CycleLaunchProject(delta) => {
                if self.retry_target.is_none() {
                    self.launch_project = (self.launch_project as isize + delta as isize)
                        .rem_euclid(PROJECTS.len() as isize)
                        as usize;
                }
            }
            Msg::CycleLaunchProgram(delta) => {
                let programs = ["Shell", "Claude Code", "OpenCode", "Custom"];
                let current = programs
                    .iter()
                    .position(|p| *p == self.launch_program)
                    .unwrap_or(0);
                self.launch_program = programs[(current as isize + delta as isize)
                    .rem_euclid(programs.len() as isize)
                    as usize];
            }
            Msg::CustomProgram(program) => self.custom_program = program,
            Msg::LaunchFixture(failed) => {
                let state = if failed {
                    FixtureSession::LaunchFailed
                } else {
                    FixtureSession::Running
                };
                if let Some(target) = self.retry_target.take() {
                    if let Some(console) = self.panes.get_mut(target) {
                        console.title = self.launch_program;
                        console.state = state;
                        self.selected = target;
                    }
                } else if self.empty {
                    let (panes, pane) = pane_grid::State::new(Console {
                        project: self.launch_project,
                        title: self.launch_program,
                        state,
                        fixture_input: String::new(),
                    });
                    self.panes = panes;
                    self.selected = pane;
                    self.empty = false;
                } else if let Some((pane, _)) = self.panes.split(
                    Axis::Vertical,
                    self.selected,
                    Console {
                        project: self.launch_project,
                        title: self.launch_program,
                        state,
                        fixture_input: String::new(),
                    },
                ) {
                    self.selected = pane;
                }
                self.launch = false;
            }
            Msg::Retry(pane) => {
                if let Some(console) = self.panes.get(pane) {
                    if console.state != FixtureSession::Running {
                        self.terminal_focus = None;
                        self.selected = pane;
                        self.launch_project = console.project;
                        self.launch_program = console.title;
                        self.retry_target = Some(pane);
                        self.launch = true;
                    }
                }
            }
            Msg::SimulateExit(pane) => {
                if let Some(console) = self.panes.get_mut(pane) {
                    console.state = FixtureSession::Exited;
                }
                if self.terminal_focus == Some(pane) {
                    self.terminal_focus = None;
                }
            }
            Msg::PreviewEmpty => {
                self.empty = true;
                self.registration = false;
                self.search = false;
                self.launch = false;
                self.document = false;
            }
            Msg::ToggleKeyboardNav => {
                self.nav_keyboard = !self.nav_keyboard;
                self.nav_cursor = self.navigation[self.project()];
            }
            Msg::MoveKeyboardNav(delta) => {
                self.nav_cursor = (self.nav_cursor as isize + delta as isize)
                    .rem_euclid(NAV.len() as isize) as usize;
            }
            Msg::ActivateKeyboardNav => {
                self.navigation[self.project()] = self.nav_cursor;
                self.document = true;
                self.compact_sidebar = false;
                self.reader_section[self.project()] = "Summary";
                self.nav_keyboard = false;
            }
            Msg::Scale(delta) => {
                self.ui_scale = (self.ui_scale as i16 + delta).clamp(100, 200) as u16
            }
            Msg::FocusAdjacent(direction) => {
                if let Some(p) = self.panes.adjacent(self.selected, direction) {
                    self.selected = p;
                }
            }
        }
    }
    fn subscription(&self) -> Subscription<Msg> {
        if self.pending_close.is_some() {
            Subscription::batch([
                keyboard::on_key_press(close_shortcut),
                iced::event::listen_with(dialog_escape),
            ])
        } else if self.launch {
            Subscription::batch([
                keyboard::on_key_press(launch_shortcut),
                iced::event::listen_with(dialog_escape),
            ])
        } else if self.registration || self.search {
            iced::event::listen_with(dialog_escape)
        } else {
            Subscription::none()
        }
    }
    fn view(&self) -> Element<'_, Msg> {
        responsive(move |size| self.view_at_width(size.width)).into()
    }

    fn inspector_visibility(&self, width: f32) -> (bool, bool, bool) {
        let compact = self.document && width < 1050.0;
        let sidebar = !self.empty
            && (self.nav_keyboard
                || if compact {
                    self.compact_sidebar
                } else {
                    self.sidebar
                });
        (compact, sidebar, self.document && !(compact && sidebar))
    }

    fn fixture_document_link_available(&self) -> bool {
        let project = self.project();
        !self.empty
            && self.document
            && !self.nav_keyboard
            && !(project == 0 && self.live_plant.is_some())
            && NAV[self.navigation[project]] == "All documents"
            && self.selected_document[project] == Some(0)
            && self.reader_section[project] == "Summary"
            && !self.reader_source[project]
    }

    fn open_fixture_document(&mut self, index: usize) {
        if index < FIXTURE_DOCUMENTS.len() {
            let project = self.project();
            self.selected_document[project] = Some(index);
            self.reader_source[project] = false;
            self.reader_section[project] = "Summary";
            self.reader_find[project].clear();
            self.fixture_find_index[project] = 0;
            self.fixture_find_open[project] = false;
        }
    }

    fn view_at_width(&self, width: f32) -> Element<'_, Msg> {
        let secondary = if self.light {
            Color::from_rgb8(83, 99, 91)
        } else {
            muted()
        };
        let project = self.project();
        let (fixture_name, fixture_branch, fixture_version) = PROJECTS[project];
        let live = self.live_plant.as_ref().filter(|_| project == 0);
        let (name, branch, version) = live
            .map(|p| (p.name.as_str(), "branch unavailable", p.version.as_str()))
            .unwrap_or((fixture_name, fixture_branch, fixture_version));
        let header = container(
            row![
                text("C").size(23).color(green()),
                text("CYPRESS").size(17),
                text(if width < 1000.0 { "" } else { " /  Workspace" })
                    .size(15)
                    .color(secondary),
                Space::with_width(Fill),
                button(text("Search records").size(13))
                    .on_press_maybe(self.can_search_records().then_some(Msg::Search))
                    .style(button::secondary),
                text(if width < 1000.0 {
                    String::new()
                } else {
                    format!(
                        "{}  ·  {} simulated consoles",
                        if self.live_plant.is_some() {
                            "READ-ONLY PLANT PREVIEW"
                        } else {
                            "3 fixture plants"
                        },
                        if self.empty { 0 } else { self.panes.len() }
                    )
                })
                .size(12)
                .color(secondary),
                button(text("−").size(14))
                    .style(button::text)
                    .on_press_maybe((self.ui_scale > 100).then_some(Msg::Scale(-25))),
                text(format!("{}%", self.ui_scale))
                    .size(12)
                    .color(secondary),
                button(text("+").size(14))
                    .style(button::text)
                    .on_press_maybe((self.ui_scale < 200).then_some(Msg::Scale(25))),
                button(text(if self.light { "Dark" } else { "Light" }).size(12))
                    .on_press(Msg::Theme)
                    .style(button::text)
            ]
            .spacing(if width < 1000.0 { 6 } else { 16 })
            .align_y(iced::Alignment::Center),
        )
        .padding([14, 20])
        .width(Fill)
        .style(header_style);
        let mut side = column![
            text("ACTIVE PLANT").size(11).color(secondary),
            row![
                text(name).size(20),
                Space::with_width(Fill),
                button(text("+"))
                    .on_press(Msg::Register)
                    .style(button::text)
            ]
            .align_y(iced::Alignment::Center),
            text(format!("●  {}   ·   CYPRESS {}", branch, version))
                .size(12)
                .color(secondary),
            Space::with_height(20),
            text(if self.nav_keyboard {
                "KEYBOARD: ↑ ↓  ENTER  ESC"
            } else {
                "ENGINEERING"
            })
            .size(11)
            .color(secondary)
        ]
        .spacing(8);
        for (i, label) in NAV.iter().enumerate() {
            side = side.push(
                button(
                    text(format!(
                        "{}  {}",
                        if self.nav_keyboard && self.nav_cursor == i {
                            "▶"
                        } else if self.navigation[project] == i {
                            "▸"
                        } else {
                            " "
                        },
                        label
                    ))
                    .size(14),
                )
                .width(Fill)
                .padding([8, 10])
                .style(
                    if (self.nav_keyboard && self.nav_cursor == i)
                        || (!self.nav_keyboard && self.navigation[project] == i)
                    {
                        button::secondary
                    } else {
                        button::text
                    },
                )
                .on_press(Msg::Navigate(i)),
            );
        }
        side = side
            .push(Space::with_height(16))
            .push(
                button(text("+  New console"))
                    .width(Fill)
                    .padding(10)
                    .style(button::secondary)
                    .on_press(Msg::LaunchDialog),
            )
            .push(
                button(text("Manage projects").size(12))
                    .style(button::text)
                    .on_press(Msg::Register),
            );
        let selected = self.selected;
        let terminal_focus = self.terminal_focus;
        let terminal_light = self.light;
        let grid = PaneGrid::new(&self.panes, move |id, pane, maximized| {
            let focused = id == selected;
            let title = row![
                text(if focused { "●" } else { "○" })
                    .color(if focused { green() } else { muted() })
                    .size(12),
                text(format!("{}  /  {}", PROJECTS[pane.project].0, pane.title)).size(13)
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center);
            let controls = row![
                button(text(if maximized { "Restore" } else { "Zoom" }).size(11))
                    .style(button::text)
                    .on_press(if maximized {
                        Msg::Restore
                    } else {
                        Msg::Zoom(id)
                    }),
                button(text("×").size(15))
                    .style(button::text)
                    .on_press(Msg::Close(id))
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center);
            let input: Element<'_, Msg> =
                if pane.state == FixtureSession::Running && terminal_focus == Some(id) {
                    text_input("Simulated input — never executed", &pane.fixture_input)
                        .id(format!("fixture-input-{id:?}"))
                        .on_input(move |value| Msg::FixtureInput(id, value))
                        .on_submit(Msg::FixtureInputSubmit(id))
                        .size(12)
                        .into()
                } else if pane.state == FixtureSession::Running {
                    button(text("Focus simulated input").size(11))
                        .style(button::text)
                        .on_press(Msg::Select(id))
                        .into()
                } else {
                    Space::with_height(1).into()
                };
            let terminal_secondary = if terminal_light {
                Color::from_rgb8(77, 91, 82)
            } else {
                muted()
            };
            let terminal_foreground = if terminal_light {
                Color::from_rgb8(32, 42, 37)
            } else {
                Color::from_rgb8(225, 231, 227)
            };
            let terminal_accent = if terminal_light {
                Color::from_rgb8(61, 110, 77)
            } else {
                green()
            };
            let body = column![
                text(match pane.state {
                    FixtureSession::Running => "SIMULATED CONSOLE",
                    FixtureSession::LaunchFailed => "SIMULATED LAUNCH FAILURE",
                    FixtureSession::Exited => "SIMULATED EXIT",
                })
                .size(10)
                .color(terminal_accent),
                Space::with_height(12),
                text(format!(
                    "{}  ~  {}",
                    PROJECTS[pane.project].0.to_lowercase(),
                    PROJECTS[pane.project].1
                ))
                .font(Font::MONOSPACE)
                .size(12)
                .color(terminal_secondary),
                text(match pane.state {
                    FixtureSession::Running => "$  This is an interface fixture, not a terminal.",
                    FixtureSession::LaunchFailed =>
                        "Executable not found. Check the program and retry.",
                    FixtureSession::Exited => "The simulated console has exited.",
                })
                .font(Font::MONOSPACE)
                .color(terminal_foreground)
                .size(12),
                text(match pane.state {
                    FixtureSession::Running => "No shell or harness has been started.",
                    FixtureSession::LaunchFailed => "No process was started (fixture).",
                    FixtureSession::Exited => "No process was running (fixture).",
                })
                .font(Font::MONOSPACE)
                .size(12)
                .color(terminal_secondary),
                button(
                    text(if pane.state == FixtureSession::Running {
                        "Preview exit"
                    } else {
                        "Retry…"
                    })
                    .size(11)
                )
                .style(button::secondary)
                .on_press(if pane.state == FixtureSession::Running {
                    Msg::SimulateExit(id)
                } else {
                    Msg::Retry(id)
                }),
                input,
                row![
                    text("Simulated reference:")
                        .size(11)
                        .color(terminal_secondary),
                    button(text("ADR-001").size(11).color(terminal_accent))
                        .style(button::text)
                        .on_press(Msg::FixtureTerminalIdentifier(id))
                ]
                .spacing(3)
                .align_y(iced::Alignment::Center)
            ]
            .spacing(6);
            pane_grid::Content::new(
                container(
                    scrollable(container(body).padding(18).width(Fill))
                        .width(Fill)
                        .height(Fill),
                )
                .width(Fill)
                .height(Fill)
                .style(terminal_body_style),
            )
            .title_bar(
                pane_grid::TitleBar::new(title)
                    .controls(pane_grid::Controls::new(controls))
                    .always_show_controls()
                    .padding([8, 12])
                    .style(header_style),
            )
            .style(move |_| pane_style(focused))
        })
        .width(Fill)
        .height(Fill)
        .spacing(6)
        .on_click(Msg::Select)
        .on_drag(Msg::Drag)
        .on_resize(8, Msg::Resize);
        let mut content = row![].spacing(0).height(Fill);
        let (compact_inspector, show_sidebar, show_reader) = self.inspector_visibility(width);
        let sidebar_action = if compact_inspector {
            Msg::CompactSidebar
        } else {
            Msg::Sidebar
        };
        if show_sidebar {
            content = content.push(
                container(scrollable(side).id(scrollable::Id::new("engineering-navigation")))
                    .width(Length::Fixed(230.0))
                    .height(Fill)
                    .padding([20, 14])
                    .style(side_style),
            );
        }
        let document_only = width < 800.0 && show_reader;
        let mut work = row![].height(Fill);
        if self.empty {
            work = work.push(container(column![
                text("No consoles open").size(25),
                text("Choose a registered project and program, or register another plant.").size(14),
                text("Fixture preview: no project files are accessed and no process is started.").size(12).color(secondary),
                row![button("Register a project").style(button::secondary).on_press(Msg::Register),
                    button("New console").style(accent_button).on_press(Msg::LaunchDialog)].spacing(10)
            ].spacing(16)).center_x(Fill).center_y(Fill));
        } else if !document_only {
            work = work.push(container(grid).width(Fill).height(Fill).padding(8));
        }
        if show_reader {
            work = work.push(self.reader(if document_only {
                width
            } else if width < 1050.0 {
                350.0
            } else {
                (width * 0.30).clamp(430.0, 640.0)
            }));
        }
        content = content.push(work);
        let status = container(
            row![
                text(if self.empty {
                    "No active console".to_owned()
                } else {
                    format!(
                        "{}  /  {}",
                        name,
                        self.panes
                            .get(self.selected)
                            .map(|p| p.title)
                            .unwrap_or("Console")
                    )
                })
                .size(12),
                Space::with_width(Fill),
                button(text("Split vertical").size(12))
                    .style(button::text)
                    .on_press_maybe((!self.empty).then_some(Msg::Split(Axis::Vertical))),
                button(text("Split horizontal").size(12))
                    .style(button::text)
                    .on_press_maybe((!self.empty).then_some(Msg::Split(Axis::Horizontal))),
                button(
                    text(if compact_inspector {
                        if show_sidebar {
                            "Reader"
                        } else {
                            "Inspector"
                        }
                    } else {
                        "Inspector"
                    })
                    .size(12)
                )
                .style(button::text)
                .on_press(sidebar_action.clone()),
                button(text("Restore").size(12))
                    .style(button::text)
                    .on_press_maybe(
                        (!self.empty && self.panes.maximized().is_some()).then_some(Msg::Restore)
                    ),
                text(if width >= 1200.0 && !self.empty && live.is_none() {
                    "Open ADR-001 · Ctrl+Shift+O"
                } else {
                    ""
                })
                .size(11)
                .color(secondary),
                text("FIXTURE  ·  No processes").size(11).color(secondary)
            ]
            .spacing(12)
            .align_y(iced::Alignment::Center),
        )
        .padding([8, 18])
        .width(Fill)
        .style(header_style);
        let mut layout = column![header];
        if let Some(pane) = self.pending_close {
            if let Some(console) = self.panes.get(pane) {
                layout = layout.push(container(column![
                    text("Close console? · fixture").size(18),
                    text(format!("{} / {}", PROJECTS[console.project].0, console.title)).size(14),
                    text("In the real workspace, closing a running console ends its managed session. Other consoles are unaffected.").size(13),
                    text("This fixture has no running processes.").size(12).color(secondary),
                    row![button("Close simulated console").style(button::danger).on_press(Msg::ConfirmClose),
                        button("Cancel").style(button::secondary).on_press(Msg::Dismiss)].spacing(8),
                    text("Enter confirms · Escape cancels").size(11).color(secondary)
                ].spacing(10)).padding(18).width(Fill).style(side_style));
            }
        }
        if self.launch {
            let mut projects = row![].spacing(8);
            for (i, (name, _, _)) in PROJECTS.iter().enumerate() {
                projects = projects.push(
                    button(text(*name).size(12))
                        .style(if i == self.launch_project {
                            accent_button
                        } else {
                            button::secondary
                        })
                        .on_press_maybe(
                            self.retry_target.is_none().then_some(Msg::LaunchProject(i)),
                        ),
                );
            }
            let mut programs = row![].spacing(8);
            for program in ["Shell", "Claude Code", "OpenCode", "Custom"] {
                programs = programs.push(
                    button(text(program).size(12))
                        .style(if program == self.launch_program {
                            accent_button
                        } else {
                            button::secondary
                        })
                        .on_press(Msg::LaunchProgram(program)),
                );
            }
            let custom: Element<'_, Msg> = if self.launch_program == "Custom" {
                text_input("Executable path or command (fixture)", &self.custom_program)
                    .id("custom-program")
                    .on_input(Msg::CustomProgram)
                    .on_submit(Msg::LaunchFixture(false))
                    .into()
            } else {
                Space::with_height(1).into()
            };
            layout = layout.push(container(column![
                text(if self.retry_target.is_some() { "Retry console · fixture" } else { "New console · fixture" }).size(18),
                text(if self.retry_target.is_some() { "Project association · fixed for this console" } else { "Project association" }).size(12), projects,
                text("Program").size(12), programs, custom,
                text(if self.retry_target.is_some() { "Keyboard: ↑/↓ program · Enter retry · Escape cancel" } else { "Keyboard: ←/→ project · ↑/↓ program · Enter create · Escape cancel" }).size(11).color(secondary),
                text("Consoles in the same project share its files. Concurrent writing harnesses may conflict.").size(12),
                row![button(if self.retry_target.is_some() { "Retry simulated console" } else { "Create simulated console" }).style(accent_button).on_press(Msg::LaunchFixture(false)),
                    button("Preview launch failure").style(button::secondary).on_press(Msg::LaunchFixture(true)),
                    button("Cancel").style(button::text).on_press(Msg::Dismiss)].spacing(8),
                text("Fixture only: no process will be started.").size(11).color(secondary)
            ].spacing(8)).padding(16).width(Fill).style(side_style));
        }
        if self.registration {
            layout = layout.push(
                container(
                    column![
                        text("Register a project · fixture").size(18),
                        text("Project directory").size(12),
                        text_input("/path/to/project", &self.path).id("project-path").on_input(Msg::Path).on_submit(Msg::RegisterSubmit),
                        row![
                            button("Check directory").style(accent_button).on_press(Msg::RegisterSubmit),
                            button("Cancel")
                                .on_press(Msg::Dismiss)
                                .style(button::secondary)
                        ]
                        .spacing(8),
                        text("No filesystem access occurs in this fixture.")
                            .size(12)
                            .color(secondary),
                        text("Preview a registration state:").size(12),
                        row![
                            button("Missing directory").style(button::secondary).on_press(Msg::RegistrationExample("Directory not found. Choose another path and try again.")),
                            button("Access denied").style(button::secondary).on_press(Msg::RegistrationExample("Directory cannot be read. Check filesystem permissions.")),
                            button("Not a plant").style(button::secondary).on_press(Msg::RegistrationExample("CYPRESS metadata was not found. This directory is not registered as a plant."))
                        ].spacing(8)
                        ,button("Preview empty workspace").style(button::text).on_press(Msg::PreviewEmpty)
                    ]
                    .spacing(10),
                )
                .padding(18)
                .width(Fill)
                .style(side_style),
            );
        }
        if self.live_search_open() {
            layout = layout.push(self.live_record_search());
        } else if self.search {
            let query = self.query.trim().to_lowercase();
            let results = fixture_search(&query);
            let mut rows = column![].spacing(6);
            for &index in &results {
                let (title, path, _) = FIXTURE_DOCUMENTS[index];
                rows = rows.push(
                    button(
                        column![
                            text(title).size(13),
                            text(path).font(Font::MONOSPACE).size(11).color(secondary)
                        ]
                        .spacing(3),
                    )
                    .width(Fill)
                    .padding(8)
                    .style(document_button)
                    .on_press(Msg::OpenSearchResult(index)),
                );
            }
            layout = layout.push(
                container(
                    column![
                        row![
                            text("Search project records · fixture").size(17),
                            Space::with_width(Fill),
                            button("Close").on_press(Msg::Dismiss).style(button::text)
                        ],
                        text_input("Identifier, heading or text", &self.query)
                            .id("global-search")
                            .on_input(Msg::Query)
                            .on_submit_maybe(results.first().copied().map(Msg::OpenSearchResult)),
                        text(if query.is_empty() {
                            "Enter a search term to explore simulated results."
                        } else if !results.is_empty() {
                            "Select a simulated result, or press Enter to open the first."
                        } else {
                            "No matching fixture records. Try SPEC-0042 or console."
                        })
                        .size(13),
                        container(scrollable(rows).height(Length::Shrink)).max_height(280)
                    ]
                    .spacing(10),
                )
                .padding(16)
                .width(Fill)
                .style(side_style),
            );
        }
        if !self.notice.is_empty() {
            layout = layout.push(
                container(row![
                    text(&self.notice).size(13),
                    Space::with_width(Fill),
                    button("Dismiss").on_press(Msg::Dismiss).style(button::text)
                ])
                .padding(10)
                .width(Fill)
                .style(side_style),
            );
        }
        if self.launch || self.registration || self.search || self.pending_close.is_some() {
            layout.push(Space::with_height(Fill)).push(status).into()
        } else {
            shortcut_guard::ShortcutGuard::new(
                layout.push(content).push(status),
                self.nav_keyboard,
                sidebar_action,
                self.inspector_visibility(width).2 && self.fixture_document_link_available(),
            )
            .into()
        }
    }
    fn live_record_search(&self) -> Element<'_, Msg> {
        let searching = self.live_project_search.running.is_some();
        let can_submit = !searching && !self.query.is_empty();
        let submit = can_submit.then_some(Msg::LiveProjectSearchStart);
        let generation = self.live_project_search.generation;
        let mut rows = column![].spacing(6);
        let status = match &self.live_project_search.outcome {
            Some(Ok(matches)) => {
                for (index, hit) in matches.hits.iter().enumerate() {
                    rows = rows.push(
                        button(
                            column![
                                text(hit.path.to_string_lossy().replace(char::is_control, " "))
                                    .font(Font::MONOSPACE)
                                    .size(12),
                                text(format!("Byte {}", hit.offset)).size(11)
                            ]
                            .spacing(3),
                        )
                        .width(Fill)
                        .padding(8)
                        .style(document_button)
                        .on_press_maybe(
                            (!searching).then_some(Msg::LiveProjectSearchOpen(generation, index))
                        ),
                    );
                }
                let count = matches.hits.len();
                if matches.incomplete {
                    format!("{count} matches · Search incomplete")
                } else if count == 0 {
                    "No matching records".into()
                } else {
                    format!("{count} matches")
                }
            }
            Some(Err(reason)) => reason.clone(),
            None if searching => "Searching…".into(),
            None => "Enter exact, case-sensitive text to search this plant’s Markdown records.".into(),
        };
        container(
            column![
                row![
                    text("Search project records").size(17),
                    Space::with_width(Fill),
                    button("Close").on_press(Msg::Dismiss).style(button::text)
                ],
                row![
                    text_input("Identifier, heading or text", &self.query)
                        .id("global-search")
                        .on_input(Msg::Query)
                        .on_submit_maybe(submit.clone()),
                    button("Search").on_press_maybe(submit).style(button::secondary)
                ]
                .spacing(8),
                text(status).size(13),
                text(
                    self.live_project_search.notice.as_deref().unwrap_or(if self.live_project_search.opening {
                        "Opening source…"
                    } else {
                        ""
                    })
                ).size(13),
                container(scrollable(rows).height(Length::Shrink)).max_height(280)
            ]
            .spacing(10),
        )
        .padding(16)
        .width(Fill)
        .style(side_style)
        .into()
    }

    fn live_reader(&self) -> Element<'_, Msg> {
        let mut content = column![
            text("READ-ONLY PLANT · MARKDOWN READER")
                .size(11)
                .color(green()),
            text(NAV[self.navigation[self.project()]]).size(22)
        ]
        .spacing(10);
        if let Some(error) = &self.live_error {
            content = content.push(text(error).size(13));
        }
        if let Some(preview) = &self.live_preview {
            content = content
                .push(
                    row![
                        button("← Collection")
                            .on_press(Msg::LiveBack)
                            .style(button::secondary),
                        button(if self.table_view_open() {
                            "Raw source"
                        } else {
                            "Tables"
                        })
                        .on_press(Msg::TableToggle)
                        .style(button::secondary),
                    ]
                    .spacing(8),
                )
                .push(
                    text(preview.path.display().to_string())
                        .font(Font::MONOSPACE)
                        .size(12),
                );
            if self.table_view_open() {
                content = content.push(self.table_panel());
            } else {
                content =
                    content.push(source_navigation(preview.start, preview.end, preview.total));
                let searching = self.live_find_cancel.is_some();
                content = content.push(
                    row![
                        text_input(
                            "Find in this document (case-sensitive)",
                            &self.live_find_query
                        )
                        .id("live-reader-find")
                        .on_input(Msg::LiveFindText)
                        .on_submit_maybe(
                            (!searching && !self.live_find_query.is_empty())
                                .then_some(Msg::LiveFindStart)
                        )
                        .size(12),
                        button(if searching { "Searching…" } else { "Find" })
                            .style(button::secondary)
                            .on_press_maybe(
                                (!searching && !self.live_find_query.is_empty())
                                    .then_some(Msg::LiveFindStart)
                            ),
                        button("Next match")
                            .style(button::secondary)
                            .on_press_maybe(
                                (!searching && self.live_find_results
                                    .as_ref()
                                    .is_some_and(|r| !r.offsets.is_empty()))
                                    .then_some(Msg::LiveFindNext)
                            )
                    ]
                    .spacing(8),
                );
                if let Some(results) = &self.live_find_results {
                    let selected = self
                        .live_find_index
                        .map(|index| format!(" · showing {}", index + 1))
                        .unwrap_or_default();
                    content = content.push(
                        text(format!(
                            "{} matches{} · case-sensitive{}",
                            results.offsets.len(),
                            selected,
                            if results.incomplete {
                                " · scan incomplete (limit reached)"
                            } else {
                                ""
                            }
                        ))
                        .size(12),
                    );
                }
                if self.live_find_index.is_some() {
                    content = content.push(
                        text(
                            "Source starts at the selected match. Use Previous for preceding text.",
                        )
                        .size(12)
                        .color(muted()),
                    );
                }
                if preview.lossy {
                    content = content.push(
                        text("Invalid or incomplete UTF-8 was replaced in this preview.").size(12),
                    );
                }
                content = content.push(
                    text(&preview.text)
                        .font(Font::MONOSPACE)
                        .size(13)
                        .width(Fill),
                );
            }
        } else if let Some(catalog) = &self.live_catalog {
            if self.navigation[self.project()] == 9 {
                content = content.push(text("Project Markdown · build, dependency, version-control and graft-backup directories are excluded.").size(12).color(muted()));
            }
            content = content.push(
                row![
                    text_input("Identifier, e.g. ADR-0034", &self.live_identifier)
                        .on_input(Msg::LiveIdentifierText)
                        .padding(8),
                    button(if self.live_identifier_searching {
                        "Searching…"
                    } else {
                        "Find ID"
                    })
                    .style(button::secondary)
                    .on_press_maybe(
                        (!self.live_identifier_searching
                            && !self.live_identifier.trim().is_empty())
                        .then_some(Msg::LiveIdentifierStart)
                    )
                ]
                .spacing(8),
            );
            if let Some(results) = &self.live_identifier_results {
                content = content.push(
                    text(format!(
                        "{} source occurrences{}",
                        results.hits.len(),
                        if results.incomplete {
                            " · incomplete search"
                        } else {
                            ""
                        }
                    ))
                    .size(12),
                );
                if results.hits.is_empty() {
                    content = content
                        .push(text("No source occurrence found in searched records.").size(12));
                }
                for (index, hit) in results.hits.iter().enumerate() {
                    content = content.push(
                        button(
                            text(format!(
                                "{}:{}{}",
                                hit.path.display(),
                                hit.line,
                                if hit.heading { " · heading" } else { "" }
                            ))
                            .font(Font::MONOSPACE)
                            .size(12),
                        )
                        .style(document_button)
                        .width(Fill)
                        .on_press(Msg::LiveIdentifierOpen(index)),
                    );
                }
            }
            content = content.push(
                text_input("Filter displayed paths", &self.live_filter)
                    .on_input(Msg::LiveFilter)
                    .padding(8),
            );
            if catalog.incomplete {
                content = content.push(
                    text("Collection is incomplete: a traversal limit or read error was reached.")
                        .size(12),
                );
            }
            let query = self.live_filter.to_lowercase();
            let matches: Vec<_> = catalog
                .paths
                .iter()
                .enumerate()
                .filter(|(_, path)| path.to_string_lossy().to_lowercase().contains(&query))
                .collect();
            let pages = matches.len().saturating_add(49) / 50;
            let page = self.live_page.min(pages.saturating_sub(1));
            content = content.push(
                row![
                    button("Previous")
                        .style(button::secondary)
                        .on_press_maybe((page > 0).then_some(Msg::LivePage(-1))),
                    text(format!(
                        "{} paths · page {} of {}",
                        matches.len(),
                        page + 1,
                        pages.max(1)
                    ))
                    .size(12),
                    button("Next")
                        .style(button::secondary)
                        .on_press_maybe((page + 1 < pages).then_some(Msg::LivePage(1))),
                    button("Refresh")
                        .style(button::secondary)
                        .on_press(Msg::LiveRefresh)
                ]
                .spacing(10)
                .align_y(iced::Alignment::Center),
            );
            if matches.is_empty() {
                content = content
                    .push(text("No readable Markdown paths found in this collection.").size(13));
            }
            for (index, path) in matches.into_iter().skip(page * 50).take(50) {
                content = content.push(
                    button(
                        text(path.display().to_string())
                            .font(Font::MONOSPACE)
                            .size(12),
                    )
                    .on_press(Msg::OpenLiveDocument(index))
                    .style(button::text),
                );
            }
        } else if self.live_collection_loading {
            content = content.push(text("Loading project documents…").size(13));
        } else if self.live_error.is_some() {
            content = content.push(
                button("Retry collection")
                    .style(button::secondary)
                    .on_press(Msg::LiveRefresh),
            );
        } else {
            content = content.push(
                text("Select an engineering collection to inspect its source documents.").size(13),
            );
        }
        container(
            scrollable(content.padding(20))
                .id(scrollable::Id::new("live-reader"))
                .height(Fill),
        )
        .width(Fill)
        .height(Fill)
        .into()
    }

    fn table_panel(&self) -> Element<'_, Msg> {
        let panel = column![text("Authored tables · snapshot").size(17)].spacing(10);
        match &self.table_mode {
            TableMode::Source => Space::with_height(0).into(),
            TableMode::Loading => panel.push(text("Loading authored tables…")).into(),
            TableMode::Failed(error) => panel
                .push(text(format!("Unable to show authored tables: {error}")).size(13))
                .into(),
            TableMode::Ready {
                snapshot,
                table,
                page,
            } => {
                let tables = &snapshot.tables;
                let panel = if tables.incomplete {
                    panel.push(
                        text("Table results are incomplete. Open raw source for more.").size(12),
                    )
                } else {
                    panel
                };
                let Some(selected) = tables.tables.get(*table) else {
                    return panel
                        .push(
                            text(if tables.incomplete {
                                "No authored tables found within the preview limits."
                            } else {
                                "This document has no authored Markdown tables."
                            })
                            .size(13),
                        )
                        .into();
                };

                let start = page * TABLE_ROWS_PER_PAGE;
                let end = (start + TABLE_ROWS_PER_PAGE).min(selected.rows.len());
                let mut cells = column![authored_table_row(
                    snapshot,
                    selected,
                    &selected.header,
                    true
                )];
                for entry in &selected.rows[start..end] {
                    cells = cells.push(authored_table_row(snapshot, selected, entry, false));
                }
                panel
                    .push(
                        row![
                            button("‹ Table")
                                .style(button::secondary)
                                .on_press_maybe((*table > 0).then_some(Msg::TableSelect(-1))),
                            text(format!("{} / {}", table + 1, tables.tables.len())).size(13),
                            button("Table ›").style(button::secondary).on_press_maybe(
                                (table + 1 < tables.tables.len()).then_some(Msg::TableSelect(1))
                            ),
                        ]
                        .spacing(8)
                        .align_y(iced::Alignment::Center),
                    )
                    .push(
                        row![
                            button("‹ Rows")
                                .style(button::secondary)
                                .on_press_maybe((start > 0).then_some(Msg::TablePage(-1))),
                            text(if end == 0 {
                                "Header only".into()
                            } else {
                                format!("{}–{} / {}", start + 1, end, selected.rows.len())
                            })
                            .size(13),
                            button("Rows ›").style(button::secondary).on_press_maybe(
                                (end < selected.rows.len()).then_some(Msg::TablePage(1))
                            ),
                        ]
                        .spacing(8)
                        .align_y(iced::Alignment::Center),
                    )
                    .push(
                        scrollable(cells.spacing(2))
                            .id(scrollable::Id::new("authored-table-columns"))
                            .direction(scrollable::Direction::Horizontal(
                                scrollable::Scrollbar::new(),
                            ))
                            .width(Fill),
                    )
                    .push(
                        text("Ctrl+Shift+PgUp/PgDn pages rows. Ctrl+Shift+T opens raw source.")
                            .size(11),
                    )
                    .into()
            }
        }
    }

    fn reader(&self, width: f32) -> Element<'_, Msg> {
        if self.project() == 0 && self.live_plant.is_some() {
            return self.live_reader();
        }
        let secondary = if self.light {
            Color::from_rgb8(83, 99, 91)
        } else {
            muted()
        };
        let section = NAV[self.navigation[self.project()]];
        let current_section = self.reader_section[self.project()];
        let selected_document = if section == "All documents" {
            self.selected_document[self.project()]
        } else {
            None
        };
        let show_tables = selected_document.is_some() && self.table_view_open();
        let table_toggle = selected_document.map(|_| {
            button(if show_tables { "Raw source" } else { "Tables" })
                .style(button::secondary)
                .on_press(Msg::TableToggle)
        });
        let body = match (section, current_section) {
            ("Specifications", "Acceptance") => "Acceptance criteria\n\nAC-1  ·  Selecting a console updates the inspector.\nAC-2  ·  Opening a document does not submit terminal input.\n\nEvidence  ·  Not established. A test reference alone does not establish verification.",
            ("Specifications", "Related") => "Related records\n\nPLAN-001 · Workspace delivery\nADR-001 · Project identity\nVerification evidence · Not established\n\nAll references shown here are simulated.",
            ("Development", "Increment 01") => "Increment 01  ·  Interface\n\nRecorded state  ·  In progress\nDependencies  ·  None\nScope  ·  Workspace layout and inspection surfaces\nVerification  ·  UI gate evidence required\nAcceptance  ·  Not established\n\nBuild sheet and review outcomes are fixture records.",
            ("Development", "Increment 02") => "Increment 02  ·  Terminals\n\nRecorded state  ·  Held\nDepends on  ·  Increment 01\nScope  ·  Independent project consoles\nBlocker  ·  Interface gate not established\nAcceptance  ·  Not established",
            ("Decisions", "Decision") => "ADR-001  ·  Explicit project identity\n\nStatus  ·  Proposed (fixture)\nContext  ·  Several consoles can operate concurrently.\nDecision  ·  Associate each console with a project at creation.\nConsequences  ·  Focus changes update inspection context without reassociation.\nRelated  ·  SPEC-0042",
            ("Knowledge graph", "Relationships") => "NODE: workspace\n\nRequires  →  project identity\nPeer  ↔  terminal session\nLeaf  →  SPEC-0042\n\nThis bounded relationship view is simulated; source remains authoritative.",
            ("Overview", _) => "Project overview\n\nActive plan  ·  Workspace delivery (fixture)\nIncrement progress  ·  Not established\nOutstanding questions  ·  2 recorded (fixture)\nVerification  ·  Not established\n\nOpen Development or Verification for source-linked detail.",
            ("Specifications", _) => "SPEC-0042  /  Workspace contracts\n\nStatus  ·  Draft (fixture)\n\nFunctional contract\nThe selected console determines the active plant. Opening a document does not send terminal input.\n\nAcceptance criteria\n• Selecting a console updates the inspector.\n• Existing consoles retain their project identity.\n\nEvidence  ·  Not established in this fixture.",
            ("Development", _) => "Development plan\n\nINCREMENT        STATE              DEPENDENCIES\n01  Interface     In progress        —\n02  Terminals     Held               01\n03  Documents     Not established    01\n\nRecorded status shown here is simulated. Acceptance is not inferred.",
            ("Decisions", _) => "Decision register\n\nADR-001  ·  Explicit project identity  ·  Proposed\nOpen questions  ·  2 fixture entries\n\nSelect Decision for context and consequences.",
            ("Design", _) => "Design and product\n\nWorkspace layout  ·  Draft\nTerminal interaction flow  ·  Draft\n\nLocal design artifacts and source references would appear here. All entries are simulated.",
            ("Verification", _) => "Verification evidence\n\nPassed  ·  Fixture pointer interaction\nNot run  ·  Native keyboard interaction\nUnavailable  ·  Integrated terminal evidence\nNot established  ·  Acceptance\n\nOpening this surface runs no checks.",
            ("Knowledge graph", _) => "Knowledge graph\n\nNODE                    KIND          STATUS\nworkspace               feature       draft\nproject-identity        concept       active\nterminal-session        concept       draft\n\nSelect Relationships for a focused view.",
            ("All documents", _) => "Document explorer\n\ndocs/graph/specs/SPEC-0042.md\ndocs/graph/plans/grill.md\ndocs/graph/decisions/adr-001.md\ndocs/graph/nodes/workspace.md\ndocs/graph/runbooks/verification.md\n\nPaths are simulated. Unrecognized or incomplete records remain readable in the intended product.",
            _ => "Engineering record\n\nThis representative document is simulated. The production reader must preserve source text, links, tables, code, headings and unavailable states.\n\nSource access and document navigation will be connected after interface validation.",
        };
        let body = if let Some(index) = selected_document {
            FIXTURE_DOCUMENTS[index].2
        } else if self.reader_source[self.project()] && section == "Specifications" {
            "---\nstatus: draft\nowner: architect\n---\n\n# SPEC-0042: Workspace contracts\n\n## Functional contracts\n\n### Contract: SELECTED_CONSOLE_SETS_CONTEXT\n- Given: multiple simulated consoles\n- When: a console is selected\n- Then: the inspector follows its project\n\nThis source is simulated, not a plant file."
        } else if self.reader_source[self.project()] {
            "Original source is unavailable in this fixture. No project document was read."
        } else if section == "Specifications"
            && self.reader_section[self.project()] == "Functional contracts"
        {
            "Functional contracts\n\nSELECTED_CONSOLE_SETS_CONTEXT\n\nGiven multiple simulated consoles, when a console is selected, the inspector follows its associated project.\n\nAcceptance criteria\n• Selecting a console updates the inspector.\n• Existing consoles retain their project identity.\n\nEvidence  ·  Not established in this fixture."
        } else {
            body
        };
        let literal_query = self.reader_find[self.project()].as_str();
        let query = literal_query.trim().to_lowercase();
        let searching_document = section != "All documents" || selected_document.is_some();
        let matches: Vec<_> = if searching_document && !literal_query.is_empty() {
            body.match_indices(literal_query)
                .map(|(index, _)| index)
                .collect()
        } else {
            Vec::new()
        };
        let visible_documents = FIXTURE_DOCUMENTS
            .iter()
            .filter(|(title, path, _)| {
                query.is_empty()
                    || title.to_lowercase().contains(&query)
                    || path.to_lowercase().contains(&query)
            })
            .count();
        let match_message = if section == "All documents" && selected_document.is_none() {
            format!("{visible_documents} fixture documents")
        } else if literal_query.is_empty() {
            "Find text in this fixture document · case-sensitive".to_owned()
        } else if !matches.is_empty() {
            let selected = self.fixture_find_index[self.project()] % matches.len();
            format!("Fixture match {} of {}", selected + 1, matches.len())
        } else {
            "No match in simulated text".to_owned()
        };
        let match_excerpt = matches
            .get(self.fixture_find_index[self.project()] % matches.len().max(1))
            .map(|&offset| {
                body[offset..]
                    .chars()
                    .take(56)
                    .collect::<String>()
                    .replace('\n', " ")
            })
            .unwrap_or_default();
        let excerpt_view: Element<'_, Msg> = if match_excerpt.is_empty() {
            Space::with_height(0).into()
        } else {
            text(match_excerpt)
                .size(12)
                .width(Fill)
                .color(secondary)
                .into()
        };
        let next_control: Element<'_, Msg> = if searching_document {
            button("Next match")
                .style(button::secondary)
                .on_press_maybe((!matches.is_empty()).then_some(Msg::FixtureFindNext))
                .into()
        } else {
            Space::with_width(0).into()
        };
        let sections: &[(&str, &str)] = match section {
            "Specifications" => &[
                ("Summary", "Summary"),
                ("Contracts", "Functional contracts"),
                ("Acceptance", "Acceptance"),
                ("Related", "Related"),
            ],
            "Development" => &[
                ("Increments", "Summary"),
                ("01", "Increment 01"),
                ("02", "Increment 02"),
            ],
            "Decisions" => &[("Register", "Summary"), ("Decision", "Decision")],
            "Knowledge graph" => &[("Nodes", "Summary"), ("Relationships", "Relationships")],
            "All documents" if selected_document == Some(0) => {
                &[("Overview", "Summary"), ("Acceptance", "Acceptance")]
            }
            _ => &[("Summary", "Summary")],
        };
        let mut outline = row![].spacing(4);
        for &(label, target) in sections {
            outline = outline.push(
                button(text(label).size(12))
                    .style(if current_section == target {
                        button::secondary
                    } else {
                        button::text
                    })
                    .on_press(Msg::ReaderSection(target)),
            );
        }
        if show_tables {
            return container(
                column![
                    row![
                        button("← Documents")
                            .style(button::text)
                            .on_press(Msg::DocumentList),
                        table_toggle.unwrap(),
                        Space::with_width(Fill),
                        button("Close")
                            .style(button::text)
                            .on_press(Msg::Document(false)),
                    ]
                    .spacing(8),
                    text(FIXTURE_DOCUMENTS[selected_document.unwrap()].1)
                        .font(Font::MONOSPACE)
                        .size(12),
                    scrollable(self.table_panel())
                        .id(scrollable::Id::new("fixture-reader"))
                        .width(Fill)
                        .height(Fill),
                ]
                .spacing(12),
            )
            .width(Length::Fixed(width))
            .height(Fill)
            .padding(22)
            .style(side_style)
            .into();
        }
        let reader_content: Element<'_, Msg> = if self.fixture_find_open[self.project()]
            && !matches.is_empty()
        {
            let offset = matches[self.fixture_find_index[self.project()] % matches.len()];
            column![
                text("MATCH LOCATION · FIXTURE SOURCE · preceding text omitted")
                    .size(11)
                    .color(secondary),
                text(&body[offset..])
                    .font(Font::MONOSPACE)
                    .size(13)
                    .width(Fill)
            ]
            .spacing(10)
            .into()
        } else if section == "All documents" && selected_document.is_none() {
            let mut list = column![
                text("Documents · fixture").size(15),
                text("Project Markdown, including records outside the graph · fixture.")
                    .size(12)
                    .color(secondary)
            ]
            .spacing(8);
            for (index, (title, path, _)) in FIXTURE_DOCUMENTS.iter().enumerate() {
                if !query.is_empty()
                    && !title.to_lowercase().contains(&query)
                    && !path.to_lowercase().contains(&query)
                {
                    continue;
                }
                list = list.push(
                    button(
                        column![
                            text(*title).size(13),
                            text(*path).font(Font::MONOSPACE).size(11).color(secondary)
                        ]
                        .spacing(3),
                    )
                    .width(Fill)
                    .padding(8)
                    .style(document_button)
                    .on_press(Msg::OpenFixtureDocument(index)),
                );
            }
            list.into()
        } else if selected_document == Some(2) && !self.reader_source[self.project()] {
            column![
                text("Explicit project identity").size(23),
                text("Status · proposed (fixture)")
                    .size(12)
                    .color(secondary),
                text("Each console has an explicit association with one project.")
                    .size(14)
                    .line_height(1.6)
            ]
            .spacing(12)
            .width(Fill)
            .into()
        } else if selected_document.is_some() && self.reader_source[self.project()] {
            text(body)
                .font(Font::MONOSPACE)
                .size(13)
                .line_height(1.6)
                .width(Fill)
                .into()
        } else if section == "All documents"
            && selected_document == Some(0)
            && current_section == "Acceptance"
            && !self.reader_source[self.project()]
        {
            column![
                text("Acceptance").size(20),
                text("Context follows selection").size(14),
                text("Evidence  ·  Not established (fixture)")
                    .size(13)
                    .color(secondary),
                text("The original source remains available using the Source control.").size(12)
            ]
            .spacing(12)
            .width(Fill)
            .into()
        } else if section == "All documents"
            && selected_document == Some(0)
            && !self.reader_source[self.project()]
        {
            column![
                text("Workspace contracts").size(23),
                text("Status  ·  draft (fixture)").size(12).color(secondary),
                text("Functional contract").size(17),
                text("The active inspector follows the selected console's associated project.")
                    .size(14),
                text("•  Selection updates context.\n•  Other sessions remain independent.")
                    .size(14)
                    .line_height(1.5),
                text("Acceptance").size(17),
                container(
                    column![
                        row![
                            text("CRITERION")
                                .size(10)
                                .width(iced::Length::FillPortion(3)),
                            text("EVIDENCE")
                                .size(10)
                                .width(iced::Length::FillPortion(2))
                        ]
                        .spacing(8),
                        row![
                            text("Context follows selection")
                                .size(13)
                                .width(iced::Length::FillPortion(3)),
                            text("Not established")
                                .size(13)
                                .width(iced::Length::FillPortion(2))
                        ]
                        .spacing(8)
                    ]
                    .spacing(8)
                )
                .width(Fill)
                .padding(10)
                .style(side_style),
                text(">  Source records are authoritative.")
                    .size(13)
                    .color(secondary),
                container(
                    text("SPEC-0042 / SELECTED_CONSOLE_SETS_CONTEXT")
                        .font(Font::MONOSPACE)
                        .size(12)
                        .width(Fill)
                )
                .width(Fill)
                .padding(10)
                .style(header_style),
                button("External reference · fixture")
                    .style(button::text)
                    .on_press(Msg::FixtureExternalLink),
                text("Rendered from a static fixture layout, not parsed Markdown.")
                    .size(11)
                    .color(secondary)
            ]
            .spacing(12)
            .width(Fill)
            .into()
        } else if section == "Development"
            && current_section == "Summary"
            && !self.reader_source[self.project()]
        {
            column![
                text("Development plan · fixture").size(15),
                row![
                    text("INCREMENT").width(150).size(10).color(secondary),
                    text("STATE").width(100).size(10).color(secondary),
                    text("DEPENDS ON").size(10).color(secondary)
                ]
                .spacing(4),
                row![
                    button(text("01  Interface").size(12))
                        .width(150)
                        .style(button::text)
                        .on_press(Msg::ReaderSection("Increment 01")),
                    text("In progress").width(100).size(12),
                    text("—").size(12)
                ]
                .spacing(4),
                row![
                    button(text("02  Terminals").size(12))
                        .width(150)
                        .style(button::text)
                        .on_press(Msg::ReaderSection("Increment 02")),
                    text("Held").width(100).size(12),
                    text("01").size(12)
                ]
                .spacing(4),
                row![
                    text("03  Documents").width(150).size(12),
                    text("Not established").width(100).size(12),
                    text("01").size(12)
                ]
                .spacing(4),
                text("Acceptance is not inferred from recorded progress.")
                    .size(12)
                    .color(secondary),
            ]
            .spacing(10)
            .width(Fill)
            .into()
        } else {
            text(body).size(14).line_height(1.6).width(Fill).into()
        };
        container(
            column![
                row![
                    column![
                        text("INSPECTOR  /  SIMULATED").size(10).color(green()),
                        text(match selected_document {
                            Some(0) => "SPEC-0042 · Workspace contracts",
                            Some(2) => "ADR-001 · Explicit project identity",
                            Some(index) => FIXTURE_DOCUMENTS[index].0,
                            None => section,
                        })
                        .size(20)
                    ]
                    .spacing(5),
                    Space::with_width(Fill),
                    button("Close")
                        .style(button::text)
                        .on_press(Msg::Document(false))
                ],
                text(format!(
                    "{}  ·  FIXTURE SOURCE",
                    PROJECTS[self.project()].0.to_uppercase()
                ))
                .size(10)
                .color(secondary),
                if let Some(index) = selected_document {
                    let document_path = row![
                        button("← Documents")
                            .style(button::text)
                            .on_press(Msg::DocumentList),
                        text(FIXTURE_DOCUMENTS[index].1)
                            .font(Font::MONOSPACE)
                            .size(10)
                            .color(secondary)
                    ]
                    .spacing(6);
                    column![document_path].spacing(8).push_maybe(
                        self.fixture_document_link_available().then(|| {
                            button(text("Open related ADR-001 · Ctrl+Shift+L").size(12))
                                .style(button::secondary)
                                .on_press(Msg::FollowFixtureDocumentLink)
                        }),
                    )
                } else {
                    column![]
                },
                row![
                    button(if self.reader_source[self.project()] {
                        "Rendered"
                    } else {
                        "Source"
                    })
                    .style(button::secondary)
                    .on_press_maybe(
                        (section != "All documents" || selected_document.is_some())
                            .then_some(Msg::ReaderSource)
                    ),
                    outline
                ]
                .push_maybe(table_toggle)
                .spacing(6),
                row![
                    text_input(
                        if section == "All documents" && selected_document.is_none() {
                            "Filter fixture documents"
                        } else {
                            "Find in document"
                        },
                        &self.reader_find[self.project()]
                    )
                    .id("fixture-reader-find")
                    .on_input(Msg::ReaderFind)
                    .on_submit_maybe(
                        (searching_document && !matches.is_empty()).then_some(Msg::FixtureFindNext)
                    )
                    .size(12),
                    next_control
                ]
                .spacing(8),
                text(format!(
                    "{}  ·  {}",
                    self.reader_section[self.project()],
                    match_message
                ))
                .size(11)
                .color(secondary),
                excerpt_view,
                scrollable(reader_content)
                    .id(scrollable::Id::new("fixture-reader"))
                    .width(Fill)
                    .height(Fill),
                text("Fixture content  ·  not a parsed plant record")
                    .size(11)
                    .color(secondary)
            ]
            .spacing(18),
        )
        .width(Length::Fixed(width))
        .height(Fill)
        .padding(22)
        .style(side_style)
        .into()
    }
}
fn authored_table_row<'a>(
    snapshot: &'a TableSnapshot,
    table: &markdown_tables::Table,
    row_source: &markdown_tables::Row,
    header: bool,
) -> Element<'a, Msg> {
    let mut displayed = row![].spacing(2);
    for (index, alignment) in table.alignments.iter().enumerate() {
        let authored = row_source.cells.get(index).map_or("", |cell| {
            // Delimiters and padding remain available in the raw document.
            snapshot.source[cell.clone()].trim_matches([' ', '\t'])
        });
        let preview = if let Some((end, _)) = authored.char_indices().nth(192) {
            std::borrow::Cow::Owned(format!("{}…", &authored[..end]))
        } else {
            std::borrow::Cow::Borrowed(authored)
        };
        let cell = text(preview)
            .font(Font::MONOSPACE)
            .size(if header { 12 } else { 13 });
        let cell = match alignment {
            pulldown_cmark::Alignment::Center => cell.center(),
            pulldown_cmark::Alignment::Right => cell.align_x(iced::alignment::Horizontal::Right),
            _ => cell,
        };
        displayed = displayed.push(container(cell.width(Fill)).width(172).padding(6));
    }
    container(displayed)
        .style(if header {
            header_style
        } else {
            terminal_body_style
        })
        .into()
}
fn fixture_search(query: &str) -> Vec<usize> {
    if query.is_empty() {
        return Vec::new();
    }
    FIXTURE_DOCUMENTS
        .iter()
        .enumerate()
        .filter_map(|(index, (title, path, body))| {
            [*title, *path, *body]
                .iter()
                .any(|field| field.to_lowercase().contains(query))
                .then_some(index)
        })
        .collect()
}
fn dialog_escape(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Msg> {
    match event {
        iced::Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Escape),
            ..
        }) => Some(Msg::Dismiss),
        _ => None,
    }
}
fn close_shortcut(key: keyboard::Key, _modifiers: keyboard::Modifiers) -> Option<Msg> {
    matches!(
        key.as_ref(),
        keyboard::Key::Named(keyboard::key::Named::Enter)
    )
    .then_some(Msg::ConfirmClose)
}
fn launch_shortcut(key: keyboard::Key, _modifiers: keyboard::Modifiers) -> Option<Msg> {
    use keyboard::key::{Key, Named};
    match key.as_ref() {
        Key::Named(Named::ArrowLeft) => Some(Msg::CycleLaunchProject(-1)),
        Key::Named(Named::ArrowRight) => Some(Msg::CycleLaunchProject(1)),
        Key::Named(Named::ArrowUp) => Some(Msg::CycleLaunchProgram(-1)),
        Key::Named(Named::ArrowDown) => Some(Msg::CycleLaunchProgram(1)),
        Key::Named(Named::Enter) => Some(Msg::LaunchFixture(false)),
        _ => None,
    }
}
fn shortcut(
    key: keyboard::Key,
    modifiers: keyboard::Modifiers,
    dialog_open: bool,
    nav_keyboard: bool,
) -> Option<Msg> {
    use keyboard::key::{Key, Named};
    if dialog_open {
        return matches!(key.as_ref(), Key::Named(Named::Escape)).then_some(Msg::Dismiss);
    }
    if nav_keyboard {
        return match key.as_ref() {
            Key::Named(Named::ArrowUp) => Some(Msg::MoveKeyboardNav(-1)),
            Key::Named(Named::ArrowDown) => Some(Msg::MoveKeyboardNav(1)),
            Key::Named(Named::Enter) => Some(Msg::ActivateKeyboardNav),
            Key::Named(Named::Escape) => Some(Msg::ToggleKeyboardNav),
            _ => None,
        };
    }
    if !(modifiers.control() && modifiers.shift()) {
        return None;
    }
    match key.as_ref() {
        Key::Character("f") | Key::Character("F") => Some(Msg::Search),
        Key::Character("b") | Key::Character("B") => Some(Msg::Sidebar),
        Key::Character("v") | Key::Character("V") => Some(Msg::Split(Axis::Vertical)),
        Key::Character("h") | Key::Character("H") => Some(Msg::Split(Axis::Horizontal)),
        Key::Character("i") | Key::Character("I") => Some(Msg::ToggleKeyboardNav),
        Key::Character("n") | Key::Character("N") => Some(Msg::LaunchDialog),
        Key::Character("o") | Key::Character("O") => Some(Msg::OpenSelectedFixtureIdentifier),
        Key::Character("p") | Key::Character("P") => Some(Msg::Register),
        Key::Character("w") | Key::Character("W") => Some(Msg::CloseSelected),
        Key::Character("z") | Key::Character("Z") => Some(Msg::ToggleZoom),
        Key::Character("t") | Key::Character("T") => Some(Msg::TableToggle),
        Key::Named(Named::PageUp) => Some(Msg::TablePage(-1)),
        Key::Named(Named::PageDown) => Some(Msg::TablePage(1)),
        Key::Character("+") | Key::Character("=") => Some(Msg::Scale(25)),
        Key::Character("-") | Key::Character("_") => Some(Msg::Scale(-25)),
        Key::Named(Named::ArrowLeft) => Some(Msg::FocusAdjacent(pane_grid::Direction::Left)),
        Key::Named(Named::ArrowRight) => Some(Msg::FocusAdjacent(pane_grid::Direction::Right)),
        Key::Named(Named::ArrowUp) => Some(Msg::FocusAdjacent(pane_grid::Direction::Up)),
        Key::Named(Named::ArrowDown) => Some(Msg::FocusAdjacent(pane_grid::Direction::Down)),
        Key::Named(Named::Enter) => Some(Msg::FocusSelected),
        _ => None,
    }
}
fn workspace_theme(light: bool) -> Theme {
    let palette = if light {
        iced::theme::Palette {
            background: Color::from_rgb8(241, 245, 242),
            text: Color::from_rgb8(29, 39, 34),
            primary: Color::from_rgb8(64, 112, 82),
            ..iced::theme::Palette::LIGHT
        }
    } else {
        iced::theme::Palette {
            background: Color::from_rgb8(25, 30, 30),
            text: Color::from_rgb8(225, 233, 227),
            primary: Color::from_rgb8(84, 137, 103),
            ..iced::theme::Palette::DARK
        }
    };
    Theme::custom(
        if light {
            "Cypress Light"
        } else {
            "Cypress Dark"
        }
        .into(),
        palette,
    )
}
fn source_navigation(start: u64, end: u64, total: u64) -> Element<'static, Msg> {
    row![
        button("Previous")
            .style(button::secondary)
            .on_press_maybe((start > 0).then_some(Msg::SourceMove(-1))),
        text(format!("Bytes {start}..{end} / {total}")).size(12),
        button("Next")
            .style(button::secondary)
            .on_press_maybe((end < total).then_some(Msg::SourceMove(1)))
    ]
    .spacing(10)
    .align_y(iced::Alignment::Center)
    .into()
}
fn document_button(theme: &Theme, status: button::Status) -> button::Style {
    let light = theme.palette().background.r > 0.5;
    let hovered = matches!(status, button::Status::Hovered);
    let background = match (light, hovered) {
        (true, true) => Color::from_rgb8(210, 224, 214),
        (true, false) => Color::from_rgb8(226, 234, 228),
        (false, true) => Color::from_rgb8(57, 75, 66),
        (false, false) => Color::from_rgb8(39, 49, 45),
    };
    button::Style {
        background: Some(background.into()),
        text_color: if light { Color::BLACK } else { Color::WHITE },
        ..Default::default()
    }
}
fn accent_button(_theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(
            Color::from_rgb8(
                if matches!(status, button::Status::Hovered) {
                    79
                } else {
                    58
                },
                104,
                79,
            )
            .into(),
        ),
        text_color: Color::WHITE,
        border: iced::Border {
            radius: 3.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}
fn green() -> Color {
    Color::from_rgb8(135, 181, 153)
}
fn muted() -> Color {
    Color::from_rgb8(151, 164, 163)
}
fn header_style(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(if theme.palette().background.r > 0.5 {
            Color::from_rgb8(220, 226, 222).into()
        } else {
            Color::from_rgb8(37, 46, 46).into()
        }),
        ..Default::default()
    }
}
fn side_style(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(if theme.palette().background.r > 0.5 {
            Color::from_rgb8(237, 241, 238).into()
        } else {
            Color::from_rgb8(31, 39, 39).into()
        }),
        ..Default::default()
    }
}
fn terminal_body_style(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(if theme.palette().background.r > 0.5 {
            Color::from_rgb8(247, 249, 247).into()
        } else {
            Color::from_rgb8(24, 28, 27).into()
        }),
        ..Default::default()
    }
}
fn pane_style(focused: bool) -> container::Style {
    container::Style {
        border: iced::Border {
            color: if focused {
                green()
            } else {
                Color::from_rgb8(56, 67, 69)
            },
            width: if focused { 2.0 } else { 1.0 },
            ..Default::default()
        },
        ..Default::default()
    }
}

#[cfg(test)]
fn finish_fixture_tasks(app: &mut App, task: Task<Msg>) {
    use iced_futures::futures::StreamExt;
    let mut tasks = vec![task];
    while let Some(task) = tasks.pop() {
        if let Some(mut stream) = iced_runtime::task::into_stream(task) {
            while let Some(action) = iced_futures::futures::executor::block_on(stream.next()) {
                if let iced_runtime::Action::Output(message) = action {
                    tasks.push(app.update(message));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authored_fixture_tables_page_and_restore_raw_source() {
        let mut app = App::default();
        app.apply(Msg::Navigate(9));
        app.apply(Msg::OpenFixtureDocument(1));
        app.terminal_focus = Some(app.selected);
        let modifiers = keyboard::Modifiers::CTRL | keyboard::Modifiers::SHIFT;
        let toggle = shortcut(
            keyboard::Key::Character("T".into()),
            modifiers,
            false,
            false,
        )
        .unwrap();
        let task = app.update(toggle.clone());
        assert!(app.terminal_focus.is_none());
        assert!(matches!(app.table_mode, TableMode::Loading));
        finish_fixture_tasks(&mut app, task);
        assert!(matches!(
            app.table_mode,
            TableMode::Ready {
                table: 0,
                page: 0,
                ..
            }
        ));
        let next = shortcut(
            keyboard::Key::Named(keyboard::key::Named::PageDown),
            modifiers,
            false,
            false,
        )
        .unwrap();
        let _ = app.update(next);
        assert!(matches!(
            app.table_mode,
            TableMode::Ready {
                table: 0,
                page: 1,
                ..
            }
        ));
        let _ = app.update(Msg::TableSelect(1));
        assert!(matches!(
            app.table_mode,
            TableMode::Ready {
                table: 1,
                page: 0,
                ..
            }
        ));
        let _ = app.update(toggle.clone());
        assert!(matches!(app.table_mode, TableMode::Source));
        assert!(app.reader_source[0]);

        let task = app.update(toggle);
        app.apply(Msg::DocumentList);
        finish_fixture_tasks(&mut app, task);
        assert!(matches!(app.table_mode, TableMode::Source));
    }

    #[test]
    fn authored_tables_reset_when_launch_or_close_switches_projects() {
        let mut app = App::default();
        let first = app.selected;
        let _ = app.update(Msg::Navigate(9));
        let _ = app.update(Msg::OpenFixtureDocument(1));
        let task = app.update(Msg::TableToggle);
        finish_fixture_tasks(&mut app, task);
        assert!(matches!(app.table_mode, TableMode::Ready { .. }));

        let _ = app.update(Msg::LaunchDialog);
        let _ = app.update(Msg::LaunchProject(1));
        let _ = app.update(Msg::LaunchFixture(false));
        assert_eq!(app.project(), 1);
        assert!(matches!(app.table_mode, TableMode::Source));

        let _ = app.update(Msg::Navigate(9));
        let _ = app.update(Msg::OpenFixtureDocument(0));
        let task = app.update(Msg::TableToggle);
        finish_fixture_tasks(&mut app, task);
        assert!(matches!(app.table_mode, TableMode::Ready { .. }));

        let _ = app.update(Msg::CloseSelected);
        let _ = app.update(Msg::ConfirmClose);
        assert_eq!(app.selected, first);
        assert_eq!(app.selected_document[0], Some(1));
        assert!(matches!(app.table_mode, TableMode::Source));
    }

    #[test]
    fn authored_tables_cancel_when_closing_the_last_console() {
        let mut app = App::default();
        let _ = app.update(Msg::PreviewEmpty);
        let _ = app.update(Msg::LaunchDialog);
        let _ = app.update(Msg::LaunchFixture(false));
        assert_eq!(app.panes.len(), 1);
        let _ = app.update(Msg::Navigate(9));
        let _ = app.update(Msg::OpenFixtureDocument(1));
        let task = app.update(Msg::TableToggle);
        assert!(matches!(app.table_mode, TableMode::Loading));
        let cancelled = Arc::new(AtomicBool::new(false));
        app.table_cancel = Some(cancelled.clone());

        let _ = app.update(Msg::CloseSelected);
        let _ = app.update(Msg::ConfirmClose);
        assert!(!app.document);
        assert!(cancelled.load(Ordering::Acquire));
        finish_fixture_tasks(&mut app, task);
        assert!(matches!(app.table_mode, TableMode::Source));
    }

    #[cfg(unix)]
    #[test]
    fn authored_live_tables_read_selected_revision_and_cancel_on_back() {
        use std::{fs, path::Path};

        let root =
            std::env::temp_dir().join(format!("cypress-table-reader-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/plans")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/plans/book.md");
        let prefix = format!("{}\n\n", "prelude ".repeat(1600));
        fs::write(
            root.join(path),
            format!("{prefix}| Doc | Note |\n| --- | --- |\n| A | **café** \\| raw |\n"),
        )
        .unwrap();

        let mut app = App::default();
        app.live_plant = Some(plant::Plant::open(&root).unwrap());
        let task = app.update(Msg::Navigate(2));
        finish_fixture_tasks(&mut app, task);
        let _ = app.update(Msg::OpenLiveDocument(0));
        let preview = app.live_preview.clone().unwrap();
        assert_eq!(preview.path, path);
        assert!(!preview.text.contains("| Doc |"));
        let task = app.update(Msg::TableToggle);
        assert!(matches!(app.table_mode, TableMode::Loading));
        finish_fixture_tasks(&mut app, task);
        let TableMode::Ready { snapshot, .. } = &app.table_mode else {
            panic!("expected authored table snapshot");
        };
        let table = &snapshot.tables.tables[0];
        assert_eq!(table.source.start, prefix.len());
        let cell = &table.rows[0].cells[1];
        assert_eq!(&snapshot.source[cell.clone()], " **café** \\| raw ");

        let _ = app.update(Msg::TableToggle);
        assert_eq!(app.live_preview.as_ref().unwrap().text, preview.text);
        let task = app.update(Msg::TableToggle);
        let cancelled = app.table_cancel.clone().unwrap();
        let _ = app.update(Msg::LiveBack);
        assert!(cancelled.load(Ordering::Acquire));
        finish_fixture_tasks(&mut app, task);
        assert!(matches!(app.table_mode, TableMode::Source));
        assert!(!app.table_in_flight.load(Ordering::Acquire));

        let _ = app.update(Msg::OpenLiveDocument(0));
        fs::write(root.join(path), "# changed revision\n").unwrap();
        let task = app.update(Msg::TableToggle);
        finish_fixture_tasks(&mut app, task);
        assert!(
            matches!(&app.table_mode, TableMode::Failed(error) if error.contains("Document changed"))
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn authored_table_reader_keeps_a_lossless_prefix_before_invalid_tail_bytes() {
        use std::{fs, path::Path};

        let root = std::env::temp_dir().join(format!("cypress-table-utf8-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/plans")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/plans/book.md");
        let limit = markdown_tables::MAX_SOURCE_BYTES;
        let heading = "| name |\n| --- |\n| café � |\n\n";
        let mut bytes = vec![b'x'; limit + 2];
        bytes[..heading.len()].copy_from_slice(heading.as_bytes());
        // A multibyte character moves the segment grid so the final read
        // begins below the scan limit and extends beyond it.
        bytes[8191..8193].copy_from_slice("é".as_bytes());
        bytes[limit + 1] = 0xff;
        fs::write(root.join(path), &bytes).unwrap();

        let plant = plant::Plant::open(&root).unwrap();
        let preview = plant.read(path).unwrap();
        assert_eq!(preview.end, 8191);
        let snapshot = TableSnapshot::read(&plant, &preview, &AtomicBool::new(false)).unwrap();
        assert!(snapshot.tables.incomplete);
        assert!(snapshot.source.len() < limit);
        let cell = &snapshot.tables.tables[0].rows[0].cells[0];
        assert_eq!(&snapshot.source[cell.clone()], " café � ");
        assert_eq!(snapshot.source.as_bytes(), &bytes[..snapshot.source.len()]);

        bytes[limit - 8192] = 0xff;
        fs::write(root.join(path), &bytes).unwrap();
        let preview = plant.read(path).unwrap();
        let error = TableSnapshot::read(&plant, &preview, &AtomicBool::new(false)).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
        assert!(error.to_string().contains("requires UTF-8"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn stale_identifier_lookup_results_are_not_shown() {
        let mut app = App::default();
        app.live_identifier_searching = true;
        app.apply(Msg::LiveIdentifierText("new-id".into()));
        app.apply(Msg::LiveIdentifierDone(
            "old-id".into(),
            Ok(identifier::Results {
                hits: Vec::new(),
                incomplete: false,
            }),
        ));
        assert!(!app.live_identifier_searching);
        assert!(app.live_identifier_results.is_none());
    }

    #[cfg(unix)]
    #[test]
    fn live_project_search_opens_a_versioned_source_location_and_ignores_stale_work() {
        use std::{fs, path::Path};

        let root = std::env::temp_dir().join(format!("cypress-project-search-ui-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        let path = Path::new("docs/graph/specs/book.md");
        let second = Path::new("docs/graph/specs/next.md");
        fs::write(root.join(path), "# Preface\n\ncurrent decision\n").unwrap();
        fs::write(root.join(second), "# Next\n\ncurrent decision\n").unwrap();

        let mut app = App::default();
        app.live_plant = Some(plant::Plant::open(&root).unwrap());
        let _ = app.update(Msg::Search);
        assert!(app.live_search_open());
        let _ = app.update(Msg::Query("old query".into()));
        let task = app.update(Msg::LiveProjectSearchStart);
        let (stale, cancel) = app.live_project_search.running.clone().unwrap();
        let _ = app.update(Msg::Query("current decision".into()));
        assert!(cancel.load(Ordering::Acquire));
        finish_fixture_tasks(&mut app, task);
        assert!(app.live_project_search.outcome.is_none());
        assert!(app.live_project_search.running.is_none());

        let task = app.update(Msg::LiveProjectSearchStart);
        finish_fixture_tasks(&mut app, task);
        let current = app.live_project_search.generation;
        let _ = app.update(Msg::LiveProjectSearchOpen(stale, 0));
        assert!(app.live_preview.is_none());
        let _ = app.update(Msg::Query("é".repeat(document_search::MAX_QUERY_BYTES)));
        assert_eq!(app.query, "current decision");
        assert!(app.live_project_search.notice.as_deref().is_some_and(|notice| notice.contains("512")));

        fs::write(root.join(path), "changed").unwrap();
        let task = app.update(Msg::LiveProjectSearchOpen(current, 0));
        finish_fixture_tasks(&mut app, task);
        assert!(app.live_search_open());
        assert!(app.live_project_search.notice.as_deref().is_some_and(|notice| notice.contains("book.md")));
        assert!(matches!(&app.live_project_search.outcome, Some(Ok(matches)) if matches.hits.len() == 2));
        let task = app.update(Msg::LiveProjectSearchOpen(current, 1));
        let cancel = app.live_project_search.running.as_ref().unwrap().1.clone();
        let _ = app.update(Msg::Dismiss);
        assert!(cancel.load(Ordering::Acquire));
        finish_fixture_tasks(&mut app, task);
        assert!(app.live_preview.is_none());

        let _ = app.update(Msg::Search);
        let task = app.update(Msg::LiveProjectSearchStart);
        finish_fixture_tasks(&mut app, task);
        let task = app.update(Msg::LiveProjectSearchOpen(app.live_project_search.generation, 0));
        finish_fixture_tasks(&mut app, task);
        assert!(!app.search);
        assert!(app.document);
        assert!(app.terminal_focus.is_none());
        let preview = app.live_preview.as_ref().unwrap();
        assert_eq!(preview.path, second);
        assert_eq!(preview.text, "current decision\n");

        let _ = app.update(Msg::LiveFindText("é".repeat(document_search::MAX_QUERY_BYTES)));
        assert!(app.live_find_query.is_empty());
        assert!(app.live_error.as_deref().is_some_and(|error| error.contains("512")));
        let _ = app.update(Msg::LiveFindText("decision".into()));
        let find = app.update(Msg::LiveFindStart);
        finish_fixture_tasks(&mut app, find);
        let start = app.live_preview.as_ref().unwrap().start;
        let next = app.update(Msg::LiveFindNext);
        assert_eq!(app.live_preview.as_ref().unwrap().start, start);
        finish_fixture_tasks(&mut app, next);
        assert_eq!(app.live_find_index, Some(0));
        assert_eq!(app.live_preview.as_ref().unwrap().text, "decision\n");

        let next = app.update(Msg::LiveFindNext);
        let cancel = app.live_find_cancel.clone().unwrap();
        let _ = app.update(Msg::SourceMove(-1));
        let manual_start = app.live_preview.as_ref().unwrap().start;
        assert_eq!(manual_start, 0);
        assert!(cancel.load(Ordering::Acquire));
        finish_fixture_tasks(&mut app, next);
        assert_eq!(app.live_preview.as_ref().unwrap().start, manual_start);
        assert_eq!(app.live_find_results.as_ref().unwrap().offsets.len(), 1);
        assert!(app.live_error.is_none());

        let next = app.update(Msg::LiveFindNext);
        let cancel = app.live_find_cancel.clone().unwrap();
        app.nav_keyboard = true;
        app.nav_cursor = 1;
        let navigate = app.update(Msg::ActivateKeyboardNav);
        assert!(cancel.load(Ordering::Acquire));
        finish_fixture_tasks(&mut app, navigate);
        finish_fixture_tasks(&mut app, next);
        assert!(app.live_preview.is_none());
        assert!(app.live_find_results.is_none());
        assert!(app.live_error.is_none());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn document_find_rejects_stale_results_and_cancels_on_context_change() {
        use std::sync::{
            atomic::{AtomicBool, Ordering},
            Arc,
        };
        let mut app = App::default();
        let cancelled = Arc::new(AtomicBool::new(false));
        app.live_find_cancel = Some(cancelled.clone());
        let old_generation = app.live_find_generation;
        let _ = app.update(Msg::Navigate(2));
        assert!(cancelled.load(Ordering::Acquire));
        app.apply(Msg::LiveFindDone(
            old_generation,
            Ok(document_search::Matches {
                offsets: vec![42],
                incomplete: false,
            }),
        ));
        assert!(app.live_find_results.is_none());
    }

    #[cfg(unix)]
    #[test]
    fn collection_discovery_coalesces_navigation_and_ignores_stale_results() {
        use std::{fs, path::PathBuf, sync::atomic::Ordering};
        let root = std::env::temp_dir().join(format!("cypress-catalog-{}", std::process::id()));
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph/specs")).unwrap();
        fs::create_dir_all(root.join("docs/graph/decisions")).unwrap();
        fs::write(
            root.join(".cypress/seed.json"),
            br#"{"seed":"cypress","version":"fixture"}"#,
        )
        .unwrap();
        fs::write(root.join("docs/README.md"), "project documentation").unwrap();
        fs::write(root.join("docs/graph/specs/spec.md"), "spec").unwrap();
        let mut app = App::default();
        app.live_plant = Some(plant::Plant::open(&root).unwrap());
        let first = app.update(Msg::Navigate(1));
        let first_generation = app.live_collection_generation;
        let cancelled = app.live_collection_cancel.clone().unwrap();
        let _ = app.update(Msg::Navigate(3));
        let _ = app.update(Msg::Navigate(9));
        assert!(cancelled.load(Ordering::Acquire));
        assert_eq!(app.live_collection_pending, Some(9));
        assert!(app.live_collection_loading);
        finish_fixture_tasks(&mut app, first);
        assert!(!app.live_collection_loading);
        assert!(app
            .live_catalog
            .as_ref()
            .unwrap()
            .paths
            .contains(&PathBuf::from("docs/README.md")));
        let _ = app.update(Msg::LiveCollectionDone(
            first_generation,
            Ok(plant::Catalog {
                paths: vec!["stale.md".into()],
                incomplete: false,
            }),
        ));
        assert!(!app
            .live_catalog
            .as_ref()
            .unwrap()
            .paths
            .contains(&PathBuf::from("stale.md")));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn simulated_terminal_identifier_selects_the_source_console_context() {
        let mut app = App::default();
        let first = app.selected;
        let other = *app
            .panes
            .iter()
            .find(|(_, console)| console.project == 1)
            .unwrap()
            .0;
        app.apply(Msg::FocusSelected);
        app.apply(Msg::FixtureInput(first, "do not submit".into()));
        app.apply(Msg::Select(other));
        app.apply(Msg::ReaderFind("stale search".into()));
        app.apply(Msg::Select(first));
        app.apply(Msg::FixtureTerminalIdentifier(other));
        assert_eq!(app.selected, other);
        assert_eq!(app.project(), 1);
        assert_eq!(app.navigation[1], 9);
        assert_eq!(app.selected_document[1], Some(2));
        assert!(app.document);
        assert!(app.sidebar);
        assert!(app.reader_find[1].is_empty());
        assert!(!app.reader_source[1]);
        app.apply(Msg::ReaderSource);
        assert!(app.reader_source[1]);
        assert!(app.terminal_focus.is_none());
        assert_eq!(app.panes.get(first).unwrap().fixture_input, "do not submit");
    }

    #[test]
    fn switching_panes_preserves_project_navigation_and_split_identity() {
        let mut app = App::default();
        let first = app.selected;
        app.apply(Msg::Navigate(1));
        app.apply(Msg::ReaderSection("Acceptance"));
        app.apply(Msg::ReaderFind("criterion".into()));
        let other = app
            .panes
            .iter()
            .find(|(_, c)| c.project == 1)
            .map(|(p, _)| *p)
            .unwrap();
        app.apply(Msg::Select(other));
        assert_eq!(app.project(), 1);
        app.apply(Msg::Navigate(2));
        app.apply(Msg::Split(Axis::Vertical));
        assert_eq!(app.project(), 1);
        app.apply(Msg::Select(first));
        assert_eq!(app.project(), 0);
        assert_eq!(app.navigation[0], 1);
        assert_eq!(app.navigation[1], 2);
        assert_eq!(app.reader_section[0], "Acceptance");
        assert_eq!(app.reader_find[0], "criterion");
        assert_eq!(app.reader_section[1], "Summary");
        assert!(app.reader_find[1].is_empty());
    }

    #[test]
    fn fixture_find_resets_and_dialog_blocks_navigation() {
        let mut app = App::default();
        app.apply(Msg::Navigate(1));
        app.apply(Msg::ReaderFind("console".into()));
        app.apply(Msg::FixtureFindNext);
        assert!(app.fixture_find_open[0]);
        assert_eq!(app.fixture_find_index[0], 0);
        app.apply(Msg::FixtureFindNext);
        assert_eq!(app.fixture_find_index[0], 1);
        app.apply(Msg::Register);
        app.apply(Msg::FixtureFindNext);
        assert_eq!(app.fixture_find_index[0], 1);
        app.apply(Msg::Dismiss);
        app.apply(Msg::ReaderFind("different".into()));
        assert_eq!(app.fixture_find_index[0], 0);
        assert!(!app.fixture_find_open[0]);
    }

    #[test]
    fn fixture_explorer_opens_document_outside_graph() {
        let mut app = App::default();
        app.apply(Msg::Navigate(9));
        app.apply(Msg::OpenFixtureDocument(5));
        assert_eq!(app.selected_document[0], Some(5));
        assert_eq!(FIXTURE_DOCUMENTS[5].1, "docs/README.md");
        app.apply(Msg::DocumentList);
        assert_eq!(app.selected_document[0], None);
    }

    #[test]
    fn fixture_input_targets_only_the_explicitly_focused_pane() {
        let mut app = App::default();
        let first = app.selected;
        let other = *app.panes.iter().find(|(_, c)| c.project == 1).unwrap().0;
        app.apply(Msg::Select(first));
        app.apply(Msg::FixtureInput(first, "draft A".into()));
        app.apply(Msg::Select(other));
        app.apply(Msg::FixtureInput(first, "misrouted".into()));
        app.apply(Msg::FixtureInput(other, "draft B".into()));
        assert_eq!(app.panes.get(first).unwrap().fixture_input, "draft A");
        assert_eq!(app.panes.get(other).unwrap().fixture_input, "draft B");
        app.apply(Msg::Navigate(1));
        app.apply(Msg::FixtureInput(other, "unexpected".into()));
        assert_eq!(app.panes.get(other).unwrap().fixture_input, "draft B");
        assert_eq!(app.selected, other);
        assert!(app.terminal_focus.is_none());
        app.apply(Msg::FocusSelected);
        app.apply(Msg::FixtureInputSubmit(other));
        assert!(app.notice.contains("nothing was executed"));
    }

    #[test]
    fn simulated_launch_and_failure_keep_explicit_project_identity() {
        let mut app = App::default();
        let original = app.selected;
        let original_count = app.panes.len();
        app.apply(Msg::LaunchDialog);
        app.apply(Msg::LaunchProject(1));
        app.apply(Msg::LaunchProgram("OpenCode"));
        app.apply(Msg::LaunchFixture(true));
        let failed = app.selected;
        let console = app.panes.get(failed).unwrap();
        assert_eq!(console.project, 1);
        assert_eq!(console.title, "OpenCode");
        assert!(console.state == FixtureSession::LaunchFailed);
        assert_eq!(app.panes.len(), original_count + 1);
        app.apply(Msg::Close(failed));
        assert!(app.panes.get(failed).is_some());
        app.apply(Msg::ConfirmClose);
        assert_eq!(app.panes.len(), original_count);
        assert_eq!(app.panes.get(original).unwrap().project, 0);
    }

    #[test]
    fn retry_keeps_the_same_pane_and_project_without_affecting_others() {
        let mut app = App::default();
        let pane = app.selected;
        let count = app.panes.len();
        let project = app.project();
        app.apply(Msg::SimulateExit(pane));
        app.apply(Msg::Retry(pane));
        app.apply(Msg::LaunchProject((project + 1) % PROJECTS.len()));
        assert_eq!(app.launch_project, project);
        app.apply(Msg::LaunchFixture(true));
        assert_eq!(app.panes.len(), count);
        assert_eq!(app.panes.get(pane).unwrap().project, project);
        assert!(app.panes.get(pane).unwrap().state == FixtureSession::LaunchFailed);
        app.apply(Msg::Retry(pane));
        app.apply(Msg::LaunchFixture(false));
        assert!(app.panes.get(pane).unwrap().state == FixtureSession::Running);
        assert_eq!(app.panes.len(), count);
    }

    #[test]
    fn dialogs_block_console_actions_and_escape_dismisses() {
        use keyboard::key::{Key, Named};
        let mut app = App::default();
        let selected = app.selected;
        let count = app.panes.len();
        let other = app
            .panes
            .iter()
            .find(|(_, c)| c.project == 1)
            .map(|(p, _)| *p)
            .unwrap();
        app.apply(Msg::LaunchDialog);
        app.apply(Msg::Select(other));
        app.apply(Msg::Split(Axis::Vertical));
        assert_eq!(app.selected, selected);
        assert_eq!(app.panes.len(), count);
        let modifiers = keyboard::Modifiers::CTRL | keyboard::Modifiers::SHIFT;
        assert!(shortcut(Key::Character("v".into()), modifiers, true, false).is_none());
        let escape = shortcut(
            Key::Named(Named::Escape),
            keyboard::Modifiers::empty(),
            true,
            false,
        )
        .unwrap();
        app.apply(escape);
        assert!(!app.launch);
        assert!(matches!(
            shortcut(Key::Character("v".into()), modifiers, false, false),
            Some(Msg::Split(_))
        ));
    }

    #[test]
    fn keyboard_inspector_navigation_keeps_selected_project() {
        use keyboard::key::{Key, Named};
        let mut app = App::default();
        let selected = app.selected;
        let modifiers = keyboard::Modifiers::CTRL | keyboard::Modifiers::SHIFT;
        app.apply(shortcut(Key::Character("i".into()), modifiers, false, false).unwrap());
        app.apply(
            shortcut(
                Key::Named(Named::ArrowDown),
                keyboard::Modifiers::empty(),
                false,
                true,
            )
            .unwrap(),
        );
        app.apply(
            shortcut(
                Key::Named(Named::Enter),
                keyboard::Modifiers::empty(),
                false,
                true,
            )
            .unwrap(),
        );
        assert_eq!(app.selected, selected);
        assert_eq!(app.navigation[app.project()], 1);
        assert!(app.document);
        assert!(!app.nav_keyboard);
    }

    #[test]
    fn compact_inspector_switches_surfaces_without_changing_sidebar_preference() {
        let mut app = App::default();
        app.apply(Msg::Sidebar);
        app.apply(Msg::OpenSelectedFixtureIdentifier);
        assert_eq!(app.inspector_visibility(700.0), (true, false, true));

        app.apply(Msg::CompactSidebar);
        assert_eq!(app.inspector_visibility(700.0), (true, true, false));
        assert_eq!(app.inspector_visibility(1920.0), (false, false, true));
        app.apply(Msg::CompactSidebar);
        assert_eq!(app.inspector_visibility(700.0), (true, false, true));
        assert_eq!(app.selected_document[app.project()], Some(2));

        app.apply(Msg::ToggleKeyboardNav);
        assert_eq!(app.inspector_visibility(700.0), (true, true, false));
        app.apply(Msg::MoveKeyboardNav(1));
        app.apply(Msg::ActivateKeyboardNav);
        assert_eq!(app.inspector_visibility(700.0), (true, false, true));
        assert_eq!(app.navigation[app.project()], 0);
        assert!(!app.sidebar);

        app.apply(Msg::Sidebar);
        app.apply(Msg::CompactSidebar);
        app.apply(Msg::Navigate(1));
        assert_eq!(app.inspector_visibility(700.0), (true, false, true));
        assert_eq!(app.inspector_visibility(1920.0), (false, true, true));
    }

    #[test]
    fn interface_scale_is_bounded_and_preserves_workspace_state() {
        let mut app = App::default();
        let selected = app.selected;
        let count = app.panes.len();
        app.apply(Msg::Scale(500));
        assert_eq!(app.ui_scale, 200);
        app.apply(Msg::Scale(-500));
        assert_eq!(app.ui_scale, 100);
        assert_eq!(app.selected, selected);
        assert_eq!(app.panes.len(), count);
    }

    #[test]
    fn document_selection_and_return_are_scoped_to_the_project() {
        let mut app = App::default();
        let first = app.selected;
        app.apply(Msg::Navigate(9));
        app.apply(Msg::OpenFixtureDocument(4));
        let other = *app.panes.iter().find(|(_, c)| c.project == 1).unwrap().0;
        app.apply(Msg::Select(other));
        app.apply(Msg::Navigate(9));
        app.apply(Msg::OpenFixtureDocument(1));
        app.apply(Msg::Select(first));
        assert_eq!(app.selected_document[app.project()], Some(4));
        app.apply(Msg::DocumentList);
        assert_eq!(app.selected_document[0], None);
        assert_eq!(app.selected_document[1], Some(1));
    }

    #[test]
    fn fixture_reader_switches_source_and_follows_local_reference() {
        let mut app = App::default();
        let selected = app.selected;
        app.selected_document[1] = Some(1);
        app.apply(Msg::Navigate(9));
        app.apply(Msg::OpenFixtureDocument(0));
        app.apply(Msg::ReaderSection("Acceptance"));
        assert_eq!(app.reader_section[0], "Acceptance");
        app.apply(Msg::ReaderSource);
        assert!(app.reader_source[0]);
        app.apply(Msg::FollowFixtureDocumentLink);
        assert_eq!(app.selected_document[0], Some(0));
        app.apply(Msg::ReaderSource);
        app.apply(Msg::ReaderSection("Summary"));
        app.apply(Msg::ReaderFind("console".into()));
        app.apply(Msg::FixtureFindNext);
        app.apply(Msg::Search);
        app.apply(Msg::FollowFixtureDocumentLink);
        assert_eq!(app.selected_document[0], Some(0));
        app.apply(Msg::Dismiss);
        app.apply(Msg::FollowFixtureDocumentLink);
        assert_eq!(app.selected_document[0], Some(2));
        assert_eq!(app.selected_document[1], Some(1));
        assert_eq!(app.selected, selected);
        assert!(!app.reader_source[0]);
        assert_eq!(app.reader_section[0], "Summary");
        assert!(app.reader_find[0].is_empty());
        assert!(!app.fixture_find_open[0]);
        assert_eq!(app.fixture_find_index[0], 0);
        app.apply(Msg::FixtureExternalLink);
        assert!(app.notice.contains("not performed"));
    }

    #[test]
    fn fixture_search_opens_a_matching_record_in_the_selected_project() {
        let mut app = App::default();
        let backend = *app.panes.iter().find(|(_, c)| c.project == 1).unwrap().0;
        app.apply(Msg::Select(backend));
        app.apply(Msg::Search);
        app.apply(Msg::Query("adr-001".into()));
        assert_eq!(fixture_search(&app.query), vec![0, 2]);
        app.apply(Msg::OpenSearchResult(2));
        assert_eq!(app.project(), 1);
        assert_eq!(app.navigation[1], 9);
        assert_eq!(app.selected_document[1], Some(2));
        assert_eq!(app.reader_find[1], "adr-001");
        assert!(!app.search);
        assert!(fixture_search("no such fixture").is_empty());
    }

    #[test]
    fn launch_dialog_keyboard_choices_create_selected_fixture() {
        use keyboard::key::{Key, Named};
        let mut app = App::default();
        app.apply(Msg::LaunchDialog);
        for key in [Named::ArrowRight, Named::ArrowDown, Named::Enter] {
            app.apply(launch_shortcut(Key::Named(key), keyboard::Modifiers::empty()).unwrap());
        }
        let console = app.panes.get(app.selected).unwrap();
        assert_eq!(console.project, 1);
        assert_eq!(console.title, "Claude Code");
        assert!(!app.launch);
    }

    #[test]
    fn escape_dismisses_dialog_even_if_input_captured_it() {
        use keyboard::key::{Key, Named, NativeCode, Physical};
        let event = iced::Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Escape),
            modified_key: Key::Named(Named::Escape),
            physical_key: Physical::Unidentified(NativeCode::Unidentified),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
        });
        assert!(matches!(
            dialog_escape(
                event,
                iced::event::Status::Captured,
                iced::window::Id::unique()
            ),
            Some(Msg::Dismiss)
        ));
    }

    #[test]
    fn empty_workspace_launches_one_selected_fixture_console() {
        let mut app = App::default();
        app.apply(Msg::PreviewEmpty);
        app.apply(Msg::Split(Axis::Vertical));
        assert!(app.empty);
        app.apply(Msg::LaunchDialog);
        app.apply(Msg::LaunchProject(2));
        app.apply(Msg::LaunchFixture(false));
        assert!(!app.empty);
        assert_eq!(app.panes.len(), 1);
        assert_eq!(app.project(), 2);
        let last = app.selected;
        app.apply(Msg::Close(last));
        app.apply(Msg::Dismiss);
        assert!(!app.empty);
        assert!(app.panes.get(last).is_some());
        app.apply(Msg::Close(last));
        app.apply(Msg::ConfirmClose);
        assert!(app.empty);
    }

    #[test]
    fn zoom_and_resize_preserve_panes_and_project_associations() {
        let mut app = App::default();
        let identities: Vec<_> = app.panes.iter().map(|(p, c)| (*p, c.project)).collect();
        let split = *app.panes.layout().splits().next().unwrap();
        app.apply(Msg::Resize(pane_grid::ResizeEvent { split, ratio: 0.65 }));
        app.apply(Msg::Zoom(app.selected));
        assert_eq!(app.panes.maximized(), Some(app.selected));
        app.apply(Msg::Restore);
        assert!(app.panes.maximized().is_none());
        for (pane, project) in identities {
            assert_eq!(app.panes.get(pane).unwrap().project, project);
        }
        if let pane_grid::Node::Split { ratio, .. } = app.panes.layout() {
            assert!((*ratio - 0.65).abs() < 0.001);
        } else {
            panic!("expected split");
        }
    }

    #[test]
    fn pane_rearrangement_preserves_selection_and_project_identity() {
        let mut app = App::default();
        let origin = app.selected;
        let destination = *app.panes.iter().find(|(_, c)| c.project == 1).unwrap().0;
        app.apply(Msg::Drag(pane_grid::DragEvent::Dropped {
            pane: origin,
            target: pane_grid::Target::Pane(destination, pane_grid::Region::Center),
        }));
        assert_eq!(app.selected, origin);
        assert_eq!(app.panes.get(origin).unwrap().project, 0);
        assert_eq!(app.panes.get(destination).unwrap().project, 1);
        assert_eq!(app.panes.len(), 4);
    }
}

#[cfg(test)]
mod render_fixture {
    use super::*;
    use iced::{mouse, Pixels, Rectangle, Size};
    use iced_runtime::user_interface::{Cache, UserInterface};

    #[test]
    fn render_interface_for_review() {
        let Some(dir) = std::env::var_os("CYPRESS_FIXTURE_RENDER_DIR") else {
            return;
        };
        let standard_cases = [
            ("workspace", 1440, 900, 0),
            ("specification", 1440, 900, 1),
            ("compact", 900, 650, 1),
            ("launch", 1440, 900, 2),
            ("registration", 1440, 900, 3),
            ("light", 1440, 900, 4),
            ("light-launch", 1440, 900, 21),
            ("light-registration", 1440, 900, 22),
            ("narrow", 700, 600, 1),
            ("compact-launch", 900, 650, 2),
            ("empty", 900, 650, 5),
            ("keyboard", 1440, 900, 6),
            ("development", 1440, 900, 7),
            ("graph", 1440, 900, 8),
            ("full-hd", 1920, 1080, 7),
            ("qhd", 2560, 1440, 1),
            ("uhd", 3840, 2160, 1),
            ("ultrawide", 3440, 1440, 1),
            ("macbook-m2-native", 2560, 1600, 1),
            ("document-list", 1920, 1080, 11),
            ("document-legacy", 1920, 1080, 12),
            ("document-rendered-fixture", 1920, 1080, 18),
            ("document-source-fixture", 1920, 1080, 19),
            ("document-link-compact", 700, 600, 18),
            ("document-link-destination-compact", 700, 600, 35),
            ("console-identifier-rendered", 1920, 1080, 31),
            ("console-identifier-source-compact", 700, 600, 32),
            ("console-identifier-inspector-compact", 700, 600, 33),
            ("console-identifier-keyboard-compact", 700, 600, 34),
            ("focused-console-fixture", 1920, 1080, 20),
            ("close-console", 1920, 1080, 13),
            ("console-failure", 1920, 1080, 14),
            ("console-retry", 1920, 1080, 15),
            ("search-results", 1920, 1080, 16),
            ("search-empty", 1920, 1080, 17),
            ("identifier-results", 1920, 1080, 23),
            ("identifier-empty", 1920, 1080, 24),
            ("identifier-searching", 1920, 1080, 25),
            ("document-find-fixture", 1920, 1080, 26),
            ("document-find-empty-fixture", 1920, 1080, 27),
            ("document-find-live-fixture", 1920, 1080, 28),
            ("collection-loading-fixture", 1920, 1080, 29),
            ("collection-failed-fixture", 1920, 1080, 30),
            ("authored-tables-control", 1440, 900, 36),
            ("authored-tables-loading", 1440, 900, 37),
            ("authored-tables-page-1", 1440, 900, 38),
            ("authored-tables-page-2-compact", 700, 600, 39),
            ("authored-tables-empty", 1440, 900, 40),
            ("authored-tables-error", 1440, 900, 41),
            ("authored-tables-incomplete", 1440, 900, 42),
        ];
        let display_cases = [
            ("full-hd-150", 1920, 1080, 1, 1.0, 50),
            ("ultrawide-150", 3440, 1440, 1, 1.0, 50),
            ("macbook-m2-retina-2x", 2560, 1600, 1, 2.0, 0),
            ("console-identifier-full-hd-150", 1920, 1080, 31, 1.0, 50),
            ("console-identifier-ultrawide", 3440, 1440, 31, 1.0, 0),
            ("console-identifier-ultrawide-150", 3440, 1440, 31, 1.0, 50),
            ("console-identifier-retina-2x", 2560, 1600, 31, 2.0, 0),
            ("console-identifier-retina-2x-125", 2560, 1600, 31, 2.0, 25),
            ("console-identifier-uhd", 3840, 2160, 31, 1.0, 0),
        ];
        for (name, width, height, mode, backing_scale, zoom_delta) in standard_cases
            .into_iter()
            .map(|(name, width, height, mode)| (name, width, height, mode, 1.0, 0))
            .chain(display_cases)
        {
            if let Ok(only) = std::env::var("CYPRESS_FIXTURE_RENDER_ONLY") {
                if !only.split(',').any(|selected| selected == name) {
                    continue;
                }
            }
            if ((23..=25).contains(&mode) || (28..=30).contains(&mode))
                && std::env::var_os("CYPRESS_FIXTURE_PLANT_DIR").is_none()
            {
                continue;
            }
            let mut app = App::default();
            if zoom_delta != 0 {
                app.apply(Msg::Scale(zoom_delta));
            }
            let mut navigation_task = None;
            match mode {
                1 => {
                    app.apply(Msg::Navigate(1));
                    if width < 1050 {
                        app.sidebar = false;
                    }
                }
                2 => app.apply(Msg::LaunchDialog),
                3 => {
                    app.apply(Msg::Register);
                    app.apply(Msg::RegistrationExample("Directory not found."));
                }
                4 => {
                    app.apply(Msg::Theme);
                    app.apply(Msg::Navigate(1));
                }
                5 => app.apply(Msg::PreviewEmpty),
                6 => {
                    app.apply(Msg::ToggleKeyboardNav);
                    app.apply(Msg::MoveKeyboardNav(1));
                }
                7 => app.apply(Msg::Navigate(2)),
                8 => {
                    app.apply(Msg::Navigate(6));
                    app.apply(Msg::ReaderSection("Relationships"));
                }
                11 => app.apply(Msg::Navigate(9)),
                12 => {
                    app.apply(Msg::Navigate(9));
                    app.apply(Msg::OpenFixtureDocument(4));
                }
                13 => {
                    let selected = app.selected;
                    app.apply(Msg::Close(selected));
                }
                14 => {
                    app.apply(Msg::LaunchDialog);
                    app.apply(Msg::LaunchFixture(true));
                }
                15 => {
                    app.apply(Msg::LaunchDialog);
                    app.apply(Msg::LaunchFixture(true));
                    let pane = app.selected;
                    app.apply(Msg::Retry(pane));
                }
                16 => {
                    app.apply(Msg::Search);
                    app.apply(Msg::Query("workspace".into()));
                }
                17 => {
                    app.apply(Msg::Search);
                    app.apply(Msg::Query("unknown record".into()));
                }
                18 | 35 => {
                    app.apply(Msg::Navigate(9));
                    app.apply(Msg::OpenFixtureDocument(0));
                    if mode == 35 {
                        navigation_task = Some(app.update(Msg::FollowFixtureDocumentLink));
                    }
                }
                19 => {
                    app.apply(Msg::Navigate(9));
                    app.apply(Msg::OpenFixtureDocument(0));
                    app.apply(Msg::ReaderSource);
                }
                31..=34 => {
                    app.apply(Msg::OpenSelectedFixtureIdentifier);
                    match mode {
                        32 => app.apply(Msg::ReaderSource),
                        33 => app.apply(Msg::CompactSidebar),
                        34 => navigation_task = Some(app.update(Msg::ToggleKeyboardNav)),
                        _ => {}
                    }
                }
                26..=27 => {
                    app.apply(Msg::Navigate(9));
                    app.apply(Msg::OpenFixtureDocument(0));
                    app.apply(Msg::ReaderFind(
                        if mode == 26 {
                            "console"
                        } else {
                            "no-such-text"
                        }
                        .into(),
                    ));
                    if mode == 26 {
                        app.apply(Msg::FixtureFindNext);
                    }
                }
                28 => {
                    use iced_futures::futures::StreamExt;
                    let root = std::env::var_os("CYPRESS_FIXTURE_PLANT_DIR").unwrap();
                    app.live_plant = Some(plant::Plant::open(std::path::Path::new(&root)).unwrap());
                    let task = app.update(Msg::Navigate(1));
                    finish_fixture_tasks(&mut app, task);
                    app.apply(Msg::OpenLiveDocument(0));
                    let _ = app.update(Msg::LiveFindText("sample".into()));
                    let task = app.update(Msg::LiveFindStart);
                    let mut stream = iced_runtime::task::into_stream(task).unwrap();
                    let iced_runtime::Action::Output(message) =
                        iced_futures::futures::executor::block_on(stream.next()).unwrap()
                    else {
                        panic!("expected result");
                    };
                    app.apply(message);
                    let task = app.update(Msg::LiveFindNext);
                    finish_fixture_tasks(&mut app, task);
                }
                29..=30 => {
                    let root = std::env::var_os("CYPRESS_FIXTURE_PLANT_DIR").unwrap();
                    app.live_plant = Some(plant::Plant::open(std::path::Path::new(&root)).unwrap());
                    app.navigation[0] = 9;
                    app.document = true;
                    app.live_collection_loading = mode == 29;
                    if mode == 30 {
                        app.live_error = Some("Fixture: collection could not be read.".into());
                    }
                }
                23..=25 => {
                    let root = std::env::var_os("CYPRESS_FIXTURE_PLANT_DIR")
                        .expect("synthetic fixture plant required");
                    app.live_plant = Some(plant::Plant::open(std::path::Path::new(&root)).unwrap());
                    let task = app.update(Msg::Navigate(1));
                    finish_fixture_tasks(&mut app, task);
                    app.live_identifier = "ADR-0034".into();
                    if mode == 25 {
                        app.live_identifier_searching = true;
                    } else {
                        let hits = if mode == 23 {
                            vec![
                                identifier::Hit {
                                    path: "docs/graph/decisions/adr-0034-example.md".into(),
                                    line: 12,
                                    offset: 100,
                                    heading: true,
                                    version: plant::FileVersion {
                                        size: 1000,
                                        modified: None,
                                        change_time: None,
                                        device: 0,
                                        inode: 0,
                                    },
                                },
                                identifier::Hit {
                                    path: "docs/graph/specs/SPEC-0001-example.md".into(),
                                    line: 73,
                                    offset: 500,
                                    heading: false,
                                    version: plant::FileVersion {
                                        size: 1000,
                                        modified: None,
                                        change_time: None,
                                        device: 0,
                                        inode: 0,
                                    },
                                },
                            ]
                        } else {
                            Vec::new()
                        };
                        app.live_identifier_results = Some(identifier::Results {
                            hits,
                            incomplete: mode == 23,
                        });
                    }
                }
                36..=42 => {
                    app.apply(Msg::Navigate(9));
                    app.apply(Msg::OpenFixtureDocument(if mode == 40 { 2 } else { 1 }));
                    if mode != 36 {
                        let task = app.update(Msg::TableToggle);
                        match mode {
                            37 => drop(task),
                            41 => app.apply(Msg::TableDone(
                                app.table_generation,
                                Err("Document changed. Reopen it from the collection.".into()),
                            )),
                            42 => {
                                let mut snapshot = TableSnapshot::extract(
                                    FIXTURE_DOCUMENTS[1].2.into(),
                                    &std::sync::atomic::AtomicBool::new(false),
                                )
                                .unwrap();
                                snapshot.tables.incomplete = true;
                                app.apply(Msg::TableDone(
                                    app.table_generation,
                                    Ok(Arc::new(snapshot)),
                                ));
                            }
                            _ => finish_fixture_tasks(&mut app, task),
                        }
                        if mode == 39 {
                            app.apply(Msg::TablePage(1));
                        }
                    }
                }
                21 => {
                    app.apply(Msg::Theme);
                    app.apply(Msg::LaunchDialog);
                }
                22 => {
                    app.apply(Msg::Theme);
                    app.apply(Msg::Register);
                }
                20 => {
                    let pane = app.selected;
                    app.apply(Msg::Select(pane));
                    app.apply(Msg::FixtureInput(
                        pane,
                        "fixture text, never executed".into(),
                    ));
                }
                _ => {}
            }
            // Model a display backing scale independently from the app's zoom.
            let scale = backing_scale * f64::from(app.ui_scale) / 100.0;
            let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
            let mut ui = UserInterface::build(
                app.view(),
                Size::new(width as f32 / scale as f32, height as f32 / scale as f32),
                Cache::default(),
                &mut renderer,
            );
            if let Some(task) = navigation_task {
                use iced::futures::{executor::block_on, StreamExt};
                let mut actions = iced_runtime::task::into_stream(task).unwrap();
                while let Some(action) = block_on(actions.next()) {
                    if let iced_runtime::Action::Widget(mut operation) = action {
                        ui.operate(&renderer, operation.as_mut());
                    }
                }
            }
            ui.draw(
                &mut renderer,
                &workspace_theme(app.light),
                &iced::advanced::renderer::Style {
                    text_color: if app.light {
                        Color::BLACK
                    } else {
                        Color::WHITE
                    },
                },
                mouse::Cursor::Unavailable,
            );
            let mut pixmap = tiny_skia::Pixmap::new(width, height).unwrap();
            let mut mask = tiny_skia::Mask::new(width, height).unwrap();
            let viewport =
                iced_graphics::Viewport::with_physical_size(Size::new(width, height), scale);
            renderer.draw(
                &mut pixmap.as_mut(),
                &mut mask,
                &viewport,
                &[Rectangle::new(
                    iced::Point::ORIGIN,
                    Size::new(width as f32 / scale as f32, height as f32 / scale as f32),
                )],
                workspace_theme(app.light).palette().background,
                &[] as &[&str],
            );
            pixmap
                .save_png(std::path::Path::new(&dir).join(format!("{name}.png")))
                .unwrap();
        }
    }

    #[test]
    fn clicking_simulated_identifier_targets_its_pane() {
        use iced::{Event, Point};
        let app = App::default();
        let target = *app
            .panes
            .iter()
            .find(|(_, console)| console.project == 1)
            .unwrap()
            .0;
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(1440.0, 900.0),
            Cache::default(),
            &mut renderer,
        );
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        ui.update(
            &[
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            mouse::Cursor::Available(Point::new(980.0, 303.0)),
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(
            messages.iter().any(
                |message| matches!(message, Msg::FixtureTerminalIdentifier(pane) if *pane == target)
            ),
            "fixture link did not target its console: {messages:?}"
        );
    }

    #[test]
    fn scrolling_a_short_pane_reveals_its_fixture_identifier() {
        use iced::{Event, Point};

        let mut app = App::default();
        let target = *app
            .panes
            .iter()
            .find(|(_, console)| console.project == 1)
            .unwrap()
            .0;
        app.apply(Msg::OpenSelectedFixtureIdentifier);
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(1024.0, 640.0),
            Cache::default(),
            &mut renderer,
        );
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        let cursor = mouse::Cursor::Available(Point::new(488.0, 296.0));
        ui.update(
            &[
                Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -120.0 },
                }),
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            cursor,
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(
            messages.iter().any(
                |message| matches!(message, Msg::FixtureTerminalIdentifier(pane) if *pane == target)
            ),
            "scrolling the short pane did not reveal its fixture link: {messages:?}"
        );
    }

    #[test]
    fn specification_navigation_responds_to_pointer_events() {
        use iced::{Event, Point};
        let app = App::default();
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(1440.0, 900.0),
            Cache::default(),
            &mut renderer,
        );
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        let cursor = mouse::Cursor::Available(Point::new(80.0, 272.0));
        ui.update(
            &[
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            cursor,
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(
            messages
                .iter()
                .any(|message| matches!(message, Msg::Navigate(1))),
            "specification control did not respond: {messages:?}"
        );
    }

    #[test]
    fn pointer_selection_emits_the_clicked_project_pane() {
        use iced::{Event, Point};
        let app = App::default();
        let expected = *app.panes.iter().find(|(_, c)| c.project == 1).unwrap().0;
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(1440.0, 900.0),
            Cache::default(),
            &mut renderer,
        );
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        ui.update(
            &[
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            mouse::Cursor::Available(Point::new(1000.0, 180.0)),
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(
            messages
                .iter()
                .any(|message| matches!(message, Msg::Select(pane) if *pane == expected)),
            "wrong pane selection: {messages:?}"
        );
    }

    #[test]
    fn pointer_drag_on_boundary_emits_resize() {
        use iced::{Event, Point};
        let app = App::default();
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(1440.0, 900.0),
            Cache::default(),
            &mut renderer,
        );
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        let start = Point::new(834.0, 250.0);
        ui.update(
            &[Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left,
            ))],
            mouse::Cursor::Available(start),
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        let end = Point::new(900.0, 250.0);
        ui.update(
            &[Event::Mouse(mouse::Event::CursorMoved { position: end })],
            mouse::Cursor::Available(end),
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        ui.update(
            &[Event::Mouse(mouse::Event::ButtonReleased(
                mouse::Button::Left,
            ))],
            mouse::Cursor::Available(end),
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(
            messages
                .iter()
                .any(|message| matches!(message, Msg::Resize(_))),
            "resize handle did not emit resize: {messages:?}"
        );
    }

    #[test]
    fn dragging_a_pane_header_emits_a_drop_on_another_pane() {
        use iced::{Event, Point};
        let app = App::default();
        let origin = app.selected;
        let destination = *app.panes.iter().find(|(_, c)| c.project == 1).unwrap().0;
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(1440.0, 900.0),
            Cache::default(),
            &mut renderer,
        );
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        let start = Point::new(400.0, 88.0);
        ui.update(
            &[Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left,
            ))],
            mouse::Cursor::Available(start),
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        let end = Point::new(1100.0, 250.0);
        ui.update(
            &[Event::Mouse(mouse::Event::CursorMoved { position: end })],
            mouse::Cursor::Available(end),
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        ui.update(
            &[Event::Mouse(mouse::Event::ButtonReleased(
                mouse::Button::Left,
            ))],
            mouse::Cursor::Available(end),
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(messages.iter().any(|message| matches!(message, Msg::Drag(pane_grid::DragEvent::Dropped { pane, target: pane_grid::Target::Pane(target, _) }) if *pane == origin && *target == destination)), "pane drop not emitted: {messages:?}");
    }

    #[test]
    fn pane_header_zoom_emits_the_pane_to_maximize() {
        use iced::{Event, Point};
        let app = App::default();
        let selected = app.selected;
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(1440.0, 900.0),
            Cache::default(),
            &mut renderer,
        );
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        ui.update(
            &[
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            mouse::Cursor::Available(Point::new(758.0, 88.0)),
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(
            messages
                .iter()
                .any(|message| matches!(message, Msg::Zoom(pane) if *pane == selected)),
            "zoom control did not select the expected pane: {messages:?}"
        );
    }

    #[test]
    fn increment_row_opens_its_fixture_detail() {
        use iced::{Event, Point};
        let mut app = App::default();
        app.apply(Msg::Navigate(2));
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(1440.0, 900.0),
            Cache::default(),
            &mut renderer,
        );
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        ui.update(
            &[
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            mouse::Cursor::Available(Point::new(1080.0, 403.0)),
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(
            messages
                .iter()
                .any(|message| matches!(message, Msg::ReaderSection("Increment 01"))),
            "increment row did not open: {messages:?}"
        );
    }

    #[test]
    fn document_list_row_emits_a_document_selection() {
        use iced::{Event, Point};
        let mut app = App::default();
        app.apply(Msg::Navigate(9));
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(1920.0, 1080.0),
            Cache::default(),
            &mut renderer,
        );
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        ui.update(
            &[
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            mouse::Cursor::Available(Point::new(1430.0, 410.0)),
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(
            messages
                .iter()
                .any(|message| matches!(message, Msg::OpenFixtureDocument(0))),
            "document row did not respond: {messages:?}"
        );
    }

    #[test]
    fn compact_related_document_button_opens_the_fixture_decision() {
        use iced::{Event, Point};
        let mut app = App::default();
        app.apply(Msg::Navigate(9));
        app.apply(Msg::OpenFixtureDocument(0));
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(700.0, 600.0),
            Cache::default(),
            &mut renderer,
        );
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        ui.update(
            &[
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            mouse::Cursor::Available(Point::new(100.0, 224.0)),
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(
            matches!(messages.as_slice(), [Msg::FollowFixtureDocumentLink]),
            "expected one related document action: {messages:?}"
        );
        drop(ui);
        drop(app.update(messages.pop().unwrap()));
        assert_eq!(app.selected_document[0], Some(2));
    }

    #[test]
    fn focused_console_shortcut_follows_the_visible_related_document_link() {
        use iced::{
            keyboard::key::{Key, NativeCode, Physical},
            Event,
        };
        let mut app = App::default();
        let pane = *app
            .panes
            .iter()
            .find(|(_, console)| console.project == 1)
            .unwrap()
            .0;
        app.apply(Msg::Select(pane));
        app.apply(Msg::Navigate(9));
        app.apply(Msg::OpenFixtureDocument(0));
        app.apply(Msg::FocusSelected);
        app.apply(Msg::FixtureInput(pane, "draft".into()));
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(1920.0, 1080.0),
            Cache::default(),
            &mut renderer,
        );
        let mut operation = iced::advanced::widget::operation::focusable::focus(
            iced::advanced::widget::Id::new(format!("fixture-input-{pane:?}")),
        );
        ui.operate(&renderer, &mut operation);
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        ui.update(
            &[Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Character("L".into()),
                modified_key: Key::Character("L".into()),
                physical_key: Physical::Unidentified(NativeCode::Unidentified),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::CTRL | keyboard::Modifiers::SHIFT,
                text: Some("L".into()),
            })],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(
            matches!(messages.as_slice(), [Msg::FollowFixtureDocumentLink]),
            "expected only the document shortcut: {messages:?}"
        );
        drop(ui);
        drop(app.update(messages.pop().unwrap()));
        assert_eq!(app.selected, pane);
        assert_eq!(app.selected_document[1], Some(2));
        assert_eq!(app.selected_document[0], None);
        assert!(app.terminal_focus.is_none());
        assert_eq!(app.panes.get(pane).unwrap().fixture_input, "draft");
    }

    #[test]
    fn focused_registration_field_submits_with_enter() {
        use iced::{
            keyboard::{
                self,
                key::{Key, Named, NativeCode, Physical},
            },
            Event,
        };
        let mut app = App::default();
        app.apply(Msg::Register);
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(1920.0, 1080.0),
            Cache::default(),
            &mut renderer,
        );
        let mut operation = iced::advanced::widget::operation::focusable::focus(
            iced::advanced::widget::Id::new("project-path"),
        );
        ui.operate(&renderer, &mut operation);
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        ui.update(
            &[Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Enter),
                modified_key: Key::Named(Named::Enter),
                physical_key: Physical::Unidentified(NativeCode::Unidentified),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::empty(),
                text: None,
            })],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(
            messages
                .iter()
                .any(|message| matches!(message, Msg::RegisterSubmit)),
            "focused path input did not submit: {messages:?}"
        );
    }

    #[test]
    fn focused_fixture_input_emits_only_its_pane_identity() {
        use iced::{
            keyboard::{
                self,
                key::{Key, NativeCode, Physical},
            },
            Event,
        };
        let mut app = App::default();
        let selected = app.selected;
        app.apply(Msg::Select(selected));
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(1920.0, 1080.0),
            Cache::default(),
            &mut renderer,
        );
        let mut operation = iced::advanced::widget::operation::focusable::focus(
            iced::advanced::widget::Id::new(format!("fixture-input-{selected:?}")),
        );
        ui.operate(&renderer, &mut operation);
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        ui.update(
            &[Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Character("x".into()),
                modified_key: Key::Character("x".into()),
                physical_key: Physical::Unidentified(NativeCode::Unidentified),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::empty(),
                text: Some("x".into()),
            })],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(messages.iter().any(|message| matches!(message, Msg::FixtureInput(pane, value) if *pane == selected && value == "x")), "focused fixture input did not route its identity: {messages:?}");
    }

    #[test]
    fn focused_search_enter_opens_the_first_matching_fixture() {
        use iced::{
            keyboard::{
                self,
                key::{Key, Named, NativeCode, Physical},
            },
            Event,
        };
        let mut app = App::default();
        app.apply(Msg::Search);
        app.apply(Msg::Query("adr-001".into()));
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(1920.0, 1080.0),
            Cache::default(),
            &mut renderer,
        );
        let mut operation = iced::advanced::widget::operation::focusable::focus(
            iced::advanced::widget::Id::new("global-search"),
        );
        ui.operate(&renderer, &mut operation);
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        ui.update(
            &[Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Enter),
                modified_key: Key::Named(Named::Enter),
                physical_key: Physical::Unidentified(NativeCode::Unidentified),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::empty(),
                text: None,
            })],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(
            messages
                .iter()
                .any(|message| matches!(message, Msg::OpenSearchResult(0))),
            "search input did not open expected result: {messages:?}"
        );
    }

    #[test]
    fn focused_fixture_input_opens_its_reference_without_receiving_the_shortcut() {
        use iced::{
            keyboard::{
                self,
                key::{Key, NativeCode, Physical},
            },
            Event,
        };
        let mut app = App::default();
        let selected = app.selected;
        app.apply(Msg::Select(selected));
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(1920.0, 1080.0),
            Cache::default(),
            &mut renderer,
        );
        let mut operation = iced::advanced::widget::operation::focusable::focus(
            iced::advanced::widget::Id::new(format!("fixture-input-{selected:?}")),
        );
        ui.operate(&renderer, &mut operation);
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        ui.update(
            &[Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Character("O".into()),
                modified_key: Key::Character("O".into()),
                physical_key: Physical::Unidentified(NativeCode::Unidentified),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::CTRL | keyboard::Modifiers::SHIFT,
                text: Some("O".into()),
            })],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(
            messages
                .iter()
                .any(|message| matches!(message, Msg::OpenSelectedFixtureIdentifier)),
            "shortcut was not delivered: {messages:?}"
        );
        assert!(
            !messages
                .iter()
                .any(|message| matches!(message, Msg::FixtureInput(_, _))),
            "shortcut reached fixture input: {messages:?}"
        );
        drop(ui);
        for message in messages {
            app.apply(message);
        }
        assert_eq!(app.selected, selected);
        assert_eq!(app.selected_document[app.project()], Some(2));
        assert!(app.document);
        assert!(app.terminal_focus.is_none());
        assert!(app.panes.get(selected).unwrap().fixture_input.is_empty());
    }

    #[test]
    fn focused_reader_find_routes_compact_inspector_shortcuts() {
        use iced::{
            keyboard::{
                self,
                key::{Key, NativeCode, Physical},
            },
            Event,
        };
        let mut app = App::default();
        app.apply(Msg::OpenSelectedFixtureIdentifier);
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut ui = UserInterface::build(
            app.view(),
            Size::new(700.0, 600.0),
            Cache::default(),
            &mut renderer,
        );
        let mut operation = iced::advanced::widget::operation::focusable::focus(
            iced::advanced::widget::Id::new("fixture-reader-find"),
        );
        ui.operate(&renderer, &mut operation);
        let mut clipboard = iced::advanced::clipboard::Null;
        let mut messages = Vec::new();
        let key = |value: &'static str, modifiers| {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Character(value.into()),
                modified_key: Key::Character(value.into()),
                physical_key: Physical::Unidentified(NativeCode::Unidentified),
                location: keyboard::Location::Standard,
                modifiers,
                text: Some(value.into()),
            })
        };
        let shortcut_modifiers = keyboard::Modifiers::CTRL | keyboard::Modifiers::SHIFT;
        ui.update(
            &[
                key("a", keyboard::Modifiers::empty()),
                key("T", shortcut_modifiers),
                key("B", shortcut_modifiers),
                key("I", shortcut_modifiers),
            ],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard,
            &mut messages,
        );
        assert!(
            matches!(
                messages.as_slice(),
                [Msg::ReaderFind(value), Msg::TableToggle, Msg::CompactSidebar, Msg::ToggleKeyboardNav]
                    if value == "a"
            ),
            "unexpected reader input or shortcut: {messages:?}"
        );
    }

    #[test]
    fn authored_table_controls_open_page_and_restore_source_with_pointer() {
        use iced::{Event, Point};
        let mut app = App::default();
        app.apply(Msg::Navigate(9));
        app.apply(Msg::OpenFixtureDocument(1));
        let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
        let mut clipboard = iced::advanced::clipboard::Null;
        for (point, expected_page) in [
            (Point::new(1210.0, 237.0), Some(0)),
            (Point::new(1190.0, 238.0), Some(1)),
            (Point::new(1200.0, 95.0), None),
        ] {
            let mut messages = Vec::new();
            let mut ui = UserInterface::build(
                app.view(),
                Size::new(1440.0, 900.0),
                Cache::default(),
                &mut renderer,
            );
            ui.update(
                &[
                    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                    Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                ],
                mouse::Cursor::Available(point),
                &mut renderer,
                &mut clipboard,
                &mut messages,
            );
            drop(ui);
            assert!(
                match expected_page {
                    Some(1) => matches!(messages.as_slice(), [Msg::TablePage(1)]),
                    _ => matches!(messages.as_slice(), [Msg::TableToggle]),
                },
                "unexpected pointer messages: {messages:?}"
            );
            let task = app.update(messages.pop().unwrap());
            finish_fixture_tasks(&mut app, task);
            match expected_page {
                Some(expected) => assert!(
                    matches!(app.table_mode, TableMode::Ready { page, .. } if page == expected)
                ),
                None => {
                    assert!(matches!(app.table_mode, TableMode::Source) && app.reader_source[0])
                }
            }
        }
    }
}

#[cfg(test)]
mod live_plant_tests {
    use super::*;
    use std::{fs, io::Read, path::Path};

    #[test]
    #[ignore = "requires explicitly supplied read-only first-plant plant path"]
    fn quick_default_plan_opens_in_authored_tables_reader() {
        let root = std::env::var_os("CYPRESS_READONLY_PLANT_QUICK")
            .expect("plant path must be explicitly supplied");
        let root = Path::new(&root);
        assert!(root.is_absolute());
        let mut app = App::default();
        app.live_plant = Some(plant::Plant::open(root).unwrap());
        let task = app.update(Msg::Navigate(2));
        finish_fixture_tasks(&mut app, task);
        let plan = Path::new("docs/graph/plans/grill.md");
        let index = app
            .live_catalog
            .as_ref()
            .unwrap()
            .paths
            .iter()
            .position(|relative| relative == plan)
            .expect("default plan in collection");
        let _ = app.update(Msg::OpenLiveDocument(index));
        let task = app.update(Msg::TableToggle);
        finish_fixture_tasks(&mut app, task);
        let TableMode::Ready { snapshot, .. } = &app.table_mode else {
            panic!("expected authored tables in the plant reader");
        };
        assert!(!snapshot.tables.incomplete);
        assert!(snapshot
            .tables
            .tables
            .iter()
            .any(|table| table.rows.len() >= 500));
        let _ = app.update(Msg::TableToggle);
        assert!(matches!(app.table_mode, TableMode::Source));
        assert_eq!(app.live_preview.as_ref().unwrap().path, plan);
    }

    #[test]
    #[ignore = "requires explicitly supplied read-only plant paths"]
    fn actual_plants_open_project_documents_outside_graph() {
        for (key, relative) in [
            ("CYPRESS_READONLY_PLANT_CASA", "docs/README.md"),
            ("CYPRESS_READONLY_PLANT_QUICK", "docs/security-model.md"),
        ] {
            let root = std::env::var_os(key).expect("plant path must be explicitly supplied");
            let mut app = App::default();
            app.live_plant = Some(plant::Plant::open(Path::new(&root)).unwrap());
            let task = app.update(Msg::Navigate(9));
            finish_fixture_tasks(&mut app, task);
            let catalog = app.live_catalog.as_ref().expect("project document catalog");
            let index = catalog
                .paths
                .iter()
                .position(|path| path == Path::new(relative))
                .expect("outside-graph document is listed");
            app.apply(Msg::OpenLiveDocument(index));
            let preview = app.live_preview.as_ref().expect("source opened");
            assert_eq!(preview.path, Path::new(relative));
            let mut bytes = Vec::new();
            fs::File::open(Path::new(&root).join(relative))
                .unwrap()
                .take(8192)
                .read_to_end(&mut bytes)
                .unwrap();
            assert_eq!(preview.text, String::from_utf8_lossy(&bytes));
        }
    }

    #[test]
    #[ignore = "requires explicitly supplied read-only plant paths"]
    fn actual_plants_find_and_open_source_match() {
        use iced_futures::futures::StreamExt;
        for key in [
            "CYPRESS_READONLY_PLANT_CASA",
            "CYPRESS_READONLY_PLANT_QUICK",
        ] {
            let root = std::env::var_os(key).expect("plant path must be explicitly supplied");
            let plant = plant::Plant::open(Path::new(&root)).unwrap();
            let catalog = plant.list(1).unwrap();
            let (path, preview) = catalog
                .paths
                .iter()
                .filter_map(|path| {
                    let preview = plant.read(path).ok()?;
                    (!preview.lossy && preview.total < 4 * 1024 * 1024 && preview.text.len() > 40)
                        .then_some((path.clone(), preview))
                })
                .next()
                .expect("readable specification");
            let query: String = preview.text.chars().take(24).collect();
            let source = fs::read_to_string(Path::new(&root).join(&path)).unwrap();
            let expected = source.find(&query).unwrap() as u64;
            let mut app = App::default();
            app.live_plant = Some(plant);
            app.live_preview = Some(preview);
            let _ = app.update(Msg::LiveFindText(query.clone()));
            let task = app.update(Msg::LiveFindStart);
            let mut stream = iced_runtime::task::into_stream(task).expect("find task");
            let action =
                iced_futures::futures::executor::block_on(stream.next()).expect("find result");
            let iced_runtime::Action::Output(message) = action else {
                panic!("expected find result");
            };
            app.apply(message);
            let results = app.live_find_results.as_ref().expect("source matches");
            assert_eq!(results.offsets.first(), Some(&expected));
            let task = app.update(Msg::LiveFindNext);
            finish_fixture_tasks(&mut app, task);
            let opened = app.live_preview.as_ref().unwrap();
            assert_eq!(opened.path, path);
            assert_eq!(opened.start, expected);
            assert!(opened.text.starts_with(&query));
        }
    }

    #[test]
    #[ignore = "requires explicitly supplied read-only plant paths"]
    fn actual_plant_identifier_lookup_opens_exact_source_location() {
        use std::io::{Seek, SeekFrom};
        for key in [
            "CYPRESS_READONLY_PLANT_CASA",
            "CYPRESS_READONLY_PLANT_QUICK",
        ] {
            let root = std::env::var_os(key).expect("plant path must be explicitly supplied");
            let directory = Path::new(&root).join("docs/graph/decisions");
            let source = fs::read_dir(directory)
                .unwrap()
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .find(|path| {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| {
                            let mut parts = name.split('-');
                            parts
                                .next()
                                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("adr"))
                                && parts.next().is_some_and(|number| {
                                    !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())
                                })
                        })
                })
                .expect("decision record");
            let filename = source.file_name().unwrap().to_string_lossy();
            let mut parts = filename.split('-');
            let query =
                format!("{}-{}", parts.next().unwrap(), parts.next().unwrap()).to_ascii_uppercase();
            let relative = source.strip_prefix(Path::new(&root)).unwrap();
            let plant = plant::Plant::open(Path::new(&root)).unwrap();
            let mut app = App::default();
            app.live_plant = Some(plant);
            app.live_identifier = query;
            let task = app.update(Msg::LiveIdentifierStart);
            assert!(app.live_identifier_searching);
            let mut stream = iced_runtime::task::into_stream(task).expect("identifier task");
            use iced_futures::futures::StreamExt;
            let action = iced_futures::futures::executor::block_on(stream.next())
                .expect("identifier result");
            let iced_runtime::Action::Output(message) = action else {
                panic!("expected identifier result");
            };
            app.apply(message);
            assert!(!app.live_identifier_searching);
            let results = app
                .live_identifier_results
                .as_ref()
                .expect("identifier results");
            let position = results
                .hits
                .iter()
                .position(|hit| hit.path == relative && hit.heading)
                .expect("decision heading found");
            let hit = results.hits[position].clone();
            app.apply(Msg::LiveIdentifierOpen(position));
            let preview = app.live_preview.as_ref().expect("source location opened");
            assert_eq!(preview.path, relative);
            assert_eq!(preview.start, hit.offset);
            let mut file = fs::File::open(&source).unwrap();
            file.seek(SeekFrom::Start(hit.offset)).unwrap();
            let mut bytes = vec![0; (preview.end - preview.start) as usize];
            file.read_exact(&mut bytes).unwrap();
            assert!(
                preview.text == String::from_utf8_lossy(&bytes),
                "source location differs from plant file"
            );
        }
    }

    #[test]
    #[ignore = "requires explicitly supplied read-only plant paths"]
    fn actual_plants_drive_inspector_source_preview() {
        for key in [
            "CYPRESS_READONLY_PLANT_CASA",
            "CYPRESS_READONLY_PLANT_QUICK",
        ] {
            let root = std::env::var_os(key).expect("plant path must be explicitly supplied");
            let mut app = App::default();
            app.live_plant =
                Some(plant::Plant::open(Path::new(&root)).expect("open plant metadata"));
            for section in [1, 2, 3, 6] {
                let task = app.update(Msg::Navigate(section));
                finish_fixture_tasks(&mut app, task);
                let catalog = app.live_catalog.as_ref().expect("collection available");
                assert!(
                    !catalog.paths.is_empty(),
                    "collection {section} has no Markdown records"
                );
                let index = if section == 2 {
                    catalog
                        .paths
                        .iter()
                        .position(|p| p.ends_with("grill.md"))
                        .expect("plan source")
                } else {
                    0
                };
                let path = catalog.paths[index].clone();
                app.apply(Msg::OpenLiveDocument(index));
                let preview = app.live_preview.as_ref().expect("UI loaded source preview");
                assert_eq!(preview.path, path);
                let mut source = Vec::new();
                fs::File::open(Path::new(&root).join(&path))
                    .unwrap()
                    .take(8_192)
                    .read_to_end(&mut source)
                    .unwrap();
                assert!(
                    preview.text == String::from_utf8_lossy(&source),
                    "source preview differs from plant file"
                );
                if section == 2 {
                    use std::io::{Seek, SeekFrom};
                    let mut file = fs::File::open(Path::new(&root).join(&path)).unwrap();
                    loop {
                        let segment = app.live_preview.as_ref().unwrap();
                        file.seek(SeekFrom::Start(segment.start)).unwrap();
                        let mut bytes = vec![0; (segment.end - segment.start) as usize];
                        file.read_exact(&mut bytes).unwrap();
                        assert!(
                            segment.text == String::from_utf8_lossy(&bytes),
                            "source segment differs from plant file"
                        );
                        if segment.end == segment.total {
                            break;
                        }
                        let old_end = segment.end;
                        app.apply(Msg::SourceMove(1));
                        assert_eq!(app.live_preview.as_ref().unwrap().start, old_end);
                    }
                    loop {
                        let segment = app.live_preview.as_ref().unwrap();
                        if segment.start == 0 {
                            break;
                        }
                        let old_start = segment.start;
                        app.apply(Msg::SourceMove(-1));
                        let segment = app.live_preview.as_ref().unwrap();
                        assert_eq!(segment.end, old_start);
                        file.seek(SeekFrom::Start(segment.start)).unwrap();
                        let mut bytes = vec![0; (segment.end - segment.start) as usize];
                        file.read_exact(&mut bytes).unwrap();
                        assert!(
                            segment.text == String::from_utf8_lossy(&bytes),
                            "source segment differs from plant file"
                        );
                    }
                }
                if section == 1 {
                    use iced::{mouse, Pixels, Rectangle, Size};
                    use iced_runtime::user_interface::{Cache, UserInterface};
                    let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
                    let mut ui = UserInterface::build(
                        app.view(),
                        Size::new(1920.0, 1080.0),
                        Cache::default(),
                        &mut renderer,
                    );
                    ui.draw(
                        &mut renderer,
                        &Theme::Dark,
                        &iced::advanced::renderer::Style {
                            text_color: Color::WHITE,
                        },
                        mouse::Cursor::Unavailable,
                    );
                    let mut pixmap = tiny_skia::Pixmap::new(1920, 1080).unwrap();
                    let mut mask = tiny_skia::Mask::new(1920, 1080).unwrap();
                    let viewport =
                        iced_graphics::Viewport::with_physical_size(Size::new(1920, 1080), 1.0);
                    renderer.draw(
                        &mut pixmap.as_mut(),
                        &mut mask,
                        &viewport,
                        &[Rectangle::new(
                            iced::Point::ORIGIN,
                            Size::new(1920.0, 1080.0),
                        )],
                        Color::BLACK,
                        &[] as &[&str],
                    );
                }
                app.apply(Msg::LiveBack);
            }
        }
    }
}

#[cfg(test)]
mod source_navigation_fixture {
    use super::*;
    use iced::{mouse, Pixels, Size};
    use iced_runtime::user_interface::{Cache, UserInterface};
    #[test]
    fn simulated_source_navigation_builds_at_start_middle_and_end() {
        for (start, end, total) in [(0, 4, 12), (4, 8, 12), (8, 12, 12), (0, 0, 0)] {
            let mut renderer = iced::Renderer::new(Font::default(), Pixels(16.0));
            let mut ui = UserInterface::build(
                source_navigation(start, end, total),
                Size::new(700.0, 100.0),
                Cache::default(),
                &mut renderer,
            );
            ui.draw(
                &mut renderer,
                &Theme::Dark,
                &iced::advanced::renderer::Style {
                    text_color: Color::WHITE,
                },
                mouse::Cursor::Unavailable,
            );
            if let Some(dir) = std::env::var_os("CYPRESS_SOURCE_FIXTURE_RENDER_DIR") {
                use iced::Rectangle;
                let mut pixmap = tiny_skia::Pixmap::new(700, 100).unwrap();
                let mut mask = tiny_skia::Mask::new(700, 100).unwrap();
                let viewport =
                    iced_graphics::Viewport::with_physical_size(Size::new(700, 100), 1.0);
                renderer.draw(
                    &mut pixmap.as_mut(),
                    &mut mask,
                    &viewport,
                    &[Rectangle::new(iced::Point::ORIGIN, Size::new(700.0, 100.0))],
                    Color::from_rgb8(25, 28, 30),
                    &[] as &[&str],
                );
                pixmap
                    .save_png(std::path::Path::new(&dir).join(format!("source-{start}.png")))
                    .unwrap();
            }
        }
    }
}
