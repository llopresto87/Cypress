//! Synthetic project navigation in the native layout trial.
#[cfg(feature = "plant-link-check")]
mod authored_plan_rows;
mod catalog;
#[cfg(feature = "plant-link-check")]
mod catalog_worker;
#[cfg(feature = "plant-link-check")]
mod contract_mappings;
mod cycle_readiness;
#[cfg(feature = "plant-link-check")]
mod decision_refs;
mod document_pages;
#[cfg(feature = "plant-link-check")]
mod document_structure;
#[cfg(feature = "plant-link-check")]
mod evidence_records;
#[cfg(feature = "plant-link-check")]
mod knowledge_graph;
pub(super) mod page_keys;
#[cfg(feature = "plant-link-check")]
mod plan_decisions;
#[cfg(feature = "plant-link-check")]
mod plan_handoff;
#[cfg(feature = "plant-link-check")]
mod plan_issues;
#[cfg(feature = "plant-link-check")]
mod record_metadata;
#[cfg(feature = "plant-link-check")]
mod recorded_batch;
mod recorded_usage;
#[cfg(feature = "plant-link-check")]
mod session_handoff;
#[cfg(feature = "plant-link-check")]
mod source_prefix;
#[cfg(all(test, feature = "plant-link-check"))]
mod search_results_tests;
mod sidebar_view;
mod status_head;
#[cfg(feature = "plant-link-check")]
mod spec_contracts;
#[cfg(feature = "plant-link-check")]
mod spec_criteria;
#[cfg(feature = "plant-link-check")]
mod spec_related;
#[cfg(feature = "plant-link-check")]
mod spec_values;
#[cfg(feature = "plant-link-check")]
mod verification_gates;
#[cfg(feature = "plant-link-check")]
mod verification_records;

use super::{reader::Context, ConsoleId, PaneCommand, ProjectId};
use crate::icons::Icon;
use crate::theme;
use page_keys::Stop;
use accesskit::{Action, ActionRequest, Node, NodeId, Rect, Role};
use fltk::{
    app,
    browser::HoldBrowser,
    button::Button,
    enums::{Align, CallbackTrigger, Event as NativeEvent, FrameType, Key},
    frame::Frame,
    group::Flex,
    input::Input,
    menu::Choice,
    prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

const WIDE_AT: i32 = 1100;
const OVERVIEW_DETAILS_HEIGHT: i32 = 84;
const SEARCH_SCOPE_HEIGHT: i32 = 26;
/// Room inside the filter field for the magnifier (left) and the clear mark (right).
pub(super) const FIELD_LEFT: i32 = 26;
pub(super) const FIELD_RIGHT: i32 = 24;
const SEARCH_HINT: &str = "Search the project";
pub(super) const SIDEBAR_WIDTH: i32 = 248;
pub(super) const NODE_BASE: u64 = 1 << 61;
const NAVIGATION_START: u64 = 4;
const RECORD_LIST_NODE: u64 = NAVIGATION_START + NAVIGATION.len() as u64;
const PREVIOUS_PAGE_NODE: u64 = RECORD_LIST_NODE + 1;
const NEXT_PAGE_NODE: u64 = PREVIOUS_PAGE_NODE + 1;
const FIRST_RECORD_NODE: u64 = NEXT_PAGE_NODE + 1;
const SEARCH_QUERY_NODE: u64 = FIRST_RECORD_NODE + catalog::MAX_PAGE_SIZE as u64;
const SEARCH_SUBMIT_NODE: u64 = SEARCH_QUERY_NODE + 1;
const REFRESH_NODE: u64 = SEARCH_SUBMIT_NODE + 1;
const REFRESH_TOOLTIP: &str = "Reload this list from the project folder";
const NODES_PER_PRESENTATION: u64 = REFRESH_NODE + 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Placement {
    Hidden,
    Sidebar,
    WorkArea,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Section {
    #[default]
    Overview,
    Specifications,
    Development,
    DefaultPlan,
    AuthoredPlanRows,
    Decisions,
    Design,
    Verification,
    RecordedEvidence,
    RecordedBatchRows,
    CycleReadiness,
    RecordedUsage,
    Evaluations,
    Sessions,
    Api,
    Data,
    KnowledgeGraph,
    Architecture,
    Runbooks,
    Documents,
    Search,
}

const NAVIGATION: [(&str, Option<Section>); 25] = [
    ("Overview", Some(Section::Overview)),
    ("@bEngineering records", None),
    ("  Specifications", Some(Section::Specifications)),
    ("  Development", Some(Section::Development)),
    ("  Default plan file", Some(Section::DefaultPlan)),
    ("  Authored plan rows", Some(Section::AuthoredPlanRows)),
    ("  Decisions", Some(Section::Decisions)),
    ("@bEvidence and handoff", None),
    ("  Verification", Some(Section::Verification)),
    ("  Recorded evidence", Some(Section::RecordedEvidence)),
    ("  Recorded batch rows", Some(Section::RecordedBatchRows)),
    ("  Cycle readiness", Some(Section::CycleReadiness)),
    ("  Recorded usage", Some(Section::RecordedUsage)),
    ("  Evaluations", Some(Section::Evaluations)),
    ("  Sessions", Some(Section::Sessions)),
    ("@bArchitecture and operations", None),
    ("  Design", Some(Section::Design)),
    ("  Architecture", Some(Section::Architecture)),
    ("  API", Some(Section::Api)),
    ("  Data", Some(Section::Data)),
    ("  Runbooks", Some(Section::Runbooks)),
    ("@bKnowledge and discovery", None),
    ("  Knowledge graph", Some(Section::KnowledgeGraph)),
    ("  All documents", Some(Section::Documents)),
    ("Search project", Some(Section::Search)),
];

impl Section {
    #[cfg(feature = "plant-link-check")]
    fn collection(self) -> Option<crate::plant::Collection> {
        use crate::plant::Collection;
        Some(match self {
            Self::Overview => Collection::Index,
            Self::Specifications => Collection::Specifications,
            Self::Development => Collection::Plans,
            Self::DefaultPlan | Self::AuthoredPlanRows => Collection::DefaultPlan,
            Self::Decisions => Collection::Decisions,
            Self::Design => Collection::Design,
            Self::Verification => Collection::Verification,
            Self::RecordedEvidence => Collection::RecordedEvidence,
            Self::RecordedBatchRows => Collection::RecordedBatchRows,
            Self::CycleReadiness => Collection::CycleReadiness,
            Self::RecordedUsage => Collection::Changelog,
            Self::Evaluations => Collection::Evaluations,
            Self::Sessions => Collection::Sessions,
            Self::Api => Collection::Api,
            Self::Data => Collection::Data,
            Self::KnowledgeGraph => Collection::Nodes,
            Self::Architecture => Collection::Architecture,
            Self::Runbooks => Collection::Runbooks,
            Self::Documents => Collection::Documents,
            Self::Search => return None,
        })
    }

    fn has_fixture_catalog(self) -> bool {
        matches!(
            self,
            Self::Overview
                | Self::Specifications
                | Self::AuthoredPlanRows
                | Self::DefaultPlan
                | Self::Decisions
                | Self::Verification
                | Self::RecordedEvidence
                | Self::RecordedBatchRows
                | Self::CycleReadiness
                | Self::RecordedUsage
                | Self::Evaluations
                | Self::Sessions
                | Self::Api
                | Self::Architecture
                | Self::Data
                | Self::Runbooks
                | Self::KnowledgeGraph
                | Self::Documents
        )
    }

    fn has_source_outline(self) -> bool {
        matches!(
            self,
            Self::Specifications
                | Self::Decisions
                | Self::Sessions
                | Self::Evaluations
                | Self::Api
                | Self::Architecture
                | Self::Data
                | Self::Verification
                | Self::RecordedEvidence
                | Self::RecordedBatchRows
                | Self::CycleReadiness
                | Self::DefaultPlan
        )
    }

    #[cfg(feature = "plant-link-check")]
    fn retains_outline_catalog(self) -> bool {
        matches!(
            self,
            Self::Verification
                | Self::Sessions
                | Self::Evaluations
                | Self::Api
                | Self::Architecture
                | Self::Data
                | Self::RecordedEvidence
                | Self::RecordedBatchRows
                | Self::CycleReadiness
                | Self::DefaultPlan
        )
    }

    fn supports_path_filter(self) -> bool {
        matches!(
            self,
            Self::Specifications
                | Self::Development
                | Self::Decisions
                | Self::Design
                | Self::Evaluations
                | Self::Sessions
                | Self::Api
                | Self::Data
                | Self::Architecture
                | Self::Runbooks
        )
    }

    fn catalog_filter(self) -> Option<catalog::Filter> {
        if self == Self::AuthoredPlanRows {
            Some(catalog::Filter::PlanCaption)
        } else {
            self.supports_path_filter().then_some(catalog::Filter::Path)
        }
    }

    /// The section's name as the old navigation list showed it.
    pub(super) fn label(self) -> &'static str {
        NAVIGATION[self.line() as usize - 1].0.trim()
    }

    fn catalog_name(self) -> &'static str {
        match self {
            Self::Overview => "Overview records",
            Self::Development => "Development documents",
            _ => NAVIGATION[self.line() as usize - 1].0.trim(),
        }
    }

    fn line(self) -> i32 {
        NAVIGATION
            .iter()
            .position(|(_, section)| *section == Some(self))
            .unwrap() as i32
            + 1
    }

    fn details(self) -> &'static str {
        match self {
            Self::Overview => "Overview\nPlant metadata is unavailable in this fixture.",
            Self::Specifications => "Specifications\nThis fixture collection is empty.",
            Self::Development => "Development\nPlan and readiness data are unavailable.",
            Self::DefaultPlan => {
                "Default plan file\nAuthored docs/graph/plans/grill.md is unavailable."
            }
            Self::AuthoredPlanRows => "Authored plan rows unavailable · Open Default plan file",
            Self::Decisions => "Decisions\nNo decisions are loaded.",
            Self::Design => "Design\nNo design documents are loaded.",
            Self::Verification => "Verification\nAuthored verification runbook unavailable.",
            Self::RecordedEvidence => "Recorded verification evidence is unavailable.",
            Self::RecordedBatchRows => "Recorded batch rows are unavailable.",
            Self::CycleReadiness => "Cycle readiness is unavailable.",
            Self::RecordedUsage => "Recorded usage is unavailable.",
            Self::Evaluations => "Evaluations\nEvaluation documents are unavailable.",
            Self::Sessions => "Sessions\nSession records are unavailable.",
            Self::Api => "API\nAPI references are unavailable.",
            Self::Data => "Data\nData documents are unavailable.",
            Self::KnowledgeGraph => "Knowledge graph\nGraph data is unavailable.",
            Self::Architecture => "Architecture\nNo architecture documents are loaded.",
            Self::Runbooks => "Runbooks\nNo runbooks are loaded.",
            Self::Documents => "All documents\nThis fixture collection is empty.",
            Self::Search => "Enter text to search this project.",
        }
    }
}

/// The longest search or filter text, in the unit the search itself checks
/// (`document_search`).
const QUERY_BYTES: usize = 512;

/// Keeps the query field within `QUERY_BYTES`; FLTK's own limit counts
/// characters, so text that is not ASCII passes it. As there, the end of the text just inserted, before the caret, is refused.
fn cut_to_query_bytes(input: &mut Input) {
    let value = input.value();
    let over = value.len().saturating_sub(QUERY_BYTES);
    if over == 0 {
        return;
    }
    let caret = value.floor_char_boundary(input.position().max(0) as usize);
    // Text put there with the caret elsewhere is cut at its end.
    let end = if caret < over { value.len() } else { caret };
    let start = value.floor_char_boundary(end - over);
    input.set_value(&format!("{}{}", &value[..start], &value[end..]));
    let _ = input.set_position(start as i32);
}

fn section_at(line: i32) -> Option<Section> {
    usize::try_from(line - 1)
        .ok()
        .and_then(|index| NAVIGATION.get(index))
        .and_then(|(_, section)| *section)
}

fn next_section(line: i32, direction: i32) -> Option<(i32, Section)> {
    let mut next = line + direction;
    while (1..=NAVIGATION.len() as i32).contains(&next) {
        if let Some(section) = section_at(next) {
            return Some((next, section));
        }
        next += direction;
    }
    None
}

fn pointer_record(line: i32, button: i32, click: bool, repeated: bool) -> Option<usize> {
    (line > 0 && button == 1 && click && repeated).then(|| (line - 1) as usize)
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum CatalogDetail {
    #[default]
    Primary,
    DecisionRecord,
    SpecCriteria,
    SpecRelated,
    SpecValues,
    PlanChecks,
    PlanDecisions,
    PlanDesign,
    PlanIssues,
    PlanReferencedBy,
    VerificationRecords,
    ContractMappings,
}

#[derive(Clone)]
pub(super) enum Event {
    Toggle,
    Close,
    /// Tab (+1) or Shift+Tab (-1) on the sidebar's page: the next control.
    Step(i32),
    /// Enter or Space on the page's header: Resume Reader, when it is there.
    Press,
    Select(Section),
    /// Open the collection browser on a section: the sidebar's destinations.
    Open(Section),
    Page(isize, u64),
    GraphView(usize, u64),
    CatalogSupplement(usize, u64),
    ContractMappings(usize, u64),
    GraphFilter(String, u64),
    FilterCatalog(String, u64),
    ResumeReader(u64),
    OpenRecord(usize, u64),
    FocusRecord(usize, u64),
    SearchEdited(String),
    SearchSubmit(String),
    SearchScope(SearchScope, u64),
    #[cfg(feature = "plant-link-check")]
    Refresh,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum SearchScope {
    #[default]
    All,
    Specifications,
    Decisions,
    Development,
    Sessions,
}

impl SearchScope {
    const OPTIONS: [Self; 5] = [
        Self::All,
        Self::Specifications,
        Self::Decisions,
        Self::Development,
        Self::Sessions,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::All => "All Markdown",
            Self::Specifications => "Specifications",
            Self::Decisions => "Decisions",
            Self::Development => "Development plans",
            Self::Sessions => "Sessions",
        }
    }

    fn index(self) -> i32 {
        Self::OPTIONS
            .iter()
            .position(|scope| *scope == self)
            .unwrap_or_default() as i32
    }

    #[cfg(feature = "plant-link-check")]
    fn collection(self) -> Option<crate::plant::Collection> {
        use crate::plant::Collection;
        Some(match self {
            Self::All => return None,
            Self::Specifications => Collection::Specifications,
            Self::Decisions => Collection::Decisions,
            Self::Development => Collection::Plans,
            Self::Sessions => Collection::Sessions,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum QueryMode {
    Search,
    Graph,
    Paths,
    PlanRows,
}

struct State {
    wide_open: bool,
    compact_open: bool,
    /// The panel is hosted inside the left sidebar's drill-in page: it is open or
    /// closed whatever the window width, and never fills the work area.
    embedded: bool,
    project: Option<ProjectId>,
    selection: std::collections::HashMap<ProjectId, Section>,
    presentation: u64,
    presented_placement: Placement,
    native_resize_epoch: u64,
    parked_catalog: Option<(Context, Section)>,
    /// The section the sidebar's drill-in page showed when the console selection
    /// last left a plant. A console of another plant opens on the same section, so
    /// the page never falls back by itself.
    carried: Option<Section>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            wide_open: true,
            compact_open: false,
            embedded: false,
            project: None,
            selection: std::collections::HashMap::new(),
            presentation: 0,
            presented_placement: Placement::Hidden,
            native_resize_epoch: 0,
            parked_catalog: None,
            carried: None,
        }
    }
}

impl State {
    /// Called as the console selection changes: remembers the section the drill-in
    /// page shows now.
    fn remember_open_section(&mut self) {
        if self.embedded && self.wide_open && self.project.is_some() {
            self.carried = self.section();
        }
    }

    /// A console of another plant was selected while the drill-in page is open:
    /// the new plant shows the same section, its content loading, instead of the
    /// section it last showed or the default one.
    fn adopt_carried_section(&mut self) {
        if !(self.embedded && self.wide_open) {
            return;
        }
        if let (Some(project), Some(section)) = (self.project, self.carried) {
            self.selection.insert(project, section);
        }
    }

    fn placement(&self, width: i32) -> Placement {
        if self.embedded {
            return if self.wide_open {
                Placement::Sidebar
            } else {
                Placement::Hidden
            };
        }
        if width >= WIDE_AT {
            if self.wide_open {
                Placement::Sidebar
            } else {
                Placement::Hidden
            }
        } else if self.compact_open {
            Placement::WorkArea
        } else {
            Placement::Hidden
        }
    }

    fn set_open(&mut self, width: i32, open: bool) {
        let before = self.placement(width);
        if self.embedded || width >= WIDE_AT {
            self.wide_open = open;
        } else {
            self.compact_open = open;
        }
        if self.placement(width) != before {
            self.revise();
        }
    }

    fn park_catalog(&mut self, width: i32, context: Context) -> bool {
        let Some(section) = self.section() else {
            return false;
        };
        if self.placement(width) != Placement::WorkArea || self.project != Some(context.project) {
            return false;
        }
        self.set_open(width, false);
        self.parked_catalog = Some((context, section));
        true
    }

    fn keeps_parked_catalog(&self, context: Option<Context>) -> bool {
        self.parked_catalog
            .is_some_and(|parked| context.zip(self.section()) == Some(parked))
    }

    fn revise(&mut self) {
        self.presentation = self.presentation.wrapping_add(1);
    }

    fn sync_presentation(&mut self, width: i32, native_resize_epoch: u64) -> Placement {
        let placement = self.placement(width);
        if self.presented_placement != placement || self.native_resize_epoch != native_resize_epoch
        {
            self.presented_placement = placement;
            self.native_resize_epoch = native_resize_epoch;
            self.revise();
        }
        placement
    }

    fn section(&self) -> Option<Section> {
        self.project.map(|project| {
            self.selection
                .get(&project)
                .copied()
                .unwrap_or(Section::Overview)
        })
    }
}

pub(super) struct Inspector {
    pub(super) panel: Flex,
    project_row: Flex,
    project: Frame,
    resume_reader: Button,
    resume_serial: Rc<Cell<Option<u64>>>,
    registered: std::collections::HashMap<ProjectId, (String, String)>,
    navigation: HoldBrowser,
    overview_details: Frame,
    overview_width: i32,
    #[cfg(feature = "plant-link-check")]
    overview_head: Option<crate::plant::GitHead>,
    /// The recorded HEAD of the plant, read once per plant without needing the
    /// browser. Unlike `overview_head` a list completion never clears it.
    #[cfg(feature = "plant-link-check")]
    plant_head: Option<crate::plant::GitHead>,
    /// The project `plant_head` was last read for (even when the read found
    /// nothing), so an unreadable HEAD is not requested again and again.
    #[cfg(feature = "plant-link-check")]
    head_project: Option<ProjectId>,
    details: Frame,
    records: HoldBrowser,
    record_buttons: Flex,
    name_column: i32,
    /// How the record rows are laid out now (see `RowSpacers`).
    row_spacers: RowSpacers,
    /// The height of each record row, for the list's hover and selection marks.
    row_heights: Rc<RefCell<Vec<i32>>>,
    page_row: Flex,
    page_caption: Frame,
    search_hint: Rc<RefCell<String>>,
    previous_page: Button,
    next_page: Button,
    graph_view: Button,
    detail_supplement: Button,
    contract_mappings: Button,
    contract_overview: Option<(catalog::CatalogView, i32)>,
    catalog_detail: CatalogDetail,
    catalog: catalog::CatalogView,
    document_pages: Option<document_pages::Pages>,
    graph_overview: Option<(catalog::CatalogView, i32)>,
    graph_filter_base: Option<catalog::CatalogView>,
    query_mode: Rc<Cell<QueryMode>>,
    catalog_filter_base: Option<catalog::CatalogView>,
    plan_status_filter: bool,
    record_tooltips: Rc<RefCell<Vec<String>>>,
    catalog_presentation: Rc<Cell<u64>>,
    title: Frame,
    #[cfg(feature = "plant-link-check")]
    refresh: Button,
    #[cfg(feature = "plant-link-check")]
    watch_unavailable: bool,
    #[cfg(feature = "plant-link-check")]
    git_watch_unavailable: bool,
    search_controls: Flex,
    search_scope_controls: Flex,
    search_scope_choice: Choice,
    search_scope: SearchScope,
    search_input: Input,
    search_submit: Button,
    submitted_query: Option<String>,
    fixture_search_due: Option<Instant>,
    #[cfg(feature = "plant-link-check")]
    loader: Option<catalog_worker::Loader>,
    state: State,
    shown: Rc<Cell<Option<Context>>>,
    /// The console and project the query state (the query field's text, the
    /// submitted search and the filter state) was made with. A frame with no
    /// context leaves it, so the same console's return finds the query as it
    /// was, whatever its selection epoch (SPEC-0002 §6.9
    /// `carried_context.query`).
    query_owner: Option<(ConsoleId, ProjectId)>,
    selected_line: Rc<Cell<i32>>,
    /// The control a keyboard session on the sidebar's page has the keyboard
    /// on (see `page_keys`); none outside one, and on the page's section.
    page_keys: Rc<Cell<Option<page_keys::Stop>>>,
}

impl Inspector {
    pub(super) fn new(
        watch_focus: impl Fn() + 'static,
        send: impl Fn(Context, Event) + 'static,
    ) -> Self {
        let shown = Rc::new(Cell::new(None));
        let displayed = shown.clone();
        let send: Rc<dyn Fn(Event)> = Rc::new(move |event| {
            if let Some(context) = displayed.get() {
                send(context, event);
            }
        });
        let watch_focus = Rc::new(watch_focus);
        let page_keys = Rc::new(Cell::new(None));
        let keys: Rc<dyn Fn(Stop) -> bool> = {
            let (session, send) = (page_keys.clone(), send.clone());
            Rc::new(move |stop| page_keys::page_key(stop, &session, &*send))
        };
        // A button's own part of a key: Enter presses it, as Space does.
        let button_key = {
            let keys = keys.clone();
            move |button: &mut Button, stop: Stop| {
                keys(stop)
                    || (matches!(app::event_key(), Key::Enter | Key::KPEnter) && {
                        button.do_callback();
                        true
                    })
            }
        };
        let palette = theme::selected();
        let mut panel = Flex::default().column();
        panel.set_frame(FrameType::FlatBox);
        panel.set_color(theme::Role::Sidebar.color());
        panel.set_margin(9);
        panel.set_pad(4);
        // A press in the panel makes the keyboard's place the pointer's choice:
        // Escape then closes the page for the console, as without a session.
        let pointer_session = page_keys.clone();
        panel.handle(move |_, event| {
            if event == NativeEvent::Push {
                pointer_session.set(None);
            }
            false
        });

        let mut header = Flex::default().row();
        let mut title = Frame::default().with_label("Project inspector · Fixture");
        palette.style_frame(&mut title, theme::Role::Sidebar, 14);
        title.set_label_font(theme::UI_BOLD_FONT);
        #[cfg(feature = "plant-link-check")]
        let refresh = {
            let mut button = Button::default().with_label("Refresh");
            theme::outlined::style(&mut button, theme::outlined::Face::Icon(Icon::Refresh));
            button.set_tooltip(REFRESH_TOOLTIP);
            header.fixed(&button, 30);
            button.hide();
            let (press, watch) = (button_key.clone(), watch_focus.clone());
            button.handle(move |button, event| {
                theme::outlined::hover(button, event);
                if matches!(event, NativeEvent::Focus | NativeEvent::Unfocus) {
                    watch();
                }
                event == NativeEvent::KeyDown && press(button, Stop::Refresh)
            });
            let refresh = send.clone();
            button.set_callback(move |_| refresh(Event::Refresh));
            button
        };
        header.end();
        title.set_align(Align::Left | Align::Inside | Align::Clip);
        // The reference's list heading: small, spaced, muted capitals.
        title.super_draw(false);
        title.draw(|title| {
            let t = crate::theme::tokens();
            fltk::draw::set_draw_color(theme::color(t.sidebar));
            fltk::draw::draw_rectf(title.x(), title.y(), title.w(), title.h());
            fltk::draw::push_clip(title.x(), title.y(), title.w(), title.h());
            super::sidebar::spaced_label(
                &title.label().to_uppercase(),
                title.x() + 2,
                title.y(),
                title.h(),
                theme::color(t.muted),
            );
            fltk::draw::pop_clip();
        });

        let mut project_row = Flex::default().row();
        project_row.set_pad(4);
        let mut project = Frame::default();
        palette.style_frame(&mut project, theme::Role::Sidebar, 16);
        project.set_label_font(theme::UI_BOLD_FONT);
        project.set_align(Align::Left | Align::Inside | Align::Clip);
        let mut resume_reader = Button::default().with_label("Resume Reader");
        theme::outlined::style(&mut resume_reader, theme::outlined::Face::Label);
        project_row.fixed(&resume_reader, 113);
        project_row.end();
        resume_reader.hide();
        let resume_serial = Rc::new(Cell::new(None));
        let resume_target = resume_serial.clone();
        let resume = send.clone();
        resume_reader.set_callback(move |_| {
            if let Some(serial) = resume_target.get() {
                resume(Event::ResumeReader(serial));
            }
        });

        let mut overview_details = Frame::default();
        palette.style_frame(&mut overview_details, theme::Role::Sidebar, 13);
        overview_details.set_label_color(theme::Role::Muted.color());
        overview_details.set_align(Align::Left | Align::Inside | Align::Top | Align::Clip);
        overview_details.hide();

        let mut navigation = HoldBrowser::default();
        palette.style_list(&mut navigation);
        navigation.set_text_size(14);
        for (label, _) in NAVIGATION {
            navigation.add(label);
        }
        let resume_focus = watch_focus.clone();
        let close_inspector = send.clone();
        resume_reader.handle(move |button, event| {
            theme::outlined::hover(button, event);
            if matches!(event, NativeEvent::Focus | NativeEvent::Unfocus) {
                resume_focus();
            }
            if event == NativeEvent::KeyDown && app::event_key() == Key::Escape {
                close_inspector(Event::Close);
                return true;
            }
            false
        });
        let watch_navigation = watch_focus.clone();
        let selected_line = Rc::new(Cell::new(1));
        let last_line = selected_line.clone();
        let send_choice = send.clone();
        let arrow_line = selected_line.clone();
        navigation.set_trigger(CallbackTrigger::Changed);
        navigation.set_callback(move |browser| {
            if let Some(section) = section_at(browser.value()) {
                last_line.set(browser.value());
                send_choice(Event::Select(section));
            } else {
                browser.select(last_line.get());
            }
        });
        let nav_keys = send.clone();
        navigation.handle(move |browser, event| {
            if matches!(event, NativeEvent::Focus | NativeEvent::Unfocus) {
                watch_navigation();
            }
            if event != NativeEvent::KeyDown {
                return false;
            }
            let direction = match app::event_key() {
                Key::Escape => {
                    nav_keys(Event::Close);
                    return true;
                }
                Key::Up => -1,
                Key::Down => 1,
                _ => return false,
            };
            if let Some((line, section)) = next_section(arrow_line.get(), direction) {
                browser.select(line);
                arrow_line.set(line);
                nav_keys(Event::Select(section));
            }
            true
        });

        let catalog_presentation = Rc::new(Cell::new(0));
        let mut search_scope_controls = Flex::default().row();
        let mut search_scope_label = Frame::default().with_label("Search in");
        palette.style_frame(&mut search_scope_label, theme::Role::Sidebar, 12);
        search_scope_label.set_align(Align::Left | Align::Inside | Align::Clip);
        search_scope_controls.fixed(&search_scope_label, 58);
        let mut search_scope_choice = Choice::default();
        search_scope_choice.set_color(theme::Role::Button.color());
        search_scope_choice.set_text_color(theme::Role::Text.color());
        search_scope_choice.set_text_font(theme::UI_FONT);
        search_scope_choice.set_text_size(12);
        search_scope_choice.set_selection_color(theme::Role::Accent.color());
        theme::outlined::style_choice(&mut search_scope_choice);
        search_scope_choice.add_choice(&SearchScope::OPTIONS.map(SearchScope::label).join("|"));
        search_scope_choice.set_value(0);
        search_scope_choice.set_tooltip("Choose which project Markdown to search");
        let choose_scope = send.clone();
        let scope_revision = catalog_presentation.clone();
        search_scope_choice.set_callback(move |choice| {
            if let Some(scope) = usize::try_from(choice.value())
                .ok()
                .and_then(|index| SearchScope::OPTIONS.get(index))
                .copied()
            {
                choose_scope(Event::SearchScope(scope, scope_revision.get()));
            }
        });
        let scope_focus = watch_focus.clone();
        let scope_keys = keys.clone();
        search_scope_choice.handle(move |choice, event| {
            theme::outlined::hover(choice, event);
            if matches!(
                event,
                NativeEvent::Focus | NativeEvent::Unfocus | NativeEvent::Hide
            ) {
                scope_focus();
            }
            event == NativeEvent::KeyDown && scope_keys(Stop::Scope)
        });
        search_scope_controls.end();
        search_scope_controls.hide();

        let search_hint = Rc::new(RefCell::new(String::from(SEARCH_HINT)));
        let mut search_controls = Flex::default().row();
        search_controls.set_pad(4);
        // One rounded field: a magnifier, the input, a clear mark. The field
        // paints the chrome and the input paints its own text area.
        let mut field = Flex::default().row();
        field.set_margins(FIELD_LEFT, 4, FIELD_RIGHT, 4);
        let mut search_input = Input::default();
        search_input.set_maximum_size(QUERY_BYTES as i32);
        palette.style_input(&mut search_input);
        search_input.set_frame(FrameType::FlatBox);
        search_input.set_color(theme::Role::Reader.color());
        search_input.set_text_size(12);
        search_input.set_tooltip("Literal project search text");
        field.end();
        let mut search_submit = Button::default().with_label("Search");
        theme::outlined::style(&mut search_submit, theme::outlined::Face::Label);
        search_submit.set_tooltip("Search the whole project for this text");
        search_controls.fixed(&search_submit, 76);
        search_controls.end();
        search_controls.hide();
        let chrome_input = search_input.clone();
        let chrome_hint = search_hint.clone();
        field.draw(move |field| paint_field(field, &chrome_input, &chrome_hint.borrow()));
        let query_mode = Rc::new(Cell::new(QueryMode::Search));
        let edit_mode = query_mode.clone();
        let edit_revision = catalog_presentation.clone();
        let edit_send = send.clone();
        // The path, row and node filters work on rows already loaded, so they
        // apply as the text changes; a project search runs only on submit.
        let on_edit: Rc<dyn Fn(String)> = Rc::new(move |value| {
            edit_send(match edit_mode.get() {
                QueryMode::Search => Event::SearchEdited(value),
                QueryMode::Graph => Event::GraphFilter(value, edit_revision.get()),
                QueryMode::Paths | QueryMode::PlanRows => {
                    Event::FilterCatalog(value, edit_revision.get())
                }
            });
        });
        search_input.set_trigger(CallbackTrigger::Changed);
        let changed = on_edit.clone();
        search_input.set_callback(move |input| {
            cut_to_query_bytes(input);
            changed(input.value());
            if let Some(mut field) = input.parent() {
                field.redraw();
            }
        });
        let mut click_input = search_input.clone();
        let clear_edit = on_edit.clone();
        field.handle(move |field, event| {
            if event != NativeEvent::Push
                || app::event_button() != 1
                || super::terminal_menu::secondary_click(app::event_button(), app::event_state())
            {
                return false;
            }
            let at = app::event_x() - field.x();
            if at >= field.w() - FIELD_RIGHT && !click_input.value().is_empty() {
                click_input.set_value("");
                clear_edit(String::new());
                field.redraw();
                true
            } else if at < FIELD_LEFT {
                let _ = click_input.take_focus();
                true
            } else {
                false
            }
        });
        let submit_mode = query_mode.clone();
        let submit_revision = catalog_presentation.clone();
        let submit = send.clone();
        let submit_query = Rc::new(move |value| {
            submit(match submit_mode.get() {
                QueryMode::Search => Event::SearchSubmit(value),
                QueryMode::Graph => Event::GraphFilter(value, submit_revision.get()),
                QueryMode::Paths | QueryMode::PlanRows => {
                    Event::FilterCatalog(value, submit_revision.get())
                }
            });
        });
        let input_keys = keys.clone();
        let input_submit = submit_query.clone();
        let input_focus = watch_focus.clone();
        super::text_edit_menu::install(&mut search_input, move |input, event| {
            if matches!(event, NativeEvent::Focus | NativeEvent::Unfocus) {
                input_focus();
                if let Some(mut field) = input.parent() {
                    field.redraw();
                }
            }
            if event == NativeEvent::KeyDown {
                if matches!(app::event_key(), Key::Enter | Key::KPEnter) {
                    input_submit(input.value());
                    return true;
                }
                return input_keys(Stop::Query);
            }
            false
        });
        let query_widget = search_input.clone();
        search_submit.set_callback(move |_| submit_query(query_widget.value()));
        let submit_keys = button_key.clone();
        let submit_focus = watch_focus.clone();
        search_submit.handle(move |button, event| {
            theme::outlined::hover(button, event);
            if matches!(event, NativeEvent::Focus | NativeEvent::Unfocus) {
                submit_focus();
            }
            event == NativeEvent::KeyDown && submit_keys(button, Stop::Submit)
        });

        let record_tooltips = Rc::new(RefCell::new(Vec::new()));
        let mut records = HoldBrowser::default();
        palette.style_list(&mut records);
        records.set_frame(theme::LIST_FRAME);
        let row_heights: Rc<RefCell<Vec<i32>>> = Rc::new(RefCell::new(Vec::new()));
        let hover_line = Rc::new(Cell::new(0_i32));
        {
            // The box is drawn before the rows: tell it where the hovered and the
            // selected row are, and give the rows their fill colour.
            let heights = row_heights.clone();
            let hover = hover_line.clone();
            records.super_draw_first(false);
            records.draw(move |list| {
                let t = crate::theme::tokens();
                list.set_selection_color(theme::color(t.row_selected));
                let heights = heights.borrow();
                let span = |line: i32| {
                    let index = usize::try_from(line - 1).ok()?;
                    let height = *heights.get(index)?;
                    let top: i32 = heights[..index].iter().sum::<i32>() - list.position();
                    Some((top, height))
                };
                let selected = span(list.value());
                let hovered = span(hover.get()).filter(|_| hover.get() != list.value());
                theme::set_list_marks(theme::ListMarks {
                    hover: hovered,
                    selected,
                });
            });
        }
        records.set_format_char('\u{1}');
        records.set_text_size(13);
        records.hide();
        let open_pointer = send.clone();
        let pointer_presentation = catalog_presentation.clone();
        let tooltip_rows = record_tooltips.clone();
        records.set_trigger(CallbackTrigger::Changed | CallbackTrigger::EnterKey);
        records.set_callback(move |list| {
            list.redraw();
            set_record_tooltip(list, &tooltip_rows.borrow());
            // Changed may also fire on press and arrow navigation. Only the
            // double-click callback on release opens a pointer-selected row.
            if app::event() == NativeEvent::Released {
                if let Some(record) = pointer_record(
                    list.value(),
                    app::event_button(),
                    app::event_is_click(),
                    app::event_clicks(),
                ) {
                    open_pointer(Event::OpenRecord(record, pointer_presentation.get()));
                }
            }
        });
        let open_record = send.clone();
        let record_presentation = catalog_presentation.clone();
        let watch_records = watch_focus.clone();
        let list_keys = keys.clone();
        let hover_heights = row_heights.clone();
        let hover_state = hover_line.clone();
        records.handle(move |list, event| {
            if matches!(event, NativeEvent::Focus | NativeEvent::Unfocus) {
                watch_records();
                // The panel draws the list's ring over it.
                list.redraw();
            }
            // Row hover: the line under the pointer, from the rows' own heights.
            if matches!(
                event,
                NativeEvent::Enter | NativeEvent::Move | NativeEvent::Leave | NativeEvent::MouseWheel
            ) {
                let line = if event == NativeEvent::Leave
                    || event == NativeEvent::MouseWheel
                    || app::event_x() >= list.x() + list.w() - app::scrollbar_size()
                {
                    0
                } else {
                    let mut at = app::event_y() - list.y() + list.position();
                    let mut found = 0;
                    for (index, height) in hover_heights.borrow().iter().enumerate() {
                        if at < *height {
                            found = index as i32 + 1;
                            break;
                        }
                        at -= height;
                    }
                    found
                };
                if hover_state.replace(line) != line {
                    list.redraw();
                }
            }
            if event == NativeEvent::KeyDown && list_keys(Stop::Records) {
                return true;
            }
            if event == NativeEvent::KeyDown
                && matches!(app::event_key(), Key::Enter | Key::KPEnter)
                && list.value() > 0
            {
                open_record(Event::OpenRecord(
                    (list.value() - 1) as usize,
                    record_presentation.get(),
                ));
                return true;
            }
            false
        });
        // Paging: two chevrons flanking the page caption, shown only when the
        // list has more than one page.
        let mut page_row = Flex::default().row();
        page_row.set_pad(4);
        let mut previous_page = Button::default().with_label("Previous");
        let mut page_caption = Frame::default();
        palette.style_frame(&mut page_caption, theme::Role::Sidebar, 12);
        page_caption.set_label_color(theme::Role::Muted.color());
        let mut next_page = Button::default().with_label("Next");
        page_row.fixed(&previous_page, 34);
        page_row.fixed(&next_page, 34);
        page_row.end();
        page_row.hide();
        theme::outlined::style(
            &mut previous_page,
            theme::outlined::Face::Icon(Icon::ChevronLeft),
        );
        theme::outlined::style(
            &mut next_page,
            theme::outlined::Face::Icon(Icon::ChevronRight),
        );
        previous_page.set_tooltip("Previous page of the list");
        next_page.set_tooltip("Next page of the list");
        let mut record_buttons = Flex::default().row();
        record_buttons.set_pad(4);
        let mut graph_view = Button::default().with_label("Relationships");
        let mut detail_supplement = Button::default().with_label("Criteria");
        let mut contract_mappings = Button::default().with_label("Covers");
        for button in [&mut graph_view, &mut detail_supplement, &mut contract_mappings] {
            theme::outlined::style(button, theme::outlined::Face::Label);
        }
        contract_mappings
            .set_tooltip("Inspect test-design rows that explicitly name this contract");
        contract_mappings.hide();
        detail_supplement.set_tooltip("Inspect authored acceptance criteria and test design");
        detail_supplement.hide();
        graph_view.hide();
        record_buttons.end();
        record_buttons.hide();
        let previous = send.clone();
        let previous_revision = catalog_presentation.clone();
        previous_page.set_callback(move |_| previous(Event::Page(-1, previous_revision.get())));
        let next_revision = catalog_presentation.clone();
        let next = send.clone();
        next_page.set_callback(move |_| next(Event::Page(1, next_revision.get())));
        let graph_send = send.clone();
        let graph_revision = catalog_presentation.clone();
        let graph_rows = records.clone();
        graph_view.set_callback(move |_| {
            let index = usize::try_from(graph_rows.value() - 1).unwrap_or(0);
            graph_send(Event::GraphView(index, graph_revision.get()));
        });
        let criteria_send = send.clone();
        let criteria_revision = catalog_presentation.clone();
        let criteria_rows = records.clone();
        detail_supplement.set_callback(move |_| {
            let index = usize::try_from(criteria_rows.value() - 1).unwrap_or(0);
            criteria_send(Event::CatalogSupplement(index, criteria_revision.get()));
        });
        let mapping_send = send.clone();
        let mapping_revision = catalog_presentation.clone();
        let mapping_rows = records.clone();
        contract_mappings.set_callback(move |_| {
            if let Ok(index) = usize::try_from(mapping_rows.value() - 1) {
                mapping_send(Event::ContractMappings(index, mapping_revision.get()));
            }
        });
        for (button, stop) in [
            (&mut previous_page, Stop::PreviousPage),
            (&mut graph_view, Stop::GraphView),
            (&mut detail_supplement, Stop::Supplement),
            (&mut contract_mappings, Stop::Mappings),
            (&mut next_page, Stop::NextPage),
        ] {
            let watch = watch_focus.clone();
            let press = button_key.clone();
            button.handle(move |button, event| {
                theme::outlined::hover(button, event);
                if matches!(event, NativeEvent::Focus | NativeEvent::Unfocus) {
                    watch();
                }
                event == NativeEvent::KeyDown && press(button, stop)
            });
        }
        let mut details = Frame::default();
        palette.style_frame(&mut details, theme::Role::Sidebar, 13);
        details.set_label_color(theme::Role::Muted.color());
        details.set_align(Align::Left | Align::Inside | Align::Top | Align::Wrap | Align::Clip);

        panel.fixed(&header, 28);
        panel.fixed(&project_row, 26);
        panel.fixed(&overview_details, OVERVIEW_DETAILS_HEIGHT);
        panel.fixed(&search_scope_controls, SEARCH_SCOPE_HEIGHT);
        panel.fixed(&search_controls, 30);
        panel.fixed(&page_row, 30);
        panel.fixed(&record_buttons, 30);
        panel.end();
        panel.hide();
        // The list's ring, over the rows (its own frame is drawn under them).
        let ringed = records.clone();
        panel.draw(move |_| {
            if ringed.visible() && ringed.has_focus() && theme::focus_ring_visible() {
                fltk::draw::set_draw_color(theme::color(theme::tokens().accent_bright));
                for inset in 0..2 {
                    fltk::draw::draw_rect(
                        ringed.x() + inset,
                        ringed.y() + inset,
                        ringed.w() - 2 * inset,
                        ringed.h() - 2 * inset,
                    );
                }
            }
        });

        let mut inspector = Self {
            panel,
            project_row,
            project,
            resume_reader,
            resume_serial,
            registered: std::collections::HashMap::new(),
            navigation,
            overview_details,
            overview_width: 0,
            #[cfg(feature = "plant-link-check")]
            overview_head: None,
            #[cfg(feature = "plant-link-check")]
            plant_head: None,
            #[cfg(feature = "plant-link-check")]
            head_project: None,
            details,
            records,
            record_buttons,
            name_column: 0,
            row_spacers: RowSpacers::default(),
            row_heights,
            page_row,
            page_caption,
            search_hint,
            previous_page,
            next_page,
            graph_view,
            detail_supplement,
            contract_mappings,
            contract_overview: None,
            catalog_detail: CatalogDetail::Primary,
            graph_overview: None,
            graph_filter_base: None,
            query_mode,
            catalog_filter_base: None,
            plan_status_filter: false,
            catalog: catalog::CatalogView::Unavailable,
            document_pages: None,
            record_tooltips,
            catalog_presentation,
            title,
            #[cfg(feature = "plant-link-check")]
            refresh,
            #[cfg(feature = "plant-link-check")]
            watch_unavailable: false,
            #[cfg(feature = "plant-link-check")]
            git_watch_unavailable: false,
            search_controls,
            search_scope_controls,
            search_scope_choice,
            search_scope: SearchScope::All,
            search_input,
            search_submit,
            submitted_query: None,
            fixture_search_due: None,
            #[cfg(feature = "plant-link-check")]
            loader: None,
            state: State::default(),
            shown,
            query_owner: None,
            selected_line,
            page_keys,
        };
        inspector.render();
        inspector
    }

    pub(super) fn placement(&self, width: i32) -> Placement {
        self.state.placement(width)
    }

    /// Hosts the panel inside the left sidebar's drill-in page. The sidebar draws
    /// the plant, the destination and its sections, so the panel's own title,
    /// project line and section list are hidden; what stays is the refresh button,
    /// the resume button, the search controls, the records and their details.
    pub(super) fn embed(&mut self) {
        self.state.embedded = true;
        self.state.wide_open = false;
        self.state.compact_open = false;
        self.title.set_label("");
        self.project.hide();
        self.navigation.hide();
        self.panel.set_margins(PANEL_SIDE, 6, PANEL_SIDE, 6);
        // The sidebar's plant card carries Resume Reader.
        self.project_row.hide();
        self.panel.layout();
    }

    pub(super) fn is_embedded(&self) -> bool {
        self.state.embedded
    }

    pub(super) fn present_resume(&mut self, resume: Option<(u64, &str)>) {
        let serial = resume.map(|(serial, _)| serial);
        if self.resume_serial.replace(serial) != serial {
            if let Some((_, label)) = resume {
                self.resume_reader.set_tooltip(label);
                self.resume_reader.show();
            } else {
                self.resume_reader.hide();
                self.resume_reader.set_tooltip("");
            }
            // Embedded, the plant card of the drill page carries the button and
            // this row stays hidden.
            self.project_row.layout();
        }
    }

    /// The serial of the reader the Resume Reader button would reopen.
    pub(super) fn resume_serial(&self) -> Option<u64> {
        self.resume_serial.get()
    }

    pub(super) fn presents_resume(&self, serial: u64) -> bool {
        // Embedded, the button's row is hidden and the plant card carries it.
        (self.resume_reader.visible_r() || self.state.embedded)
            && self.resume_reader.visible()
            && self.resume_reader.active_r()
            && self.resume_serial.get() == Some(serial)
    }

    pub(super) fn set_open(&mut self, width: i32, open: bool) {
        self.state.parked_catalog = None;
        self.state.set_open(width, open);
        if !open && !self.keeps_search() {
            let filtered = self.catalog_filter_base.is_some();
            self.cancel_catalog();
            if filtered || self.state.section() == Some(Section::KnowledgeGraph) {
                self.render_catalog();
            }
        }
    }

    pub(super) fn close_compact(&mut self, width: i32) {
        if self.placement(width) == Placement::WorkArea {
            self.set_open(width, false);
        }
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn close_compact_for_record(&mut self, width: i32, context: Option<Context>) {
        if (self.document_pages.is_some()
            || self.catalog_filter_base.is_some()
            || (self
                .state
                .section()
                .is_some_and(Section::has_source_outline)
                && self.graph_overview.is_some()))
            && context.is_some_and(|context| {
                Some(context) == self.shown.get() && self.state.park_catalog(width, context)
            })
        {
            return;
        }
        self.close_compact(width);
    }

    /// Show `context` (`None`: no console shown, or nothing carried). The
    /// query state belongs to a console of a project: a change to `None` keeps
    /// it, stored and unused, and only another console or another project
    /// clears it. The selection epoch never decides this; `shown` still takes
    /// the new context, so the inspector's events carry the current epoch.
    pub(super) fn set_context(&mut self, context: Option<Context>) {
        self.state.remember_open_section();
        self.shown.set(context);
        let changed = context.is_some_and(|context| {
            let owner = (context.console, context.project);
            self.query_owner.replace(owner) != Some(owner)
        });
        if changed {
            self.present_resume(None);
            self.cancel_catalog();
            #[cfg(feature = "plant-link-check")]
            if self.head_project != context.map(|context| context.project) {
                self.plant_head = None;
                self.head_project = None;
            }
            self.search_scope = SearchScope::All;
            #[cfg(feature = "plant-link-check")]
            {
                self.git_watch_unavailable = false;
            }
            self.search_input.set_value("");
            self.state.revise();
            self.catalog = catalog::CatalogView::Unavailable;
        }
        let project = context.map(|context| context.project);
        if changed || self.state.project != project {
            let other_plant = self.state.project != project;
            self.state.project = project;
            if other_plant {
                self.state.adopt_carried_section();
            }
            if self.is_fixture() {
                if std::env::var("CYPRESS_DYNAMIC_EVIDENCE_FIXTURE").as_deref() == Ok("1") {
                    if let Some(project) = project {
                        self.state
                            .selection
                            .entry(project)
                            .or_insert(Section::RecordedEvidence);
                    }
                } else if std::env::var("CYPRESS_DYNAMIC_RELATIONSHIPS_FIXTURE").as_deref()
                    == Ok("1")
                {
                    if let Some(project) = project {
                        self.state
                            .selection
                            .entry(project)
                            .or_insert(Section::KnowledgeGraph);
                    }
                } else if std::env::var("CYPRESS_DYNAMIC_USAGE_FIXTURE").as_deref() == Ok("1") {
                    if let Some(project) = project {
                        self.state
                            .selection
                            .entry(project)
                            .or_insert(Section::RecordedUsage);
                    }
                }
                if let Some(section) = self.state.section() {
                    self.show_fixture_catalog(section);
                }
            }
            self.render();
        }
    }

    pub(super) fn select(&mut self, section: Section) {
        if let Some(project) = self.state.project {
            if self.state.section() == Some(section) {
                return;
            }
            self.cancel_catalog();
            self.search_input.set_value("");
            self.state.selection.insert(project, section);
            if self.is_fixture() {
                self.show_fixture_catalog(section);
            } else {
                self.catalog = catalog::CatalogView::Unavailable;
            }
            self.state.revise();
            self.render();
        }
    }

    fn show_fixture_catalog(&mut self, section: Section) {
        if section == Section::Documents {
            let mut pages = document_pages::Pages::default();
            pages.accept(Vec::new(), true, false);
            self.catalog = pages.view();
            self.document_pages = Some(pages);
        } else {
            self.catalog = catalog::CatalogView::synthetic(section);
        }
    }

    pub(super) fn focus_navigation(&mut self) -> bool {
        if self.state.embedded {
            // The section list lives in the sidebar page; focus goes to the
            // records, or to the query box when there are no records.
            return self.state.project.is_some()
                && ((self.records.visible() && self.records.take_focus().is_ok())
                    || (self.search_input.visible() && self.search_input.take_focus().is_ok()));
        }
        self.state.project.is_some() && self.navigation.take_focus().is_ok()
    }

    /// The query kept in Search project is selected, so typing replaces it and
    /// an arrow key keeps it.
    pub(super) fn focus_current_section(&mut self) -> bool {
        if self.state.section() == Some(Section::Search) {
            let focused = self.search_input.take_focus().is_ok();
            let _ = self.search_input.set_position(self.search_input.value().len() as i32);
            let _ = self.search_input.set_mark(0);
            focused
        } else {
            self.focus_navigation()
        }
    }

    pub(super) fn has_focus(&self) -> bool {
        self.resume_reader.has_focus() || self.navigation.has_focus() || self.focused_stop().is_some()
    }

    pub(super) fn sync_presentation(&mut self, width: i32, native_resize_epoch: u64) -> Placement {
        let placement = self.state.sync_presentation(width, native_resize_epoch);
        self.catalog_presentation.set(self.state.presentation);
        placement
    }

    /// Fits the rows a page holds to the room the embedded list has (wrapped rows
    /// take two lines each, so the estimate never overfills), keeping the first
    /// row shown where it was.
    fn fit_page_size(&mut self, available: i32) {
        // The estimate assumes every row wraps to two lines, so it never overfills.
        fltk::draw::set_font(fltk::enums::Font::Helvetica, self.records.text_size());
        let wrapped_row = 2 * fltk::draw::height() + 2 + ROW_PAD;
        let rows = usize::try_from(available / wrapped_row).unwrap_or(0);
        let Some(old) = catalog::set_page_size(rows) else {
            return;
        };
        self.catalog.repage(old);
        for view in [&mut self.graph_filter_base, &mut self.catalog_filter_base]
            .into_iter()
            .flatten()
        {
            view.repage(old);
        }
        for view in [&mut self.contract_overview, &mut self.graph_overview] {
            if let Some((view, _)) = view {
                view.repage(old);
            }
        }
        self.state.revise();
        self.render_catalog();
    }

    pub(super) fn resize_navigation(&mut self) {
        self.fit_overview_details();
        let input_space = 34 * i32::from(self.search_controls.visible())
            + (SEARCH_SCOPE_HEIGHT + 4) * i32::from(self.search_scope_controls.visible());
        let overview_space = if self.overview_details.visible() {
            OVERVIEW_DETAILS_HEIGHT + 4
        } else {
            0
        };
        if self.state.embedded {
            // No section list in the panel: the records take the room.
            if self.records.visible() {
                if self.panel.w() != self.row_spacers.width {
                    self.refit_record_lines();
                }
                // The list has no horizontal bar, so no room is kept for one.
                let scrollbar = 0;
                let button_rows = i32::from(self.page_row.visible())
                    + i32::from(self.record_buttons.visible());
                let available = embedded_available_height(
                    self.panel.h(),
                    input_space,
                    overview_space,
                    button_rows,
                );
                self.fit_page_size(available);
                let record_height =
                    embedded_record_height(
                        self.catalog.visible().len(),
                        available,
                        scrollbar,
                        self.row_spacers.extra,
                    );
                if self.records.h() != record_height {
                    self.panel.fixed(&self.records, record_height);
                    self.panel.layout();
                }
            }
            return;
        }
        let available = catalog_available_height(self.panel.h(), input_space, overview_space);
        let navigation_limit = if self.graph_overview.is_some() {
            64
        } else {
            215
        };
        let height = if self.records.visible() {
            available / 2
        } else {
            available
        }
        .clamp(8, navigation_limit);
        if self.panel.visible_r() && self.navigation.h() != height {
            self.panel.fixed(&self.navigation, height);
            self.panel.layout();
            self.navigation.make_visible(self.selected_line.get());
        }
        if self.records.visible() {
            let scrollbar = 0;
            let record_height =
                catalog_record_height(self.catalog.visible().len(), available - height, scrollbar);
            if self.records.h() != record_height {
                self.panel.fixed(&self.records, record_height);
                self.panel.layout();
            }
        }
    }

    pub(super) fn turn_page(&mut self, amount: isize, presentation: u64) {
        if self.ax_revision_is(presentation) && self.active_catalog().is_some() {
            let fixture = self.is_fixture();
            if let Some(pages) = &mut self.document_pages {
                let request = pages.request();
                if !pages.turn(amount) {
                    return;
                }
                if fixture && pages.request() != request {
                    let row = catalog::Row::graph(
                        "docs/fixture-continuation.md".into(),
                        "Continuation record".into(),
                        None,
                    );
                    pages.accept(vec![row], false, false);
                }
                self.catalog = pages.view();
            } else {
                self.catalog.turn(amount);
            }
            self.state.revise();
            self.render_catalog();
            self.keep_paging_keys(amount);
        }
    }

    pub(super) fn toggle_graph_view(&mut self, index: usize, presentation: u64) {
        self.toggle_catalog_detail(index, presentation, CatalogDetail::Primary);
    }

    pub(super) fn open_detail_supplement(&mut self, index: usize, presentation: u64) {
        if !self.ax_revision_is(presentation) {
            return;
        }
        let Some(section) = self.active_catalog() else {
            return;
        };
        if section == Section::AuthoredPlanRows {
            if let Some((overview, line)) = &self.graph_overview {
                let Some(row) = overview.visible().get((*line - 1) as usize) else {
                    return;
                };
                match self.catalog_detail {
                    CatalogDetail::Primary => {
                        let base = self.catalog_filter_base.as_ref().unwrap_or(overview);
                        let Some(referrers) = base.focus_plan_referrers(row) else {
                            return;
                        };
                        self.catalog = referrers;
                        self.catalog_detail = CatalogDetail::PlanReferencedBy;
                    }
                    CatalogDetail::PlanReferencedBy => {
                        let base = self.catalog_filter_base.as_ref().unwrap_or(overview);
                        let Some(dependencies) = base.focus_plan_dependencies(row) else {
                            return;
                        };
                        self.catalog = dependencies;
                        self.catalog_detail = CatalogDetail::Primary;
                    }
                    _ => return,
                }
                self.present_catalog_detail(1);
            } else if matches!(self.catalog, catalog::CatalogView::Ready { .. }) {
                self.reset_catalog_filter();
                self.plan_status_filter = !self.plan_status_filter;
                self.search_input.set_value("");
                self.state.revise();
                self.render_catalog();
                let _ = self.search_input.take_focus();
            }
            return;
        }
        let detail = match (section, self.graph_overview.is_some(), self.catalog_detail) {
            (Section::Decisions, false, _) => CatalogDetail::DecisionRecord,
            (Section::Verification, false, _) => CatalogDetail::VerificationRecords,
            (Section::DefaultPlan, false, _) => CatalogDetail::PlanDecisions,
            (Section::DefaultPlan, true, CatalogDetail::PlanDecisions) => CatalogDetail::PlanIssues,
            (Section::DefaultPlan, true, CatalogDetail::PlanIssues) => CatalogDetail::PlanDecisions,
            (Section::DefaultPlan, true, CatalogDetail::Primary) => CatalogDetail::PlanDesign,
            (Section::DefaultPlan, true, CatalogDetail::PlanDesign) => CatalogDetail::PlanChecks,
            (Section::DefaultPlan, true, CatalogDetail::PlanChecks) => CatalogDetail::Primary,
            (Section::Specifications, false, _) => CatalogDetail::SpecCriteria,
            (Section::Specifications, true, CatalogDetail::Primary) => CatalogDetail::SpecValues,
            (Section::Specifications, true, CatalogDetail::SpecValues) => CatalogDetail::Primary,
            (Section::Specifications, true, CatalogDetail::SpecCriteria) => {
                CatalogDetail::SpecRelated
            }
            (Section::Specifications, true, CatalogDetail::SpecRelated) => {
                CatalogDetail::SpecCriteria
            }
            _ => return,
        };
        let Some((overview, line)) = &self.graph_overview else {
            self.toggle_catalog_detail(index, presentation, detail);
            return;
        };
        let Some(row) = overview.visible().get((*line - 1) as usize) else {
            return;
        };
        self.catalog = self.source_outline_view(section, row, detail);
        self.catalog_detail = detail;
        self.present_catalog_detail(1);
    }

    pub(super) fn open_contract_mappings(&mut self, index: usize, presentation: u64) {
        if self.active_catalog() != Some(Section::Specifications)
            || self.graph_overview.is_none()
            || self.catalog_detail != CatalogDetail::Primary
            || !self.ax_revision_is(presentation)
        {
            return;
        }
        let Some(row) = self
            .catalog
            .visible()
            .get(index)
            .filter(|row| row.contract_slug.is_some())
        else {
            self.details
                .set_label("Select an authored contract to view its Covers rows.");
            return;
        };
        let mapped = self.source_outline_view(
            Section::Specifications,
            row,
            CatalogDetail::ContractMappings,
        );
        self.contract_overview = Some((
            std::mem::replace(&mut self.catalog, mapped),
            index as i32 + 1,
        ));
        self.catalog_detail = CatalogDetail::ContractMappings;
        self.present_catalog_detail(1);
    }

    fn source_outline_view(
        &self,
        section: Section,
        row: &catalog::Row,
        catalog_detail: CatalogDetail,
    ) -> catalog::CatalogView {
        if !self.is_fixture() {
            return catalog::CatalogView::Loading;
        }
        let (label, tooltip) = match section {
            Section::DefaultPlan if catalog_detail == CatalogDetail::PlanChecks => (
                "Verification Plan",
                Some("## 10. Verification Plan"),
            ),
            Section::DefaultPlan if catalog_detail == CatalogDetail::PlanDesign => (
                "Options Considered",
                Some("## 7. Options Considered"),
            ),
            Section::DefaultPlan if catalog_detail == CatalogDetail::PlanIssues => (
                "Risk · Fixture risk",
                Some("Risk · Fixture risk\nImpact · authored impact\nOwner · fixture owner"),
            ),
            Section::DefaultPlan if catalog_detail == CatalogDetail::PlanDecisions => (
                "Decision · Fixture choice",
                Some("Decision · Fixture choice\nRationale · recorded reason\nADR · ADR-0001"),
            ),
            Section::DefaultPlan => (
                "14. Recommended Next Step",
                Some("## 14. Recommended Next Step"),
            ),
            Section::RecordedEvidence => (
                "Line 1 · Evidence ID · fixture-record",
                Some("ID · fixture-record\nCommand · fixture-tool --check\nResult · recorded result"),
            ),
            Section::RecordedBatchRows => (
                "Line 3 · review 1 fixture reviewer rev detail",
                Some("review 1 fixture reviewer rev detail"),
            ),
            Section::CycleReadiness => (
                "Unavailable · landed · needs git (fixture)",
                Some("This status is not computed by the workspace and is never inferred."),
            ),
            Section::Specifications if catalog_detail == CatalogDetail::ContractMappings => (
                "Authored Covers row",
                Some("Covers · FIXTURE_CONTRACT\nTest · synthetic test reference"),
            ),
            Section::Specifications if catalog_detail == CatalogDetail::SpecRelated => (
                "Related ADRs · ADR-0001",
                Some("- **Related ADRs:** ADR-0001"),
            ),
            Section::Specifications if catalog_detail == CatalogDetail::SpecCriteria => (
                "Acceptance criterion · AC-1",
                Some("- [ ] AC-1: authored fixture wording"),
            ),
            Section::Specifications if catalog_detail == CatalogDetail::SpecValues => (
                "Data shapes",
                Some("## 6. Data shapes"),
            ),
            Section::Specifications => (
                "Contract · FIXTURE_CONTRACT",
                Some("Given · fixture input\nCheck · covered by authored fixture"),
            ),
            Section::Verification if catalog_detail == CatalogDetail::VerificationRecords => (
                "Increment Fixture",
                Some("### Increment Fixture · authored verification record"),
            ),
            Section::Verification => (
                "Gate · fixture check",
                Some("Command · fixture-tool --check\nExpected outcome · recorded output\nTrusted since · authored date"),
            ),
            Section::Api => ("Request contract", Some("## Request contract")),
            Section::Architecture => ("System boundary", Some("## System boundary")),
            Section::Data => ("Dataset fields", Some("## Dataset fields")),
            Section::Evaluations => ("Recorded observations", Some("## Recorded observations")),
            Section::Sessions => ("Paused state", None),
            Section::Decisions if catalog_detail == CatalogDetail::DecisionRecord => (
                "Context",
                Some("## Context"),
            ),
            _ => ("Amendment · Fixture revision", None),
        };
        let mut detail = catalog::Row::graph(row.path.clone(), label.into(), None);
        detail.record_metadata = tooltip.map(str::to_owned);
        if section == Section::Specifications && catalog_detail == CatalogDetail::Primary {
            detail.contract_slug = Some("FIXTURE_CONTRACT".into());
        }
        catalog::CatalogView::ready(vec![row.clone(), detail], false)
    }

    fn toggle_catalog_detail(
        &mut self,
        index: usize,
        presentation: u64,
        catalog_detail: CatalogDetail,
    ) {
        let section = self.active_catalog();
        if !self.ax_revision_is(presentation)
            || !section.is_some_and(|section| {
                section.has_source_outline()
                    || matches!(section, Section::KnowledgeGraph | Section::AuthoredPlanRows)
            })
        {
            return;
        }
        let line = if let Some((contracts, line)) = self.contract_overview.take() {
            self.catalog_detail = CatalogDetail::Primary;
            self.catalog = contracts;
            line
        } else if let Some((overview, line)) = self.graph_overview.take() {
            self.catalog_detail = CatalogDetail::Primary;
            self.catalog = overview;
            line
        } else {
            let focused = if section == Some(Section::AuthoredPlanRows) {
                self.catalog.visible().get(index).and_then(|row| {
                    self.catalog_filter_base
                        .as_ref()
                        .unwrap_or(&self.catalog)
                        .focus_plan_dependencies(row)
                })
            } else if let Some(section) = section.filter(|section| section.has_source_outline()) {
                self.catalog
                    .visible()
                    .get(index)
                    .map(|row| self.source_outline_view(section, row, catalog_detail))
            } else {
                self.catalog.focus_graph(index)
            };
            let Some(focused) = focused else { return };
            self.catalog_detail = catalog_detail;
            self.graph_overview = Some((
                std::mem::replace(&mut self.catalog, focused),
                index as i32 + 1,
            ));
            1
        };
        self.present_catalog_detail(line);
    }

    fn present_catalog_detail(&mut self, line: i32) {
        self.state.revise();
        self.render_catalog_rows(line);
        if self.records.visible_r() {
            let _ = self.records.take_focus();
        } else {
            let _ = self.graph_view.take_focus();
        }
    }

    pub(super) fn filter_graph(&mut self, query: String, presentation: u64) {
        if !self.ax_revision_is(presentation)
            || self.active_catalog() != Some(Section::KnowledgeGraph)
            || self.graph_overview.is_some()
            || query.len() > QUERY_BYTES
        {
            return;
        }
        let query = query.trim();
        if query.is_empty() {
            if let Some(base) = self.graph_filter_base.take() {
                self.catalog = base;
            }
        } else {
            let base = self.graph_filter_base.as_ref().unwrap_or(&self.catalog);
            let Some(filtered) = base.filter_graph(query) else {
                return;
            };
            if self.graph_filter_base.is_none() {
                self.graph_filter_base = Some(std::mem::replace(&mut self.catalog, filtered));
            } else {
                self.catalog = filtered;
            }
        }
        self.state.revise();
        self.render_catalog();
    }

    fn catalog_filter(&self, section: Section) -> Option<catalog::Filter> {
        if section == Section::AuthoredPlanRows && self.plan_status_filter {
            Some(catalog::Filter::PlanStatus)
        } else {
            section.catalog_filter()
        }
    }

    pub(super) fn filter_catalog(&mut self, query: String, presentation: u64) {
        if !self.ax_revision_is(presentation) || self.graph_overview.is_some() || query.len() > QUERY_BYTES
        {
            return;
        }
        let Some(field) = self
            .active_catalog()
            .and_then(|section| self.catalog_filter(section))
        else {
            return;
        };
        let query = query.trim();
        if query.is_empty() {
            let Some(base) = self.catalog_filter_base.take() else {
                return;
            };
            self.catalog = base;
        } else {
            let base = self.catalog_filter_base.as_ref().unwrap_or(&self.catalog);
            let Some(filtered) = base.filter(query, field) else {
                return;
            };
            if self.catalog_filter_base.is_none() {
                self.catalog_filter_base = Some(std::mem::replace(&mut self.catalog, filtered));
            } else {
                self.catalog = filtered;
            }
        }
        self.state.revise();
        self.render_catalog();
    }

    pub(super) fn record(&self, index: usize, presentation: u64) -> Option<&catalog::Row> {
        if !self.ax_revision_is(presentation) || self.active_catalog().is_none() {
            return None;
        }
        self.catalog
            .visible()
            .get(index)
            .filter(|row| !row.detail_only)
    }

    pub(super) fn fixture_record_unavailable(&mut self) {
        self.details.set_label("Fixture record source unavailable");
    }

    pub(super) fn focus_record(&mut self, index: usize, presentation: u64) {
        if self.record(index, presentation).is_some() && self.records.visible_r() {
            let line = index as i32 + 1;
            select_record_line(&mut self.records, line, &self.record_tooltips.borrow());
            let _ = self.records.take_focus();
        }
    }

    pub(super) fn is_fixture(&self) -> bool {
        #[cfg(feature = "plant-link-check")]
        return self.loader.is_none();
        #[cfg(not(feature = "plant-link-check"))]
        true
    }

    pub(super) fn is_search(&self) -> bool {
        self.state.section() == Some(Section::Search)
    }

    /// A submitted Search project query keeps its results while the panel is
    /// closed or hidden, so reopening shows them as they were (SPEC-0002
    /// REOPENED_SEARCH_SHOWS_ITS_KEPT_RESULTS_WHOLE).
    fn keeps_search(&self) -> bool {
        self.is_search() && self.submitted_query.is_some()
    }

    pub(super) fn is_recorded_usage(&self) -> bool {
        self.state.section() == Some(Section::RecordedUsage)
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn has_authored_source_offsets(&self) -> bool {
        matches!(
            self.state.section(),
            Some(Section::RecordedUsage | Section::AuthoredPlanRows)
        ) || (self
            .state
            .section()
            .is_some_and(Section::has_source_outline)
            && self.graph_overview.is_some())
    }

    fn active_catalog(&self) -> Option<Section> {
        let section = self.state.section()?;
        #[cfg(feature = "plant-link-check")]
        if let (Some(loader), Some(context)) = (&self.loader, self.shown.get()) {
            loader.plant(context)?;
        }
        if section == Section::Search {
            return Some(section);
        }
        if self.is_fixture() {
            return section.has_fixture_catalog().then_some(section);
        }
        #[cfg(feature = "plant-link-check")]
        return section.collection().map(|_| section);
        #[cfg(not(feature = "plant-link-check"))]
        None
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn use_plants(&mut self, plants: [crate::plant::Plant; 2]) {
        self.loader = Some(catalog_worker::Loader::new(plants));
        self.title.set_label("Project inspector · Read-only");
        self.refresh.show();
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn registered_mode(&mut self) {
        // The left sidebar is the always-present navigation here; the
        // collection browser opens only when a destination is chosen.
        self.state.wide_open = false;
        self.state.compact_open = false;
        self.loader = Some(catalog_worker::Loader::new([]));
        self.title.set_label("Project inspector");
        self.refresh.show();
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn set_registered_project(
        &mut self,
        project: ProjectId,
        path: String,
        status: String,
        plant: Option<crate::plant::Plant>,
    ) {
        self.registered.insert(project, (path, status));
        if let Some(loader) = &mut self.loader {
            if let Some(plant) = plant {
                loader.register_plant(project, plant);
            } else {
                loader.remove_plant(project);
            }
        }
        if self.state.project == Some(project) {
            self.refresh_catalog();
            self.render();
        }
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn remove_registered_project(&mut self, project: ProjectId) {
        self.registered.remove(&project);
        self.state.selection.remove(&project);
        if let Some(loader) = &mut self.loader {
            loader.remove_plant(project);
        }
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn refresh_catalog(&mut self) {
        self.state.parked_catalog = None;
        self.document_pages = None;
        self.reset_graph_views();
        self.reset_catalog_filter();
        if let Some(loader) = &mut self.loader {
            loader.select(None);
            self.catalog = catalog::CatalogView::Unavailable;
            self.overview_head = None;
            // An explicit refresh, or a change the Git watcher saw, re-reads the
            // HEAD too.
            self.plant_head = None;
            self.head_project = None;
            self.state.revise();
            self.render_catalog();
        }
    }

    #[cfg(all(feature = "plant-link-check", any(target_os = "macos", target_os = "linux", windows)))]
    pub(super) fn refresh_watched_catalog(&mut self, changes: &super::project_sync::Changes) {
        if !changes.refreshes_catalog(self.state.section().and_then(Section::collection)) {
            return;
        }
        if let Some(pages) = &mut self.document_pages {
            if let Some(loader) = &mut self.loader {
                loader.select(None);
                pages.stale();
                self.catalog = pages.view();
                self.state.revise();
                self.render_catalog();
                return;
            }
        }
        self.reset_graph_views();
        let filtered = self.reset_catalog_filter();
        let snapshot_visible = matches!(
            self.active_catalog(),
            Some(
                Section::KnowledgeGraph
                    | Section::Specifications
                    | Section::Decisions
                    | Section::AuthoredPlanRows
                    | Section::DefaultPlan
                    | Section::Sessions
                    | Section::Verification
                    | Section::Evaluations
                    | Section::Api
                    | Section::Architecture
                    | Section::Data
                    | Section::RecordedEvidence
                    | Section::RecordedBatchRows
                    | Section::CycleReadiness
            )
        );
        if let Some(loader) = &mut self.loader {
            loader.select(None);
            if snapshot_visible || filtered {
                // A delimited watch batch has reported a change. Retire
                // the previous presentation and its pending open events.
                self.catalog = catalog::CatalogView::Loading;
                self.state.revise();
                self.render_catalog();
            }
        }
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn has_selected_plant(&self, context: Context) -> bool {
        self.loader
            .as_ref()
            .and_then(|loader| loader.plant(context))
            .is_some()
    }

    #[cfg(all(feature = "plant-link-check", any(target_os = "macos", target_os = "linux", windows)))]
    pub(super) fn watch_target(
        &self,
        visible: bool,
    ) -> Option<(crate::plant::Plant, Option<crate::plant::Collection>)> {
        let context = self.shown.get()?;
        let plant = self.loader.as_ref()?.plant(context)?.clone();
        let collection = visible
            .then(|| self.active_catalog())
            .flatten()
            .and_then(|section| {
                if section == Section::Search {
                    Some(
                        self.search_scope
                            .collection()
                            .unwrap_or(crate::plant::Collection::Documents),
                    )
                } else {
                    section.collection()
                }
            });
        Some((plant, collection))
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn set_watch_unavailable(&mut self, unavailable: bool) {
        if self.watch_unavailable == unavailable {
            return;
        }
        self.watch_unavailable = unavailable;
        self.refresh.set_tooltip(if unavailable {
            "Live notices unavailable. Reload this list from the project folder to see changes."
        } else {
            REFRESH_TOOLTIP
        });
        self.render_catalog_status();
    }

    #[cfg(all(feature = "plant-link-check", any(target_os = "macos", target_os = "linux", windows)))]
    pub(super) fn set_git_watch_unavailable(&mut self, unavailable: bool) {
        if self.git_watch_unavailable != unavailable {
            self.git_watch_unavailable = unavailable;
            self.render_catalog_status();
        }
    }

    fn cancel_catalog(&mut self) {
        self.state.parked_catalog = None;
        self.document_pages = None;
        self.reset_graph_views();
        self.reset_catalog_filter();
        self.plan_status_filter = false;
        self.submitted_query = None;
        if self.fixture_search_due.take().is_some() {
            app::remove_timeout2(wake_fixture_search);
        }
        #[cfg(feature = "plant-link-check")]
        if let Some(loader) = &mut self.loader {
            loader.select(None);
            self.catalog = catalog::CatalogView::Unavailable;
            self.overview_head = None;
        }
    }

    fn reset_graph_views(&mut self) -> bool {
        self.contract_overview = None;
        self.catalog_detail = CatalogDetail::Primary;
        let mut changed = false;
        if let Some((overview, _)) = self.graph_overview.take() {
            self.catalog = overview;
            changed = true;
        }
        if let Some(base) = self.graph_filter_base.take() {
            self.catalog = base;
            self.search_input.set_value("");
            changed = true;
        }
        changed
    }

    fn reset_catalog_filter(&mut self) -> bool {
        let Some(base) = self.catalog_filter_base.take() else {
            return false;
        };
        self.catalog = base;
        self.search_input.set_value("");
        true
    }

    pub(super) fn edit_search(&mut self, query: &str) {
        if self.state.section() == Some(Section::Search)
            && self.submitted_query.as_deref() != Some(query)
        {
            self.cancel_catalog();
            self.catalog = catalog::CatalogView::Unavailable;
            self.state.revise();
            self.render_catalog();
        }
    }

    pub(super) fn set_search_scope(&mut self, scope: SearchScope, presentation: u64) {
        if !self.ax_revision_is(presentation) || self.state.section() != Some(Section::Search) {
            self.search_scope_choice
                .set_value(self.search_scope.index());
            return;
        }
        if self.search_scope == scope {
            return;
        }
        self.search_scope = scope;
        self.cancel_catalog();
        self.catalog = catalog::CatalogView::Unavailable;
        self.state.revise();
        self.render_catalog();
    }

    pub(super) fn submit_search(&mut self, query: String) {
        if self.state.section() != Some(Section::Search) {
            return;
        }
        self.cancel_catalog();
        self.submitted_query = Some(query.clone());
        self.catalog = if query.is_empty() || query.len() > QUERY_BYTES {
            catalog::CatalogView::Failed
        } else {
            if self.is_fixture() {
                let delay = Duration::from_millis(650);
                self.fixture_search_due = Some(Instant::now() + delay);
                app::add_timeout2(delay.as_secs_f64(), wake_fixture_search);
            }
            catalog::CatalogView::Loading
        };
        self.state.revise();
        self.render_catalog();
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn search_query(&self) -> Option<&str> {
        self.submitted_query.as_deref().filter(|_| self.is_search())
    }

    pub(super) fn update_catalog(&mut self, visible: bool, parked_context: Option<Context>) {
        if self.shown.get().is_none() {
            // No context: the catalog, its filter and a submitted search stay
            // as they are, unused, for the context's return (`set_context`).
            return;
        }
        if visible {
            self.state.parked_catalog = None;
        } else if self.state.keeps_parked_catalog(parked_context) || self.keeps_search() {
            // The compact Reader temporarily replaced the collection, or a
            // submitted search keeps its results for the next open.
            return;
        } else if self.state.parked_catalog.is_some() {
            self.cancel_catalog();
        }
        #[cfg(feature = "plant-link-check")]
        if self.loader.is_some() && self.state.section() == Some(Section::Documents) {
            if visible && self.active_catalog() == Some(Section::Documents) {
                if self.document_pages.is_none() {
                    let pages = document_pages::Pages::default();
                    self.catalog = pages.view();
                    self.document_pages = Some(pages);
                    self.state.revise();
                    self.render_catalog();
                }
            } else if self.document_pages.take().is_some() {
                self.state.revise();
                self.catalog = catalog::CatalogView::Unavailable;
                self.render_catalog();
            }
        }
        if visible
            && self
                .fixture_search_due
                .is_some_and(|deadline| Instant::now() >= deadline)
        {
            self.fixture_search_due = None;
            if let Some(query) = &self.submitted_query {
                self.catalog = catalog::CatalogView::fixture_search(query, self.search_scope);
                self.state.revise();
                self.render_catalog();
            }
        }
        #[cfg(feature = "plant-link-check")]
        let selected = self
            .shown
            .get()
            .zip(self.active_catalog())
            .filter(|_| visible)
            .and_then(|(context, section)| {
                if section == Section::Documents {
                    self.document_pages
                        .as_ref()
                        .filter(|pages| pages.can_request())
                        .map(|pages| catalog_worker::Request::Documents(context, pages.request()))
                } else if section == Section::Search {
                    self.submitted_query
                        .as_ref()
                        .filter(|query| crate::document_search::validate_query(query).is_ok())
                        .map(|query| {
                            catalog_worker::Request::Search(
                                context,
                                query.clone(),
                                self.search_scope,
                            )
                        })
                } else {
                    let outline = if let Some((contracts, line)) = &self.contract_overview {
                        let row = contracts.visible().get(usize::try_from(line - 1).ok()?)?;
                        Some(catalog_worker::SourceOutline::ContractMappings(
                            row.contract_slug.clone()?,
                            row.offset?,
                        ))
                    } else {
                        catalog_worker::SourceOutline::for_section(section, self.catalog_detail)
                    };
                    if let Some((outline, (overview, line))) =
                        outline.zip(self.graph_overview.as_ref())
                    {
                        let row = overview.visible().get(usize::try_from(line - 1).ok()?)?;
                        return Some(catalog_worker::Request::SourceOutline(
                            context,
                            outline,
                            (row.path.clone(), row.version?),
                        ));
                    }
                    if section.retains_outline_catalog()
                        && matches!(self.catalog, catalog::CatalogView::Ready { .. })
                    {
                        return None;
                    }
                    if matches!(section, Section::Specifications | Section::Decisions) {
                        let records = self.catalog.page_records();
                        if !records.is_empty() {
                            return Some(catalog_worker::Request::Metadata(
                                context, section, records,
                            ));
                        }
                        if self.catalog_filter_base.is_some() {
                            return None;
                        }
                    }
                    Some(catalog_worker::Request::Collection(context, section))
                }
            });
        #[cfg(feature = "plant-link-check")]
        let selected = selected.or_else(|| {
            let context = self.shown.get()?;
            (self.head_project != Some(context.project)
                && self
                    .loader
                    .as_ref()
                    .is_some_and(|loader| loader.plant(context).is_some()))
            .then_some(catalog_worker::Request::Head(context))
        });
        #[cfg(feature = "plant-link-check")]
        if let Some(loader) = &mut self.loader {
            let loading = selected.is_some();
            let selection_changed = loader.select(selected);
            let completed = loader.poll();
            let mut selected_line = 1;
            if let Some(catalog_worker::Completion::Documents(page)) = completed {
                if let Some(pages) = &mut self.document_pages {
                    if let Some(page) = page {
                        pages.accept(
                            page.records.into_iter().map(Into::into).collect(),
                            page.more,
                            page.incomplete,
                        );
                    } else {
                        pages.stale();
                    }
                    self.catalog = pages.view();
                    self.state.revise();
                    self.render_catalog();
                }
                return;
            }
            if let Some(catalog_worker::Completion::Head(head)) = completed {
                self.plant_head = head;
                self.head_project = self.shown.get().map(|context| context.project);
                return;
            }
            if self.document_pages.is_some() {
                return;
            }
            if self
                .state
                .section()
                .is_some_and(Section::has_source_outline)
                && self.graph_overview.is_some()
            {
                if let Some(catalog_worker::Completion::SourceOutline(view)) = completed {
                    let back_focused = self.graph_view.has_focus();
                    self.catalog = view;
                    self.state.revise();
                    self.render_catalog();
                    if back_focused {
                        let _ = self.graph_view.take_focus();
                    }
                }
                return;
            }
            if let Some(catalog_worker::Completion::Metadata(records, labels)) = completed {
                if let Some(base) = &mut self.catalog_filter_base {
                    base.cache_metadata(&records, &labels);
                }
                if self.catalog.apply_page_metadata(&records, labels) {
                    self.render_catalog_rows(self.records.value().max(1));
                }
                return;
            }
            if let Some(catalog_worker::Completion::List((mut view, head))) = completed {
                let changed_graph = self.reset_graph_views();
                let changed_filter = self.reset_catalog_filter();
                let current = usize::try_from(self.records.value() - 1)
                    .ok()
                    .and_then(|index| self.catalog.visible().get(index));
                if let Some(row) = current {
                    selected_line = view.reveal(row).unwrap_or(1);
                }
                if let Some(head) = &head {
                    // `GitHead` is shared with the reader and is not `Clone`.
                    self.plant_head = Some(match head {
                        crate::plant::GitHead::Branch(branch) => {
                            crate::plant::GitHead::Branch(branch.clone())
                        }
                        crate::plant::GitHead::Detached(oid) => {
                            crate::plant::GitHead::Detached(oid.clone())
                        }
                    });
                    self.head_project = self.shown.get().map(|context| context.project);
                }
                self.overview_head = head;
                if self.catalog == view && !changed_graph && !changed_filter {
                    self.render_catalog_status();
                    return;
                }
                self.catalog = view;
                // The first metadata page becomes requestable only after the
                // path listing completes, even when the terminal is idle.
                if matches!(
                    self.state.section(),
                    Some(Section::Specifications | Section::Decisions)
                ) && !self.catalog.visible().is_empty()
                {
                    app::awake();
                }
            } else if selection_changed {
                if visible
                    && !loading
                    && (self.catalog_filter_base.is_some()
                        || (self
                            .state
                            .section()
                            .is_some_and(Section::retains_outline_catalog)
                            && matches!(self.catalog, catalog::CatalogView::Ready { .. })))
                {
                    return;
                }
                if loading && matches!(self.catalog, catalog::CatalogView::Ready { .. }) {
                    return;
                }
                self.overview_head = None;
                self.reset_graph_views();
                self.reset_catalog_filter();
                self.catalog = if loading {
                    catalog::CatalogView::Loading
                } else {
                    catalog::CatalogView::Unavailable
                };
            } else {
                return;
            }
            self.state.revise();
            self.render_catalog_rows(selected_line);
        }
        #[cfg(not(feature = "plant-link-check"))]
        let _ = visible;
    }

    fn node_id(&self, slot: u64) -> Option<NodeId> {
        let offset = self
            .state
            .presentation
            .checked_mul(NODES_PER_PRESENTATION)?
            .checked_add(slot)?;
        (offset < NODE_BASE).then(|| NodeId(NODE_BASE + offset))
    }

    pub(super) fn ax_append(
        &self,
        nodes: &mut Vec<(NodeId, Node)>,
        focus: &mut NodeId,
    ) -> Option<NodeId> {
        if !self.panel.visible_r() || !self.panel.active_r() {
            return None;
        }
        let root = self.node_id(0)?;
        let project_id = self.node_id(1)?;
        let list_id = self.node_id(2)?;
        let details_id = self.node_id(3)?;
        let mut project = Node::new(Role::Heading);
        project.set_label(self.project.label());
        project.set_level(2);
        project.set_bounds(widget_bounds(&self.project));
        let mut details = Node::new(Role::Label);
        let detail = if self.overview_details.visible_r() {
            &self.overview_details
        } else {
            &self.details
        };
        let detail_label = if self.overview_details.visible_r() {
            detail.tooltip().unwrap_or_else(|| detail.label())
        } else {
            detail.label()
        };
        details.set_label(detail_label);
        details.set_bounds(widget_bounds(detail));
        let mut children = vec![project_id];
        nodes.push((project_id, project));
        if let Some(selected) = self.state.section() {
            let mut list = Node::new(Role::ListBox);
            list.set_label("Project engineering navigation");
            list.set_bounds(widget_bounds(&self.navigation));
            let mut options = Vec::new();
            for (index, (label, section)) in NAVIGATION.iter().enumerate() {
                let id = self.node_id(NAVIGATION_START + index as u64)?;
                let mut option = if let Some(section) = section {
                    let mut node = Node::new(Role::ListBoxOption);
                    node.set_selected(*section == selected);
                    node.add_action(Action::Click);
                    node.add_action(Action::Focus);
                    if *section == selected && self.has_focus() {
                        *focus = id;
                    }
                    node
                } else {
                    Node::new(Role::Label)
                };
                option.set_label(label.trim_start_matches("@b").trim());
                options.push(id);
                nodes.push((id, option));
            }
            list.set_children(options);
            children.push(list_id);
            nodes.push((list_id, list));
        }
        if self.search_controls.visible_r() {
            let query_id = self.node_id(SEARCH_QUERY_NODE)?;
            let submit_id = self.node_id(SEARCH_SUBMIT_NODE)?;
            let mut query = Node::new(Role::TextInput);
            query.set_label(match self.query_mode.get() {
                QueryMode::Search => "Project search text",
                QueryMode::Graph => "Node label or source path",
                QueryMode::Paths => "Loaded relative path filter",
                QueryMode::PlanRows => "Loaded plan caption filter",
            });
            query.set_value(self.search_input.value());
            query.set_bounds(widget_bounds(&self.search_input));
            query.add_action(Action::Focus);
            nodes.push((query_id, query));
            children.push(query_id);
            // Only a project search has a submit button; the filters apply as typed.
            if self.search_submit.visible_r() {
                let mut submit = Node::new(Role::Button);
                submit.set_label(self.search_submit.label().as_str());
                submit.set_bounds(widget_bounds(&self.search_submit));
                submit.add_action(Action::Click);
                nodes.push((submit_id, submit));
                children.push(submit_id);
            }
            if self.search_input.has_focus() {
                *focus = query_id;
            }
            if self.search_submit.has_focus() {
                *focus = submit_id;
            }
        }
        if self.records.visible_r() {
            let record_list_id = self.node_id(RECORD_LIST_NODE)?;
            let mut list = Node::new(Role::ListBox);
            list.set_label("Collection records");
            list.set_bounds(widget_bounds(&self.records));
            let mut records = Vec::new();
            for (index, path) in self.catalog.visible().iter().enumerate() {
                let id = self.node_id(FIRST_RECORD_NODE + index as u64)?;
                let selected = self.records.value() == index as i32 + 1;
                let mut record = Node::new(Role::ListBoxOption);
                record.set_label(record_name(path));
                record.set_selected(selected);
                record.add_action(Action::Focus);
                record.add_action(Action::Click);
                if selected && self.records.has_focus() {
                    *focus = id;
                }
                records.push(id);
                nodes.push((id, record));
            }
            list.set_children(records);
            children.push(record_list_id);
            nodes.push((record_list_id, list));
            for (slot, button) in [
                (PREVIOUS_PAGE_NODE, &self.previous_page),
                (NEXT_PAGE_NODE, &self.next_page),
            ] {
                if !button.visible_r() {
                    continue;
                }
                let id = self.node_id(slot)?;
                let mut page = Node::new(Role::Button);
                page.set_label(format!("{} record page", button.label()));
                page.set_bounds(widget_bounds(button));
                if button.active_r() {
                    page.add_action(Action::Click);
                    if button.has_focus() {
                        *focus = id;
                    }
                } else {
                    page.set_disabled();
                }
                children.push(id);
                nodes.push((id, page));
            }
        }
        children.push(details_id);
        nodes.push((details_id, details));
        let mut group = Node::new(Role::Group);
        group.set_label(if self.is_fixture() {
            "Project inspector · Fixture"
        } else {
            "Project inspector · Read-only"
        });
        #[cfg(feature = "plant-link-check")]
        if self.refresh.visible_r() {
            let id = self.node_id(REFRESH_NODE)?;
            let mut refresh = Node::new(Role::Button);
            refresh.set_label("Refresh project");
            if let Some(tooltip) = self.refresh.tooltip() {
                refresh.set_description(tooltip);
            }
            refresh.set_bounds(widget_bounds(&self.refresh));
            refresh.add_action(Action::Click);
            if self.refresh.has_focus() {
                *focus = id;
            }
            children.push(id);
            nodes.push((id, refresh));
        }
        group.set_bounds(widget_bounds(&self.panel));
        group.set_children(children);
        nodes.push((root, group));
        Some(root)
    }

    pub(super) fn ax_revision_is(&self, revision: u64) -> bool {
        self.state.presentation == revision
    }

    pub(super) fn ax_event(&self, request: &ActionRequest) -> Option<(Context, u64, Event)> {
        if !self.panel.visible_r()
            || !self.panel.active_r()
            || !matches!(request.action, Action::Click | Action::Focus)
        {
            return None;
        }
        let context = self.shown.get()?;
        #[cfg(feature = "plant-link-check")]
        if self.refresh.visible_r()
            && request.action == Action::Click
            && self.node_id(REFRESH_NODE) == Some(request.target)
        {
            return Some((context, self.state.presentation, Event::Refresh));
        }
        if self.is_search() && self.search_controls.visible_r() {
            if request.action == Action::Click
                && self.node_id(SEARCH_SUBMIT_NODE) == Some(request.target)
            {
                return Some((
                    context,
                    self.state.presentation,
                    Event::SearchSubmit(self.search_input.value()),
                ));
            }
            if request.action == Action::Focus
                && self.node_id(SEARCH_QUERY_NODE) == Some(request.target)
            {
                return Some((
                    context,
                    self.state.presentation,
                    Event::Select(Section::Search),
                ));
            }
        }
        if self.active_catalog().is_some() {
            let revision = self.state.presentation;
            if request.action == Action::Click {
                if self.node_id(PREVIOUS_PAGE_NODE) == Some(request.target)
                    && self.previous_page.active_r()
                {
                    return Some((context, revision, Event::Page(-1, revision)));
                }
                if self.node_id(NEXT_PAGE_NODE) == Some(request.target) && self.next_page.active_r()
                {
                    return Some((context, revision, Event::Page(1, revision)));
                }
            }
            for index in 0..self.catalog.visible().len() {
                if self.node_id(FIRST_RECORD_NODE + index as u64) == Some(request.target) {
                    let event = if request.action == Action::Focus {
                        Event::FocusRecord(index, revision)
                    } else {
                        Event::OpenRecord(index, revision)
                    };
                    return Some((context, revision, event));
                }
            }
        }
        NAVIGATION
            .iter()
            .enumerate()
            .find_map(|(index, (_, section))| {
                if self.node_id(NAVIGATION_START + index as u64) == Some(request.target) {
                    section
                        .map(|section| (context, self.state.presentation, Event::Select(section)))
                } else {
                    None
                }
            })
    }

    fn render(&mut self) {
        if let (Some(project), Some(section)) = (self.state.project, self.state.section()) {
            #[cfg(feature = "plant-link-check")]
            let name = self
                .loader
                .as_ref()
                .zip(self.shown.get())
                .and_then(|(loader, context)| loader.plant(context))
                .map(|plant| plant.name.replace(char::is_control, " "));
            #[cfg(feature = "plant-link-check")]
            self.project.set_label(
                name.as_deref()
                    .or_else(|| self.registered.get(&project).map(|(path, _)| path.as_str()))
                    .unwrap_or_else(|| project.label()),
            );
            #[cfg(not(feature = "plant-link-check"))]
            self.project.set_label(project.label());
            self.navigation.activate();
            self.navigation.select(section.line());
            self.selected_line.set(section.line());
            self.navigation.make_visible(section.line());
            let registered_status = self
                .registered
                .get(&project)
                .map(|(_, status)| status.as_str());
            self.details.set_label(
                registered_status
                    .filter(|status| !status.is_empty())
                    .unwrap_or_else(|| section.details()),
            );
        } else {
            self.project.set_label("No console selected");
            self.navigation.deactivate();
            self.details
                .set_label("Open a project from Projects or start a New terminal.");
        }
        self.render_catalog();
    }

    fn overview_metadata(&self) -> String {
        #[cfg(feature = "plant-link-check")]
        if let Some(plant) = self
            .loader
            .as_ref()
            .zip(self.shown.get())
            .and_then(|(loader, context)| loader.plant(context))
        {
            let version: String = plant
                .version
                .chars()
                .take(80)
                .map(|ch| if ch.is_control() { ' ' } else { ch })
                .collect();
            let version = version.trim();
            if !version.is_empty() && version != "unavailable" {
                return format!("Recorded CYPRESS version: {version}");
            }
        }
        "CYPRESS version unavailable".into()
    }

    fn overview_head_label(&self) -> String {
        if self.is_fixture() && self.state.project == Some(ProjectId::Alpha) {
            return "Recorded HEAD branch: fixture/example".into();
        }
        #[cfg(feature = "plant-link-check")]
        match &self.overview_head {
            Some(crate::plant::GitHead::Branch(branch)) => {
                return format!("Recorded HEAD branch: {branch}");
            }
            Some(crate::plant::GitHead::Detached(oid)) => {
                return format!("Recorded detached HEAD: {oid}");
            }
            None => {}
        }
        if matches!(self.catalog, catalog::CatalogView::Loading) {
            return "Reading Git HEAD…".into();
        }
        "Recorded Git HEAD unavailable".into()
    }

    fn fit_overview_details(&mut self) {
        let width = self.overview_details.w().saturating_sub(8);
        if !self.overview_details.visible() || width <= 0 || self.overview_width == width {
            return;
        }
        let Some(description) = self.overview_details.tooltip() else {
            return;
        };
        self.overview_width = width;
        fltk::draw::set_font(
            self.overview_details.label_font(),
            self.overview_details.label_size(),
        );
        let visible = fit_overview_label(&description, width, |line| {
            fltk::draw::measure(line, false).0
        });
        self.overview_details.set_label(&visible);
    }

    fn render_catalog_status(&mut self) {
        self.details.set_tooltip("");
        let section = self.active_catalog();
        let searching = section == Some(Section::Search);
        if searching {
            self.search_scope_choice
                .set_value(self.search_scope.index());
            self.search_scope_controls.show();
        } else {
            self.search_scope_controls.hide();
        }
        if self.state.embedded {
            let outline = matches!(
                section,
                Some(
                    Section::Api | Section::Architecture | Section::Data | Section::Evaluations
                )
            ) && self.catalog.visible().iter().any(|row| row.offset.is_some());
            let caption = if outline {
                "OUTLINE"
            } else {
                section.map_or("", list_caption)
            };
            self.title.set_label(caption);
        }
        let graph_filtering =
            section == Some(Section::KnowledgeGraph) && self.graph_overview.is_none();
        let filter = section
            .and_then(|section| self.catalog_filter(section))
            .filter(|_| self.graph_overview.is_none());
        self.query_mode.set(match filter {
            Some(catalog::Filter::Path) => QueryMode::Paths,
            Some(catalog::Filter::PlanCaption | catalog::Filter::PlanStatus) => QueryMode::PlanRows,
            None if graph_filtering => QueryMode::Graph,
            None => QueryMode::Search,
        });
        if section == Some(Section::Overview) {
            self.overview_details.show();
            self.details.hide();
        } else {
            self.overview_details.hide();
            self.details.show();
        }
        if searching || graph_filtering || filter.is_some() {
            self.search_submit
                .set_label(query_submit_label(self.query_mode.get(), self.plan_status_filter));
            let (hint, tooltip) = query_hint(self.query_mode.get(), self.plan_status_filter);
            self.search_input.set_tooltip(tooltip);
            *self.search_hint.borrow_mut() = hint.to_owned();
            // Filters apply as the text changes; only a project search needs its button.
            if self.query_mode.get() == QueryMode::Search {
                self.search_submit.show();
            } else {
                self.search_submit.hide();
            }
            self.search_controls.redraw();
            if filter.is_some() && !matches!(self.catalog, catalog::CatalogView::Ready { .. }) {
                self.search_controls.deactivate();
            } else {
                self.search_controls.activate();
            }
            self.search_controls.show();
        } else {
            self.search_controls.hide();
        }
        if let Some(section) = section {
            let name = if searching {
                "Search"
            } else if self.is_fixture() && section == Section::Decisions {
                "Fixture records"
            } else {
                section.catalog_name()
            };
            if let Some(pages) = &self.document_pages {
                self.details.set_label(&pages.status());
            } else if searching && self.submitted_query.is_none() {
                self.details.set_label(if self.search_input.value().is_empty() {
                    "Enter text to search this project."
                } else {
                    "Press Enter to search for this text."
                });
            } else if searching
                && self
                    .submitted_query
                    .as_ref()
                    .is_some_and(|query| query.is_empty() || query.len() > QUERY_BYTES)
            {
                self.details.set_label("Enter 1–512 UTF-8 bytes.");
            } else {
                let status = filter
                    .filter(|_| self.catalog_filter_base.is_some())
                    .map_or_else(
                        || self.catalog.status(name),
                        |field| self.catalog.filter_status(field),
                    );
                let status = if searching {
                    format!("{status} · {}", self.search_scope.label())
                } else {
                    status
                };
                if section == Section::Overview {
                    let metadata = self.overview_metadata();
                    let head = self.overview_head_label();
                    let status = if matches!(
                        self.catalog,
                        catalog::CatalogView::Ready {
                            incomplete: true,
                            ..
                        }
                    ) {
                        "\nOverview records incomplete".to_owned()
                    } else if self.catalog.visible().is_empty() {
                        format!("\n{status}")
                    } else {
                        String::new()
                    };
                    let description =
                        format!("{metadata}\nWorking tree status unavailable\n{head}{status}");
                    #[cfg(feature = "plant-link-check")]
                    let description = if self.git_watch_unavailable && !self.watch_unavailable {
                        format!("{description}\nHEAD watch unavailable · Use Refresh")
                    } else {
                        description
                    };
                    self.overview_details.set_tooltip(&description);
                    self.overview_width = 0;
                } else {
                    if section.has_source_outline() && self.graph_overview.is_some() {
                        let (name, empty) = match section {
                            Section::Decisions
                                if self.catalog_detail == CatalogDetail::DecisionRecord =>
                            {
                                (
                                    "Authored decision record",
                                    "No authored decision record sections",
                                )
                            }
                            Section::DefaultPlan
                                if self.catalog_detail == CatalogDetail::PlanChecks =>
                            {
                                (
                                    "Authored verification plan and done criteria",
                                    "No authored verification plan or done criteria",
                                )
                            }
                            Section::DefaultPlan
                                if self.catalog_detail == CatalogDetail::PlanDesign =>
                            {
                                (
                                    "Authored options and architecture",
                                    "No authored plan options or architecture",
                                )
                            }
                            Section::DefaultPlan
                                if self.catalog_detail == CatalogDetail::PlanIssues =>
                            {
                                (
                                    "Authored plan risks and questions",
                                    "No authored plan risk or question rows",
                                )
                            }
                            Section::DefaultPlan
                                if self.catalog_detail == CatalogDetail::PlanDecisions =>
                            {
                                ("Authored plan decisions", "No authored plan decision rows")
                            }
                            Section::DefaultPlan => {
                                ("Authored plan handoff", "No authored plan handoff sections")
                            }
                            Section::RecordedEvidence => (
                                "Authored evidence records",
                                "No authored evidence records in this ledger",
                            ),
                            Section::RecordedBatchRows => (
                                "Authored batch rows",
                                "No authored batch rows in this record",
                            ),
                            Section::CycleReadiness => (
                                "Cycle export (authored facts only)",
                                "The export returned nothing for this unit",
                            ),
                            Section::Specifications
                                if self.catalog_detail == CatalogDetail::SpecRelated =>
                            {
                                (
                                    "Authored specification relationships",
                                    "No authored relationship fields in specification metadata",
                                )
                            }
                            Section::Specifications
                                if self.catalog_detail == CatalogDetail::ContractMappings =>
                            {
                                (
                                    "Authored test mappings",
                                    "No authored Covers rows name this contract",
                                )
                            }
                            Section::Specifications
                                if self.catalog_detail == CatalogDetail::SpecValues =>
                            {
                                (
                                    "Authored declared values and data shapes",
                                    "No authored declared values or data shapes",
                                )
                            }
                            Section::Specifications
                                if self.catalog_detail == CatalogDetail::SpecCriteria =>
                            {
                                (
                                    "Authored acceptance criteria and test design",
                                    "No supported authored criteria or test-design entries",
                                )
                            }
                            Section::Specifications => (
                                "Authored contracts and failure modes",
                                "No supported authored contracts or failure modes",
                            ),
                            Section::Verification
                                if self.catalog_detail == CatalogDetail::VerificationRecords =>
                            {
                                (
                                    "Authored verification records",
                                    "No authored per-increment verification records",
                                )
                            }
                            Section::Verification => (
                                "Authored verification gates",
                                "No supported authored gate table rows",
                            ),
                            Section::Api => (
                                "Authored API structure",
                                "No authored headings, table rows, or examples",
                            ),
                            Section::Architecture => (
                                "Authored architecture structure",
                                "No authored headings, table rows, or examples",
                            ),
                            Section::Evaluations => (
                                "Authored evaluation structure",
                                "No authored headings, table rows, or examples",
                            ),
                            Section::Data => (
                                "Authored data structure",
                                "No authored headings, table rows, or examples",
                            ),
                            Section::Sessions => {
                                ("Authored session handoff", "No authored handoff sections")
                            }
                            _ => (
                                "Authored references and amendments",
                                "No authored reference or amendment sections",
                            ),
                        };
                        let label = match &self.catalog {
                            catalog::CatalogView::Loading => format!("Reading {name}…"),
                            catalog::CatalogView::Failed | catalog::CatalogView::Unavailable => {
                                format!("{name} unavailable · Back or Refresh")
                            }
                            catalog::CatalogView::Ready {
                                paths,
                                incomplete: true,
                                ..
                            } if self.catalog_detail == CatalogDetail::ContractMappings
                                && paths.iter().all(|row| row.record_metadata.is_none()) =>
                            {
                                "Covers mapping incomplete or unavailable · Open source".into()
                            }
                            catalog::CatalogView::Ready {
                                paths,
                                incomplete: false,
                                ..
                            } if paths.len() == 1
                                || (self.catalog_detail == CatalogDetail::PlanDecisions
                                    && paths.iter().all(|row| row.record_metadata.is_none())) =>
                            {
                                empty.into()
                            }
                            catalog::CatalogView::Ready {
                                paths,
                                incomplete: true,
                                ..
                            } if self.catalog_detail == CatalogDetail::PlanDecisions
                                && paths.len() <= 2 =>
                            {
                                "Decision table incomplete or ambiguous · Open plan source".into()
                            }
                            catalog::CatalogView::Ready {
                                paths,
                                incomplete: true,
                                ..
                            } if self.catalog_detail == CatalogDetail::VerificationRecords
                                && paths.len() == 1 =>
                            {
                                "Verification records incomplete · Open runbook source".into()
                            }
                            catalog::CatalogView::Ready {
                                paths,
                                incomplete: true,
                                ..
                            } if section == Section::Verification && paths.len() == 1 => {
                                "Gate table incomplete or ambiguous · Open runbook source".into()
                            }
                            _ if section == Section::CycleReadiness => format!(
                                "{}\nNot a readiness result · Unavailable items are listed · Enter opens source",
                                self.catalog.status(name),
                            ),
                            _ if section == Section::RecordedBatchRows => format!(
                                "{}\nHover for raw row · Enter opens source",
                                self.catalog.status(name),
                            ),
                            _ if matches!(
                                section,
                                Section::Specifications | Section::Verification
                            ) =>
                            {
                                format!(
                                    "{}\nHover for fields · Enter opens source",
                                    self.catalog.status(name),
                                )
                            }
                            _ => format!("{}\nEnter opens source", self.catalog.status(name)),
                        };
                        self.details.set_label(&label);
                    } else if matches!(section, Section::Specifications | Section::Decisions) {
                        let rows = self.catalog.visible();
                        let fields = if rows.is_empty() {
                            ""
                        } else if rows.iter().any(|row| row.record_metadata.is_none()) {
                            "\nReading recorded fields…"
                        } else {
                            "\nLast-read metadata · Enter to open source"
                        };
                        self.details.set_label(&format!("{status}{fields}"));
                    } else if section == Section::AuthoredPlanRows && self.graph_overview.is_some()
                    {
                        let name = match self.catalog_detail {
                            CatalogDetail::PlanReferencedBy => "Rows referencing selected ID",
                            _ => "Authored dependencies",
                        };
                        let status = self.catalog.status(name);
                        self.details
                            .set_label(&format!("{status}\nEnter to open source"));
                    } else if section == Section::AuthoredPlanRows {
                        let label = match &self.catalog {
                            _ if self.catalog_filter_base.is_some() => status,
                            catalog::CatalogView::Unavailable => {
                                "Default plan file unavailable".into()
                            }
                            catalog::CatalogView::Loading => "Reading authored plan rows…".into(),
                            catalog::CatalogView::Failed => {
                                "Unable to read authored plan rows".into()
                            }
                            catalog::CatalogView::Ready {
                                paths,
                                incomplete: false,
                                ..
                            } if paths.is_empty() => "No authored plan entries in section 9".into(),
                            catalog::CatalogView::Ready {
                                paths,
                                incomplete: true,
                                ..
                            } if paths.is_empty() => "Incomplete or ambiguous section 9".into(),
                            _ => status,
                        };
                        self.details.set_label(&format!(
                            "{label}\nAuthored values · Readiness unavailable\nLast scan · Refresh to recheck"
                        ));
                        self.details.set_tooltip(
                            "Section 9 of docs/graph/plans/grill.md. Enter opens the source row. Default plan file opens the full document.",
                        );
                    } else if matches!(
                        section,
                        Section::RecordedBatchRows | Section::CycleReadiness
                    ) {
                        let description = match &self.catalog {
                            catalog::CatalogView::Unavailable => {
                                "Batch record directory unavailable".into()
                            }
                            catalog::CatalogView::Loading => {
                                "Looking for authored batch records…".into()
                            }
                            catalog::CatalogView::Failed => {
                                "Unable to list authored batch records".into()
                            }
                            catalog::CatalogView::Ready {
                                paths,
                                incomplete: false,
                                ..
                            } if paths.is_empty() => {
                                "No batch-record.txt files in direct plan units".into()
                            }
                            _ => status,
                        };
                        self.details
                            .set_label(&format!("{description}\nLast scan · Refresh to recheck"));
                    } else if section == Section::RecordedEvidence {
                        let detail = match &self.catalog {
                            catalog::CatalogView::Ready {
                                paths,
                                incomplete: false,
                                ..
                            } if paths.is_empty() => {
                                "\nNo ledger in docs/graph/plans/<unit>/\nLast scan · Refresh to recheck"
                            }
                            catalog::CatalogView::Ready { paths, .. } if !paths.is_empty() => {
                                "\nRecorded values · Enter to open\nLast scan · Refresh to recheck"
                            }
                            _ => "",
                        };
                        self.details.set_label(&format!("{status}{detail}"));
                    } else if section == Section::RecordedUsage {
                        let description = match &self.catalog {
                            catalog::CatalogView::Unavailable => "Changelog unavailable",
                            catalog::CatalogView::Ready {
                                paths,
                                incomplete: false,
                                ..
                            } if paths.is_empty() => "Last scan found no headings",
                            catalog::CatalogView::Ready {
                                incomplete: true, ..
                            } => "Authored heading scan incomplete",
                            catalog::CatalogView::Ready { .. } => {
                                "Authored headings from last scan"
                            }
                            catalog::CatalogView::Loading => "Reading authored headings…",
                            catalog::CatalogView::Failed => {
                                self.details.set_tooltip("The changelog must be a readable regular file with one hard link.");
                                "Unable to load authored headings"
                            }
                        };
                        self.details.set_label(&format!(
                            "{description}\n{}\nRefresh to recheck",
                            recorded_usage::INTERPRETATION
                        ));
                    } else if section == Section::KnowledgeGraph && self.graph_overview.is_some() {
                        let root = self.catalog.graph_root_label().unwrap_or("Selected node");
                        self.details
                            .set_label(&format!("{root}\n{status}\nDirect authored relationships"));
                        self.details.set_tooltip(&format!(
                            "{root}\n{status}\nDirect authored relationships"
                        ));
                    } else if section == Section::KnowledgeGraph {
                        let detail = match &self.catalog {
                            catalog::CatalogView::Ready {
                                paths,
                                incomplete: false,
                                ..
                            } if paths.is_empty() && self.graph_filter_base.is_some() => {
                                "\nNo matching node labels or paths"
                            }
                            catalog::CatalogView::Ready { .. } => {
                                "\nRelationships from last scan · Enter to open"
                            }
                            catalog::CatalogView::Loading => {
                                "\nRelationship targets unavailable until scan completes"
                            }
                            _ => "",
                        };
                        self.details.set_label(&format!("{status}{detail}"));
                    } else {
                        self.details.set_label(&status);
                    }
                }
            }
        }
        #[cfg(feature = "plant-link-check")]
        if section.is_some() && self.watch_unavailable {
            if let Some(description) = self
                .overview_details
                .tooltip()
                .filter(|_| self.overview_details.visible())
            {
                self.overview_details.set_tooltip(&format!(
                    "{description}\nLive notices unavailable · Use Refresh"
                ));
                self.overview_width = 0;
            } else {
                self.details.set_label(&format!(
                    "{}\nLive notices unavailable · Use Refresh",
                    self.details.label()
                ));
            }
        }
        self.fit_overview_details();
    }

    fn render_catalog(&mut self) {
        self.render_catalog_rows(1);
    }

    /// Adds the visible rows to the cleared record list, fitted to the panel's
    /// width. The list has no horizontal bar: a name too long for its row takes
    /// a second line (`fit_row_name`) and the row grows to hold it.
    fn fill_record_lines(&mut self) {
        let room = list_room(self.panel.w(), app::scrollbar_size());
        fltk::draw::set_font(fltk::enums::Font::Helvetica, self.records.text_size());
        let line_height = fltk::draw::height();
        let dim = format!("\u{1}C{}", theme::Role::Muted.color().bits());
        let (lines, column) = list_lines(&self.catalog.visible_labels(), room, &dim, &|text| {
            fltk::draw::measure(text, false).0
        });
        if column != self.name_column {
            self.name_column = column;
            let widths = [column];
            self.records
                .set_column_widths(if column > 0 { &widths[..] } else { &[] });
        }
        self.row_spacers.width = self.panel.w();
        self.row_spacers.extra = 0;
        let mut heights = Vec::with_capacity(lines.len());
        for (index, line) in lines.iter().enumerate() {
            self.records.add(line);
            let wrapped = line.contains('\n');
            // FLTK's row height: the text's, or its icon's plus 2 (see `RowSpacers`).
            heights.push(if wrapped {
                2 * line_height + 2 + ROW_PAD
            } else {
                line_height + ROW_PAD
            });
            if wrapped {
                self.row_spacers.extra += line_height + 2;
            }
            let spacer = self.row_spacers.image(line_height, wrapped);
            self.records.set_icon(index as i32 + 1, Some(spacer));
        }
        *self.row_heights.borrow_mut() = heights;
    }

    /// Empties the record list. FLTK's `Browser::clear` frees the lines but not
    /// the icon copy each line holds (`set_icon` stores a copy, replaced or
    /// deleted only when the same line is given another icon), so every refill
    /// leaked one image per row; each icon is cleared first.
    fn clear_record_lines(&mut self) {
        clear_browser(&mut self.records);
    }

    /// The panel changed width (the sidebar's edge was dragged): fit the rows
    /// again, keeping the selected row and the scroll position.
    fn refit_record_lines(&mut self) {
        let (selected, position) = (self.records.value(), self.records.position());
        self.clear_record_lines();
        self.fill_record_lines();
        if selected > 0 {
            self.records.select(selected);
        }
        self.records.set_position(position);
        self.records.redraw();
    }

    fn render_catalog_rows(&mut self, selected_line: i32) {
        let record_focus = self.records.has_focus();
        self.catalog_presentation.set(self.state.presentation);
        self.render_catalog_status();
        let section = self.active_catalog();
        let rows = self.catalog.visible();
        let show_mappings = section == Some(Section::Specifications)
            && self.graph_overview.is_some()
            && self.catalog_detail == CatalogDetail::Primary
            && rows.iter().any(|row| row.contract_slug.is_some());
        let detail = section.is_some_and(|section| {
            section.has_source_outline()
                || matches!(section, Section::KnowledgeGraph | Section::AuthoredPlanRows)
        });
        // Nothing to relate: a section with no records, or a filter that matches
        // none, shows no full-width detail button (the "back" button of an open
        // detail still shows).
        let empty_structure = rows.is_empty() && self.graph_overview.is_none();
        if detail && !empty_structure {
            self.graph_view
                .set_label(match (section, self.graph_overview.is_some()) {
                    (Some(Section::DefaultPlan), true) => "Plan file",
                    (Some(Section::DefaultPlan), false) => "Handoff",
                    (Some(Section::RecordedEvidence), true) => "All ledgers",
                    (Some(Section::RecordedEvidence), false) => "Records",
                    (Some(Section::RecordedBatchRows), true) => "All records",
                    (Some(Section::RecordedBatchRows), false) => "Rows",
                    (Some(Section::CycleReadiness), true) => "All units",
                    (Some(Section::CycleReadiness), false) => "Readiness",
                    (Some(Section::Specifications), true)
                        if self.catalog_detail == CatalogDetail::ContractMappings =>
                    {
                        "Contracts"
                    }
                    (Some(Section::Specifications), true) if show_mappings => "Specs",
                    (Some(Section::Specifications), true) => "All specs",
                    (Some(Section::Specifications), false) => "Contracts",
                    (Some(Section::Verification), true) => "Runbook",
                    (Some(Section::Verification), false) => "Gates",
                    (Some(Section::Api), true) => "All API",
                    (Some(Section::Architecture | Section::Evaluations), true) => "All docs",
                    (Some(Section::Data), true) => "All data",
                    (
                        Some(
                            Section::Api
                            | Section::Architecture
                            | Section::Data
                            | Section::Evaluations,
                        ),
                        false,
                    ) => "File outline",
                    (Some(Section::Sessions), true) => "All sessions",
                    (Some(Section::Sessions), false) => "Handoff",
                    (Some(Section::Decisions), true) => "All decisions",
                    (Some(Section::Decisions), false) => "References",
                    (Some(Section::AuthoredPlanRows), true) => "Back to rows",
                    (Some(Section::AuthoredPlanRows), false) => "Dependencies",
                    (_, true) => "All nodes",
                    _ => "Relationships",
                });
            self.graph_view
                .set_tooltip(match (section, self.graph_overview.is_some()) {
                    (Some(Section::DefaultPlan), true) => "Back to the default plan file",
                    (Some(Section::DefaultPlan), false) => {
                        "Inspect authored next step and changelog entries"
                    }
                    (Some(Section::RecordedEvidence), true) => "Back to the evidence ledger list",
                    (Some(Section::RecordedEvidence), false) => "Inspect authored evidence records",
                    (Some(Section::RecordedBatchRows), true) => "Back to the batch record list",
                    (Some(Section::RecordedBatchRows), false) => {
                        "Inspect authored batch record rows"
                    }
                    (Some(Section::CycleReadiness), true) => "Back to the plan unit list",
                    (Some(Section::CycleReadiness), false) => {
                        "Inspect the cycle export for this unit"
                    }
                    (Some(Section::Specifications), true)
                        if self.catalog_detail == CatalogDetail::ContractMappings =>
                    {
                        "Back to the selected contract"
                    }
                    (Some(Section::Specifications), true) => "Back to the specifications page",
                    (Some(Section::Specifications), false) => {
                        "Inspect authored contracts and failure modes"
                    }
                    (Some(Section::Verification), true) => "Back to the verification runbook",
                    (Some(Section::Verification), false) => "Inspect authored gate fields",
                    (Some(Section::Api), true) => "Back to the API documents page",
                    (Some(Section::Architecture), true) => {
                        "Back to the architecture documents page"
                    }
                    (Some(Section::Data), true) => "Back to the data documents page",
                    (Some(Section::Evaluations), true) => "Back to the evaluation documents page",
                    (
                        Some(
                            Section::Api
                            | Section::Architecture
                            | Section::Data
                            | Section::Evaluations,
                        ),
                        false,
                    ) => "List the headings, tables and examples of the selected file; pick one to open the source there",
                    (Some(Section::Sessions), true) => "Back to the previous sessions page",
                    (Some(Section::Sessions), false) => "Inspect authored session handoff sections",
                    (Some(Section::Decisions), true) => "Back to the previous decisions page",
                    (Some(Section::Decisions), false) => {
                        "Inspect authored references and amendments"
                    }
                    _ => "",
                });
            self.graph_view.show();
        } else {
            self.graph_view.hide();
        }
        let supplementary = match (section, self.graph_overview.is_some(), self.catalog_detail) {
            (Some(Section::Decisions), false, _) if !rows.is_empty() => Some((
                "Record",
                "Inspect authored context, decision, consequences, and status",
            )),
            (Some(Section::AuthoredPlanRows), true, CatalogDetail::Primary) => Some((
                "Used by",
                "Find rows whose authored Depends on names this ID",
            )),
            (Some(Section::AuthoredPlanRows), true, CatalogDetail::PlanReferencedBy) => Some((
                "Depends",
                "Return to the selected row’s authored dependencies",
            )),
            (Some(Section::AuthoredPlanRows), false, _)
                if matches!(self.catalog, catalog::CatalogView::Ready { .. }) =>
            {
                if self.plan_status_filter {
                    Some(("Captions", "Switch to the plan caption filter"))
                } else {
                    Some(("Status", "Switch to an exact authored status filter"))
                }
            }
            (Some(Section::DefaultPlan), true, CatalogDetail::Primary) => {
                Some(("Design", "Inspect authored options and architecture"))
            }
            (Some(Section::DefaultPlan), true, CatalogDetail::PlanDesign) => Some((
                "Checks",
                "Inspect the authored verification plan and done criteria",
            )),
            (Some(Section::DefaultPlan), true, CatalogDetail::PlanChecks) => {
                Some(("Handoff", "Return to the plan handoff"))
            }
            (Some(Section::DefaultPlan), true, CatalogDetail::PlanDecisions) => {
                Some(("Risks", "Inspect authored plan risks and open questions"))
            }
            (Some(Section::DefaultPlan), true, CatalogDetail::PlanIssues) => {
                Some(("Decisions", "Return to authored plan decisions"))
            }
            (Some(Section::Verification), false, _) if !rows.is_empty() => Some((
                "Records",
                "Inspect authored per-increment verification records",
            )),
            (Some(Section::DefaultPlan), false, _) if !rows.is_empty() => Some((
                "Decisions",
                "Inspect authored decisions in the default plan",
            )),
            (Some(Section::Specifications), false, _) if !rows.is_empty() => Some((
                "Criteria",
                "Inspect authored acceptance criteria and test design",
            )),
            (Some(Section::Specifications), true, CatalogDetail::SpecCriteria) => {
                Some(("Related", "Inspect authored related specification records"))
            }
            (Some(Section::Specifications), true, CatalogDetail::SpecRelated) => Some((
                "Criteria",
                "Return to authored acceptance criteria and test design",
            )),
            (Some(Section::Specifications), true, CatalogDetail::Primary) => {
                Some(("Values", "Inspect authored declared values and data shapes"))
            }
            (Some(Section::Specifications), true, CatalogDetail::SpecValues) => Some((
                "Contracts",
                "Return to authored contracts and failure modes",
            )),
            _ => None,
        };
        if let Some((label, tooltip)) = supplementary {
            self.detail_supplement.set_label(label);
            self.detail_supplement.set_tooltip(tooltip);
            self.detail_supplement.show();
        } else {
            self.detail_supplement.hide();
        }
        self.previous_page
            .set_label(if show_mappings { "Prev" } else { "Previous" });
        if show_mappings {
            self.contract_mappings.show();
        } else {
            self.contract_mappings.hide();
        }
        *self.record_tooltips.borrow_mut() = if matches!(
            section,
            Some(
                Section::Specifications
                    | Section::Decisions
                    | Section::KnowledgeGraph
                    | Section::AuthoredPlanRows
                    | Section::DefaultPlan
                    | Section::Sessions
                    | Section::Verification
                    | Section::Evaluations
                    | Section::Api
                    | Section::Architecture
                    | Section::Data
                    | Section::RecordedEvidence
                    | Section::RecordedBatchRows
                    | Section::CycleReadiness
            )
        ) || rows.iter().any(|row| row.offset.is_some())
        {
            rows.iter().map(record_tooltip).collect()
        } else {
            Vec::new()
        };
        clear_browser(&mut self.records);
        if section.is_some() && !rows.is_empty() {
            self.fill_record_lines();
            select_record_line(
                &mut self.records,
                selected_line,
                &self.record_tooltips.borrow(),
            );
            self.records.show();
        } else {
            self.records.hide();
            self.records.set_tooltip("");
        }
        let (previous, next) = self
            .document_pages
            .as_ref()
            .map_or_else(|| self.catalog.paging(), document_pages::Pages::paging);
        let next_label = self
            .document_pages
            .as_ref()
            .map_or("Next", document_pages::Pages::next_label);
        self.next_page.set_label(next_label);
        let caption = match &self.document_pages {
            Some(pages) => pages
                .page_number()
                .map_or_else(String::new, |page| format!("Page {page}")),
            None => self
                .catalog
                .page_position()
                .map_or_else(String::new, |(page, pages)| format!("Page {page} of {pages}")),
        };
        self.page_caption.set_label(&caption);
        if previous {
            self.previous_page.activate();
        } else {
            self.previous_page.deactivate();
        }
        if next {
            self.next_page.activate();
        } else {
            self.next_page.deactivate();
        }
        // Paging shows only when there is more than one page.
        if previous || next {
            self.page_row.show();
        } else {
            self.page_row.hide();
        }
        if self.graph_view.visible()
            || self.detail_supplement.visible()
            || self.contract_mappings.visible()
        {
            self.record_buttons.show();
        } else {
            self.record_buttons.hide();
        }
        self.page_row.redraw();
        self.panel.layout();
        self.fit_overview_details();
        if record_focus && !self.records.has_focus() {
            if self.records.visible_r() {
                let _ = self.records.take_focus();
            } else {
                self.focus_current_section();
            }
        }
    }
}

fn catalog_available_height(panel: i32, input_space: i32, overview_space: i32) -> i32 {
    (panel - 129 - input_space - overview_space).max(16)
}

/// Height the embedded panel can give its records: what is left after the
/// margins, the refresh row, the query controls, the page buttons and a minimum
/// of room for the details text.
fn embedded_available_height(
    panel: i32,
    input_space: i32,
    overview_space: i32,
    button_rows: i32,
) -> i32 {
    (panel - (12 + 28 + 4 + 60) - 34 * button_rows - input_space - overview_space).max(16)
}

/// The gap between the embedded panel's controls and the column's edges: the
/// plant card's own margin, so no control reaches the sidebar's edge or its grip.
const PANEL_SIDE: i32 = 12;

/// What a row's text may use in a panel `panel_width` wide: the list's width less
/// its scrollbar (always reserved, so a wrapped row never changes width when the
/// bar appears), the browser's 8 px text inset (its own 5 px and the row spacer icon's width plus 2) and a 4 px safety.
fn list_room(panel_width: i32, scrollbar: i32) -> i32 {
    (panel_width - 2 * PANEL_SIDE - scrollbar - 8 - 4).max(40)
}

/// Air added to a single-line list row (file names, search hits, outline), so the
/// text does not touch the selection band.
const ROW_PAD: i32 = 5;

/// What a one-line row measures, text and padding (the layout estimate; the rows
/// themselves are sized from the real font).
const ROW_ESTIMATE: i32 = 18 + ROW_PAD;

/// FLTK's browser makes a row one text line tall, or as tall as the row's icon.
/// A name wrapped over two lines needs the taller row, so every record row
/// carries an invisible icon one pixel wide: one line tall for most rows, two
/// lines tall for a wrapped one. Every row has one so the text starts at the same
/// x in all of them. The browser keeps the images by pointer, so they live here.
#[derive(Default)]
struct RowSpacers {
    /// The line height the images were made for, a one-line and a two-line one.
    images: Option<(i32, fltk::image::RgbImage, fltk::image::RgbImage)>,
    /// The panel width the rows were last fitted to.
    width: i32,
    /// The height the wrapped rows add to the list.
    extra: i32,
}

impl RowSpacers {
    fn image(&mut self, line_height: i32, wrapped: bool) -> fltk::image::RgbImage {
        if self.images.as_ref().is_none_or(|(height, _, _)| *height != line_height) {
            let make = |height: i32| {
                let height = height.max(1);
                let pixels = vec![0_u8; height as usize * 4];
                fltk::image::RgbImage::new(&pixels, 1, height, fltk::enums::ColorDepth::Rgba8)
                    .expect("a transparent 1 px wide image")
            };
            // FLTK makes a row as tall as its icon plus 2: the one-line spacer
            // makes the row its text height plus `ROW_PAD`, the two-line one holds
            // two lines, a little air and the same padding. The browser centres
            // the text in the row, so the padding falls above and below.
            self.images = Some((
                line_height,
                make(line_height + ROW_PAD - 2),
                make(2 * line_height + ROW_PAD),
            ));
        }
        let (_, single, double) = self.images.as_ref().expect("made above");
        if wrapped { double.clone() } else { single.clone() }
    }
}

/// The embedded list shows every row of the page when the room allows, instead of
/// the eight rows the beside-the-sidebar list was limited to. `extra` is what the
/// wrapped rows of the page add.
fn embedded_record_height(rows: usize, available: i32, scrollbar: i32, extra: i32) -> i32 {
    let required = (rows.min(catalog::page_size()) as i32 * ROW_ESTIMATE).max(8) + extra + scrollbar;
    available.clamp(8, required.max(8))
}

fn catalog_record_height(rows: usize, available: i32, scrollbar: i32) -> i32 {
    // FLTK draws the horizontal scrollbar inside the browser's content height
    // when a relative path or search excerpt exceeds the sidebar width.
    let rows = rows.min(8) as i32;
    let required = (rows * ROW_ESTIMATE).clamp(8, 8 * ROW_ESTIMATE) + scrollbar;
    available.clamp(8, required)
}

fn fit_overview_label(text: &str, width: i32, measure: impl Fn(&str) -> i32) -> String {
    text.lines()
        .map(|line| super::reader::fit_heading(line, width, &measure))
        .collect::<Vec<_>>()
        .join("\n")
}

fn wake_fixture_search() {
    app::awake();
}

impl Drop for Inspector {
    fn drop(&mut self) {
        if self.fixture_search_due.is_some() {
            app::remove_timeout2(wake_fixture_search);
        }
    }
}

pub(super) fn resume_layout_fixture() {
    let mut layout = crate::pane_layout::Layout::default();
    let alpha = layout.open_first().unwrap();
    let (beta, _) = layout
        .split(alpha, crate::pane_layout::Axis::Vertical)
        .unwrap();
    let observed = Rc::new(Cell::new(None));
    let record = observed.clone();
    let mut inspector = Inspector::new(
        || {},
        move |context, event| {
            if let Event::ResumeReader(serial) = event {
                record.set(Some((context.console, serial)));
            }
        },
    );
    inspector.panel.show();
    for (width, console, project, serial, label) in [
        (
            SIDEBAR_WIDTH,
            alpha,
            ProjectId::Alpha,
            11,
            "Alpha specification",
        ),
        (730, beta, ProjectId::Beta, 22, "Beta paged Source"),
    ] {
        inspector.panel.resize(0, 0, width, 400);
        inspector.set_context(Some(Context {
            console,
            project,
            selection_epoch: serial,
        }));
        assert!(!inspector.resume_reader.visible());
        inspector.present_resume(Some((serial, label)));
        inspector.panel.layout();
        inspector.project_row.layout();
        assert!(inspector.presents_resume(serial));
        assert!(inspector.project.w() >= 100);
        assert_eq!(inspector.project_row.h(), 26);
        assert!(inspector.resume_reader.w() >= inspector.resume_reader.measure_label().0);
        inspector.resume_reader.do_callback();
        assert_eq!(observed.get(), Some((console, serial)));
    }
    inspector.present_resume(None);
    assert!(!inspector.presents_resume(22));
}

pub(super) fn evidence_records_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let mut inspector = Inspector::new(|| {}, |_, _| {});
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::RecordedEvidence);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        let overview = inspector.state.presentation;
        assert_eq!(inspector.graph_view.label(), "Records");
        inspector.toggle_graph_view(0, overview);
        assert!(inspector
            .details
            .label()
            .contains("Authored evidence records"));
        assert_eq!(inspector.graph_view.label(), "All ledgers");
        assert!(inspector.graph_view.w() >= inspector.graph_view.measure_label().0);
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Line 1 · Evidence ID · fixture-record");
        assert_eq!(
            row.path.to_str(),
            Some("docs/graph/plans/fixture/evidence.jsonl")
        );
        assert!(record_tooltip(row).contains("Result · recorded result"));
        inspector.toggle_graph_view(0, overview);
        assert_eq!(inspector.graph_view.label(), "All ledgers");
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.records.value(), 1);
    }
}

pub(super) fn recorded_batch_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let mut inspector = Inspector::new(|| {}, |_, _| {});
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::RecordedBatchRows);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        assert_eq!(inspector.graph_view.label(), "Rows");
        let catalog = inspector.state.presentation;
        inspector.toggle_graph_view(0, catalog);
        assert!(inspector.details.label().contains("Authored batch rows"));
        assert_eq!(inspector.graph_view.label(), "All records");
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(
            record_name(row),
            "Line 3 · review 1 fixture reviewer rev detail"
        );
        assert!(record_tooltip(row).contains("review 1 fixture reviewer rev detail"));
        assert!(row.path.ends_with("unit-fixture/batch-record.txt"));
        inspector.toggle_graph_view(0, catalog);
        assert_eq!(inspector.graph_view.label(), "All records");
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.records.value(), 1);
    }
}

pub(super) fn cycle_readiness_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let mut inspector = Inspector::new(|| {}, |_, _| {});
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::CycleReadiness);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        assert_eq!(inspector.graph_view.label(), "Readiness");
        let catalog = inspector.state.presentation;
        inspector.toggle_graph_view(0, catalog);
        assert!(inspector
            .details
            .label()
            .contains("Cycle export (authored facts only)"));
        assert_eq!(inspector.graph_view.label(), "All units");
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(
            record_name(row),
            "Unavailable · landed · needs git (fixture)"
        );
        assert!(record_tooltip(row).contains("never inferred"));
        assert!(!record_name(row).starts_with("Ready"));
        inspector.toggle_graph_view(0, catalog);
        assert_eq!(inspector.graph_view.label(), "All units");
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.records.value(), 1);
    }
}

pub(super) fn plan_decisions_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let callback = Rc::new(Cell::new(None));
    let dispatched = callback.clone();
    let mut inspector = Inspector::new(
        || {},
        move |_, event| {
            if let Event::CatalogSupplement(index, revision) = event {
                dispatched.set(Some((index, revision)));
            }
        },
    );
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::DefaultPlan);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        assert_eq!(inspector.graph_view.label(), "Handoff");
        assert_eq!(inspector.detail_supplement.label(), "Decisions");
        assert!(inspector.detail_supplement.w() >= inspector.detail_supplement.measure_label().0);
        inspector.detail_supplement.do_callback();
        let (index, revision) = callback.take().unwrap();
        inspector.open_detail_supplement(index, revision);
        assert!(inspector
            .details
            .label()
            .contains("Authored plan decisions"));
        assert_eq!(inspector.detail_supplement.label(), "Risks");
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Decision · Fixture choice");
        assert!(record_tooltip(row).contains("ADR · ADR-0001"));
        assert_eq!(row.path.to_str(), Some("docs/graph/plans/grill.md"));
        inspector.toggle_graph_view(0, revision);
        assert!(inspector.catalog_detail == CatalogDetail::PlanDecisions);
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert!(inspector.catalog_detail == CatalogDetail::Primary);
        assert_eq!(inspector.records.value(), 1);
    }
}

pub(super) fn plan_issues_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let mut inspector = Inspector::new(|| {}, |_, _| {});
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::DefaultPlan);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        inspector.open_detail_supplement(0, inspector.state.presentation);
        assert_eq!(inspector.detail_supplement.label(), "Risks");
        assert!(inspector.detail_supplement.w() >= inspector.detail_supplement.measure_label().0);
        let decisions = inspector.state.presentation;
        inspector.open_detail_supplement(0, decisions);
        assert!(inspector
            .details
            .label()
            .contains("Authored plan risks and questions"));
        assert_eq!(inspector.detail_supplement.label(), "Decisions");
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Risk · Fixture risk");
        assert!(record_tooltip(row).contains("Impact · authored impact"));
        inspector.open_detail_supplement(0, decisions);
        assert!(inspector.catalog_detail == CatalogDetail::PlanIssues);
        inspector.open_detail_supplement(0, inspector.state.presentation);
        assert!(inspector.catalog_detail == CatalogDetail::PlanDecisions);
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.records.value(), 1);
    }
}

pub(super) fn plan_design_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let callback = Rc::new(Cell::new(None));
    let dispatched = callback.clone();
    let mut inspector = Inspector::new(
        || {},
        move |_, event| {
            if let Event::CatalogSupplement(index, revision) = event {
                dispatched.set(Some((index, revision)));
            }
        },
    );
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::DefaultPlan);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.detail_supplement.label(), "Design");
        assert!(inspector.detail_supplement.w() >= inspector.detail_supplement.measure_label().0);
        inspector.detail_supplement.do_callback();
        let (index, handoff_revision) = callback.take().unwrap();
        inspector.open_detail_supplement(index, handoff_revision);
        assert!(inspector
            .details
            .label()
            .contains("Authored options and architecture"));
        assert_eq!(inspector.detail_supplement.label(), "Checks");
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Options Considered");
        assert_eq!(row.path.to_str(), Some("docs/graph/plans/grill.md"));
        inspector.open_detail_supplement(0, handoff_revision);
        assert!(inspector.catalog_detail == CatalogDetail::PlanDesign);
        let design_revision = inspector.state.presentation;
        inspector.detail_supplement.do_callback();
        let (index, revision) = callback.take().unwrap();
        inspector.open_detail_supplement(index, revision);
        assert!(inspector
            .details
            .label()
            .contains("Authored verification plan and done criteria"));
        assert_eq!(inspector.detail_supplement.label(), "Handoff");
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Verification Plan");
        assert_eq!(row.path.to_str(), Some("docs/graph/plans/grill.md"));
        inspector.open_detail_supplement(0, design_revision);
        assert!(inspector.catalog_detail == CatalogDetail::PlanChecks);
        inspector.open_detail_supplement(0, inspector.state.presentation);
        assert!(inspector.details.label().contains("Authored plan handoff"));
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.records.value(), 1);
    }
}

pub(super) fn plan_handoff_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let mut inspector = Inspector::new(|| {}, |_, _| {});
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::DefaultPlan);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        let overview = inspector.state.presentation;
        assert_eq!(inspector.graph_view.label(), "Handoff");
        inspector.toggle_graph_view(0, overview);
        assert!(inspector.details.label().contains("Authored plan handoff"));
        assert_eq!(inspector.graph_view.label(), "Plan file");
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "14. Recommended Next Step");
        assert_eq!(row.path.to_str(), Some("docs/graph/plans/grill.md"));
        inspector.toggle_graph_view(0, overview);
        assert_eq!(inspector.graph_view.label(), "Plan file");
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.records.value(), 1);
    }
}

pub(super) fn spec_values_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let mut inspector = Inspector::new(|| {}, |_, _| {});
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::Specifications);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        inspector.search_input.set_value("spec-0002");
        inspector.filter_catalog("spec-0002".into(), inspector.state.presentation);
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.detail_supplement.label(), "Values");
        assert!(inspector.detail_supplement.w() >= inspector.detail_supplement.measure_label().0);
        let contracts = inspector.state.presentation;
        inspector.open_detail_supplement(0, contracts);
        assert!(inspector
            .details
            .label()
            .contains("Authored declared values and data shapes"));
        assert_eq!(inspector.detail_supplement.label(), "Contracts");
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Data shapes");
        inspector.open_detail_supplement(0, contracts);
        assert!(inspector.catalog_detail == CatalogDetail::SpecValues);
        inspector.open_detail_supplement(0, inspector.state.presentation);
        assert!(inspector.catalog_detail == CatalogDetail::Primary);
        inspector.open_detail_supplement(0, inspector.state.presentation);
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.catalog.visible().len(), 1);
        assert_eq!(inspector.search_input.value(), "spec-0002");
        inspector.filter_catalog(String::new(), inspector.state.presentation);
    }
}

pub(super) fn spec_criteria_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let callback = Rc::new(Cell::new(None));
    let dispatched = callback.clone();
    let mut inspector = Inspector::new(
        || {},
        move |_, event| {
            if let Event::CatalogSupplement(index, revision) = event {
                dispatched.set(Some((index, revision)));
            }
        },
    );
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::Specifications);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        inspector.search_input.set_value("spec-0002");
        inspector.filter_catalog("spec-0002".into(), inspector.state.presentation);
        assert!(inspector.detail_supplement.visible_r());
        assert!(inspector.detail_supplement.w() >= inspector.detail_supplement.measure_label().0);
        assert!(inspector.graph_view.w() >= inspector.graph_view.measure_label().0);
        inspector.detail_supplement.do_callback();
        let (index, revision) = callback.take().unwrap();
        inspector.open_detail_supplement(index, revision);
        assert!(inspector
            .details
            .label()
            .contains("Authored acceptance criteria and test design"));
        assert_eq!(inspector.detail_supplement.label(), "Related");
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Acceptance criterion · AC-1");
        assert!(record_tooltip(row).contains("- [ ] AC-1"));
        inspector.toggle_graph_view(0, revision);
        assert!(inspector.catalog_detail == CatalogDetail::SpecCriteria);
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert!(inspector.catalog_detail == CatalogDetail::Primary);
        assert_eq!(inspector.catalog.visible().len(), 1);
        assert_eq!(inspector.search_input.value(), "spec-0002");
        inspector.filter_catalog(String::new(), inspector.state.presentation);
    }
}

pub(super) fn spec_related_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let mut inspector = Inspector::new(|| {}, |_, _| {});
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::Specifications);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        inspector.search_input.set_value("spec-0002");
        inspector.filter_catalog("spec-0002".into(), inspector.state.presentation);
        inspector.open_detail_supplement(0, inspector.state.presentation);
        assert_eq!(inspector.detail_supplement.label(), "Related");
        assert!(inspector.detail_supplement.w() >= inspector.detail_supplement.measure_label().0);
        let criteria = inspector.state.presentation;
        inspector.open_detail_supplement(0, criteria);
        assert!(inspector
            .details
            .label()
            .contains("Authored specification relationships"));
        assert_eq!(inspector.detail_supplement.label(), "Criteria");
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Related ADRs · ADR-0001");
        assert!(record_tooltip(row).contains("- **Related ADRs:** ADR-0001"));
        inspector.open_detail_supplement(0, criteria);
        assert!(inspector.catalog_detail == CatalogDetail::SpecRelated);
        inspector.open_detail_supplement(0, inspector.state.presentation);
        assert!(inspector.catalog_detail == CatalogDetail::SpecCriteria);
        inspector.open_detail_supplement(0, inspector.state.presentation);
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.search_input.value(), "spec-0002");
        assert_eq!(inspector.catalog.visible().len(), 1);
        inspector.filter_catalog(String::new(), inspector.state.presentation);
    }
}

pub(super) fn contract_mappings_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let mut inspector = Inspector::new(|| {}, |_, _| {});
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::Specifications);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert!(inspector.contract_mappings.visible_r());
        assert!(inspector.contract_mappings.w() >= inspector.contract_mappings.measure_label().0);
        assert!(inspector.graph_view.w() >= inspector.graph_view.measure_label().0);
        assert!(inspector.detail_supplement.w() >= inspector.detail_supplement.measure_label().0);
        let contracts = inspector.state.presentation;
        inspector.open_contract_mappings(0, contracts);
        assert!(inspector.contract_overview.is_none());
        inspector.open_contract_mappings(1, contracts);
        assert!(inspector.details.label().contains("Authored test mappings"));
        assert_eq!(inspector.graph_view.label(), "Contracts");
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Authored Covers row");
        assert!(record_tooltip(row).contains("Covers · FIXTURE_CONTRACT"));
        inspector.toggle_graph_view(0, contracts);
        assert!(inspector.catalog_detail == CatalogDetail::ContractMappings);
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.records.value(), 2);
        assert!(inspector.catalog_detail == CatalogDetail::Primary);
        inspector.toggle_graph_view(0, inspector.state.presentation);
    }
}

pub(super) fn spec_contracts_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let mut inspector = Inspector::new(|| {}, |_, _| {});
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::Specifications);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        inspector.search_input.set_value("spec-0002");
        inspector.filter_catalog("spec-0002".into(), inspector.state.presentation);
        assert_eq!(inspector.graph_view.label(), "Contracts");
        let catalog = inspector.state.presentation;
        inspector.toggle_graph_view(0, catalog);
        assert!(inspector
            .details
            .label()
            .contains("Authored contracts and failure modes"));
        assert_eq!(inspector.graph_view.label(), "Specs");
        assert!(inspector.graph_view.w() >= inspector.graph_view.measure_label().0);
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Contract · FIXTURE_CONTRACT");
        assert!(record_tooltip(row).contains("Check · covered by authored fixture"));
        inspector.toggle_graph_view(0, catalog);
        assert_eq!(inspector.graph_view.label(), "Specs");
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.search_input.value(), "spec-0002");
        assert_eq!(inspector.catalog.visible().len(), 1);
        assert_eq!(inspector.records.value(), 1);
        inspector.filter_catalog(String::new(), inspector.state.presentation);
    }
}

pub(super) fn document_structure_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let mut inspector = Inspector::new(|| {}, |_, _| {});
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    for (section, path, status, caption, back) in [
        (
            Section::Data,
            "docs/graph/data/data-contracts.md",
            "Authored data structure",
            "Dataset fields",
            "All data",
        ),
        (
            Section::Api,
            "docs/graph/api/interfaces.md",
            "Authored API structure",
            "Request contract",
            "All API",
        ),
        (
            Section::Architecture,
            "docs/graph/architecture/system.md",
            "Authored architecture structure",
            "System boundary",
            "All docs",
        ),
        (
            Section::Evaluations,
            "docs/graph/evaluations/results/fixture.md",
            "Authored evaluation structure",
            "Recorded observations",
            "All docs",
        ),
    ] {
        inspector.select(section);
        inspector.catalog = catalog::CatalogView::ready(Vec::new(), false);
        inspector.render_catalog_rows(1);
        assert!(!inspector.graph_view.visible_r());
        inspector.catalog = catalog::CatalogView::ready(
            vec![catalog::Row::graph(
                path.into(),
                "Fixture record".into(),
                None,
            )],
            false,
        );
        inspector.render_catalog_rows(1);
        for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
            inspector.panel.resize(0, 0, width, height);
            inspector.panel.layout();
            inspector.resize_navigation();
            let overview = inspector.state.presentation;
            assert_eq!(inspector.graph_view.label(), "File outline");
            inspector.toggle_graph_view(0, overview);
            assert!(inspector.details.label().contains(status));
            assert_eq!(inspector.graph_view.label(), back);
            assert!(inspector.graph_view.w() >= inspector.graph_view.measure_label().0);
            let row = inspector.record(1, inspector.state.presentation).unwrap();
            assert_eq!(record_name(row), caption);
            assert_eq!(row.path.to_str(), Some(path));
            inspector.toggle_graph_view(0, overview);
            assert_eq!(inspector.graph_view.label(), back);
            inspector.toggle_graph_view(0, inspector.state.presentation);
            assert_eq!(inspector.records.value(), 1);
        }
    }
}

pub(super) fn verification_records_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let callback = Rc::new(Cell::new(None));
    let dispatched = callback.clone();
    let mut inspector = Inspector::new(
        || {},
        move |_, event| {
            if let Event::CatalogSupplement(index, revision) = event {
                dispatched.set(Some((index, revision)));
            }
        },
    );
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::Verification);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        assert_eq!(inspector.graph_view.label(), "Gates");
        assert_eq!(inspector.detail_supplement.label(), "Records");
        assert!(inspector.detail_supplement.w() >= inspector.detail_supplement.measure_label().0);
        inspector.detail_supplement.do_callback();
        let (index, revision) = callback.take().unwrap();
        inspector.open_detail_supplement(index, revision);
        assert!(inspector
            .details
            .label()
            .contains("Authored verification records"));
        assert!(!inspector.detail_supplement.visible_r());
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Increment Fixture");
        assert!(record_tooltip(row).contains("authored verification record"));
        assert_eq!(
            row.path.to_str(),
            Some("docs/graph/runbooks/verification.md")
        );
        inspector.toggle_graph_view(0, revision);
        assert!(inspector.catalog_detail == CatalogDetail::VerificationRecords);
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.records.value(), 1);
    }
}

pub(super) fn verification_gates_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let mut inspector = Inspector::new(|| {}, |_, _| {});
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::Verification);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        assert_eq!(inspector.graph_view.label(), "Gates");
        let catalog = inspector.state.presentation;
        inspector.toggle_graph_view(0, catalog);
        assert!(inspector
            .details
            .label()
            .contains("Authored verification gates"));
        assert_eq!(inspector.graph_view.label(), "Runbook");
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Gate · fixture check");
        let tooltip = record_tooltip(row);
        for field in [
            "Command · fixture-tool --check",
            "Expected outcome",
            "Trusted since",
        ] {
            assert!(tooltip.contains(field));
        }
        inspector.toggle_graph_view(0, catalog);
        assert_eq!(inspector.graph_view.label(), "Runbook");
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.records.value(), 1);
    }
}

pub(super) fn session_handoff_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let mut inspector = Inspector::new(|| {}, |_, _| {});
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::Sessions);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        inspector.search_input.set_value("fixture-02");
        inspector.filter_catalog("fixture-02".into(), inspector.state.presentation);
        assert_eq!(inspector.graph_view.label(), "Handoff");
        let overview = inspector.state.presentation;
        inspector.toggle_graph_view(0, overview);
        assert!(inspector
            .details
            .label()
            .contains("Authored session handoff"));
        assert_eq!(inspector.graph_view.label(), "All sessions");
        assert!(inspector.graph_view.w() >= inspector.graph_view.measure_label().0);
        assert!(!inspector.search_controls.visible());
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Paused state");
        inspector.toggle_graph_view(0, overview);
        assert_eq!(inspector.graph_view.label(), "All sessions");
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.records.value(), 1);
        assert_eq!(inspector.catalog.visible().len(), 1);
        assert_eq!(inspector.search_input.value(), "fixture-02");
        inspector.filter_catalog(String::new(), inspector.state.presentation);
    }
    #[cfg(feature = "plant-link-check")]
    session_handoff_worker_fixture(console);
}

#[cfg(feature = "plant-link-check")]
fn session_handoff_worker_fixture(console: crate::pane_layout::ConsoleId) {
    use std::{fs, path::Path};

    let root =
        std::env::temp_dir().join(format!("cypress-session-outline-ui-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir_all(root.join(".cypress")).unwrap();
    fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
    let folder = "docs/graph/plans/sessions";
    fs::create_dir_all(root.join(folder)).unwrap();
    let selected = format!("{folder}/2026-03-01-fixture.md");
    let source = "# Session\n\n## Resume here\n\n### As of 2026-03-01\n";
    fs::write(root.join(&selected), source).unwrap();
    fs::write(root.join(folder).join("2026-03-02-other.md"), "# Other\n").unwrap();
    let plant = crate::plant::Plant::open(&root).unwrap();
    let mut inspector = Inspector::new(|| {}, |_, _| {});
    inspector.loader = Some(catalog_worker::Loader::new([plant]));
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::Sessions);
    let load = |inspector: &mut Inspector| {
        let deadline = Instant::now() + Duration::from_secs(3);
        while inspector.catalog.visible().is_empty() {
            inspector.update_catalog(true, None);
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    load(&mut inspector);
    assert_eq!(inspector.catalog.visible().len(), 2);
    inspector.search_input.set_value("fixture");
    inspector.filter_catalog("fixture".into(), inspector.state.presentation);
    inspector.toggle_graph_view(0, inspector.state.presentation);
    assert!(matches!(inspector.catalog, catalog::CatalogView::Loading));
    load(&mut inspector);
    let row = inspector.record(2, inspector.state.presentation).unwrap();
    assert_eq!(row.path, Path::new(&selected));
    assert_eq!(row.offset, Some(source.find("### As of").unwrap() as u64));
    inspector.toggle_graph_view(0, inspector.state.presentation);
    inspector.update_catalog(true, None);
    assert_eq!(inspector.catalog.visible().len(), 1);
    assert_eq!(inspector.search_input.value(), "fixture");
    assert_eq!(inspector.catalog.visible()[0].path, Path::new(&selected));
    fs::remove_dir_all(&root).unwrap();
}

pub(super) fn decision_refs_layout_fixture() {
    let console = crate::pane_layout::Layout::default().open_first().unwrap();
    let callback = Rc::new(Cell::new(None));
    let dispatched = callback.clone();
    let mut inspector = Inspector::new(
        || {},
        move |_, event| {
            if let Event::GraphView(index, revision) = event {
                dispatched.set(Some((index, revision)));
            }
        },
    );
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::Decisions);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        inspector.records.select(2);
        let overview = inspector.state.presentation;
        assert_eq!(inspector.graph_view.label(), "References");
        inspector.toggle_graph_view(1, overview);
        assert!(inspector
            .details
            .label()
            .contains("Authored references and amendments"));
        assert!(!inspector.search_controls.visible());
        assert_eq!(inspector.graph_view.label(), "All decisions");
        assert!(inspector.records.h() >= 18);
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Amendment · Fixture revision");
        inspector.toggle_graph_view(0, overview);
        assert_eq!(inspector.graph_view.label(), "All decisions");
        inspector.catalog = catalog::CatalogView::Loading;
        inspector.state.revise();
        inspector.render_catalog();
        assert!(inspector.graph_view.visible_r());
        assert!(inspector.graph_view.w() >= inspector.graph_view.measure_label().0);
        inspector.graph_view.do_callback();
        let (index, revision) = callback.take().unwrap();
        inspector.toggle_graph_view(index, revision);
        assert_eq!(inspector.records.value(), 2);

        let overview = inspector.state.presentation;
        assert_eq!(inspector.detail_supplement.label(), "Record");
        assert!(inspector.detail_supplement.w() >= inspector.detail_supplement.measure_label().0);
        inspector.open_detail_supplement(1, overview);
        assert!(inspector
            .details
            .label()
            .contains("Authored decision record"));
        assert!(!inspector.detail_supplement.visible_r());
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert_eq!(record_name(row), "Context");
        assert!(record_tooltip(row).contains("## Context"));
        inspector.toggle_graph_view(0, overview);
        assert!(inspector.catalog_detail == CatalogDetail::DecisionRecord);
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.records.value(), 2);
    }
}

pub(super) fn plan_rows_layout_fixture() {
    let mut layout = crate::pane_layout::Layout::default();
    let console = layout.open_first().unwrap();
    let submitted = Rc::new(RefCell::new(None));
    let dispatched = submitted.clone();
    let mut inspector = Inspector::new(
        || {},
        move |_, event| {
            if let Event::FilterCatalog(query, revision) = event {
                dispatched.replace(Some((query, revision)));
            }
        },
    );
    inspector.panel.show();
    inspector.set_context(Some(Context {
        console,
        project: ProjectId::Alpha,
        selection_epoch: 1,
    }));
    inspector.select(Section::AuthoredPlanRows);
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        assert!(inspector.records.h() >= 18);
        let row = inspector.record(1, inspector.state.presentation).unwrap();
        assert!(record_name(row).contains("Depends on 1 · Status held"));
        assert_eq!(row.path.to_str(), Some("docs/graph/plans/grill.md"));
        assert!(inspector.details.label().contains("Readiness unavailable"));
        assert_eq!(inspector.graph_view.label(), "Dependencies");
        inspector.records.select(2);
        let overview = inspector.state.presentation;
        inspector.toggle_graph_view(1, overview);
        assert_eq!(inspector.graph_view.label(), "Back to rows");
        assert!(inspector.details.label().contains("Authored dependencies"));
        assert!(!inspector.search_controls.visible());
        let target = inspector.record(2, inspector.state.presentation).unwrap();
        assert!(record_name(target).contains("1 → Line 8"));
        let dependency_revision = inspector.state.presentation;
        assert_eq!(inspector.detail_supplement.label(), "Used by");
        assert!(inspector.detail_supplement.w() >= inspector.detail_supplement.measure_label().0);
        inspector.open_detail_supplement(0, dependency_revision);
        assert!(inspector
            .details
            .label()
            .contains("Rows referencing selected ID"));
        assert_eq!(inspector.detail_supplement.label(), "Depends");
        assert!(inspector.detail_supplement.w() >= inspector.detail_supplement.measure_label().0);
        inspector.open_detail_supplement(0, dependency_revision);
        assert!(inspector.catalog_detail == CatalogDetail::PlanReferencedBy);
        inspector.open_detail_supplement(0, inspector.state.presentation);
        assert!(inspector.details.label().contains("Authored dependencies"));
        inspector.toggle_graph_view(0, overview);
        assert_eq!(inspector.graph_view.label(), "Back to rows");
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.records.value(), 2);
        inspector.search_input.set_value("Follow-up");
        inspector.filter_catalog("Follow-up".into(), inspector.state.presentation);
        assert_eq!(inspector.catalog.visible().len(), 1);
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert!(inspector.record(2, inspector.state.presentation).is_some());
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.search_input.value(), "Follow-up");
        assert_eq!(inspector.catalog.visible().len(), 1);
        inspector.filter_catalog(String::new(), inspector.state.presentation);
        inspector.search_input.set_value("Baseline");
        inspector.filter_catalog("Baseline".into(), inspector.state.presentation);
        inspector.toggle_graph_view(0, inspector.state.presentation);
        inspector.open_detail_supplement(0, inspector.state.presentation);
        let referrer = inspector.record(1, inspector.state.presentation).unwrap();
        assert!(record_name(referrer).contains("Fixture follow-up"));
        inspector.toggle_graph_view(0, inspector.state.presentation);
        assert_eq!(inspector.search_input.value(), "Baseline");
        assert_eq!(inspector.catalog.visible().len(), 1);
        inspector.filter_catalog(String::new(), inspector.state.presentation);
    }
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        let rows = (1..=171)
            .map(|row| {
                let caption = if row == 169 {
                    "Line 181 · Work notes · Late fixture marker".into()
                } else {
                    format!("Line {} · # {row} · Subject Fixture row", row + 12)
                };
                let mut record =
                    catalog::Row::graph("docs/graph/plans/grill.md".into(), caption, None);
                if row == 170 {
                    record.plan_status = Some("held until review".into());
                }
                if row == 171 {
                    record.plan_status = Some("held".into());
                }
                record
            })
            .collect();
        inspector.catalog = catalog::CatalogView::ready(rows, true);
        inspector.state.revise();
        inspector.panel.resize(0, 0, width, height);
        inspector.render_catalog();
        inspector.resize_navigation();
        assert_eq!(inspector.search_submit.label(), "Filter rows");
        let caption_revision = inspector.state.presentation;
        assert_eq!(inspector.detail_supplement.label(), "Status");
        inspector.open_detail_supplement(0, caption_revision);
        assert!(inspector.plan_status_filter);
        assert_eq!(inspector.search_submit.label(), "Status equals");
        assert!(inspector.search_submit.w() >= inspector.search_submit.measure_label().0);
        assert_eq!(inspector.detail_supplement.label(), "Captions");
        inspector.open_detail_supplement(0, caption_revision);
        assert!(inspector.plan_status_filter);
        inspector.search_input.set_value("HELD");
        inspector.search_submit.do_callback();
        let (query, revision) = submitted.borrow_mut().take().unwrap();
        inspector.filter_catalog(query, revision);
        assert!(inspector
            .details
            .label()
            .contains("Authored Status matches"));
        assert_eq!(inspector.catalog.visible().len(), 1);
        assert_eq!(
            inspector.catalog.visible()[0].plan_status.as_deref(),
            Some("held")
        );
        inspector.open_detail_supplement(0, inspector.state.presentation);
        assert_eq!(inspector.search_submit.label(), "Filter rows");

        assert!(inspector.search_controls.active_r());
        inspector.turn_page(20, inspector.state.presentation);
        let previous_page = inspector.catalog.visible()[0].graph_label.clone();
        assert!(previous_page
            .as_deref()
            .is_some_and(|label| label.contains("# 161")));
        for input in ["LaTe Fixture marker", "Not present", ""] {
            inspector.search_input.set_value(input);
            inspector.search_submit.do_callback();
            let (query, revision) = submitted.borrow_mut().take().unwrap();
            inspector.filter_catalog(query, revision);
            match input {
                "" => assert_eq!(inspector.catalog.visible()[0].graph_label, previous_page),
                "Not present" => assert!(inspector
                    .details
                    .label()
                    .contains("scanned captions · Incomplete")),
                _ => {
                    assert_eq!(inspector.catalog.visible().len(), 1);
                    assert!(inspector.details.label().contains("Row matches"));
                    assert!(record_name(&inspector.catalog.visible()[0]).contains("Line 181"));
                }
            }
        }
    }
    for (view, status) in [
        (
            catalog::CatalogView::Unavailable,
            "Default plan file unavailable",
        ),
        (
            catalog::CatalogView::ready(Vec::new(), false),
            "No authored plan entries",
        ),
        (
            catalog::CatalogView::ready(Vec::new(), true),
            "Incomplete or ambiguous",
        ),
    ] {
        inspector.catalog = view;
        inspector.state.revise();
        inspector.render_catalog();
        assert!(inspector.details.label().contains(status));
        assert!(!inspector.records.visible());
    }
}

pub(super) fn search_scope_layout_fixture() {
    let mut layout = crate::pane_layout::Layout::default();
    let alpha = layout.open_first().unwrap();
    let (beta, _) = layout
        .split(alpha, crate::pane_layout::Axis::Vertical)
        .unwrap();
    let dispatched = Rc::new(Cell::new(None));
    let capture = dispatched.clone();
    let mut inspector = Inspector::new(
        || {},
        move |_, event| {
            if let Event::SearchScope(scope, revision) = event {
                capture.set(Some((scope, revision)));
            }
        },
    );
    inspector.panel.show();
    for (width, height) in [(SIDEBAR_WIDTH, 490), (730, 330)] {
        inspector.set_context(Some(Context {
            console: alpha,
            project: ProjectId::Alpha,
            selection_epoch: 1,
        }));
        inspector.select(Section::Search);
        inspector.panel.resize(0, 0, width, height);
        inspector.panel.layout();
        inspector.resize_navigation();
        assert!(inspector.search_scope_controls.visible_r());
        assert!(inspector.search_scope_choice.w() >= 120);
        assert_eq!(
            inspector.search_scope_choice.value(),
            SearchScope::All.index()
        );
        inspector.search_input.set_value("identity");
        inspector.catalog = catalog::CatalogView::fixture_search("identity", SearchScope::All);
        inspector.submitted_query = Some("identity".into());
        inspector.render_catalog();
        assert_eq!(inspector.catalog.visible().len(), 1);

        inspector
            .search_scope_choice
            .set_value(SearchScope::Specifications.index());
        inspector.search_scope_choice.do_callback();
        let (scope, revision) = dispatched.take().unwrap();
        inspector.set_search_scope(scope, revision);
        assert!(inspector.catalog.visible().is_empty() && inspector.submitted_query.is_none());
        assert_eq!(inspector.search_input.value(), "identity");
        assert_eq!(inspector.details.label(), "Press Enter to search for this text.");
        inspector.set_search_scope(SearchScope::Decisions, revision);
        assert!(inspector.search_scope == SearchScope::Specifications);

        inspector.submitted_query = Some("identity".into());
        inspector.catalog =
            catalog::CatalogView::fixture_search("identity", SearchScope::Specifications);
        inspector.render_catalog();
        assert!(inspector
            .details
            .label()
            .contains("No matches · Specifications"));
        inspector.catalog = catalog::CatalogView::ready(Vec::new(), true);
        inspector.render_catalog();
        assert!(inspector
            .details
            .label()
            .contains("incomplete · Specifications"));

        // Reached again, the kept query is selected: typing replaces it.
        inspector.search_input.set_value("identity");
        assert!(inspector.focus_current_section());
        let caret = (inspector.search_input.position(), inspector.search_input.mark());
        assert_eq!(caret, (8, 0));

        // The field takes no more text than a search does, by the same
        // measure: what is over it is cut where it was inserted.
        inspector.search_input.set_value(&format!("a{}z", "é".repeat(300)));
        let _ = inspector.search_input.set_position(601);
        inspector.search_input.do_callback();
        let kept = inspector.search_input.value();
        assert_eq!(kept, format!("a{}z", "é".repeat(255)));
        assert_eq!(inspector.search_input.position(), 511);
        inspector.submit_search(kept);
        assert!(matches!(inspector.catalog, catalog::CatalogView::Loading));
        assert!(!inspector.details.label().contains("Enter 1"));

        inspector.set_context(Some(Context {
            console: beta,
            project: ProjectId::Beta,
            selection_epoch: 2,
        }));
        inspector.select(Section::Search);
        assert_eq!(
            inspector.search_scope_choice.value(),
            SearchScope::All.index()
        );
        assert!(inspector.search_input.value().is_empty());
    }
}

fn widget_bounds(widget: &impl WidgetExt) -> Rect {
    Rect::new(
        widget.x().into(),
        widget.y().into(),
        f64::from(widget.x()) + f64::from(widget.w()),
        f64::from(widget.y()) + f64::from(widget.h()),
    )
}

fn record_tooltip(row: &catalog::Row) -> String {
    let path = row.path.to_string_lossy().replace(char::is_control, " ");
    let label = row.record_metadata.as_ref().or(row.graph_label.as_ref());
    if let (Some(label), Some(status)) = (label, &row.plan_status) {
        return format!("{label}\nAuthored Status · {status}\n{path}");
    }
    // An outline row shows its heading text; where it is in the file goes here.
    let place = row
        .offset
        .filter(|_| label.map_or(true, |label| !label.contains("Byte ")))
        .map(|offset| format!("Byte {offset}"));
    let text = match (label, path.is_empty()) {
        (Some(label), true) => label.clone(),
        (Some(label), false) => format!("{label}\n{path}"),
        (None, _) => path,
    };
    match place {
        Some(place) => format!("{text}\n{place}"),
        None => text,
    }
}

fn select_record_line(browser: &mut HoldBrowser, line: i32, tooltips: &[String]) {
    browser.select(line);
    browser.make_visible(line);
    browser.redraw();
    set_record_tooltip(browser, tooltips);
}

fn set_record_tooltip(browser: &mut HoldBrowser, labels: &[String]) {
    browser.set_tooltip(record_tooltip_for_line(browser.value(), labels));
}

fn record_tooltip_for_line(line: i32, labels: &[String]) -> &str {
    line.checked_sub(1)
        .and_then(|index| usize::try_from(index).ok())
        .and_then(|index| labels.get(index))
        .map_or("", String::as_str)
}

/// The small caption above the list: what the rows are.
fn list_caption(section: Section) -> &'static str {
    match section {
        Section::Api | Section::Architecture | Section::Data | Section::Evaluations | Section::Documents => {
            "FILES IN THIS SECTION"
        }
        Section::Search => "MATCHING FILES",
        _ => "RECORDS IN THIS SECTION",
    }
}

fn query_submit_label(mode: QueryMode, status_filter: bool) -> &'static str {
    match mode {
        QueryMode::Search => "Search",
        QueryMode::Graph => "Filter",
        QueryMode::Paths => "Filter by path",
        QueryMode::PlanRows if status_filter => "Status equals",
        QueryMode::PlanRows => "Filter rows",
    }
}

/// The text shown inside an empty field and the tooltip that says what it does.
fn query_hint(mode: QueryMode, status_filter: bool) -> (&'static str, &'static str) {
    match mode {
        QueryMode::Search => (SEARCH_HINT, "Type text and press Enter to search the whole project"),
        QueryMode::Graph => (
            "Filter by name or path",
            "Narrow the list to node names or source paths containing this text",
        ),
        QueryMode::Paths => (
            "Filter by path",
            "Narrow the list as you type to files whose path contains this text; clear it to see every file again",
        ),
        QueryMode::PlanRows if status_filter => (
            "Exact status",
            "Narrow the list to rows with exactly this status; clear it to see every row again",
        ),
        QueryMode::PlanRows => (
            "Filter rows",
            "Narrow the list as you type to rows whose caption contains this text; clear it to see every row again",
        ),
    }
}

/// Paints the filter field: a rounded box, a magnifier on the left, a clear mark
/// on the right when there is text, and the hint when it is empty. The input
/// inside paints its own text area.
pub(super) fn paint_field(field: &mut Flex, input: &Input, hint: &str) {
    use fltk::draw;
    let t = theme::tokens::tokens();
    let (x, y, w, h) = (field.x(), field.y(), field.w(), field.h());
    draw::push_clip(x, y, w, h);
    draw::set_draw_color(theme::color(t.sidebar));
    draw::draw_rectf(x, y, w, h);
    draw::set_draw_color(theme::Role::Reader.color());
    draw::draw_rounded_rectf(x, y, w, h, theme::outlined::RADIUS);
    let focused = input.has_focus();
    draw::set_draw_color(theme::color(if focused {
        t.accent_bright
    } else {
        t.border_input
    }));
    draw::draw_rounded_rect(x, y, w, h, theme::outlined::RADIUS);
    if focused {
        draw::draw_rounded_rect(x + 1, y + 1, w - 2, h - 2, theme::outlined::RADIUS - 1);
    }
    crate::icons::draw_in(Icon::Search, x + 4, y, 20, h, 14, t.muted);
    let empty = input.value().is_empty();
    if !empty {
        crate::icons::draw_in(Icon::Close, x + w - FIELD_RIGHT, y, FIELD_RIGHT - 2, h, 12, t.muted);
    }
    field.draw_children();
    if empty {
        draw::set_font(theme::UI_FONT, 12);
        draw::set_draw_color(theme::color(t.muted));
        draw::draw_text2(
            hint,
            x + FIELD_LEFT + 3,
            y,
            w - FIELD_LEFT - FIELD_RIGHT,
            h,
            Align::Left | Align::Inside | Align::Clip,
        );
    }
    draw::pop_clip();
}

/// A row that is only a path: no label, caption or byte offset of its own.
fn is_plain_path(row: &catalog::Row) -> bool {
    if row.graph_label.is_some() || row.record_metadata.is_some() {
        return false;
    }
    #[cfg(feature = "plant-link-check")]
    if row.offset.is_some() {
        return false;
    }
    true
}

/// What a list row shows, for a list with nothing before it.
#[cfg(test)]
fn row_texts(rows: &[&catalog::Row]) -> Vec<(String, Option<String>)> {
    row_texts_after(&[], rows)
}

/// What a list row shows. A path row shows its file name alone (the full path is
/// the tooltip and what opens); when another row of the same list has the same
/// file name, its folder follows, dimmed, so the two stay apart. Other rows keep
/// their own label. `earlier` holds the rows of the pages before this one: a
/// later match in a file counts them, so its number runs over the whole result
/// (SPEC-0002 §6.8).
fn row_texts_after(
    #[cfg_attr(not(feature = "plant-link-check"), allow(unused_variables))]
    earlier: &[catalog::Row],
    rows: &[&catalog::Row],
) -> Vec<(String, Option<String>)> {
    let name_of = |row: &catalog::Row| -> String {
        row.path
            .file_name()
            .map_or_else(
                || row.path.to_string_lossy().into_owned(),
                |name| name.to_string_lossy().into_owned(),
            )
            .replace(char::is_control, " ")
    };
    let mut counts = std::collections::HashMap::<String, usize>::new();
    for row in rows.iter().filter(|row| is_plain_path(row)) {
        *counts.entry(name_of(row)).or_default() += 1;
    }
    // Several matches in one file read alike; the later ones carry their number.
    #[cfg(feature = "plant-link-check")]
    let mut matches_so_far = std::collections::HashMap::<&std::path::Path, usize>::new();
    #[cfg(feature = "plant-link-check")]
    for row in earlier.iter().filter(|row| is_numbered_match(row)) {
        *matches_so_far.entry(row.path.as_path()).or_default() += 1;
    }
    rows.iter()
        .map(|row| {
            if !is_plain_path(row) {
                #[cfg(feature = "plant-link-check")]
                if is_numbered_match(row) {
                    let nth = matches_so_far.entry(row.path.as_path()).or_default();
                    *nth += 1;
                    if *nth > 1 {
                        return (numbered_match(&record_name(row), *nth), None);
                    }
                }
                return (record_name(row), None);
            }
            let name = name_of(row);
            let folder = row
                .path
                .parent()
                .map(|parent| parent.to_string_lossy().replace(char::is_control, " "))
                .filter(|parent| !parent.is_empty() && counts.get(&name).copied().unwrap_or(0) > 1);
            (name, folder)
        })
        .collect()
}

/// A search match row: a byte offset into a file, with no graph label of its own.
#[cfg(feature = "plant-link-check")]
fn is_numbered_match(row: &catalog::Row) -> bool {
    row.offset.is_some() && row.graph_label.is_none()
}

/// A later match in the same file: `SPEC-0001 · Title` reads `SPEC-0001 #2 · Title`.
#[cfg(feature = "plant-link-check")]
fn numbered_match(label: &str, nth: usize) -> String {
    match label.split_once(" \u{b7} ") {
        Some((id, rest)) => format!("{id} #{nth} \u{b7} {rest}"),
        None => format!("{label} #{nth}"),
    }
}

/// Keeps the tail of a folder (`…/architecture`), the part that tells folders
/// apart, when the whole does not fit.
fn fit_folder(folder: &str, fits: &dyn Fn(&str) -> bool) -> Option<String> {
    if fits(folder) {
        return Some(folder.to_owned());
    }
    let parts: Vec<&str> = folder.split(['/', '\\']).collect();
    for keep in (1..parts.len()).rev() {
        let candidate = format!("…/{}", parts[parts.len() - keep..].join("/"));
        if fits(&candidate) {
            return Some(candidate);
        }
    }
    let last = parts.last().copied().unwrap_or_default();
    let chars: Vec<char> = last.chars().collect();
    (1..chars.len()).rev().find_map(|keep| {
        let candidate: String = std::iter::once('…')
            .chain(chars[chars.len() - keep..].iter().copied())
            .collect();
        fits(&candidate).then_some(candidate)
    })
}

/// Fits a row's name in two lines at most, never cutting its middle. A name that
/// fits stays whole. Otherwise it breaks after the last separator (`-`, `_`,
/// `.`, space, `/`) that fits on the first line, or where the first line is
/// full when no separator falls in its second half, and the rest goes on a
/// second line. Only when the rest does not fit either does the second line end
/// in an ellipsis, followed by the extension (`.md`) when it can keep one.
fn fit_row_name(name: &str, fits: &dyn Fn(&str) -> bool) -> String {
    if fits(name) {
        return name.to_owned();
    }
    let chars: Vec<char> = name.chars().collect();
    let text = |range: std::ops::Range<usize>| chars[range].iter().collect::<String>();
    // The longest first line that fits, at least one character.
    let full = (1..chars.len())
        .rev()
        .find(|&end| fits(&text(0..end)))
        .unwrap_or(1);
    // The extension's dot is no place to break: `plan.` over `md` reads badly.
    let extension_dot = chars.iter().rposition(|ch| *ch == '.');
    let separator = (full / 2..=full)
        .rev()
        .filter(|&end| end > 0 && Some(end - 1) != extension_dot)
        .find(|&end| matches!(chars[end - 1], '-' | '_' | '.' | ' ' | '/' | '\\'));
    // The break at a separator reads best, but the second line is the whole
    // room too: when the rest does not fit after it, the fullest first line
    // leaves the shortest rest, and only then does an ellipsis come in.
    let split = match separator {
        Some(end) if fits(&text(end..chars.len())) => end,
        _ if fits(&text(full..chars.len())) => full,
        other => other.unwrap_or(full),
    };
    let first = text(0..split);
    let rest = &chars[split..];
    if rest.is_empty() {
        return first;
    }
    let second: String = rest.iter().collect();
    if fits(&second) {
        return format!("{first}\n{second}");
    }
    // The extension, when the name has a short one that the rest contains.
    let extension = name
        .rfind('.')
        .map(|dot| &name[dot..])
        .filter(|ext| ext.chars().count() <= 8 && ext.chars().count() < rest.len())
        .unwrap_or("");
    let ext_len = extension.chars().count();
    let tail = |keep: usize| -> String {
        rest[..keep]
            .iter()
            .chain(std::iter::once(&'…'))
            .collect::<String>()
            + extension
    };
    let body = rest.len() - ext_len;
    let second = (1..body)
        .rev()
        .map(tail)
        .find(|candidate| fits(candidate))
        .or_else(|| {
            // No room for the extension: a plain end ellipsis.
            (1..rest.len())
                .rev()
                .map(|keep| rest[..keep].iter().chain(std::iter::once(&'…')).collect::<String>())
                .find(|candidate| fits(candidate))
        })
        .unwrap_or_else(|| "…".to_owned());
    format!("{first}\n{second}")
}

/// The browser lines for `texts` in `room` pixels and the width of the name
/// column (0 when no row has a folder, so every line is one field). A folder is
/// the second, dimmed field (`dim` is its format prefix); it is the folder that
/// gives way when the room is short, never the file name. A name too long for
/// its room takes a second line (see `fit_row_name`).
fn list_lines(
    texts: &[(String, Option<String>)],
    room: i32,
    dim: &str,
    measure: &dyn Fn(&str) -> i32,
) -> (Vec<String>, i32) {
    let fits_in = |limit: i32| move |text: &str| measure(text) <= limit;
    // Only the names with a folder beside them share the column.
    let widest = texts
        .iter()
        .filter(|(_, folder)| folder.is_some())
        .map(|(name, _)| measure(name))
        .max()
        .unwrap_or(0);
    let column = (widest + 12).min((room * 3 / 5).max(60)).min(room);
    let folder_room = (room - column - 6).max(0);
    // A folder squeezed to a fragment says nothing: with under 40 px for it,
    // every row keeps its name alone, at the full width.
    let two = folder_room >= 40 && texts.iter().any(|(_, folder)| folder.is_some());
    if !two {
        let fits = fits_in(room);
        return (
            texts
                .iter()
                .map(|(name, _)| fit_row_name(name, &fits))
                .collect(),
            0,
        );
    }
    let name_fits = fits_in(column - 8);
    let folder_fits = fits_in(folder_room);
    // A line without a tab is one field across the whole row, so a name with
    // no folder beside it keeps the full width.
    let whole_fits = fits_in(room);
    let lines = texts
        .iter()
        .map(|(name, folder)| {
            match folder.as_deref().and_then(|folder| fit_folder(folder, &folder_fits)) {
                Some(folder) => format!("{}\t{dim} {folder}", fit_row_name(name, &name_fits)),
                None => fit_row_name(name, &whole_fits),
            }
        })
        .collect();
    (lines, column)
}

fn record_name(row: &catalog::Row) -> String {
    if let Some(label) = &row.graph_label {
        return label.clone();
    }
    if let Some(label) = &row.record_metadata {
        return label.clone();
    }
    let path = row.path.to_string_lossy().replace(char::is_control, " ");
    #[cfg(feature = "plant-link-check")]
    if row.offset.is_some() {
        return search_label(&row.path);
    }
    path
}

/// A search hit's row: the identifier and title the file name carries
/// (`adr-0024-batch-ownership.md` reads `ADR-0024 · Batch ownership`); where in
/// the file the match is goes to the tooltip.
fn search_label(path: &std::path::Path) -> String {
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().replace(char::is_control, " "))
        .unwrap_or_default();
    let parts: Vec<&str> = stem.split('-').filter(|part| !part.is_empty()).collect();
    let capital = |words: &[&str]| {
        let text = words.join(" ");
        let mut letters = text.chars();
        letters
            .next()
            .map(|first| first.to_uppercase().chain(letters).collect::<String>())
            .unwrap_or_default()
    };
    match parts.as_slice() {
        [kind, number, rest @ ..]
            if kind.chars().all(|ch| ch.is_ascii_alphabetic())
                && (2..=6).contains(&kind.len())
                && number.chars().all(|ch| ch.is_ascii_digit()) =>
        {
            let id = format!("{}-{number}", kind.to_uppercase());
            if rest.is_empty() {
                id
            } else {
                format!("{id} \u{b7} {}", capital(rest))
            }
        }
        [] => path.to_string_lossy().replace(char::is_control, " "),
        words => capital(words),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The drill-in page's right edge on a real display: a drag over the page
    /// resizes the column, a double-click restores the starting width, the bar
    /// it shows while hovered goes away with the pointer, the keyboard focus never
    /// moves, and a wrapped name's row really is two lines tall (a press on its
    /// second line selects it, not the next row).
    #[test]
    #[ignore = "requires a display and xdotool: run under xvfb-run"]
    fn the_drill_page_edge_resizes_the_sidebar_and_wrapped_rows_are_two_lines_tall() {
        use crate::dynamic_panes::drill::support;
        use crate::dynamic_panes::sidebar;
        use fltk::{
            enums::{Color, Font, FrameType},
            frame::Frame,
            window::Window,
        };
        const CHILD: &str = "CYPRESS_SIDEBAR_EDGE_CHILD";
        const NAME: &str = "dynamic_panes::inspector::tests::the_drill_page_edge_resizes_the_sidebar_and_wrapped_rows_are_two_lines_tall";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args(["--ignored", "--exact", NAME, "--nocapture", "--test-threads=1"])
                .env(CHILD, "1")
                .output()
                .expect("run the edge child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "edge child failed:\n{log}");
            assert!(log.contains("sidebar-edge-ok"), "child did not finish:\n{log}");
            return;
        }
        let _app = app::App::default();
        fltk::misc::Tooltip::disable();
        let (window_width, height) = (1200, 600);
        let mut window = Window::new(0, 0, window_width, height, "Sidebar edge");
        let mut field = Input::new(1100, 10, 90, 24, None);
        let sidebar = sidebar::Sidebar::new();
        let mut column = sidebar.widget.clone();
        // The page and panel stand-ins, above the sidebar as in the application.
        let mut page = Frame::new(0, 0, 0, 0, None);
        page.set_frame(FrameType::FlatBox);
        page.set_color(Color::from_rgb(20, 60, 20));
        let mut list = HoldBrowser::new(0, 0, 0, 0, None);
        list.set_text_size(13);
        let mut edge = sidebar::edge_handle(&sidebar);
        window.end();
        let place = {
            let (mut column, mut page, mut list, mut edge) =
                (column.clone(), page.clone(), list.clone(), edge.clone());
            move |width: i32| {
                column.resize(0, 0, width, height);
                page.resize(0, 0, width, height);
                list.resize(10, 150, width - 20, 300);
                edge.resize(width - sidebar::GRIP, 0, sidebar::GRIP, height);
            }
        };
        sidebar.state.borrow_mut().sync_window(window_width);
        let clicks: Rc<RefCell<Vec<sidebar::Click>>> = Rc::new(RefCell::new(Vec::new()));
        {
            let seen = clicks.clone();
            let state = sidebar.state.clone();
            let mut place = place.clone();
            sidebar.links.borrow_mut().activate = Box::new(move |click| {
                seen.borrow_mut().push(click);
                if click == sidebar::Click::Layout {
                    let width = state.borrow().current_width();
                    place(width);
                    app::redraw();
                }
            });
        }
        let mut place = place;
        place(sidebar.width());
        edge.show();
        column.show();
        window.show();
        // A wrapped row, then a one-line row, with the spacers the list uses.
        fltk::draw::set_font(Font::Helvetica, 13);
        let line_height = fltk::draw::height();
        let mut spacers = RowSpacers::default();
        list.add("rollout-checklist-\ngovernance-plan.md");
        list.set_icon(1, Some(spacers.image(line_height, true)));
        list.add("README.md");
        list.set_icon(2, Some(spacers.image(line_height, false)));
        field.take_focus().expect("the field takes focus");
        let focused = app::focus().map(|w| w.as_widget_ptr());
        support::pump();

        let start = sidebar.width();
        assert_eq!(start, sidebar::EXPANDED_WIDTH);
        // Hovering shows the bar; leaving takes it away again.
        let bar_at = |window: &mut Window, x: i32| {
            let data = support::snapshot(window);
            let at = ((300 * window.w() + x) * 3) as usize;
            (data[at], data[at + 1], data[at + 2])
        };
        support::move_to(&window, 500, 300);
        let rest = bar_at(&mut window, start - 2);
        support::move_to(&window, start - 3, 300);
        assert_ne!(bar_at(&mut window, start - 2), rest, "no bar while hovered");
        support::move_to(&window, 500, 300);
        assert_eq!(bar_at(&mut window, start - 2), rest, "the bar stayed behind");

        // A drag 100 px to the right widens the column by 100 px.
        let drag = |from: i32, to: i32| {
            support::move_to(&window, from, 300);
            std::process::Command::new("xdotool").args(["mousedown", "1"]).status().unwrap();
            support::pump();
            for step in 1..=5 {
                support::move_to(&window, from + (to - from) * step / 5, 300);
            }
            std::process::Command::new("xdotool").args(["mouseup", "1"]).status().unwrap();
            support::pump();
        };
        drag(start - 3, start + 97);
        assert_eq!(sidebar.width(), start + 100);
        assert_eq!(column.w(), start + 100);
        assert_eq!(clicks.borrow().last(), Some(&sidebar::Click::LayoutSettled));
        // Past 45 percent of the window it stops there.
        let wide = sidebar.width();
        drag(wide - 3, 1000);
        assert_eq!(sidebar.width(), window_width * 9 / 20);
        // A double-click puts the starting width back.
        let edge_x = sidebar.width() - 3;
        support::move_to(&window, edge_x, 300);
        std::process::Command::new("xdotool")
            .args(["click", "--repeat", "2", "--delay", "80", "1"])
            .status()
            .unwrap();
        support::pump();
        assert_eq!(sidebar.width(), sidebar::EXPANDED_WIDTH);
        assert_eq!(clicks.borrow().last(), Some(&sidebar::Click::LayoutSettled));
        // Nothing on the edge moved the keyboard.
        assert_eq!(app::focus().map(|w| w.as_widget_ptr()), focused);

        // The wrapped row is two lines tall: its second line selects it.
        let first_row = list.y() + 2;
        support::click_at(&window, list.x() + 40, first_row + line_height + line_height / 2);
        assert_eq!(list.value(), 1, "the second line of a wrapped row is that row");
        support::click_at(&window, list.x() + 40, first_row + 2 * line_height + 2 + line_height / 2);
        assert_eq!(list.value(), 2);
        window.hide();
        eprintln!("sidebar-edge-ok");
    }

    #[test]
    fn another_plant_opens_on_the_section_the_open_page_showed() {
        let mut state = State {
            embedded: true,
            wide_open: true,
            ..State::default()
        };
        // The page is open on Cycle readiness for the first plant.
        state.project = Some(ProjectId::Alpha);
        state.selection.insert(ProjectId::Alpha, Section::CycleReadiness);
        state.remember_open_section();
        // The selection moves to a console of another plant, through a console
        // that belongs to no plant.
        state.project = None;
        state.remember_open_section();
        state.project = Some(ProjectId::Beta);
        state.adopt_carried_section();
        assert_eq!(state.section(), Some(Section::CycleReadiness));
        // Back on the first plant, still the same section.
        state.remember_open_section();
        state.project = Some(ProjectId::Alpha);
        state.adopt_carried_section();
        assert_eq!(state.section(), Some(Section::CycleReadiness));

        // With the page closed (the nav list) nothing is carried.
        let mut closed = State {
            embedded: true,
            wide_open: false,
            ..State::default()
        };
        closed.project = Some(ProjectId::Alpha);
        closed.selection.insert(ProjectId::Alpha, Section::Design);
        closed.remember_open_section();
        closed.project = Some(ProjectId::Beta);
        closed.adopt_carried_section();
        assert_eq!(closed.section(), Some(Section::Overview));
    }

    #[test]
    fn scoped_path_filter_reaches_later_pages_and_does_not_match_metadata_labels() {
        let mut fixture = catalog::CatalogView::synthetic(Section::Specifications);
        assert!(fixture.paging().1);
        let filtered = fixture
            .filter("spec-0012.MD", catalog::Filter::Path)
            .unwrap();
        assert_eq!(filtered.visible().len(), 1);
        assert_eq!(
            filtered.visible()[0].path.to_str(),
            Some("docs/graph/specs/SPEC-0012.md")
        );
        fixture.turn(1);
        assert!(fixture
            .visible()
            .iter()
            .any(|row| row == &filtered.visible()[0]));
        fixture.turn(-1);
        assert!(!filtered.paging().1);
        let empty = fixture
            .filter("terminal focus ownership", catalog::Filter::Path)
            .unwrap();
        assert_eq!(
            empty.filter_status(catalog::Filter::Path),
            "No matching paths"
        );
        assert!(fixture.paging().1);
        assert!(Section::Specifications.supports_path_filter());
        assert!(!Section::Documents.supports_path_filter());
        assert!(!Section::Search.supports_path_filter());
    }

    #[test]
    fn an_incomplete_catalog_cannot_claim_a_filter_found_no_project_matches() {
        let fixture = catalog::CatalogView::synthetic(Section::Evaluations);
        let empty = fixture
            .filter("no-such-path", catalog::Filter::Path)
            .unwrap();
        assert!(empty.visible().is_empty());
        assert_eq!(
            empty.filter_status(catalog::Filter::Path),
            "No matches in loaded paths · Incomplete"
        );
        assert!(catalog::CatalogView::Loading
            .filter("fixture", catalog::Filter::Path)
            .is_none());
    }

    #[test]
    fn temporary_compact_reader_retains_only_its_catalog_context() {
        let mut layout = crate::pane_layout::Layout::default();
        let console = layout.open_first().unwrap();
        let alpha = Context {
            project: ProjectId::Alpha,
            console,
            selection_epoch: 2,
        };
        let other = Context {
            project: ProjectId::Beta,
            ..alpha
        };
        let revised = Context {
            selection_epoch: 3,
            ..alpha
        };
        let mut state = State {
            project: Some(ProjectId::Alpha),
            ..State::default()
        };
        for section in [Section::Documents, Section::Specifications] {
            state.selection.insert(ProjectId::Alpha, section);
            state.set_open(700, true);
            assert!(state.park_catalog(700, alpha));
            assert_eq!(state.placement(700), Placement::Hidden);
            assert!(state.keeps_parked_catalog(Some(alpha)));
            assert!(!state.keeps_parked_catalog(None));
            assert!(!state.keeps_parked_catalog(Some(other)));
            assert!(!state.keeps_parked_catalog(Some(revised)));
            state.selection.insert(ProjectId::Alpha, Section::Search);
            assert!(!state.keeps_parked_catalog(Some(alpha)));
        }
    }

    #[test]
    fn a_single_wide_result_leaves_room_above_its_horizontal_scrollbar() {
        use super::super::{ARRANGE_HEIGHT, LIFECYCLE_HEIGHT, TOOLBAR_HEIGHT, WINDOW_MIN_HEIGHT};
        assert_eq!(catalog_record_height(1, 200, 16), ROW_ESTIMATE + 16);
        let panel = WINDOW_MIN_HEIGHT - ARRANGE_HEIGHT - LIFECYCLE_HEIGHT - TOOLBAR_HEIGHT;
        for (input, overview) in [(32, 0), (0, OVERVIEW_DETAILS_HEIGHT + 4)] {
            let available = catalog_available_height(panel, input, overview);
            assert_eq!(catalog_record_height(1, available - available / 2, 16), ROW_ESTIMATE + 16);
        }
    }

    /// Needs a display and xdotool. The panel's controls are drawn as buttons (a
    /// 1 px border in the border token) and a real click on each still sends its
    /// action; the filter's clear mark empties the field and applies the empty filter.
    #[test]
    #[ignore = "requires a display and xdotool: run under xvfb-run"]
    fn the_panel_controls_are_drawn_as_buttons_and_a_click_on_each_still_acts() {
        use crate::dynamic_panes::drill::support;
        const CHILD: &str = "CYPRESS_INSPECTOR_BUTTONS_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args([
                    "--ignored",
                    "--exact",
                    "dynamic_panes::inspector::tests::the_panel_controls_are_drawn_as_buttons_and_a_click_on_each_still_acts",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env(CHILD, "1")
                .output()
                .expect("run the buttons child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "buttons child failed:\n{log}");
            assert!(log.contains("inspector-buttons-ok"), "child did not finish:\n{log}");
            return;
        }
        let _app = app::App::default();
        let events = Rc::new(RefCell::new(Vec::<String>::new()));
        let mut window = fltk::window::Window::new(0, 0, 300, 420, "Inspector buttons");
        let log = events.clone();
        let mut inspector = Inspector::new(
            || {},
            move |_, event| {
                log.borrow_mut().push(match event {
                    Event::FilterCatalog(query, _) => format!("filter:{query}"),
                    Event::Page(step, _) => format!("page:{step}"),
                    Event::Refresh => "refresh".to_owned(),
                    _ => "other".to_owned(),
                });
            },
        );
        window.end();
        inspector.panel.resize(0, 0, 300, 420);
        window.show();
        let console = crate::pane_layout::Layout::default().open_first().unwrap();
        inspector.set_context(Some(Context {
            console,
            project: ProjectId::Alpha,
            selection_epoch: 1,
        }));
        inspector.panel.show();
        inspector.refresh.show();
        inspector.query_mode.set(QueryMode::Paths);
        inspector.search_controls.show();
        inspector.page_row.show();
        inspector.previous_page.deactivate();
        inspector.next_page.activate();
        inspector.panel.layout();
        support::pump();
        let tokens = theme::tokens::tokens();
        let pixels = support::snapshot(&mut window);
        let at = |x: i32, y: i32| {
            let index = ((y * window.w() + x) * 3) as usize;
            (pixels[index], pixels[index + 1], pixels[index + 2])
        };
        let centre = |widget: &dyn WidgetExt| (widget.x() + widget.w() / 2, widget.y() + widget.h() / 2);
        // A compositor can give the first button keyboard focus on show.
        // Its focus ring paints over the top edge of the ordinary border.
        for (name, widget) in [
            ("refresh", &inspector.refresh as &dyn WidgetExt),
            ("next", &inspector.next_page as &dyn WidgetExt),
        ] {
            let (x, _) = centre(widget);
            let border = if widget.has_focus() && theme::focus_ring_visible() {
                tokens.accent_bright
            } else {
                tokens.border_input
            };
            assert_eq!(at(x, widget.y()), border, "{name} has no border");
            assert_ne!(at(widget.x() + 3, widget.y() + 3), tokens.sidebar, "{name} has no fill");
        }
        let disabled = &inspector.previous_page;
        assert_eq!(
            at(disabled.x() + disabled.w() / 2, disabled.y()),
            tokens.border,
            "a disabled button has the dim border"
        );
        let field = inspector.search_input.parent().unwrap();
        assert_eq!(at(field.x() + field.w() / 2, field.y()), tokens.border_input);
        // A click on each acts.
        let (x, y) = centre(&inspector.refresh);
        support::click_at(&window, x, y);
        let (x, y) = centre(&inspector.next_page);
        support::click_at(&window, x, y);
        inspector.search_input.set_value("readme");
        window.redraw();
        support::pump();
        support::click_at(&window, field.x() + field.w() - FIELD_RIGHT / 2, field.y() + field.h() / 2);
        support::pump();
        assert_eq!(inspector.search_input.value(), "");
        assert_eq!(*events.borrow(), ["refresh", "page:1", "filter:"]);
        eprintln!("inspector-buttons-ok");
    }

    fn path_row(path: &str) -> catalog::Row {
        let mut row = catalog::Row::graph(path.into(), "label".into(), None);
        row.graph_label = None;
        row
    }

    #[test]
    fn a_path_row_shows_its_file_name_and_the_folder_only_to_tell_twins_apart() {
        let rows = [
            path_row("docs/graph/architecture/README.md"),
            path_row("docs/graph/architecture/decomposer.md"),
            path_row("docs/graph/api/README.md"),
        ];
        let refs: Vec<&catalog::Row> = rows.iter().collect();
        assert_eq!(
            row_texts(&refs),
            [
                ("README.md".to_owned(), Some("docs/graph/architecture".to_owned())),
                ("decomposer.md".to_owned(), None),
                ("README.md".to_owned(), Some("docs/graph/api".to_owned())),
            ]
        );
        // Without a twin the folder never shows, however deep the file is.
        let alone = [path_row("docs/graph/architecture/deep/x/README.md")];
        let refs: Vec<&catalog::Row> = alone.iter().collect();
        assert_eq!(row_texts(&refs), [("README.md".to_owned(), None)]);
        // A row with its own label keeps it, and never counts as a twin.
        let mut captioned = path_row("docs/graph/specs/README.md");
        captioned.record_metadata = Some("SPEC-0001 · Title".into());
        let plain = path_row("docs/graph/api/README.md");
        let refs = [&captioned, &plain];
        assert_eq!(
            row_texts(&refs),
            [
                ("SPEC-0001 · Title".to_owned(), None),
                ("README.md".to_owned(), None)
            ]
        );
        // The full path stays the tooltip.
        assert!(record_tooltip(&plain).ends_with("docs/graph/api/README.md"));
    }

    #[test]
    fn the_folder_gives_way_before_the_file_name_does() {
        let measure = |text: &str| text.chars().count() as i32 * 7;
        let texts = [
            ("README.md".to_owned(), Some("docs/graph/architecture".to_owned())),
            ("README.md".to_owned(), Some("docs/graph/api".to_owned())),
            ("notes.md".to_owned(), None),
        ];
        let (lines, column) = list_lines(&texts, 190, "\u{1}C1", &measure);
        assert!(column > 0);
        assert_eq!(lines[0], "README.md\t\u{1}C1 …/architecture");
        assert_eq!(lines[1], "README.md\t\u{1}C1 docs/graph/api");
        assert_eq!(lines[2], "notes.md");
        // A row with no folder beside it uses the whole row, not the name column.
        let mixed = [
            ("README.md".to_owned(), Some("docs/a".to_owned())),
            ("README.md".to_owned(), Some("docs/b".to_owned())),
            ("a-rather-long-decision-record-name.md".to_owned(), None),
        ];
        let (lines, column) = list_lines(&mixed, 300, "\u{1}C1", &measure);
        assert!(column > 0 && measure("a-rather-long-decision-record-name.md") > column);
        assert_eq!(lines[2], "a-rather-long-decision-record-name.md");
        // No room for a folder: the name alone, never a cut name.
        let (lines, _) = list_lines(&texts, 90, "\u{1}C1", &measure);
        assert!(lines.iter().all(|line| !line.contains('\t')));
        assert!(lines[0].starts_with("README"));
        // No twins: one field per line and no column.
        let single = [("a.md".to_owned(), None), ("b.md".to_owned(), None)];
        assert_eq!(list_lines(&single, 200, "\u{1}C1", &measure).1, 0);
        // The folder keeps its tail.
        let fits = |text: &str| text.chars().count() <= 14;
        assert_eq!(fit_folder("docs/graph/architecture", &fits).as_deref(), Some("…/architecture"));
        assert_eq!(fit_folder("a/b", &fits).as_deref(), Some("a/b"));
        let tail = fit_folder("x/very-very-long-folder-name", &fits).unwrap();
        assert!(tail.starts_with('…') && tail.ends_with("name") && tail.chars().count() <= 14);
    }

    #[test]
    fn a_long_name_wraps_over_two_lines_and_is_never_cut_in_the_middle() {
        let within = |chars: usize| move |text: &str| text.chars().count() <= chars;
        let name = "rollout-checklist-governance-plan.md";
        // Room for the whole name: one line, untouched.
        assert_eq!(fit_row_name(name, &within(40)), name);
        // Not enough: it breaks after a separator and both halves are whole.
        let wrapped = fit_row_name(name, &within(22));
        assert_eq!(wrapped, "rollout-checklist-\ngovernance-plan.md");
        assert_eq!(wrapped.replace('\n', ""), name, "nothing is dropped");
        // The extension stays with the word before it.
        assert_eq!(
            fit_row_name(name, &within(34)),
            "rollout-checklist-governance-\nplan.md"
        );
        // Two lines are not enough: the second ends in an ellipsis and keeps
        // the extension.
        let cut = fit_row_name("garden-draft-voice-assistant-subset-plan.md", &within(14));
        let (first, second) = cut.split_once('\n').expect("two lines");
        assert_eq!(first, "garden-draft-");
        assert!(second.ends_with("….md"), "{second:?}");
        assert!(second.chars().count() <= 14);
        assert!(!first.contains('…'), "the first line is never shortened");
        // No separator in the second half of the line: a hard break where the
        // line is full.
        assert_eq!(fit_row_name("abcdefghijklmnop", &within(10)), "abcdefghij\nklmnop");
        // A name without an extension ends in a plain ellipsis.
        let plain = fit_row_name("abcdefghijklmnopqrstuvwxyz", &within(8));
        assert_eq!(plain, "abcdefgh\nijklmno…");
        // A long name keeps its extension at the end of the second line.
        let long = "spec-0001-orchard-irrigation-scheduler-with-an-extremely-long-file-name-for-wrapping-tests.md";
        let cut = fit_row_name(long, &within(33));
        assert!(cut.ends_with("….md"), "{cut:?}");
        assert!(cut.lines().all(|line| line.chars().count() <= 33), "{cut:?}");
        // Nothing fits: never a panic, never an empty row.
        assert!(!fit_row_name("name.md", &within(0)).is_empty());
        assert_eq!(fit_row_name("", &within(0)), "");
    }

    #[test]
    fn later_matches_in_one_file_carry_their_number() {
        assert_eq!(numbered_match("SPEC-0001 \u{b7} Title", 2), "SPEC-0001 #2 \u{b7} Title");
        assert_eq!(numbered_match("Harvest day checklist", 3), "Harvest day checklist #3");
    }

    #[test]
    fn a_search_hit_reads_as_identifier_and_title() {
        let label = |path: &str| search_label(std::path::Path::new(path));
        assert_eq!(label("docs/graph/decisions/adr-0024-batch-ownership.md"), "ADR-0024 \u{b7} Batch ownership");
        assert_eq!(label("docs/graph/specs/spec-0012.md"), "SPEC-0012");
        assert_eq!(label("docs/graph/runbooks/harvest-day-checklist.md"), "Harvest day checklist");
    }

    #[test]
    fn list_rows_stay_readable_from_the_narrowest_to_the_widest_sidebar() {
        // About 7 px a character at the list's 13 px text.
        let measure = |text: &str| text.chars().count() as i32 * 7;
        let names = [
            "rollout-checklist-governance-plan.md",
            "garden-draft-voice-assistant-subset-plan.md",
            "README.md",
        ];
        let texts: Vec<(String, Option<String>)> =
            names.iter().map(|name| ((*name).to_owned(), None)).collect();
        // The room the list gets in a 200 px sidebar, the starting 280 px one and
        // the widest a 3440 px window allows (45 percent, 1548 px).
        for (sidebar, wrapped_rows) in [(200, 2), (280, 2), (500, 0), (1548, 0)] {
            let room = list_room(sidebar, 15);
            let (lines, _) = list_lines(&texts, room, "\u{1}C1", &measure);
            for (line, name) in lines.iter().zip(names) {
                assert!(
                    line.lines().all(|part| measure(part) <= room),
                    "{line:?} overflows {room} px"
                );
                assert!(line.lines().count() <= 2, "{line:?}");
                if !line.contains('…') {
                    assert_eq!(line.replace('\n', ""), name, "a whole name at {sidebar} px");
                }
            }
            assert_eq!(
                lines.iter().filter(|line| line.contains('\n')).count(),
                wrapped_rows,
                "{sidebar} px: {lines:?}"
            );
            if sidebar >= crate::dynamic_panes::sidebar::EXPANDED_WIDTH {
                assert!(lines.iter().all(|line| !line.contains('…')), "{sidebar} px: {lines:?}");
            }
        }
    }

    #[test]
    fn controls_say_what_they_do_and_paging_shows_only_with_several_pages() {
        for (mode, status) in [
            (QueryMode::Search, false),
            (QueryMode::Graph, false),
            (QueryMode::Paths, false),
            (QueryMode::PlanRows, false),
            (QueryMode::PlanRows, true),
        ] {
            let (hint, tooltip) = query_hint(mode, status);
            assert!(!hint.is_empty() && tooltip.len() > hint.len());
            assert!(!query_submit_label(mode, status).is_empty());
        }
        assert_eq!(query_hint(QueryMode::Paths, false).0, "Filter by path");
        assert_eq!(list_caption(Section::Architecture), "FILES IN THIS SECTION");
        assert_eq!(REFRESH_TOOLTIP, "Reload this list from the project folder");
        let rows: Vec<catalog::Row> = (0..9).map(|n| path_row(&format!("docs/f{n}.md"))).collect();
        let view = catalog::CatalogView::ready(rows, false);
        assert_eq!(view.page_position(), Some((1, 2)));
        assert_eq!(catalog::CatalogView::Loading.page_position(), None);
    }

    #[test]
    fn matching_captions_keep_distinct_source_tooltips() {
        let mut first = catalog::Row::graph(
            "docs/graph/specs/alpha/SPEC-0001.md".into(),
            "fixture".into(),
            None,
        );
        first.graph_label = None;
        first.record_metadata = Some("SPEC-0001 · draft · Same title".into());
        let mut second = first.clone();
        second.path = "docs/graph/specs/beta/SPEC-0001.md".into();
        assert_eq!(record_name(&first), record_name(&second));
        assert!(record_tooltip(&first).ends_with("docs/graph/specs/alpha/SPEC-0001.md"));
        let labels = [record_tooltip(&first), record_tooltip(&second)];
        assert!(
            record_tooltip_for_line(1, &labels).ends_with("docs/graph/specs/alpha/SPEC-0001.md")
        );
        assert!(record_tooltip_for_line(2, &labels).ends_with("docs/graph/specs/beta/SPEC-0001.md"));
        assert_eq!(record_tooltip_for_line(0, &labels), "");
        assert_eq!(record_tooltip_for_line(3, &labels), "");
    }

    #[test]
    fn populated_search_and_query_accessibility_nodes_do_not_overlap() {
        let navigation_end = NAVIGATION_START + NAVIGATION.len() as u64;
        assert!(navigation_end <= RECORD_LIST_NODE);
        assert!(FIRST_RECORD_NODE + catalog::MAX_PAGE_SIZE as u64 <= SEARCH_QUERY_NODE);
        assert!(SEARCH_SUBMIT_NODE < NODES_PER_PRESENTATION);
    }

    #[test]
    fn overview_elides_metadata_without_hiding_collection_completeness() {
        let description = format!(
            "CYPRESS version: {}\nWorking tree status unavailable\nRecorded HEAD branch: {}\nOverview records incomplete",
            "x".repeat(90),
            "é".repeat(90)
        );
        let compact = fit_overview_label(&description, 34, |line| line.chars().count() as i32);
        assert!(compact.lines().next().unwrap().ends_with('…'));
        assert!(compact.lines().nth(2).unwrap().ends_with('…'));
        assert_eq!(compact.lines().last(), Some("Overview records incomplete"));
    }

    #[test]
    fn only_a_left_double_click_on_a_selected_record_opens_it() {
        assert_eq!(pointer_record(3, 1, true, true), Some(2));
        assert_eq!(pointer_record(0, 1, true, true), None);
        assert_eq!(pointer_record(3, 1, false, true), None);
        assert_eq!(pointer_record(3, 1, true, false), None);
        assert_eq!(pointer_record(3, 2, true, true), None);
        assert_eq!(pointer_record(3, 3, true, true), None);
    }

    #[test]
    fn wide_sidebar_preference_survives_compact_navigation() {
        let mut state = State::default();
        assert_eq!(state.placement(1512), Placement::Sidebar);
        assert_eq!(state.placement(900), Placement::Hidden);
        state.set_open(900, true);
        assert_eq!(state.placement(900), Placement::WorkArea);
        state.set_open(1512, false);
        assert_eq!(state.placement(1512), Placement::Hidden);
        assert_eq!(state.placement(900), Placement::WorkArea);
    }

    #[test]
    fn section_history_follows_project_switches_without_fabricated_empty_context() {
        let mut state = State::default();
        assert!(state.section().is_none());
        state.project = Some(ProjectId::Alpha);
        state
            .selection
            .insert(ProjectId::Alpha, Section::Development);
        state.project = Some(ProjectId::Beta);
        assert_eq!(state.section(), Some(Section::Overview));
        state.project = Some(ProjectId::Alpha);
        assert_eq!(state.section(), Some(Section::Development));
    }

    #[test]
    fn a_heading_does_not_replace_the_last_valid_navigation_row() {
        let clicked = Section::Decisions.line();
        assert_eq!(section_at(clicked), Some(Section::Decisions));
        assert_eq!(section_at(clicked + 1), None);
        assert_eq!(
            next_section(clicked, 1),
            Some((Section::Verification.line(), Section::Verification))
        );
    }

    #[test]
    fn reopen_invalidates_an_older_row_action_while_retaining_project_navigation() {
        let mut state = State::default();
        state.project = Some(ProjectId::Alpha);
        state
            .selection
            .insert(ProjectId::Alpha, Section::Development);
        state.set_open(900, true);
        let queued = state.presentation;
        state.set_open(900, false);
        state.set_open(900, true);
        assert_ne!(queued, state.presentation);
        assert_eq!(state.section(), Some(Section::Development));
    }

    #[test]
    fn a_native_resize_epoch_invalidates_queued_rows_even_after_a_width_round_trip() {
        let mut state = State::default();
        assert_eq!(state.sync_presentation(1280, 0), Placement::Sidebar);
        let before = state.presentation;
        // Two native resizes were delivered before the queued row action.
        assert_eq!(state.sync_presentation(1280, 2), Placement::Sidebar);
        assert_ne!(before, state.presentation);
    }
}

/// Empties a browser, icons first (see `Inspector::clear_record_lines`).
fn clear_browser<B: fltk::prelude::BrowserExt>(browser: &mut B) {
    for line in 1..=browser.size() {
        browser.set_icon(line, None::<fltk::image::RgbImage>);
    }
    browser.clear();
}
