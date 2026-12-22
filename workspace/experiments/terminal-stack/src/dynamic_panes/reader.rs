//! Opt-in right-hand reader for the dynamic layout trial.
pub(super) mod ax;
pub(super) mod binding;
mod doc_header;
mod find;
mod open_external;
pub(super) mod grip;
pub(crate) mod outline;
mod tabs;

use super::{ConsoleId, ProjectId};
use crate::hit_test::VisibleReferences;
use crate::icons::Icon;
use crate::theme;
use crate::{reader_surface, set_reader_text, ReaderSurface};
use fltk::{
    app,
    button::Button,
    enums::{Align, Event as NativeEvent, FrameType, Key, Shortcut},
    frame::Frame,
    group::Flex,
    prelude::*,
};
use std::{
    cell::Cell,
    io,
    rc::Rc,
    time::{Duration, Instant},
};

use crate::source_pages::{Move as SourceMove, Window as SourceWindow};

const SOURCE_FIXTURE: [&str; 3] = [
    "# Synthetic large source\nFirst window · café\n",
    "Second window · 世界\nThe open document and version stay pinned.\n",
    "Final window · نهاية\nEnd of synthetic source.\n",
];

const REFERENCE: &str = "ADR-034";
const SPEC_REFERENCE: &str = "SPEC-0007";
const CONTRACT_REFERENCE: &str = "SPEC-0007/PROJECT_IDENTITY";
const NODE_REFERENCE: &str = "subsystem.fixture";
const PLAN_REFERENCE: &str = "plans/grill/increment-02-fixture.md";
const SESSION_REFERENCE: &str = "plans/sessions/2026-01-02-fixture.md";
pub(super) const EVIDENCE_FIXTURE: &str = "Synthetic evidence";
pub(super) const USAGE_FIXTURE: &str = "Synthetic recorded usage";
const USAGE_FIXTURE_RAW: &str =
    "### Session metrics\n\n- Agent usage: reported in delivery notes\n- Tokens: unavailable\n";
const EVIDENCE_FIXTURE_RAW: &str = "{\"id\":\"fixture-001\",\"command\":\"check --fixture\",\"result\":\"fail\",\"by\":\"tester\",\"at\":\"2026-01-02T03:04:05+00:00\",\"inputs\":[\"check.fixture\"],\"env\":\"fixture environment\",\"fresh_for\":900,\"external\":false}\n{malformed fixture line\n";
const COMPACT_WIDTH: i32 = 1000;
const PANEL_MARGIN: i32 = 8;
/// The `Read-only · Plant-relative reference` note under an open document.
const NOTE_HEIGHT: i32 = 32;
/// The status row's height when it has something to show.
const STATUS_ROW: i32 = 23;
/// The size of a widget that is present only for its state: FLTK's Flex reads 0
/// as "flexible".
const ABSENT: i32 = 1;
/// The reference picker's Back to console row.
const BACK_ROW_HEIGHT: i32 = 32;
pub(super) const SIDE_WIDTH: i32 = 445;
pub(super) const READ_ONLY_ENV: &str = "CYPRESS_DYNAMIC_READONLY_READER";
const CHAPTERS: [&str; 4] = ["Context", "Decision", "Consequences", "Verification"];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Context {
    pub(super) console: ConsoleId,
    pub(super) project: ProjectId,
    pub(super) selection_epoch: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Ticket {
    pub(super) context: Context,
    revision: u64,
}

#[derive(Clone)]
pub(super) enum Event {
    FindReferences,
    Open(String),
    #[cfg(feature = "plant-link-check")]
    OpenCatalogRecord(
        std::path::PathBuf,
        crate::plant::FileVersion,
        Option<(std::path::PathBuf, crate::plant::FileVersion)>,
    ),
    #[cfg(feature = "plant-link-check")]
    OpenSourceRecord(crate::document_search::DocumentHit, Option<String>),
    /// A click on a printed path of a project file (relative to the plant root)
    /// and the line it named.
    #[cfg(feature = "plant-link-check")]
    OpenProjectFile(std::path::PathBuf, Option<u32>),
    #[cfg(feature = "plant-link-check")]
    DocumentHistory(crate::link_demo::DocumentMovement, u64),
    #[cfg(feature = "plant-link-check")]
    ToggleTables(u64),
    #[cfg(feature = "plant-link-check")]
    MoveTable(crate::reader_tables::Move, u64),
    #[cfg(feature = "plant-link-check")]
    OpenTableSource(u64),
    #[cfg(feature = "plant-link-check")]
    LocalLink {
        pressed: usize,
        released: usize,
        revision: u64,
    },
    #[cfg(feature = "plant-link-check")]
    NextLocalLink,
    #[cfg(feature = "plant-link-check")]
    OpenSelectedLink(u64),
    #[cfg(feature = "plant-link-check")]
    CloseImage(u64),
    #[cfg(feature = "plant-link-check")]
    ReloadImage(u64),
    ToggleSource,
    /// A click on the view tabs (Rendered, Source, Outline): resolved against the
    /// reader's current view into its existing toggles.
    SelectTab(tabs::Tab),
    Find(find::Action, u64),
    SourceMove(SourceMove, SourceWindow),
    SourceGo(String, SourceWindow),
    ToggleOutline,
    OutlineMove(isize),
    OutlineFilter(String),
    OutlineScope,
    OutlineOpen(usize),
    FocusReader,
    Close,
    /// Hide the inspector but keep its document open.
    Collapse,
    /// Show the inspector (with its open document, or its empty state).
    Expand,
    /// Copy the open document's plant-relative path.
    CopyPath,
    /// Open the document's file with the system's default program.
    OpenExternal,
    /// A missing reference's Refresh: the dispatcher forwards it to the
    /// inspector's own Refresh.
    RefreshProject,
    /// A missing reference's Browse: the dispatcher opens the records.
    BrowseRecords,
    Choose(isize),
    OpenChoice,
    TextSection(isize),
}

pub(super) enum FocusChange {
    Keep,
    Reader,
    Console,
}

#[derive(Default)]
enum Page {
    #[default]
    Closed,
    Picking,
    Loading(Ticket),
    Ready {
        ticket: Ticket,
        source: bool,
    },
}

#[cfg(feature = "plant-link-check")]
#[derive(Default)]
enum TablesPane {
    #[default]
    Closed,
    Loading,
    Ready(crate::reader_tables::View),
    Failed(String),
}

#[derive(Default)]
struct State {
    context: Option<Context>,
    revision: u64,
    page: Page,
}

pub(super) enum Backend {
    Synthetic,
    #[cfg(feature = "plant-link-check")]
    ReadOnly(crate::link_demo::LinkDemo),
}

impl Backend {
    #[cfg(feature = "plant-link-check")]
    pub(super) fn cloned_plants(&self) -> Option<[crate::plant::Plant; 2]> {
        match self {
            Self::ReadOnly(demo) => Some([demo.plant(0).clone(), demo.plant(1).clone()]),
            Self::Synthetic => None,
        }
    }

    pub(super) fn configured() -> io::Result<Option<Self>> {
        let synthetic = std::env::var("CYPRESS_DYNAMIC_READER_FIXTURE").as_deref() == Ok("1");
        let read_only = std::env::var(READ_ONLY_ENV).as_deref() == Ok("1");
        if read_only {
            if synthetic {
                return Err(io::Error::other("Select one dynamic reader mode"));
            }
            #[cfg(feature = "plant-link-check")]
            return crate::link_demo::LinkDemo::from_environment()
                .map(|demo| Some(Self::ReadOnly(demo)));
            #[cfg(not(feature = "plant-link-check"))]
            return Err(io::Error::other("The read-only reader needs --plant-links"));
        }
        Ok(synthetic.then_some(Self::Synthetic))
    }

    pub(super) fn is_real(&self) -> bool {
        !matches!(self, Self::Synthetic)
    }

    pub(super) fn project_label(&self, project: ProjectId) -> &str {
        match self {
            Self::Synthetic => project.label(),
            #[cfg(feature = "plant-link-check")]
            Self::ReadOnly(demo) => demo.name(project.reader_index()),
        }
    }
}

impl State {
    /// The context the open document is bound to (the one its ticket carries),
    /// or the live selection when nothing is open.
    fn document_context(&self) -> Option<Context> {
        match self.page {
            Page::Loading(ticket) | Page::Ready { ticket, .. } => Some(ticket.context),
            Page::Closed | Page::Picking => self.context,
        }
    }

    fn page_kind(&self) -> binding::PageKind {
        match self.page {
            Page::Closed => binding::PageKind::Closed,
            Page::Picking => binding::PageKind::Picking,
            Page::Loading(_) => binding::PageKind::Loading,
            Page::Ready { .. } => binding::PageKind::Ready,
        }
    }

    /// Track the focused console. `context` is the *live* selection, used for
    /// the next reference that is opened; an open document keeps the context of
    /// its own ticket and survives the change (see `binding`). Returns whether
    /// the page was closed.
    fn select(&mut self, context: Option<Context>) -> bool {
        if self.context == context {
            return false;
        }
        self.context = context;
        if binding::survives_selection_change(self.page_kind()) {
            return false;
        }
        self.close();
        true
    }

    fn new_ticket(&mut self) -> Option<Ticket> {
        let context = self.context?;
        self.revision = self.revision.checked_add(1)?;
        Some(Ticket {
            context,
            revision: self.revision,
        })
    }

    fn open(&mut self) -> Option<Ticket> {
        let ticket = self.new_ticket()?;
        self.page = Page::Loading(ticket);
        Some(ticket)
    }

    fn loaded(&mut self, ticket: Ticket) -> bool {
        if !matches!(self.page, Page::Loading(active) if active == ticket) {
            return false;
        }
        self.page = Page::Ready {
            ticket,
            source: false,
        };
        true
    }

    fn close(&mut self) {
        self.page = Page::Closed;
    }

    #[cfg(feature = "plant-link-check")]
    fn is_current(&self, ticket: Ticket) -> bool {
        matches!(self.page, Page::Ready { ticket: active, .. } if active == ticket)
    }
}

struct ReferencePicker {
    choices: VisibleReferences,
    index: usize,
    stale: bool,
}

impl ReferencePicker {
    fn move_by(&mut self, delta: isize) {
        if !self.choices.tokens.is_empty() {
            self.index = self
                .index
                .saturating_add_signed(delta)
                .min(self.choices.tokens.len() - 1);
        }
    }
}

pub(super) fn fixture_reference(token: &str) -> bool {
    matches!(
        token,
        REFERENCE
            | SPEC_REFERENCE
            | CONTRACT_REFERENCE
            | NODE_REFERENCE
            | PLAN_REFERENCE
            | SESSION_REFERENCE
            | EVIDENCE_FIXTURE
            | USAGE_FIXTURE
    )
}

pub(super) fn fixture_document_reference(path: &std::path::Path) -> Option<&str> {
    let relative = path.strip_prefix("docs/graph").ok()?.to_str()?;
    if fixture_reference(relative) {
        return Some(relative);
    }
    let stem = path.file_stem()?.to_str()?;
    fixture_reference(stem).then_some(stem)
}

pub(super) fn plant_reference(token: &str) -> bool {
    #[cfg(feature = "plant-link-check")]
    if crate::link_demo::scoped_reference::parse(token).is_some() {
        return true;
    }
    let Some((kind, name)) = token.split_once('-') else {
        return false;
    };
    (kind.eq_ignore_ascii_case("adr") || kind.eq_ignore_ascii_case("spec"))
        && name
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
}

pub(super) struct Reader {
    pub(super) panel: Flex,
    doc_header: doc_header::DocHeader,
    /// The Rendered / Source / Outline strip under the header.
    tabs: tabs::DocTabs,
    /// The `Read-only · Plant-relative reference` note at the bottom.
    doc_note: fltk::widget::Widget,
    /// The document shows its source, as last applied from the link layer.
    showing_source: bool,
    /// The strip's current height (ABSENT without a document).
    tabs_height: i32,
    /// The footer note's current height (ABSENT without a document or when compact).
    note_height: i32,
    /// The old Source / Back to console row is drawn (only for the reference picker).
    back_row_shown: bool,
    /// The text wraps at the reading measure (the panel is wider than it).
    /// The open document's title and status, kept from when it was applied: the
    /// link layer follows the focused plant, but an open document stays bound to
    /// its own.
    doc_summary: (Option<String>, Option<String>),
    /// How the open document reached the inspector (terminal click or sidebar).
    origin: binding::Origin,
    /// The live consoles and their numbers, to say whether the source console
    /// of the open document is still running.
    live_consoles: Vec<(ConsoleId, u32)>,
    /// The shown workspace shows a console. Without one no document is
    /// presented and the empty state says to open a console.
    console_shown: bool,
    /// The user's choice to hide the inspector. The inspector starts hidden, as
    /// in the reference; a click on a terminal reference, or a request for the
    /// list of them, reveals it.
    collapsed: bool,
    /// The inspector was revealed by a reference click or a request for the
    /// list of references, not by the user, so closing what it shows hides it
    /// again.
    auto_revealed: bool,
    width: i32,
    /// The user changed the collapsed state or the width and it has not been saved.
    layout_dirty: bool,
    /// Hide the docked inspector when a terminal pane is clicked (default on).
    hide_on_terminal_click: bool,
    /// The plant-relative path of the open document, for the header.
    document_path: Option<String>,
    /// The open reference found no record (the header shows a warning chip).
    reference_missing: bool,
    /// A missing reference's Refresh was chosen: look the token up again once the
    /// project's records have reloaded.
    retry_token: Option<String>,
    #[cfg(feature = "plant-link-check")]
    document_header: Flex,
    #[cfg(feature = "plant-link-check")]
    document_status: Flex,
    /// The status row's height: 0 while it has neither text nor controls to show.
    status_height: i32,
    #[cfg(feature = "plant-link-check")]
    image: crate::reader_image_view::View,
    #[cfg(feature = "plant-link-check")]
    image_revision: Rc<Cell<u64>>,
    #[cfg(feature = "plant-link-check")]
    image_target: Option<crate::reader_image::Target>,
    #[cfg(feature = "plant-link-check")]
    image_version: Option<(std::path::PathBuf, crate::plant::FileVersion)>,
    title: Frame,
    status: Frame,
    outline_scope: Button,
    outline_filter: fltk::input::Input,
    source: Button,
    outline_button: Button,
    find_button: Button,
    find: find::View,
    find_revision: Rc<Cell<u64>>,
    #[cfg(feature = "plant-link-check")]
    tables_button: Button,
    #[cfg(feature = "plant-link-check")]
    tables_controls: crate::reader_tables::Controls,
    #[cfg(feature = "plant-link-check")]
    tables: TablesPane,
    #[cfg(feature = "plant-link-check")]
    tables_revision: Rc<Cell<u64>>,
    #[cfg(feature = "plant-link-check")]
    tables_visible: Rc<Cell<bool>>,
    #[cfg(feature = "plant-link-check")]
    tables_return_position: i32,
    outline: Option<outline::View>,
    outline_active: Rc<Cell<bool>>,
    /// Start offset of the selected outline row's line (-1 when none): the
    /// display's draw hook paints the accent bar there.
    outline_mark: Rc<Cell<i32>>,
    close: Button,
    footer: Flex,
    section_footer: Flex,
    previous_section: Button,
    next_section: Button,
    source_footer: Flex,
    previous_source: Button,
    next_source: Button,
    source_position: fltk::input::Input,
    source_go: Button,
    source_window: Rc<Cell<Option<SourceWindow>>>,
    source_waiting: bool,
    fixture_page: Option<usize>,
    fixture_pending_page: Option<(usize, Instant)>,
    fixture_failed_page: bool,
    sections: Option<ax::TextSections>,
    surface: ReaderSurface,
    state: State,
    pending: Option<(Ticket, Instant)>,
    backend: Backend,
    shown: Rc<Cell<Option<Ticket>>>,
    #[cfg(feature = "plant-link-check")]
    active_read: Option<Ticket>,
    #[cfg(feature = "plant-link-check")]
    saved_readers: super::reader_resume::SavedReaders<crate::link_demo::DocumentVisit>,
    /// Each project's last open document, kept while the inspector shows
    /// another project's (see `binding::project_switch`).
    project_documents:
        super::reader_resume::ProjectDocuments<(crate::link_demo::DocumentVisit, String)>,
    #[cfg(feature = "plant-link-check")]
    stale: bool,
    #[cfg(feature = "plant-link-check")]
    refreshing: bool,
    #[cfg(feature = "plant-link-check")]
    refresh_allowed: bool,
    /// A sidebar Refresh froze the open document while the records reload: read
    /// it again once they are back, so a document no byte of which changed
    /// returns to current (SPEC-0002 UNCHANGED_REFRESH_KEEPS_THE_DOCUMENT_CURRENT).
    /// Closing the document or opening another clears it with `stale`, so it
    /// never re-reads a later document without the user's Refresh.
    #[cfg(feature = "plant-link-check")]
    reread_with_records: bool,
    #[cfg(feature = "plant-link-check")]
    search_offset: Option<u64>,
    #[cfg(feature = "plant-link-check")]
    text_revision: Rc<Cell<u64>>,
    #[cfg(feature = "plant-link-check")]
    link_footer: Flex,
    #[cfg(feature = "plant-link-check")]
    history_footer: Flex,
    #[cfg(feature = "plant-link-check")]
    previous_document: Button,
    #[cfg(feature = "plant-link-check")]
    next_document: Button,
    #[cfg(feature = "plant-link-check")]
    document_history_revision: Rc<Cell<u64>>,
    #[cfg(feature = "plant-link-check")]
    fixture_history_back: bool,
    #[cfg(feature = "plant-link-check")]
    next_link: Button,
    #[cfg(feature = "plant-link-check")]
    open_link: Button,
    #[cfg(feature = "plant-link-check")]
    link_choice_revision: Rc<Cell<u64>>,
    #[cfg(feature = "plant-link-check")]
    chosen_link: Option<(usize, crate::link_demo::LinkHit)>,
    #[cfg(feature = "plant-link-check")]
    chosen_link_label: String,
    choosing: Rc<Cell<bool>>,
    picker: Option<ReferencePicker>,
    token: String,
    heading: String,
    heading_width: i32,
}

impl Reader {
    /// Construct inside the horizontal work-area Flex, after the console host.
    pub(super) fn new(
        backend: Backend,
        expose_text: bool,
        _minimum_panel_width: i32,
        watch_focus: impl Fn() + 'static,
        send: impl Fn(Option<Ticket>, Event) + 'static,
    ) -> Self {
        let watch_focus: Rc<dyn Fn()> = Rc::new(watch_focus);
        let shown = Rc::new(Cell::new(None));
        let shown_for_events = shown.clone();
        let send: Rc<dyn Fn(Event)> = Rc::new(move |event| {
            // Escape dismisses the inspector (its document stays bound and
            // re-openable); the "Back to console" button still closes the
            // document. Both arrive here as `Close`, so tell them apart by the
            // key event that is being dispatched.
            let event = match event {
                Event::Close => binding::dismissal(escape_is_being_dispatched()),
                other => other,
            };
            // The header's collapse control is the panel's own layout event:
            // it works with no document open and whatever page ticket is
            // shown (chooser, missing lookup), so it carries no ticket, as the
            // top bar's toggle does.
            if binding::needs_no_document(&event) {
                send(None, event);
            } else if let Some(ticket) = shown_for_events.get() {
                send(Some(ticket), event);
            }
        });
        let palette = theme::selected();
        let mut panel = Flex::default().column();
        panel.set_frame(FrameType::FlatBox);
        panel.set_color(theme::Role::Sidebar.color());
        panel.set_margin(PANEL_MARGIN);
        panel.set_pad(4);

        let doc_header = doc_header::DocHeader::new();
        panel.fixed(&doc_header.widget, doc_header::HEIGHT_EMPTY);
        {
            let send_header = send.clone();
            doc_header.links.borrow_mut().activate = Box::new(move |hit| {
                send_header(match hit {
                    doc_header::Hit::Copy => Event::CopyPath,
                    doc_header::Hit::OpenExternal => Event::OpenExternal,
                    doc_header::Hit::Collapse => Event::Collapse,
                    doc_header::Hit::CloseDocument => Event::Close,
                    doc_header::Hit::Refresh => Event::RefreshProject,
                    doc_header::Hit::Browse => Event::BrowseRecords,
                });
            });
        }
        let doc_tabs = tabs::DocTabs::new();
        // FLTK's Flex treats a fixed size of 0 as "flexible", so an absent widget
        // is given one pixel (and hidden), never 0.
        panel.fixed(&doc_tabs.widget, ABSENT);
        let mut header = Flex::default().row();
        let mut title = Frame::default();
        palette.style_frame(&mut title, theme::Role::Sidebar, 14);
        title.set_label_font(theme::UI_BOLD_FONT);
        header.set_pad(4);
        title.set_align(Align::Inside | Align::Left | Align::Clip);
        let mut source = Button::default().with_label("Source");
        let mut outline_button = Button::default().with_label("Outline");
        outline_button.hide();
        let outline_active = Rc::new(Cell::new(false));
        let mut close = Button::default().with_label("Back to console");
        close.set_shortcut(Shortcut::None | Key::Escape);
        palette.style_button(&mut source);
        palette.style_button(&mut outline_button);
        palette.style_button(&mut close);
        header.fixed(&source, 96);
        header.fixed(&outline_button, 75);
        header.fixed(&close, 118);
        header.end();
        // These three and the title carry state and the Escape shortcut but are
        // drawn by the tab strip and the document chip now; at one pixel high their
        // labels would still spill out, so they draw no label and no box.
        for button in [&mut source, &mut outline_button, &mut close] {
            button.set_label_type(fltk::enums::LabelType::None);
            button.set_frame(FrameType::NoBox);
            button.set_down_frame(FrameType::NoBox);
        }
        title.set_label_type(fltk::enums::LabelType::None);

        let mut status_row = Flex::default().row();
        let mut status = Frame::default();
        palette.style_frame(&mut status, theme::Role::Sidebar, 12);
        status.set_label_color(theme::Role::Muted.color());
        status.set_align(Align::Inside | Align::Left | Align::Clip);
        let mut find_button = Button::default().with_label("Find");
        palette.style_button(&mut find_button);
        // The search icon on the tab strip replaces this button on screen; it
        // stays (zero wide) because its visibility is the Find-available state.
        status_row.fixed(&find_button, ABSENT);
        find_button.set_tooltip("Find text in the current Reader view");
        find_button.set_label_type(fltk::enums::LabelType::None);
        find_button.set_frame(FrameType::NoBox);
        find_button.set_down_frame(FrameType::NoBox);
        find_button.hide();
        let find_revision = Rc::new(Cell::new(0_u64));
        {
            let send_tab = send.clone();
            let tab_find = send.clone();
            let tab_revision = find_revision.clone();
            doc_tabs.links.borrow_mut().activate = Box::new(move |hit| match hit {
                tabs::Hit::Tab(tab) => send_tab(Event::SelectTab(tab)),
                tabs::Hit::Search => tab_find(Event::Find(find::Action::Toggle, tab_revision.get())),
                // The tables icon is wired where the tables state is made.
                tabs::Hit::Tables => {}
            });
        }
        let toggle_revision = find_revision.clone();
        let toggle_find = send.clone();
        find_button.set_callback(move |_| {
            toggle_find(Event::Find(find::Action::Toggle, toggle_revision.get()));
        });
        let find_focus = watch_focus.clone();
        find_button.handle(move |_, event| {
            if matches!(event, NativeEvent::Focus | NativeEvent::Unfocus) {
                find_focus();
            }
            false
        });
        #[cfg(feature = "plant-link-check")]
        let tables_revision = Rc::new(Cell::new(0_u64));
        #[cfg(feature = "plant-link-check")]
        let tables_visible = Rc::new(Cell::new(false));
        #[cfg(feature = "plant-link-check")]
        let tables_button = {
            let mut button = Button::default().with_label("Tables");
            theme::outlined::style(&mut button, theme::outlined::Face::Label);
            button.set_tooltip("Browse authored Markdown tables");
            // The tables icon on the tab strip replaces this button on screen;
            // it stays (zero wide) because its visibility is the "this
            // document has tables" state and its callback the toggle.
            status_row.fixed(&button, ABSENT);
            button.set_label_type(fltk::enums::LabelType::None);
            button.set_frame(FrameType::NoBox);
            button.set_down_frame(FrameType::NoBox);
            // The outlined look paints a rounded outline even one pixel wide,
            // which showed as a stray thumb beside the status row.
            button.draw(|_| {});
            let revision = tables_revision.clone();
            let toggle = send.clone();
            button.set_callback(move |_| toggle(Event::ToggleTables(revision.get())));
            {
                let mut previous = std::mem::replace(
                    &mut doc_tabs.links.borrow_mut().activate,
                    Box::new(|_| {}),
                );
                let revision = tables_revision.clone();
                let toggle = send.clone();
                doc_tabs.links.borrow_mut().activate = Box::new(move |hit| match hit {
                    tabs::Hit::Tables => toggle(Event::ToggleTables(revision.get())),
                    other => previous(other),
                });
            }
            let watch = watch_focus.clone();
            let close = send.clone();
            let revision = tables_revision.clone();
            let visible = tables_visible.clone();
            button.handle(move |button, event| {
                theme::outlined::hover(button, event);
                if matches!(
                    event,
                    NativeEvent::Focus | NativeEvent::Unfocus | NativeEvent::Hide
                ) {
                    watch();
                }
                if visible.get() && event == NativeEvent::KeyDown && app::event_key() == Key::Escape
                {
                    close(Event::ToggleTables(revision.get()));
                    return true;
                }
                false
            });
            button.hide();
            button
        };
        let mut outline_scope = Button::default().with_label("All entries");
        theme::outlined::style(&mut outline_scope, theme::outlined::Face::Label);
        status_row.fixed(&outline_scope, 92);
        // The same rounded field as the sidebar's filter: the field paints the
        // chrome (magnifier, clear mark), the input its own text.
        let mut outline_field = Flex::default().row();
        outline_field.set_margins(
            super::inspector::FIELD_LEFT,
            4,
            super::inspector::FIELD_RIGHT,
            4,
        );
        let mut outline_filter = fltk::input::Input::default();
        palette.style_input(&mut outline_filter);
        outline_filter.set_frame(FrameType::FlatBox);
        outline_filter.set_color(theme::Role::Reader.color());
        outline_filter.set_text_size(12);
        outline_filter.set_maximum_size(outline::FILTER_BYTES as i32);
        outline_filter.set_tooltip("Filter authored headings and table rows");
        outline_filter.set_trigger(fltk::enums::CallbackTrigger::Changed);
        outline_field.end();
        status_row.fixed(&outline_field, 130);
        {
            let chrome_input = outline_filter.clone();
            outline_field.draw(move |field| {
                super::inspector::paint_field(field, &chrome_input, "Filter");
            });
            let mut click_input = outline_filter.clone();
            let clear = send.clone();
            outline_field.handle(move |field, event| {
                if event != NativeEvent::Push
                    || app::event_button() != 1
                    || super::terminal_menu::secondary_click(app::event_button(), app::event_state())
                {
                    return false;
                }
                let at = app::event_x() - field.x();
                if at >= field.w() - super::inspector::FIELD_RIGHT
                    && !click_input.value().is_empty()
                {
                    click_input.set_value("");
                    clear(Event::OutlineFilter(String::new()));
                    field.redraw();
                    true
                } else if at < super::inspector::FIELD_LEFT {
                    let _ = click_input.take_focus();
                    true
                } else {
                    false
                }
            });
        }
        let mut source_position = fltk::input::Input::default();
        palette.style_input(&mut source_position);
        source_position.set_maximum_size(20);
        source_position.set_tooltip("One-based source byte number");
        let mut source_go = Button::default().with_label("Go to byte");
        palette.style_button(&mut source_go);
        status_row.fixed(&source_position, 88);
        status_row.fixed(&source_go, 82);
        status_row.end();
        source_position.hide();
        source_go.hide();
        let source_window = Rc::new(Cell::new(None));
        outline_field.hide();
        outline_scope.hide();

        let send_find = send.clone();
        let action_revision = find_revision.clone();
        let find = find::View::new(
            Rc::new(move |action| send_find(Event::Find(action, action_revision.get()))),
            watch_focus.clone(),
        );
        panel.fixed(&find.row, 28);
        #[cfg(feature = "plant-link-check")]
        let tables_controls = {
            let move_revision = tables_revision.clone();
            let close_revision = tables_revision.clone();
            let navigate = send.clone();
            let close = send.clone();
            let observe = watch_focus.clone();
            let controls = crate::reader_tables::Controls::new(
                move |movement| navigate(Event::MoveTable(movement, move_revision.get())),
                move || close(Event::ToggleTables(close_revision.get())),
                move || observe(),
            );
            panel.fixed(&controls.panel, 32);
            controls
        };

        let mut surface = reader_surface();
        let outline_mark = Rc::new(Cell::new(-1_i32));
        {
            // The selected outline row is the display's own selection (a full-width
            // band in the list's selected fill); the 3 px accent bar of the
            // sidebar list's selection is painted over it once the display is drawn.
            let mark = outline_mark.clone();
            surface.display.super_draw_first(true);
            surface.display.draw(move |display| {
                draw_table_rules(display);
                let position = mark.get();
                if position < 0 {
                    return;
                }
                let (_, top) = display.position_to_xy(position);
                fltk::draw::set_font(theme::fonts::chrome_font(), crate::READER_LINE_PITCH_SIZE);
                let height = fltk::draw::height();
                fltk::draw::push_clip(display.x(), display.y(), display.w(), display.h());
                fltk::draw::set_draw_color(theme::color(theme::tokens::tokens().accent_bright));
                fltk::draw::draw_rectf(display.x(), top, 3, height);
                fltk::draw::pop_clip();
            });
        }
        #[cfg(feature = "plant-link-check")]
        let mut backend = backend;
        #[cfg(feature = "plant-link-check")]
        if let Backend::ReadOnly(demo) = &mut backend {
            demo.enable_source_paging();
            demo.enable_images();
            crate::configure_reader_table_width(
                demo,
                &surface,
                _minimum_panel_width.saturating_sub(2 * PANEL_MARGIN),
            );
        }
        let mut footer = Flex::default().row();
        let mut section_footer = Flex::default().row();
        Frame::default();
        let mut previous_section = Button::default().with_label("Previous text");
        let mut next_section = Button::default().with_label("Next text");
        footer_icon_button(&mut previous_section, Icon::ChevronLeft);
        footer_icon_button(&mut next_section, Icon::ChevronRight);
        section_footer.fixed(&previous_section, FOOTER_ICON_BUTTON);
        section_footer.fixed(&next_section, FOOTER_ICON_BUTTON);
        section_footer.end();
        section_footer.hide();
        #[cfg(feature = "plant-link-check")]
        let (link_footer, mut next_link, mut open_link) = {
            let mut footer = Flex::default().row();
            Frame::default();
            let mut next = Button::default().with_label("Next local link");
            let mut open = Button::default().with_label("Open local link");
            footer_icon_button(&mut next, Icon::ChevronRight);
            footer_icon_button(&mut open, Icon::ExternalLink);
            footer.fixed(&next, FOOTER_ICON_BUTTON);
            footer.fixed(&open, FOOTER_ICON_BUTTON);
            open.deactivate();
            footer.end();
            footer.hide();
            (footer, next, open)
        };
        let mut source_footer = Flex::default().row();
        Frame::default();
        let mut previous_source = Button::default().with_label("Previous chunk");
        let mut next_source = Button::default().with_label("Next chunk");
        footer_icon_button(&mut previous_source, Icon::ChevronLeft);
        footer_icon_button(&mut next_source, Icon::ChevronRight);
        source_footer.fixed(&previous_source, FOOTER_ICON_BUTTON);
        source_footer.fixed(&next_source, FOOTER_ICON_BUTTON);
        source_footer.end();
        source_footer.hide();
        footer.end();
        footer.hide();
        #[cfg(feature = "plant-link-check")]
        let link_choice_revision = Rc::new(Cell::new(0_u64));
        let choosing = Rc::new(Cell::new(false));
        #[cfg(feature = "plant-link-check")]
        let text_revision = Rc::new(Cell::new(0_u64));
        #[cfg(feature = "plant-link-check")]
        let (image, image_revision) = {
            let mut view = crate::reader_image_view::View::new();
            let revision = Rc::new(Cell::new(0));
            let close_revision = revision.clone();
            let reload_revision = revision.clone();
            let close = send.clone();
            let reload = send.clone();
            view.bind(
                move || close(Event::CloseImage(close_revision.get())),
                move || reload(Event::ReloadImage(reload_revision.get())),
            );
            (view, revision)
        };
        // The old Source / Outline / Back to console row now lives in the tab strip
        // and the document chip; it stays (zero high) because its buttons carry the
        // reader's state and its Escape shortcut.
        panel.fixed(&header, ABSENT);
        panel.fixed(&status_row, STATUS_ROW);
        panel.fixed(&footer, 32);
        #[cfg(feature = "plant-link-check")]
        let document_history_revision = Rc::new(Cell::new(0_u64));
        #[cfg(feature = "plant-link-check")]
        let (history_footer, previous_document, next_document) = {
            use crate::link_demo::DocumentMovement;
            let mut group = Flex::default().row();
            Frame::default();
            let mut previous = Button::default().with_label("Back");
            let mut next = Button::default().with_label("Forward");
            previous.set_tooltip("Return to the previous document location");
            next.set_tooltip("Reopen the next document location");
            for (button, movement) in [
                (&mut previous, DocumentMovement::Back),
                (&mut next, DocumentMovement::Forward),
            ] {
                footer_button(button);
                group.fixed(&*button, FOOTER_BUTTON - 20);
                let navigate = send.clone();
                let history_revision = document_history_revision.clone();
                button.set_callback(move |_| {
                    navigate(Event::DocumentHistory(movement, history_revision.get()));
                });
                let watch = watch_focus.clone();
                let close = send.clone();
                button.handle(move |button, event| {
                    theme::outlined::hover(button, event);
                    if matches!(event, NativeEvent::Focus | NativeEvent::Unfocus) {
                        watch();
                    }
                    if event == NativeEvent::KeyDown && app::event_key() == Key::Escape {
                        close(Event::Close);
                        return true;
                    }
                    false
                });
            }
            group.end();
            group.hide();
            (group, previous, next)
        };
        #[cfg(feature = "plant-link-check")]
        panel.fixed(&history_footer, 32);
        let mut doc_note = fltk::widget::Widget::default();
        doc_note.draw(|widget| {
            use crate::theme::tokens::tokens;
            let t = tokens();
            let (x, y, w, h) = (widget.x(), widget.y(), widget.w(), widget.h());
            fltk::draw::push_clip(x, y, w, h);
            fltk::draw::set_draw_color(theme::color(t.sidebar));
            fltk::draw::draw_rectf(x, y, w, h);
            fltk::draw::set_draw_color(theme::color(t.border));
            fltk::draw::draw_line(x, y, x + w, y);
            crate::icons::draw_in(crate::icons::Icon::Document, x + 12, y, 24, h, 14, t.muted);
            fltk::draw::set_draw_color(theme::color(t.muted));
            fltk::draw::set_font(theme::fonts::chrome_font(), 12);
            fltk::draw::draw_text2(
                "Read-only \u{b7} Plant-relative reference",
                x + 40,
                y,
                w - 52,
                h,
                Align::Left | Align::Inside | Align::Clip,
            );
            fltk::draw::pop_clip();
        });
        panel.fixed(&doc_note, ABSENT);
        panel.end();
        panel.hide();

        let send_source = send.clone();
        #[cfg(feature = "plant-link-check")]
        let (source_table_visible, source_table_revision) =
            (tables_visible.clone(), tables_revision.clone());
        source.set_callback(move |_| {
            #[cfg(feature = "plant-link-check")]
            if source_table_visible.get() {
                send_source(Event::OpenTableSource(source_table_revision.get()));
                return;
            }
            send_source(Event::ToggleSource);
        });
        let send_scope = send.clone();
        outline_scope.set_callback(move |_| send_scope(Event::OutlineScope));
        let scope_watch = watch_focus.clone();
        let scope_keys = send.clone();
        outline_scope.handle(move |_, event| {
            if matches!(event, NativeEvent::Focus | NativeEvent::Unfocus) {
                scope_watch();
            }
            if event == NativeEvent::KeyDown && app::event_key() == Key::Escape {
                scope_keys(Event::ToggleOutline);
                return true;
            }
            false
        });
        let filter_edit = send.clone();
        outline_filter.set_callback(move |input| {
            filter_edit(Event::OutlineFilter(
                outline::bounded_filter(&input.value()).to_owned(),
            ));
        });
        let filter_watch = watch_focus.clone();
        let filter_keyboard = send.clone();
        super::text_edit_menu::install(&mut outline_filter, move |_, event| {
            if matches!(event, NativeEvent::Focus | NativeEvent::Unfocus) {
                filter_watch();
            }
            if event == NativeEvent::KeyDown {
                match app::event_key() {
                    Key::Escape => {
                        filter_keyboard(Event::ToggleOutline);
                        return true;
                    }
                    Key::Enter | Key::KPEnter => {
                        filter_keyboard(Event::ToggleSource);
                        return true;
                    }
                    Key::Up => {
                        filter_keyboard(Event::OutlineMove(-1));
                        return true;
                    }
                    Key::Down => {
                        filter_keyboard(Event::OutlineMove(1));
                        return true;
                    }
                    _ => {}
                }
            }
            false
        });
        let send_outline = send.clone();
        outline_button.set_callback(move |_| send_outline(Event::ToggleOutline));
        let send_close = send.clone();
        close.set_callback(move |_| send_close(Event::Close));
        for (button, movement) in [
            (&mut previous_source, SourceMove::Previous),
            (&mut next_source, SourceMove::Next),
        ] {
            let navigation = send.clone();
            let shown = source_window.clone();
            button.set_callback(move |_| {
                if let Some(window) = shown.get() {
                    navigation(Event::SourceMove(movement, window));
                }
            });
        }
        let source_submit = {
            let source_window = source_window.clone();
            let position = source_position.clone();
            let send = send.clone();
            move || {
                if let Some(window) = source_window.get() {
                    send(Event::SourceGo(
                        position.value().chars().take(20).collect(),
                        window,
                    ));
                }
            }
        };
        let submit_button = source_submit.clone();
        source_go.set_callback(move |_| submit_button());
        let source_watch = watch_focus.clone();
        let source_close = send.clone();
        super::text_edit_menu::install(&mut source_position, move |_, event| {
            if matches!(event, NativeEvent::Focus | NativeEvent::Unfocus) {
                source_watch();
            }
            if event == NativeEvent::KeyDown {
                match app::event_key() {
                    Key::Enter | Key::KPEnter => {
                        source_submit();
                        return true;
                    }
                    Key::Escape => {
                        source_close(Event::Close);
                        return true;
                    }
                    _ => {}
                }
            }
            false
        });
        let send_previous = send.clone();
        previous_section.set_callback(move |_| send_previous(Event::TextSection(-1)));
        let send_next = send.clone();
        next_section.set_callback(move |_| send_next(Event::TextSection(1)));
        #[cfg(feature = "plant-link-check")]
        {
            let step = send.clone();
            next_link.set_callback(move |_| step(Event::NextLocalLink));
            let open = send.clone();
            let revision = link_choice_revision.clone();
            open_link.set_callback(move |_| open(Event::OpenSelectedLink(revision.get())));
            for button in [&mut next_link, &mut open_link] {
                let watch = watch_focus.clone();
                let dismiss = send.clone();
                button.handle(move |_, event| {
                    if matches!(event, NativeEvent::Focus | NativeEvent::Unfocus) {
                        watch();
                    }
                    if event == NativeEvent::KeyDown && app::event_key() == Key::Escape {
                        dismiss(Event::Close);
                        return true;
                    }
                    false
                });
            }
        }
        for button in [
            &mut source,
            &mut outline_button,
            &mut close,
            &mut previous_section,
            &mut next_section,
            &mut previous_source,
            &mut next_source,
            &mut source_go,
        ] {
            let watch_focus = watch_focus.clone();
            button.handle(move |_, event| {
                if matches!(event, NativeEvent::Focus | NativeEvent::Unfocus) {
                    watch_focus();
                }
                false
            });
        }
        let send_display = send.clone();
        let can_choose = choosing.clone();
        let keyboard_outline = outline_active.clone();
        #[cfg(feature = "plant-link-check")]
        let (keyboard_tables, keyboard_tables_revision) =
            (tables_visible.clone(), tables_revision.clone());
        #[cfg(feature = "plant-link-check")]
        let link_revision = text_revision.clone();
        #[cfg(feature = "plant-link-check")]
        let link_text = surface.text.clone();
        #[cfg(feature = "plant-link-check")]
        let mut link_press = None;
        // This handler runs before FLTK's: FLTK opens its right-button menu
        // and copies inside the press, so the copy epoch must move first.
        surface.display.super_handle_first(false);
        surface.display.handle(move |_display, event| {
            crate::terminal_paste::prepare_display_copy(event);
            #[cfg(feature = "plant-link-check")]
            {
                let position = (app::event_x(), app::event_y());
                let plain_left = app::event_button() == 1
                    && !app::event_clicks()
                    && !app::event_state().intersects(
                        Shortcut::Shift | Shortcut::Ctrl | Shortcut::Alt | Shortcut::Meta,
                    );
                match event {
                    NativeEvent::Push => {
                        link_press = None;
                        if plain_left {
                            link_press = crate::reader_text_position(
                                _display, &link_text, position.0, position.1,
                            )
                            .filter(|&byte| crate::press_outside_selection(&link_text, byte))
                            .map(|byte| (position, byte, link_revision.get()));
                        }
                    }
                    NativeEvent::Released => {
                        if let Some((start, pressed, revision)) = link_press.take() {
                            if plain_left
                                && app::event_is_click()
                                && !link_text.selected()
                                && revision == link_revision.get()
                                && start.0.abs_diff(position.0) <= 3
                                && start.1.abs_diff(position.1) <= 3
                            {
                                if let Some(released) = crate::reader_text_position(
                                    _display, &link_text, position.0, position.1,
                                ) {
                                    send_display(Event::LocalLink {
                                        pressed,
                                        released,
                                        revision,
                                    });
                                }
                            }
                        }
                    }
                    NativeEvent::KeyDown
                    | NativeEvent::Drag
                    | NativeEvent::MouseWheel
                    | NativeEvent::Leave
                    | NativeEvent::Unfocus
                    | NativeEvent::Hide => link_press = None,
                    _ => {}
                }
            }
            match event {
                NativeEvent::Push => send_display(Event::FocusReader),
                NativeEvent::Focus => {
                    watch_focus();
                    send_display(Event::FocusReader);
                }
                NativeEvent::Unfocus => watch_focus(),
                NativeEvent::KeyDown if app::event_key() == Key::Escape => {
                    #[cfg(feature = "plant-link-check")]
                    if keyboard_tables.get() {
                        send_display(Event::ToggleTables(keyboard_tables_revision.get()));
                        return true;
                    }
                    send_display(if keyboard_outline.get() {
                        Event::ToggleOutline
                    } else {
                        Event::Close
                    });
                    return true;
                }
                NativeEvent::KeyDown if keyboard_outline.get() => match app::event_key() {
                    Key::Up => {
                        send_display(Event::OutlineMove(-1));
                        return true;
                    }
                    Key::Down => {
                        send_display(Event::OutlineMove(1));
                        return true;
                    }
                    Key::Enter | Key::KPEnter => {
                        send_display(Event::ToggleSource);
                        return true;
                    }
                    _ => {}
                },
                NativeEvent::KeyDown if can_choose.get() => match app::event_key() {
                    Key::Up => {
                        send_display(Event::Choose(-1));
                        return true;
                    }
                    Key::Down => {
                        send_display(Event::Choose(1));
                        return true;
                    }
                    Key::Enter | Key::KPEnter => {
                        send_display(Event::OpenChoice);
                        return true;
                    }
                    _ => {}
                },
                _ => {}
            }
            false
        });

        Self {
            panel,
            doc_header,
            tabs: doc_tabs,
            doc_note,
            showing_source: false,
            tabs_height: -1,
            note_height: -1,
            back_row_shown: false,
            doc_summary: (None, None),
            origin: binding::Origin::default(),
            live_consoles: Vec::new(),
            console_shown: true,
            collapsed: true,
            auto_revealed: false,
            width: binding::DEFAULT_WIDTH,
            layout_dirty: false,
            hide_on_terminal_click: false,
            document_path: None,
            reference_missing: false,
            retry_token: None,
            #[cfg(feature = "plant-link-check")]
            document_header: header,
            #[cfg(feature = "plant-link-check")]
            document_status: status_row,
            status_height: STATUS_ROW,
            #[cfg(feature = "plant-link-check")]
            image,
            #[cfg(feature = "plant-link-check")]
            image_revision,
            #[cfg(feature = "plant-link-check")]
            image_target: None,
            #[cfg(feature = "plant-link-check")]
            image_version: None,
            title,
            status,
            outline_scope,
            outline_filter,
            source,
            outline_button,
            find_button,
            find,
            find_revision,
            #[cfg(feature = "plant-link-check")]
            tables_button,
            #[cfg(feature = "plant-link-check")]
            tables_controls,
            #[cfg(feature = "plant-link-check")]
            tables: TablesPane::default(),
            #[cfg(feature = "plant-link-check")]
            tables_revision,
            #[cfg(feature = "plant-link-check")]
            tables_visible,
            #[cfg(feature = "plant-link-check")]
            tables_return_position: 0,
            outline: None,
            outline_active,
            outline_mark,
            close,
            footer,
            section_footer,
            previous_section,
            next_section,
            source_footer,
            previous_source,
            next_source,
            source_position,
            source_go,
            source_window,
            source_waiting: false,
            fixture_page: None,
            fixture_pending_page: None,
            fixture_failed_page: false,
            sections: expose_text.then(ax::TextSections::default),
            surface,
            state: State::default(),
            pending: None,
            backend,
            shown,
            #[cfg(feature = "plant-link-check")]
            active_read: None,
            #[cfg(feature = "plant-link-check")]
            saved_readers: super::reader_resume::SavedReaders::default(),
            project_documents: super::reader_resume::ProjectDocuments::default(),
            #[cfg(feature = "plant-link-check")]
            stale: false,
            #[cfg(feature = "plant-link-check")]
            refreshing: false,
            #[cfg(feature = "plant-link-check")]
            refresh_allowed: true,
            #[cfg(feature = "plant-link-check")]
            reread_with_records: false,
            #[cfg(feature = "plant-link-check")]
            search_offset: None,
            #[cfg(feature = "plant-link-check")]
            text_revision,
            #[cfg(feature = "plant-link-check")]
            link_footer,
            #[cfg(feature = "plant-link-check")]
            history_footer,
            #[cfg(feature = "plant-link-check")]
            previous_document,
            #[cfg(feature = "plant-link-check")]
            next_document,
            #[cfg(feature = "plant-link-check")]
            document_history_revision,
            #[cfg(feature = "plant-link-check")]
            fixture_history_back: false,
            #[cfg(feature = "plant-link-check")]
            next_link,
            #[cfg(feature = "plant-link-check")]
            open_link,
            #[cfg(feature = "plant-link-check")]
            link_choice_revision,
            #[cfg(feature = "plant-link-check")]
            chosen_link: None,
            #[cfg(feature = "plant-link-check")]
            chosen_link_label: String::new(),
            choosing,
            picker: None,
            token: String::new(),
            heading: String::new(),
            heading_width: -1,
        }
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn register_plant(&mut self, project: ProjectId, plant: crate::plant::Plant) {
        if let Backend::ReadOnly(demo) = &mut self.backend {
            demo.register_plant(project.reader_index(), plant);
        }
    }

    /// A missing reference's Refresh: remember the token so that the lookup runs
    /// again when the reloaded records arrive (`retry_missing_reference`).
    pub(super) fn request_retry(&mut self) {
        if self.reference_missing && !self.token.is_empty() {
            self.retry_token = Some(self.token.clone());
        }
    }

    /// Look the remembered token up again once the records are ready. Returns
    /// whether a lookup started.
    pub(super) fn retry_missing_reference(&mut self, records_ready: bool) -> bool {
        if !records_ready || self.retry_token.is_none() {
            return false;
        }
        let Some(token) = self.retry_token.take() else {
            return false;
        };
        if !self.reference_missing || self.token != token {
            return false;
        }
        self.handle(Event::Open(token));
        true
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn remove_plant(&mut self, project: ProjectId) {
        self.saved_readers.clear_project(project);
        self.project_documents.forget(project);
        if let Backend::ReadOnly(demo) = &mut self.backend {
            demo.remove_plant(project.reader_index());
        }
    }

    pub(super) fn supports_project(&self, project: ProjectId) -> bool {
        match &self.backend {
            Backend::Synthetic => true,
            #[cfg(feature = "plant-link-check")]
            Backend::ReadOnly(demo) => demo.has_plant(project.reader_index()),
        }
    }

    pub(super) fn select(&mut self, context: Option<Context>) {
        let context = context.filter(|context| self.supports_project(context.project));
        #[cfg(feature = "plant-link-check")]
        if self.state.context != context && self.follow_project(context) {
            return;
        }
        // An open document stays bound to its source console, so it is only
        // remembered (for the resume offer) when this change will close it.
        #[cfg(feature = "plant-link-check")]
        if self.state.context != context
            && !binding::survives_selection_change(self.state.page_kind())
        {
            self.remember_document();
        }
        let list = self.state.page_kind() == binding::PageKind::Picking;
        if self.state.select(context) {
            if list {
                self.hide_revealed();
            }
            self.clear_read();
            self.clear_picker();
            self.render();
        }
    }

    /// The list of references belongs to the console it was asked in: another
    /// console selected, a plain terminal included (whose frame still carries
    /// the list's own context), drops it.
    pub(super) fn sync_list_console(&mut self, selected: Option<ConsoleId>) {
        if self.state.page_kind() == binding::PageKind::Picking
            && self.state.context.map(|context| context.console) != selected
        {
            self.select(None);
        }
    }

    /// The inspector follows the selected console's project: another project's
    /// console shows that project's last document (or its empty state), and
    /// the document left behind is remembered under its own project. A plain
    /// terminal, the same project or no project changes nothing. The
    /// inspector's width and focus are never touched, nor whether it shows,
    /// except that leaving the list of references that revealed it hides it.
    /// Returns whether it handled the change.
    #[cfg(feature = "plant-link-check")]
    fn follow_project(&mut self, context: Option<Context>) -> bool {
        let shown = binding::survives_selection_change(self.state.page_kind())
            .then(|| self.state.document_context().map(|shown| shown.project))
            .flatten();
        let selected = context.map(|context| context.project);
        let switch = binding::project_switch(shown, selected, |project| {
            self.project_documents.get(project).cloned()
        });
        if matches!(switch, binding::ProjectSwitch::Keep) {
            return false;
        }
        if let Some((project, visit, caption)) = self.current_visit() {
            self.project_documents.save(project, (visit, caption));
        }
        if self.state.page_kind() == binding::PageKind::Picking {
            self.hide_revealed();
        }
        self.state.close();
        self.state.context = context;
        self.clear_read();
        self.clear_picker();
        if let (binding::ProjectSwitch::SwitchTo((visit, _)), Some(context)) = (switch, context) {
            self.project_documents.forget(context.project);
            if self.reopen_visit(context, visit, false) {
                return true;
            }
        }
        self.render();
        true
    }

    /// A workspace switch, or no console shown: a document opened from a
    /// console that is not in view is not presented as live. It is remembered
    /// under its project and the page closed; the selection that follows shows
    /// the project's own last document (this one again when the same project
    /// is selected, as on switching back) or the empty state.
    pub(super) fn leave_foreign_document(&mut self, in_view: impl Fn(ConsoleId) -> bool) {
        let Some(ticket) = self.open_ticket() else {
            return;
        };
        if in_view(ticket.context.console) {
            return;
        }
        #[cfg(feature = "plant-link-check")]
        {
            self.remember_document();
            if let Some((project, visit, caption)) = self.current_visit() {
                self.project_documents.save(project, (visit, caption));
            }
        }
        self.state.close();
        self.clear_read();
        self.clear_picker();
        self.render();
    }

    #[cfg(feature = "plant-link-check")]
    fn remember_document(&mut self) {
        let Some(ticket) = self
            .active_read
            .filter(|ticket| self.state.is_current(*ticket))
        else {
            return;
        };
        if let Some((_, visit, caption)) = self.current_visit() {
            self.saved_readers.save(ticket.context, visit, caption);
        }
    }

    /// The open document's project and its revisit (scroll, tab and position
    /// included), when one is ready.
    #[cfg(feature = "plant-link-check")]
    fn current_visit(
        &self,
    ) -> Option<(ProjectId, crate::link_demo::DocumentVisit, String)> {
        let ticket = self
            .active_read
            .filter(|ticket| self.state.is_current(*ticket))?;
        let Backend::ReadOnly(demo) = &self.backend else {
            return None;
        };
        let position = if self.tables_visible.get() {
            Some(self.tables_return_position)
        } else {
            (self.outline.is_none() && !self.image.panel.visible())
                .then(|| self.surface.display.insert_position())
        };
        let visit = demo.document_visit(position)?;
        let caption = format!("Reopen the saved version of {}", visit.label());
        Some((ticket.context.project, visit, caption))
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn forget_console(&mut self, console: ConsoleId) {
        self.saved_readers.clear_console(console);
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn resume_label(&self) -> Option<(u64, &str)> {
        if self.is_open() || !self.refresh_allowed {
            return None;
        }
        let saved = self.saved_readers.get(self.state.context?)?;
        Some((saved.serial, saved.caption.as_str()))
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn resume_document(&mut self, serial: u64) -> bool {
        if self.resume_label().map(|(shown, _)| shown) != Some(serial) {
            return false;
        }
        let Some(context) = self.state.context else {
            return false;
        };
        let Some(visit) = self
            .saved_readers
            .get(context)
            .map(|saved| saved.visit.clone())
        else {
            return false;
        };
        self.clear_read();
        self.reopen_visit(context, visit, true)
    }

    /// Open a remembered document for `context`. `focus` moves the keyboard to
    /// the document (an explicit resume does; following a selection must not).
    #[cfg(feature = "plant-link-check")]
    fn reopen_visit(
        &mut self,
        context: Context,
        visit: crate::link_demo::DocumentVisit,
        focus: bool,
    ) -> bool {
        let Some(ticket) = self.state.open() else {
            return false;
        };
        let label = visit.label();
        let Backend::ReadOnly(demo) = &mut self.backend else {
            self.state.close();
            return false;
        };
        if !demo.resume_document(context.project.reader_index(), visit) {
            self.state.close();
            return false;
        }
        self.active_read = Some(ticket);
        self.shown.set(Some(ticket));
        self.set_heading(label);
        self.status.set_label("Reopening saved document…");
        self.status.set_tooltip("");
        self.source.deactivate();
        self.source.set_label("Source");
        self.set_text("");
        self.show_document_history(false, false, false);
        self.panel.show();
        if focus {
            let _ = self.surface.display.take_focus();
        }
        true
    }

    #[cfg(all(feature = "plant-link-check", any(target_os = "macos", target_os = "linux", windows)))]
    pub(super) fn watched_document(&self) -> Option<super::project_sync::Document> {
        let Backend::ReadOnly(demo) = &self.backend else {
            return None;
        };
        let (path, version) = demo.watched_document()?;
        Some(super::project_sync::Document { path, version })
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn set_refresh_allowed(&mut self, allowed: bool) {
        if self.refresh_allowed != allowed {
            self.refresh_allowed = allowed;
            if self.stale && !self.refreshing {
                if allowed {
                    self.source.activate();
                } else {
                    self.source.deactivate();
                }
            }
        }
        if allowed && std::mem::take(&mut self.reread_with_records) && self.stale {
            self.refresh_snapshot();
        }
    }

    /// The project's records are being reloaded on the user's Refresh: the
    /// open document shows as a previous snapshot until they are back, then is
    /// read again (`set_refresh_allowed`).
    #[cfg(feature = "plant-link-check")]
    pub(super) fn refresh_with_records(&mut self) {
        self.set_refresh_allowed(false);
        self.mark_stale("Project metadata is being refreshed. The previous document snapshot is still displayed.");
        self.reread_with_records = self.stale;
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn mark_stale(&mut self, reason: &str) {
        if self.stale && self.refresh_allowed {
            // Parent-directory churn can re-observe the already-stale version.
            // An authorized explicit reload validates its own fresh version.
            return;
        }
        if self.tables_visible.get() {
            self.restore_table_document();
        }
        self.tables_button.hide();
        let Backend::ReadOnly(demo) = &mut self.backend else {
            return;
        };
        if demo.current_path().is_none() {
            return;
        }
        demo.freeze_document();
        if self.image.panel.visible() {
            self.invalidate_image_source();
        }
        self.stale = true;
        self.refreshing = false;
        self.status
            .set_label("Source may have changed · Previous snapshot");
        self.status.set_tooltip(reason);
        self.source.set_label("Refresh");
        if self.refresh_allowed {
            self.source.activate();
        } else {
            self.source.deactivate();
        }
        self.clear_outline();
        self.outline_button.hide();
        self.set_source_window(None, false);
        self.clear_link_choice(false);
        self.show_document_history(false, false, false);
        self.bump_text_revision();
        if let Some(index) = self.sections.as_ref().map(|sections| sections.index) {
            self.set_section(index, false);
        }
    }

    #[cfg(feature = "plant-link-check")]
    fn refresh_snapshot(&mut self) {
        if !self.refresh_allowed || self.refreshing {
            return;
        }
        if let Backend::ReadOnly(demo) = &mut self.backend {
            if demo.refresh_document() {
                self.refreshing = true;
                self.search_offset = None;
                self.source.deactivate();
                self.status.set_label("Refreshing · Previous snapshot");
            }
        }
    }

    pub(super) fn project_label(&self, project: ProjectId) -> &str {
        self.backend.project_label(project)
    }

    fn set_heading(&mut self, heading: String) {
        if self.heading != heading {
            self.title.set_tooltip(&heading);
            self.heading = heading;
            self.heading_width = -1;
        }
    }

    /// Per-pass layout fit, called from the main loop (cheap when nothing changed):
    /// the compact header for a short panel, and the reading measure for a wide one.
    /// The no-document header follows the height too: an empty state drawn while
    /// the panel was still collapsed is otherwise kept compact once it opens.
    fn fit_layout(&mut self) {
        let compact = self.panel.h() < doc_header::COMPACT_BELOW;
        if self.doc_header.state.borrow().compact != compact {
            self.refresh_doc_header();
        } else if self.is_open() {
            // A title that wraps (or stops wrapping) with the panel's width.
            let (title, lines) = {
                let state = self.doc_header.state.borrow();
                (state.title.clone(), state.title_lines)
            };
            if let Some(title) = title {
                let wanted = doc_header::title_line_count(&title, self.doc_header.widget.w(), compact);
                if wanted != lines.max(1) {
                    self.refresh_doc_header();
                }
            }
        }
        if let Some(view) = &self.outline {
            if view.page_size != self.outline_page_size() {
                self.render_outline();
            }
        }
        #[cfg(feature = "plant-link-check")]
        {
            // The status row takes room only while it has text or a control.
            let controls = (1..self.document_status.children()).any(|index| {
                self.document_status
                    .child(index)
                    .is_some_and(|child| child.visible() && child.w() > ABSENT)
            });
            let wanted = if !self.status.label().is_empty() || controls { STATUS_ROW } else { ABSENT };
            if wanted != self.status_height && self.document_status.visible() {
                self.status_height = wanted;
                self.panel.fixed(&self.document_status, wanted);
                self.panel.layout();
            }
            let (present, showing) = (self.tables_button.visible_r(), self.tables_visible.get());
            self.tabs.set(|state| {
                state.tables_enabled = present;
                state.tables_active = showing;
            });
        }
        let scrollbar = self.surface.display.scrollbar_size().max(app::scrollbar_size());
        let available = self.surface.display.w() - scrollbar - 2 * TEXT_MARGIN;
        // The display does not wrap: the prose is broken at this width (the
        // reading measure at most), code lines stay whole and scroll sideways.
        let measure = reading_measure_px();
        let width = if caps_measure(available, measure) {
            measure
        } else {
            available
        };
        // A little slack: a line that just fits must not raise the scroll bar.
        if self.surface.display.w() > 120 {
            crate::rewrap_reader(&mut self.surface, width - 8);
        }
    }

    pub(super) fn refresh_heading(&mut self) {
        if self.panel.visible() {
            self.fit_layout();
        }
        let width = self.title.w().saturating_sub(6);
        if !self.panel.visible() || width == self.heading_width {
            return;
        }
        self.heading_width = width;
        fltk::draw::set_font(self.title.label_font(), self.title.label_size());
        self.title
            .set_label(&fit_heading(&self.heading, width, |value| {
                fltk::draw::measure(value, false).0
            }));
    }

    fn set_source_window(&mut self, window: Option<SourceWindow>, waiting: bool) {
        self.source_window.set(window);
        self.source_waiting = waiting;
        if let Some(window) = window {
            self.source_footer.show();
            self.source_position.show();
            self.source_go.show();
            if waiting || window.start == 0 {
                self.previous_source.deactivate();
            } else {
                self.previous_source.activate();
            }
            if waiting || window.end >= window.total {
                self.next_source.deactivate();
            } else {
                self.next_source.activate();
            }
            if waiting {
                self.source_go.deactivate();
            } else {
                self.source_go.activate();
            }
        } else {
            self.source_footer.hide();
            self.source_position.hide();
            self.source_go.hide();
            self.source_position.set_value("");
        }
        let whole_available = self.whole_source_find_available();
        let leaving_whole = self.find.whole_source() && !whole_available;
        self.find.set_whole_source_available(whole_available);
        if leaving_whole {
            self.clear_whole_source_find();
            self.find.clear_source_match(&mut self.surface);
        }
        self.layout_footer();
        self.panel.layout();
    }

    fn set_fixture_source_page(&mut self, index: usize) {
        let start = SOURCE_FIXTURE[..index]
            .iter()
            .map(|text| text.len() as u64)
            .sum();
        let end = start + SOURCE_FIXTURE[index].len() as u64;
        let total = SOURCE_FIXTURE.iter().map(|text| text.len() as u64).sum();
        let window = SourceWindow { start, end, total };
        self.set_source_window(Some(window), false);
        self.set_text(SOURCE_FIXTURE[index]);
        self.status.set_label(&window.label());
        self.status.set_tooltip(
            "Synthetic source. Formatted view and outline are unavailable in paged Source.",
        );
        self.fixture_page = Some(index);
        self.source.deactivate();
        self.source.set_label("Source");
        self.outline_button.hide();
    }

    fn move_source(&mut self, movement: SourceMove, window: SourceWindow) -> FocusChange {
        if self.source_window.get() != Some(window)
            || self.source_waiting
            || window.boundary(movement).is_none()
        {
            return FocusChange::Keep;
        }
        if let Some(index) = self.fixture_page {
            let next = match movement {
                SourceMove::Previous => index - 1,
                SourceMove::Next => index + 1,
                SourceMove::Byte(byte) => {
                    let mut end = 0;
                    SOURCE_FIXTURE
                        .iter()
                        .position(|text| {
                            end += text.len() as u64;
                            byte < end
                        })
                        .unwrap_or(index)
                }
            };
            self.set_source_window(Some(window), true);
            self.status.set_label("Loading source chunk…");
            let delay = Duration::from_millis(650);
            self.fixture_pending_page = Some((next, Instant::now() + delay));
            app::add_timeout2(delay.as_secs_f64(), wake_reader);
            let _ = self.surface.display.take_focus();
            return FocusChange::Reader;
        }
        #[cfg(feature = "plant-link-check")]
        if let Backend::ReadOnly(demo) = &mut self.backend {
            if demo.request_source_page(movement, window) {
                self.search_offset = None;
                self.set_source_window(Some(window), true);
                self.status.set_label("Loading source chunk…");
                let _ = self.surface.display.take_focus();
                return FocusChange::Reader;
            }
        }
        FocusChange::Keep
    }

    fn clear_outline(&mut self) {
        self.outline = None;
        self.surface
            .display
            .set_selection_color(theme::Role::SelectionBackground.color());
        self.outline_active.set(false);
        self.outline_mark.set(-1);
        self.set_outline_filter_visible(false);
        self.outline_scope.hide();
        self.outline_filter.set_value("");
        self.outline_button.set_label("Outline");
        set_footer_label(&mut self.previous_section, "Previous text");
        set_footer_label(&mut self.next_section, "Next text");
    }

    fn fixture_outline(&self, ticket: Ticket) -> Vec<outline::Entry> {
        let source = document(
            ticket.context.project,
            &self.token,
            "Terminal reference selection",
            true,
        );
        let mut offset = 0;
        source
            .lines()
            .filter_map(|line| {
                let byte = offset;
                offset += line.len() + 1;
                if line.starts_with("| ") && !line.starts_with("| ---") {
                    return Some(outline::Entry {
                        kind: outline::Kind::Table,
                        filter_text: None,
                        label: line
                            .trim_matches('|')
                            .split('|')
                            .map(str::trim)
                            .collect::<Vec<_>>()
                            .join(" · "),
                        level: 1,
                        byte,
                    });
                }
                let (prefix, label) = line.split_once(' ')?;
                (prefix.starts_with('#') && prefix.bytes().all(|ch| ch == b'#')).then(|| {
                    outline::Entry {
                        kind: outline::Kind::Heading,
                        filter_text: None,
                        label: label.to_owned(),
                        level: prefix.len() as u8,
                        byte,
                    }
                })
            })
            .collect()
    }

    fn show_outline(&mut self, entries: Vec<outline::Entry>, incomplete: bool) -> FocusChange {
        self.set_find_available(false);
        #[cfg(feature = "plant-link-check")]
        self.tables_button.hide();
        self.outline = Some(outline::View::new(entries, incomplete));
        self.set_outline_filter_visible(true);
        self.outline_scope.show();
        self.outline_active.set(true);
        self.render_outline();
        let _ = self.surface.display.take_focus();
        FocusChange::Reader
    }

    fn close_outline(&mut self) -> FocusChange {
        self.clear_outline();
        #[cfg(feature = "plant-link-check")]
        if let Backend::ReadOnly(demo) = &self.backend {
            if let Some(update) = demo.document_view() {
                self.apply_read_only_update(update);
            }
            let _ = self.surface.display.take_focus();
            return FocusChange::Reader;
        }
        self.render();
        let _ = self.surface.display.take_focus();
        FocusChange::Reader
    }

    #[cfg(feature = "plant-link-check")]
    fn revise_tables(&self) {
        self.tables_revision
            .set(self.tables_revision.get().wrapping_add(1));
    }

    #[cfg(feature = "plant-link-check")]
    fn reset_tables(&mut self) {
        if self.tables_visible.replace(false) {
            if let Backend::ReadOnly(demo) = &mut self.backend {
                demo.cancel_tables();
            }
            self.tables = TablesPane::Closed;
            self.tables_controls.panel.hide();
            self.tables_button.set_label("Tables");
            self.revise_tables();
        }
    }

    #[cfg(feature = "plant-link-check")]
    fn toggle_tables(&mut self, revision: u64) -> FocusChange {
        if revision != self.tables_revision.get() || !self.tables_button.visible_r() {
            return FocusChange::Keep;
        }
        if self.tables_visible.get() {
            self.restore_table_document();
        } else {
            let Some(context) = self.state.document_context() else {
                return FocusChange::Keep;
            };
            self.tables = match &mut self.backend {
                Backend::Synthetic => {
                    match crate::reader_tables::View::fixture(document(
                        context.project,
                        &self.token,
                        "Terminal reference selection",
                        true,
                    )) {
                        Ok(view) => TablesPane::Ready(view),
                        Err(error) => TablesPane::Failed(error.to_string()),
                    }
                }
                Backend::ReadOnly(demo) => {
                    if !demo.begin_tables() {
                        return FocusChange::Keep;
                    }
                    TablesPane::Loading
                }
            };
            self.tables_return_position = self.surface.display.insert_position();
            self.tables_visible.set(true);
            self.set_find_available(false);
            self.set_source_window(None, false);
            self.show_document_history(false, false, false);
            self.outline_button.hide();
            self.tables_button.set_label("Document");
            self.render_tables();
        }
        let _ = self.surface.display.take_focus();
        FocusChange::Reader
    }

    #[cfg(feature = "plant-link-check")]
    fn render_tables(&mut self) {
        let (status, body, open_source, restore_body_focus) = match &self.tables {
            TablesPane::Closed => return,
            TablesPane::Loading => (
                "Reading authored tables…".into(),
                String::new(),
                false,
                false,
            ),
            TablesPane::Failed(error) => ("Tables unavailable".into(), error.clone(), false, false),
            TablesPane::Ready(view) => {
                let open_source = view.offset().is_some();
                let restore_body_focus = if open_source {
                    self.tables_controls.show(view)
                } else {
                    self.tables_controls.panel.hide();
                    false
                };
                let (status, body) = view.presentation();
                (status, body, open_source, restore_body_focus)
            }
        };
        if open_source {
            self.source.activate();
        } else {
            self.source.deactivate();
        }
        self.source.set_label("Source row");
        self.source
            .set_tooltip("Open the authored row at its source offset");
        self.status.set_label(&status);
        self.status.set_tooltip(&status);
        self.set_text(&body);
        if matches!(self.tables, TablesPane::Ready(_)) {
            self.style_table_labels(&body);
        }
        self.panel.layout();
        if restore_body_focus {
            let _ = self.surface.display.take_focus();
        }
    }

    /// A table row reads as field label, value, blank line: the labels take the
    /// muted bold field style (`N`), so they are not mistaken for values.
    #[cfg(feature = "plant-link-check")]
    fn style_table_labels(&mut self, body: &str) {
        let safe = body.replace('\0', "\u{fffd}");
        let mut start = 0;
        for (index, line) in safe.split_inclusive('\n').enumerate() {
            let end = start + line.trim_end_matches('\n').len();
            if index % 3 == 0 && end > start {
                self.surface
                    .styles
                    .replace(start as i32, end as i32, &"N".repeat(end - start));
            }
            start += line.len();
        }
    }

    #[cfg(feature = "plant-link-check")]
    fn restore_table_document(&mut self) {
        self.reset_tables();
        if let Backend::ReadOnly(demo) = &self.backend {
            if let Some(update) = demo.document_view() {
                self.apply_read_only_update(update);
            }
        } else {
            self.render();
        }
        crate::focus_reader_position(&mut self.surface.display, self.tables_return_position);
    }

    #[cfg(feature = "plant-link-check")]
    fn open_table_source(&mut self) -> FocusChange {
        let TablesPane::Ready(view) = &self.tables else {
            return FocusChange::Keep;
        };
        let Some(offset) = view.offset() else {
            return FocusChange::Keep;
        };
        self.restore_table_document();
        if let Some(window) = self.source_window.get() {
            return self.move_source(SourceMove::Byte(offset as u64), window);
        }
        if let Backend::ReadOnly(demo) = &mut self.backend {
            if let Some(update) = demo.open_outline_source(offset) {
                self.apply_read_only_update(update);
            }
        } else if let Page::Ready { source, .. } = &mut self.state.page {
            *source = true;
            self.render();
            crate::focus_reader_position(&mut self.surface.display, offset as i32);
        }
        let _ = self.surface.display.take_focus();
        FocusChange::Reader
    }

    /// How many outline rows fill the text area: its height over the line pitch.
    fn outline_page_size(&self) -> usize {
        fltk::draw::set_font(theme::fonts::chrome_font(), crate::READER_LINE_PITCH_SIZE);
        let line = fltk::draw::height().max(1);
        usize::try_from((self.surface.display.h() - 4) / line)
            .unwrap_or(0)
            .clamp(outline::PAGE_SIZE.min(4), 60)
    }

    /// Shows or hides the filter's field, which holds the input.
    fn set_outline_filter_visible(&mut self, visible: bool) {
        if let Some(mut field) = self.outline_filter.parent() {
            if visible {
                field.show();
            } else {
                field.hide();
            }
        }
    }

    fn render_outline(&mut self) {
        let Some(view) = &self.outline else { return };
        self.outline_scope.set_label(view.scope.label());
        self.outline_scope.set_tooltip(&format!(
            "Outline view: {}. Show {}.",
            view.scope.label(),
            view.scope.next().label()
        ));
        let page_size = self.outline_page_size();
        if let Some(view) = &mut self.outline {
            view.page_size = page_size;
        }
        let Some(view) = &self.outline else { return };
        let text = view.text();
        let span = view.selected_span();
        let range = view.range();
        let count = view.len();
        let limited = if view.incomplete {
            " · Incomplete"
        } else {
            ""
        };
        self.set_text(if count == 0 {
            "No matching authored headings or table rows."
        } else {
            &text
        });
        self.outline_mark.set(-1);
        if let Some((start, end)) = span.filter(|_| count > 0) {
            // The selected row takes the list's selected-row fill.
            self.surface
                .display
                .set_selection_color(theme::color(crate::theme::tokens::tokens().row_selected));
            // Through the newline, so the fill runs to the right edge.
            self.surface.text.select(start as i32, end as i32 + 1);
            self.outline_mark.set(start as i32);
        }
        self.outline_button.set_label("Document");
        self.source.set_label("Open source");
        if count == 0 {
            self.source.deactivate();
        } else {
            self.source.activate();
        }
        let status = if count == 0 {
            format!("Authored outline · No matches{limited}")
        } else {
            format!(
                "Authored outline · {}–{} of {count}{limited}",
                range.start + 1,
                range.end
            )
        };
        let keys = if cfg!(feature = "plant-link-check") {
            "Click a row or use Up, Down, and Enter to open source."
        } else {
            "Use Up, Down, and Enter to open source."
        };
        self.status.set_tooltip(&format!(
            "{status}\n{keys}\nLong entries are searched only within their first 1,024 UTF-8 bytes. Open Source to read the full text.\nCanonical status is unavailable in this authored view."
        ));
        self.status.set_label(&status);
        if count > page_size {
            self.section_footer.show();
            set_footer_label(&mut self.previous_section, "Previous outline page");
            set_footer_label(&mut self.next_section, "Next outline page");
            if range.start > 0 {
                self.previous_section.activate();
            } else {
                self.previous_section.deactivate();
            }
            if range.end < count {
                self.next_section.activate();
            } else {
                self.next_section.deactivate();
            }
        }
        self.layout_footer();
    }

    fn open_outline_row(&mut self, row: usize) -> FocusChange {
        let Some(entry) = self.outline.as_ref().and_then(|view| view.entry(row)) else {
            return FocusChange::Keep;
        };
        let byte = entry.byte;
        self.clear_outline();
        #[cfg(feature = "plant-link-check")]
        if let Backend::ReadOnly(demo) = &mut self.backend {
            self.search_offset = None;
            if let Some(update) = demo.open_outline_source(byte) {
                self.apply_read_only_update(update);
                let _ = self.surface.display.take_focus();
            }
            return FocusChange::Reader;
        }
        if let Page::Ready { source, .. } = &mut self.state.page {
            *source = true;
            self.render();
            let position = i32::try_from(byte).unwrap_or_default();
            #[cfg(feature = "plant-link-check")]
            crate::focus_reader_position(&mut self.surface.display, position);
            #[cfg(not(feature = "plant-link-check"))]
            {
                self.surface.display.set_insert_position(position);
                self.surface.display.show_insert_position();
            }
            #[cfg(feature = "plant-link-check")]
            self.set_section(ax::TextSections::section_at(&self.surface, position), false);
            let _ = self.surface.display.take_focus();
        }
        FocusChange::Reader
    }

    fn set_text(&mut self, text: &str) {
        #[cfg(feature = "plant-link-check")]
        {
            self.bump_text_revision();
            self.clear_link_choice(false);
            self.revise_tables();
        }
        set_reader_text(&mut self.surface, text);
        self.set_section(0, false);
        self.find_text_changed();
    }

    fn revise_find(&self) {
        self.find_revision
            .set(self.find_revision.get().wrapping_add(1));
    }

    fn find_text_changed(&mut self) {
        self.revise_find();
        let in_chunk = self.find_in_chunk();
        self.find.text_changed(&mut self.surface, in_chunk);
    }

    fn find_in_chunk(&self) -> bool {
        #[cfg(feature = "plant-link-check")]
        if let Backend::ReadOnly(demo) = &self.backend {
            return demo.source_window().is_some();
        }
        self.source_window.get().is_some()
    }

    fn whole_source_find_available(&self) -> bool {
        #[cfg(feature = "plant-link-check")]
        if let Backend::ReadOnly(demo) = &self.backend {
            return !self.stale && demo.source_window().is_some() && !demo.is_evidence();
        }
        self.source_window.get().is_some()
    }

    fn clear_whole_source_find(&mut self) {
        #[cfg(feature = "plant-link-check")]
        if let Backend::ReadOnly(demo) = &mut self.backend {
            demo.clear_whole_source_find();
        }
    }

    fn set_find_available(&mut self, available: bool) {
        if self.find_button.visible() == available {
            return;
        }
        if available {
            self.find_button.show();
        } else {
            self.find_button.hide();
            if self.find.row.visible() {
                self.clear_whole_source_find();
                self.find.close(&mut self.surface);
                self.revise_find();
            }
        }
        self.panel.layout();
    }

    fn handle_find(&mut self, action: find::Action, revision: u64) -> FocusChange {
        if revision != self.find_revision.get() || !self.find_button.visible_r() {
            return FocusChange::Keep;
        }
        let in_chunk = self.find_in_chunk();
        match action {
            find::Action::Toggle if !self.find.row.visible() => {
                self.revise_find();
                self.find.open(in_chunk);
                self.panel.layout();
                FocusChange::Reader
            }
            find::Action::Toggle | find::Action::Close => {
                self.clear_whole_source_find();
                self.find.close(&mut self.surface);
                self.revise_find();
                self.panel.layout();
                let _ = self.surface.display.take_focus();
                FocusChange::Reader
            }
            find::Action::Scope => {
                self.clear_whole_source_find();
                self.find.switch_scope(&mut self.surface);
                self.revise_find();
                FocusChange::Keep
            }
            find::Action::Edited(query) => {
                if self.find.whole_source() {
                    self.clear_whole_source_find();
                    self.find.clear_source_match(&mut self.surface);
                } else {
                    self.find.edit(&query, &mut self.surface, in_chunk);
                }
                FocusChange::Keep
            }
            find::Action::Submit(query, direction) => {
                if self.find.whole_source() {
                    self.submit_whole_source_find(query, direction);
                } else {
                    self.find
                        .submit(query, direction, &mut self.surface, in_chunk);
                }
                FocusChange::Keep
            }
        }
    }

    fn submit_whole_source_find(&mut self, query: String, direction: find::Direction) {
        if !self.find.source_query_valid(&query, &mut self.surface) {
            self.clear_whole_source_find();
            return;
        }
        #[cfg(feature = "plant-link-check")]
        if let Backend::ReadOnly(demo) = &mut self.backend {
            if demo.start_whole_source_find(query, matches!(direction, find::Direction::Previous)) {
                self.find.source_match(
                    &mut self.surface,
                    "Searching source…",
                    "Scanning the open Markdown version",
                    None,
                );
            }
            return;
        }
        let Some(range) =
            self.find
                .fixture_source_match(query, direction, &SOURCE_FIXTURE.concat())
        else {
            self.find.source_match(
                &mut self.surface,
                "No matches · source",
                "No matches in the synthetic source",
                None,
            );
            return;
        };
        let mut start = 0;
        for (page, text) in SOURCE_FIXTURE.iter().enumerate() {
            if range.start < start + text.len() as i32 {
                self.set_fixture_source_page(page);
                let local = range.start - start..(range.end - start).min(text.len() as i32);
                self.find
                    .show_fixture_source_match(&mut self.surface, local);
                return;
            }
            start += text.len() as i32;
        }
    }

    #[cfg(feature = "plant-link-check")]
    fn bump_text_revision(&self) {
        self.text_revision
            .set(self.text_revision.get().wrapping_add(1));
    }

    #[cfg(feature = "plant-link-check")]
    fn follow_link(&mut self, pressed: usize, released: usize, revision: u64) -> FocusChange {
        if revision != self.text_revision.get() {
            return FocusChange::Keep;
        }
        let Backend::ReadOnly(demo) = &self.backend else {
            return FocusChange::Keep;
        };
        let Some(hit) = demo.link_at(pressed) else {
            return FocusChange::Keep;
        };
        if demo.link_at(released).as_ref() != Some(&hit) {
            return FocusChange::Keep;
        }
        self.activate_link(hit)
    }

    #[cfg(feature = "plant-link-check")]
    fn change_image_revision(&mut self) {
        self.image_revision
            .set(self.image_revision.get().wrapping_add(1));
        if let Some(sections) = &mut self.sections {
            sections.revision = sections.revision.saturating_add(1);
        }
    }

    #[cfg(feature = "plant-link-check")]
    fn open_image(&mut self, title: &str, filename: String, target: crate::reader_image::Target) {
        self.set_find_available(false);
        self.tables_button.hide();
        self.image_target = Some(target);
        self.image_version = None;
        self.change_image_revision();
        self.document_header.hide();
        self.document_status.hide();
        self.surface.display.hide();
        self.footer.hide();
        self.image.begin(title, filename);
        self.show_document_history(false, false, false);
        self.panel.layout();
        let _ = self.image.close.take_focus();
    }

    #[cfg(feature = "plant-link-check")]
    fn close_image(&mut self) {
        if !self.image.panel.visible() {
            return;
        }
        if let Backend::ReadOnly(demo) = &mut self.backend {
            demo.cancel_image();
        }
        self.change_image_revision();
        self.image_target = None;
        self.image_version = None;
        self.image.dismiss();
        self.document_header.show();
        self.document_status.show();
        self.surface.display.show();
        self.set_find_available(self.outline.is_none());
        if !self.stale && self.outline.is_none() {
            self.tables_button.show();
        }
        let (back, forward) = match &self.backend {
            Backend::ReadOnly(demo) if !self.stale => demo.document_history_available(),
            _ => (false, false),
        };
        self.show_document_history(back, forward, false);
        self.panel.layout();
    }

    #[cfg(feature = "plant-link-check")]
    fn invalidate_image_source(&mut self) {
        self.image_version = None;
        self.image_target = None;
        self.image
            .fail("Source document changed; reopen the document");
        if self.image.reload.has_focus() {
            let _ = self.image.close.take_focus();
        }
        self.image.reload.deactivate();
    }

    #[cfg(feature = "plant-link-check")]
    fn reload_image(&mut self) {
        let Backend::ReadOnly(demo) = &mut self.backend else {
            return;
        };
        let Some(target) = self.image_target.clone() else {
            return;
        };
        if self.stale || !demo.reload_image(target) {
            self.invalidate_image_source();
            return;
        }
        self.image_version = None;
        self.change_image_revision();
        self.image.loading();
        let _ = self.image.close.take_focus();
    }

    #[cfg(feature = "plant-link-check")]
    fn complete_image(
        &mut self,
        result: Result<crate::reader_image::Loaded, crate::reader_image::LoadError>,
    ) {
        if !self.image.panel.visible() {
            return;
        }
        match result {
            Ok(loaded)
                if self
                    .image_target
                    .as_ref()
                    .is_some_and(|target| target.path == loaded.path) =>
            {
                let pixels = loaded.pixels;
                let depth = fltk::enums::ColorDepth::from_u8(pixels.channels);
                if depth
                    .and_then(|depth| {
                        self.image.show_pixels(
                            &pixels.data,
                            pixels.width as i32,
                            pixels.height as i32,
                            depth,
                        )
                    })
                    .is_ok()
                {
                    self.image_version = Some((loaded.path, loaded.version));
                } else {
                    self.image.fail("Could not display decoded image");
                }
            }
            Ok(_) => self.image.fail("Image selection changed; reopen it"),
            Err(crate::reader_image::LoadError::SourceInvalid) => {
                self.mark_stale("The source document changed or became unavailable. Reopen or refresh the document before opening the image.");
            }
            Err(crate::reader_image::LoadError::ImageUnavailable(error)) => {
                self.image.fail(&format!("Image unavailable · {error}"));
            }
        }
    }

    #[cfg(all(feature = "plant-link-check", any(target_os = "macos", target_os = "linux", windows)))]
    pub(super) fn watched_image(&self) -> Option<super::project_sync::Document> {
        let (path, version) = self.image_version.as_ref()?;
        Some(super::project_sync::Document {
            path: path.clone(),
            version: *version,
        })
    }

    #[cfg(all(feature = "plant-link-check", any(target_os = "macos", target_os = "linux", windows)))]
    pub(super) fn mark_image_stale(&mut self) {
        if self.image_version.take().is_some() && self.image.panel.visible() {
            self.image
                .set_status("Image changed or became unavailable · Previous PNG snapshot");
        }
    }

    #[cfg(feature = "plant-link-check")]
    fn activate_link(&mut self, hit: crate::link_demo::LinkHit) -> FocusChange {
        let Backend::ReadOnly(demo) = &mut self.backend else {
            return FocusChange::Keep;
        };
        let activation = demo.activate_link(hit);
        let (back, forward) = demo.document_history_available();
        let anchor_location =
            if matches!(activation, Some(crate::link_demo::LinkActivation::Focus(_))) {
                self.active_read.and_then(|ticket| {
                    let status = demo.source_status()?.0;
                    let kind = status.lines().next()?;
                    let path = demo.current_path()?;
                    Some(format!(
                        "{} · {kind} · {}",
                        demo.name(ticket.context.project.reader_index()),
                        path.display()
                    ))
                })
            } else {
                None
            };
        if activation.is_some() {
            self.clear_link_choice(true);
        }
        match activation {
            Some(crate::link_demo::LinkActivation::Loading) => {
                self.set_find_available(false);
                self.search_offset = None;
                self.bump_text_revision();
                self.status.set_label("Loading linked source…");
                self.status.set_tooltip("");
            }
            Some(crate::link_demo::LinkActivation::Focus(position)) => {
                self.show_document_history(back, forward, false);
                self.search_offset = None;
                self.bump_text_revision();
                crate::focus_reader_position(&mut self.surface.display, position);
                self.set_section(ax::TextSections::section_at(&self.surface, position), false);
                if let Some(location) = anchor_location {
                    self.status.set_label(&location);
                    self.status.set_tooltip(&location);
                }
            }
            Some(crate::link_demo::LinkActivation::ImageLoading {
                title,
                filename,
                target,
            }) => {
                self.open_image(&title, filename, target);
            }
            Some(crate::link_demo::LinkActivation::Unavailable(error)) => {
                self.bump_text_revision();
                crate::set_reader_link_error(&mut self.status, &error);
            }
            None => return FocusChange::Keep,
        }
        self.ax_focus_body();
        FocusChange::Reader
    }

    #[cfg(feature = "plant-link-check")]
    fn advance_link_choice(&mut self) {
        let Backend::ReadOnly(demo) = &self.backend else {
            return;
        };
        let count = demo.formatted_link_count();
        if count == 0 || !self.link_footer.visible_r() {
            return;
        }
        let next = self
            .chosen_link
            .as_ref()
            .map_or(0, |(index, _)| (index + 1) % count);
        let Some((hit, label)) = demo.formatted_link(next) else {
            return;
        };
        let label: String = label
            .chars()
            .take(160)
            .map(|ch| if ch.is_control() { ' ' } else { ch })
            .collect();
        let status = format!("Local link {} of {count} · {label}", next + 1);
        self.chosen_link = Some((next, hit));
        self.chosen_link_label = label;
        self.bump_link_choice();
        self.status.set_label(&status);
        self.status.set_tooltip(&status);
        self.open_link.activate();
        let _ = self.next_link.take_focus();
    }

    #[cfg(feature = "plant-link-check")]
    fn show_document_history(&mut self, back: bool, forward: bool, waiting: bool) {
        self.document_history_revision
            .set(self.document_history_revision.get().wrapping_add(1));
        if back || forward || waiting {
            self.history_footer.show();
        } else {
            self.history_footer.hide();
        }
        for (button, available) in [
            (&mut self.previous_document, back),
            (&mut self.next_document, forward),
        ] {
            if available && !waiting {
                button.activate();
            } else {
                button.deactivate();
            }
        }
        self.layout_footer();
    }

    #[cfg(feature = "plant-link-check")]
    fn clear_link_choice(&mut self, visible: bool) {
        self.chosen_link = None;
        self.chosen_link_label.clear();
        self.bump_link_choice();
        self.open_link.deactivate();
        if visible {
            self.link_footer.show();
        } else {
            self.link_footer.hide();
        }
        self.layout_footer();
    }

    fn layout_footer(&mut self) {
        #[cfg(feature = "plant-link-check")]
        if self.image.panel.visible() {
            self.footer.hide();
            return;
        }
        let mut visible = self.section_footer.visible() || self.source_footer.visible();
        #[cfg(feature = "plant-link-check")]
        {
            visible |= self.link_footer.visible();
        }
        if visible {
            self.footer.show();
        } else {
            self.footer.hide();
        }
        self.panel.layout();
    }

    #[cfg(feature = "plant-link-check")]
    fn bump_link_choice(&mut self) {
        self.link_choice_revision
            .set(self.link_choice_revision.get().wrapping_add(1));
        if let Some(sections) = &mut self.sections {
            sections.revision = sections.revision.saturating_add(1);
        }
    }

    fn set_section(&mut self, index: i32, scroll: bool) {
        let Some(sections) = &mut self.sections else {
            return;
        };
        let start = sections.set(&self.surface, index);
        if sections.count > 1 {
            self.section_footer.show();
            if sections.index == 0 {
                self.previous_section.deactivate();
            } else {
                self.previous_section.activate();
            }
            if sections.index + 1 == sections.count {
                self.next_section.deactivate();
            } else {
                self.next_section.activate();
            }
        } else {
            self.section_footer.hide();
        }
        self.layout_footer();
        if scroll {
            self.surface.display.set_insert_position(start);
            self.surface.display.show_insert_position();
            let _ = self.surface.display.take_focus();
        }
    }

    pub(super) fn presents(&self, ticket: Ticket) -> bool {
        self.shown.get() == Some(ticket)
    }

    pub(super) fn pick(&mut self, choices: VisibleReferences) -> FocusChange {
        #[cfg(feature = "plant-link-check")]
        self.remember_document();
        let Some(ticket) = self.state.new_ticket() else {
            return FocusChange::Keep;
        };
        self.reveal();
        self.clear_read();
        self.state.page = Page::Picking;
        self.shown.set(Some(ticket));
        self.picker = Some(ReferencePicker {
            choices,
            index: 0,
            stale: false,
        });
        self.choosing.set(true);
        self.render_picker();
        let _ = self.surface.display.take_focus();
        FocusChange::Reader
    }

    pub(super) fn selected_reference(&self) -> Option<&str> {
        let picker = self.picker.as_ref()?;
        picker.choices.tokens.get(picker.index).map(String::as_str)
    }

    pub(super) fn refresh_references(&mut self, choices: VisibleReferences) {
        if let Some(picker) = &mut self.picker {
            picker.choices = choices;
            picker.index = 0;
            self.render_picker();
        }
    }

    pub(super) fn reject_changed_reference(&mut self) -> FocusChange {
        if let Some(picker) = &mut self.picker {
            picker.stale = true;
            self.render_picker();
        }
        FocusChange::Reader
    }

    pub(super) fn is_open(&self) -> bool {
        !matches!(self.state.page, Page::Closed)
    }

    /// Whether the inspector is shown in the work row: expanded, with its open
    /// document or its empty state.
    pub(super) fn panel_visible(&self) -> bool {
        !self.collapsed
    }

    pub(super) fn occupies_work_area(&self, width: i32) -> bool {
        self.panel_visible() && width < COMPACT_WIDTH
    }

    /// The inspector's width for a window of `window_width`.
    pub(super) fn width_for(&self, window_width: i32) -> i32 {
        binding::clamp_width(self.width, window_width)
    }

    pub(super) fn set_width(&mut self, width: i32, window_width: i32) -> bool {
        let next = binding::clamp_width(width, window_width);
        if next == self.width {
            return false;
        }
        self.width = next;
        true
    }

    /// Ask for the layout to be saved (a drag ended).
    pub(super) fn mark_layout_dirty(&mut self) {
        self.layout_dirty = true;
    }

    /// Restore the saved layout. Neither field changes the open document.
    pub(super) fn restore_layout(
        &mut self,
        collapsed: Option<bool>,
        width: Option<i32>,
        hide_on_terminal_click: bool,
    ) {
        self.hide_on_terminal_click = hide_on_terminal_click;
        if let Some(collapsed) = collapsed {
            self.collapsed = collapsed;
        }
        if let Some(width) = width {
            self.width = width.max(binding::MIN_WIDTH);
        }
        // A restored, expanded inspector with nothing open shows its empty state.
        if !self.is_open() {
            self.render_empty_state();
        }
    }

    /// The layout to save, once, after the user changed it.
    pub(super) fn take_layout_to_save(&mut self) -> Option<(bool, i32, bool)> {
        std::mem::take(&mut self.layout_dirty).then_some((
            self.collapsed,
            self.width,
            self.hide_on_terminal_click,
        ))
    }

    /// Whether a click in a terminal hides the docked inspector.
    pub(super) fn hides_on_terminal_click(&self) -> bool {
        self.hide_on_terminal_click
    }

    /// Change the "hide when a terminal is clicked" preference (the Settings
    /// panel calls this) and ask for it to be saved.
    pub(super) fn set_hide_on_terminal_click(&mut self, enabled: bool) {
        if self.hide_on_terminal_click != enabled {
            self.hide_on_terminal_click = enabled;
            self.layout_dirty = true;
        }
    }

    /// A click in a terminal pane: hide a docked inspector when the preference
    /// is on. The open document stays bound to its console and plant, and the
    /// toggle re-opens it unchanged. This is not the user choosing to collapse,
    /// so it is not saved. Returns whether the inspector was hidden.
    pub(super) fn hide_for_terminal_click(&mut self, covers_work_area: bool, dragging: bool) -> bool {
        if !binding::hide_on_terminal_click(
            self.panel_visible(),
            self.hide_on_terminal_click,
            covers_work_area,
            dragging,
        ) {
            return false;
        }
        self.collapsed = true;
        self.auto_revealed = false;
        true
    }

    /// A click on a terminal reference, a request for the list of references or
    /// a sidebar choice reveals the inspector when it was hidden. This is not
    /// the user's own choice to show it, so it is not saved, and closing the
    /// document or the list hides it again.
    fn reveal(&mut self) {
        if self.collapsed {
            self.collapsed = false;
            self.auto_revealed = true;
        }
    }

    /// What revealed the inspector was closed or left: the user did not show
    /// the inspector, so it goes away again. Like the reveal, not saved.
    fn hide_revealed(&mut self) {
        if std::mem::take(&mut self.auto_revealed) {
            self.collapsed = true;
        }
    }

    /// Record which consoles are alive and their numbers, so the source line can
    /// say that the console an open document came from has closed.
    pub(super) fn sync_sources(&mut self, live: &[(ConsoleId, u32)]) {
        if self.live_consoles != live {
            self.live_consoles = live.to_vec();
            self.refresh_doc_header();
        }
    }

    /// Whether the shown workspace shows a console. With none (a new or
    /// emptied workspace, or every console minimized) an open document is left
    /// as on a workspace switch and comes back by the project rule when a
    /// console carrying its project is selected again; the empty state says to
    /// open a console (SPEC-0002 §6.9 `reader_in_empty_workspace`).
    pub(super) fn sync_console_shown(&mut self, shown: bool) {
        if !shown {
            self.leave_foreign_document(|_| false);
        }
        if self.console_shown != shown {
            self.console_shown = shown;
            self.refresh_doc_header();
        }
    }

    /// Hand the open document's file to the system's default program.
    fn open_externally(&self) -> Result<(), String> {
        #[cfg(feature = "plant-link-check")]
        if let (Backend::ReadOnly(demo), Some(ticket)) = (&self.backend, self.open_ticket()) {
            let relative = self
                .doc_header
                .state
                .borrow()
                .path
                .clone()
                .ok_or_else(|| "This document has no file to open".to_owned())?;
            let root = demo.plant(ticket.context.project.reader_index()).root_path();
            return open_external::open(&open_external::resolve(root, &relative)?);
        }
        Err("This document has no file to open".to_owned())
    }

    fn open_ticket(&self) -> Option<Ticket> {
        match self.state.page {
            Page::Loading(ticket) | Page::Ready { ticket, .. } => Some(ticket),
            Page::Closed | Page::Picking => None,
        }
    }

    /// Rebuild the header block from the open document's ticket.
    fn refresh_doc_header(&mut self) {
        // "Source" only means something with a document; "Back to console" also
        // with the reference picker, which has no document and so no chip to close.
        let open = self.open_ticket().is_some();
        let picking = matches!(self.state.page, Page::Picking);
        self.show_back_row(picking);
        if (open || picking) != self.close.visible() || open != self.source.visible() {
            if open || picking {
                self.close.show();
            } else {
                self.close.hide();
            }
            if open {
                self.source.show();
            } else {
                self.source.hide();
            }
            #[cfg(feature = "plant-link-check")]
            self.document_header.layout();
        }
        // The title and status come from the rendered document (frontmatter
        // `title:` / `status:`, else the first heading); without them the file
        // name, then the heading text, stand in.
        let summary = self.document_summary();
        let fields = self.open_ticket().map(|ticket| {
            let number = self
                .live_consoles
                .iter()
                .find(|(console, _)| *console == ticket.context.console)
                .map(|(_, number)| *number);
            let plant = self.backend.project_label(ticket.context.project).to_owned();
            let origin = self.origin;
            let path = self.document_path.clone();
            let file_name = path
                .as_deref()
                .and_then(|path| path.rsplit('/').next())
                .map(str::to_owned);
            let chip = match origin {
                binding::Origin::Terminal if !self.token.is_empty() => self.token.clone(),
                _ => file_name.clone().unwrap_or_else(|| "Document".to_owned()),
            };
            let stem = file_name
                .as_deref()
                .map(|name| name.rsplit_once('.').map_or(name, |(stem, _)| stem).to_owned())
                .filter(|stem| !stem.is_empty());
            let title = summary
                .0
                .as_deref()
                // A heading like "ADR-0024: Cursor ownership" repeats the chip and
                // status line, which already carry the identifier.
                .map(|title| {
                    title
                        .strip_prefix(&format!("{chip}:"))
                        .map_or(title, str::trim)
                        .to_owned()
                })
                .filter(|title| !title.is_empty())
                .or(stem)
                .or_else(|| Some(self.heading.clone()).filter(|heading| !heading.is_empty()));
            let status_line = summary.1.clone().map(|status| {
                let mut letters = status.chars();
                let status: String = letters
                    .next()
                    .map(|first| first.to_uppercase().chain(letters).collect())
                    .unwrap_or_default();
                format!("{chip} \u{b7} {status}")
            });
            (
                binding::source_line(&plant, origin, number),
                binding::source_caption(origin, number).to_owned(),
                chip,
                path,
                origin == binding::Origin::Terminal && number.is_none(),
                title,
                status_line,
            )
        });
        let compact = self.panel.h() < doc_header::COMPACT_BELOW;
        let header_width = self.doc_header.widget.w();
        let missing = self.reference_missing;
        let page_closed = matches!(self.state.page, Page::Closed);
        let resized = self.doc_header.set(|state| match fields {
            Some((source, caption, chip, path, closed, title, status_line)) => {
                state.source = source;
                state.caption = caption;
                state.chip = Some(chip);
                state.hint = None;
                state.path = path;
                state.console_closed = closed;
                state.missing = missing;
                state.title_lines = title.as_deref().map_or(1, |title| {
                    doc_header::title_line_count(title, header_width, compact)
                });
                state.title = title;
                state.status_line = status_line;
                state.compact = compact;
            }
            None => {
                state.source.clear();
                state.caption.clear();
                state.chip = None;
                state.hint = page_closed.then_some(if self.console_shown {
                    doc_header::Hint::Reference
                } else {
                    doc_header::Hint::OpenConsole
                });
                state.path = None;
                state.console_closed = false;
                state.title = None;
                state.status_line = None;
                state.compact = compact;
            }
        });
        let open = self.open_ticket().is_some();
        let mode = self.tab_mode();
        let paged = self.source_window.get().is_some();
        let stale = self.is_stale();
        let (source_enabled, outline_enabled, search_enabled) = (
            self.source.active() || stale || mode == tabs::Tab::Source,
            self.outline_button.visible() || self.outline.is_some(),
            self.find_button.visible(),
        );
        self.tabs.set(|state| {
            state.mode = mode;
            state.rendered_enabled = !paged;
            state.source_enabled = source_enabled;
            state.outline_enabled = outline_enabled;
            state.search_enabled = search_enabled;
        });
        // The strip and the footer note exist only with a document.
        // The note is the first thing to go in a short panel.
        let (tabs_height, note_height) = match (open, compact) {
            (false, _) => (ABSENT, ABSENT),
            (true, true) => (tabs::HEIGHT, ABSENT),
            (true, false) => (tabs::HEIGHT, NOTE_HEIGHT),
        };
        let mut relayout = resized;
        if self.tabs_height != tabs_height || self.note_height != note_height {
            self.tabs_height = tabs_height;
            self.note_height = note_height;
            if open {
                self.tabs.widget.show();
            } else {
                self.tabs.widget.hide();
            }
            if note_height == NOTE_HEIGHT {
                self.doc_note.show();
            } else {
                self.doc_note.hide();
            }
            self.panel.fixed(&self.tabs.widget, tabs_height);
            self.panel.fixed(&self.doc_note, note_height);
            self.doc_note.redraw();
            relayout = true;
        }
        if resized {
            let height = self.doc_header.state.borrow().height();
            self.panel.fixed(&self.doc_header.widget, height);
        }
        if relayout {
            self.panel.layout();
        }
    }

    /// The old header row (the title and the Back to console button) is drawn only
    /// for the reference picker. Otherwise its widgets stay, one pixel high and
    /// label-less, because they carry state and the Escape shortcut; the tab strip
    /// and the chip's close replace them on screen.
    fn show_back_row(&mut self, show: bool) {
        if show == self.back_row_shown {
            return;
        }
        self.back_row_shown = show;
        let hidden = fltk::enums::LabelType::None;
        if show {
            theme::selected().style_button(&mut self.close);
            self.close.set_label_type(fltk::enums::LabelType::Normal);
            self.title.set_label_type(fltk::enums::LabelType::Normal);
        } else {
            for button in [&mut self.close, &mut self.source, &mut self.outline_button] {
                button.set_label_type(hidden);
                button.set_frame(FrameType::NoBox);
                button.set_down_frame(FrameType::NoBox);
            }
            self.title.set_label_type(hidden);
        }
        if let Some(header) = self.close.parent() {
            self.panel.fixed(&header, if show { BACK_ROW_HEIGHT } else { ABSENT });
        }
        self.panel.layout();
    }

    /// The open document's title and status, as kept when it was applied.
    fn document_summary(&self) -> (Option<String>, Option<String>) {
        self.doc_summary.clone()
    }

    fn is_stale(&self) -> bool {
        #[cfg(feature = "plant-link-check")]
        {
            self.stale
        }
        #[cfg(not(feature = "plant-link-check"))]
        {
            false
        }
    }

    /// Which of the three views the reader is showing.
    fn tab_mode(&self) -> tabs::Tab {
        if self.outline.is_some() {
            return tabs::Tab::Outline;
        }
        let source = match &self.backend {
            #[cfg(feature = "plant-link-check")]
            Backend::ReadOnly(_) => self.showing_source,
            _ => matches!(self.state.page, Page::Ready { source: true, .. }),
        };
        if source {
            tabs::Tab::Source
        } else {
            tabs::Tab::Rendered
        }
    }

    /// One step of a tab change: the reader's own event, with the last real focus
    /// change kept.
    fn step(&mut self, event: Event, change: &mut FocusChange) {
        let next = self.handle_document(event);
        if !matches!(next, FocusChange::Keep) {
            *change = next;
        }
    }

    /// A click on a view tab, mapped onto the reader's existing toggles: the strip
    /// is a view of the reader's state, not a second state. A stale snapshot
    /// answers any tab with its refresh, as the Source button did.
    fn select_tab(&mut self, tab: tabs::Tab) -> FocusChange {
        use tabs::Tab;
        let mut change = FocusChange::Keep;
        if self.is_stale() {
            return self.handle_document(Event::ToggleSource);
        }
        #[cfg(feature = "plant-link-check")]
        if self.tables_visible.get() {
            let revision = self.tables_revision.get();
            self.step(Event::ToggleTables(revision), &mut change);
        }
        if self.source_window.get().is_some() && tab == Tab::Rendered {
            // Paged source has no formatted view.
            return change;
        }
        match (self.tab_mode(), tab) {
            (Tab::Outline, Tab::Rendered) => {
                self.step(Event::ToggleOutline, &mut change);
                if self.tab_mode() == Tab::Source {
                    self.step(Event::ToggleSource, &mut change);
                }
            }
            (Tab::Outline, Tab::Source)
            | (Tab::Rendered, Tab::Source)
            | (Tab::Source, Tab::Rendered) => self.step(Event::ToggleSource, &mut change),
            (Tab::Rendered, Tab::Outline) | (Tab::Source, Tab::Outline) => {
                self.step(Event::ToggleOutline, &mut change);
            }
            _ => {}
        }
        change
    }

    pub(super) fn complete_due(&mut self) {
        if let Some((index, deadline)) = self.fixture_pending_page {
            if Instant::now() >= deadline {
                self.fixture_pending_page = None;
                if index == 2 && !self.fixture_failed_page {
                    self.fixture_failed_page = true;
                    self.set_source_window(self.source_window.get(), false);
                    self.status
                        .set_label("Source chunk unavailable. Try again.");
                    self.status.set_tooltip(
                        "Synthetic read failure; the last source chunk is still displayed.",
                    );
                } else {
                    self.set_fixture_source_page(index);
                }
            }
        }

        #[cfg(feature = "plant-link-check")]
        if let Backend::ReadOnly(demo) = &mut self.backend {
            let update = demo.poll();
            let tables = demo.take_tables();
            let image = demo.take_image();
            if let Some(image) = image {
                self.complete_image(image);
            }
            if let Some(tables) = tables.filter(|_| matches!(self.tables, TablesPane::Loading)) {
                self.tables = match tables {
                    Ok(view) => TablesPane::Ready(view),
                    Err(error) => TablesPane::Failed(error),
                };
                self.render_tables();
            }
            if let (Some(ticket), Some(update)) = (self.active_read, update) {
                if self.state.loaded(ticket) || self.state.is_current(ticket) {
                    if std::mem::take(&mut self.refreshing) {
                        if update.preserve_view {
                            self.status.set_label(&update.status);
                            self.status
                                .set_tooltip(update.status_tooltip.as_deref().unwrap_or(""));
                            if self.refresh_allowed {
                                self.source.activate();
                            }
                            return;
                        }
                        self.stale = false;
                    }
                    self.apply_read_only_update(update);
                }
            }
            return;
        }
        if let Some((ticket, deadline)) = self.pending {
            if Instant::now() >= deadline {
                self.pending = None;
                if self.state.loaded(ticket) {
                    let focus_document = self.close.has_focus();
                    self.render();
                    if focus_document {
                        let _ = self.surface.display.take_focus();
                    }
                }
            }
        }
    }

    pub(super) fn handle(&mut self, event: Event) -> FocusChange {
        // Layout-only events and the reveal/origin bookkeeping come first: they
        // must work in every state (tables, image, stale) and never touch the
        // open document.
        match &event {
            Event::Collapse => {
                self.collapsed = true;
                self.auto_revealed = false;
                self.layout_dirty = true;
                return FocusChange::Console;
            }
            Event::Expand => {
                self.collapsed = false;
                self.auto_revealed = false;
                self.layout_dirty = true;
                // Only the panel's presence changes. A full `render()` would
                // rebuild the document view (and, for a real plant, fall into
                // the synthetic fixture path), so it is not called here.
                if self.is_open() {
                    self.panel.show();
                    self.refresh_doc_header();
                } else {
                    self.render_empty_state();
                }
                return FocusChange::Keep;
            }
            Event::CopyPath => {
                if let Some(path) = self.doc_header.state.borrow().path.clone() {
                    crate::terminal_paste::copy(&path);
                }
                return FocusChange::Keep;
            }
            Event::OpenExternal => {
                if let Err(message) = self.open_externally() {
                    self.status.set_label(&message);
                }
                return FocusChange::Keep;
            }
            Event::Open(_) => {
                self.origin = binding::Origin::Terminal;
                self.reveal();
            }
            #[cfg(feature = "plant-link-check")]
            Event::OpenProjectFile(..) => {
                self.origin = binding::Origin::Terminal;
                self.reveal();
            }
            #[cfg(feature = "plant-link-check")]
            Event::OpenCatalogRecord(..) | Event::OpenSourceRecord(..) => {
                self.origin = binding::Origin::Sidebar;
                self.reveal();
            }
            _ => {}
        }
        let closing = matches!(event, Event::Close);
        #[cfg(feature = "plant-link-check")]
        if closing {
            // Closing a document on purpose: it is not offered again when the
            // selection returns to its project.
            if let Some(shown) = self.state.document_context() {
                self.project_documents.forget(shown.project);
            }
        }
        let result = self.handle_document(event);
        if closing && !self.is_open() {
            self.hide_revealed();
        }
        self.refresh_doc_header();
        result
    }

    fn handle_document(&mut self, event: Event) -> FocusChange {
        if let Event::SelectTab(tab) = &event {
            return self.select_tab(*tab);
        }
        #[cfg(feature = "plant-link-check")]
        if self.tables_visible.get() {
            match &event {
                Event::Open(_)
                | Event::FindReferences
                | Event::OpenCatalogRecord(..)
                | Event::OpenProjectFile(..)
                | Event::OpenSourceRecord(..) => self.restore_table_document(),
                Event::ToggleTables(_)
                | Event::MoveTable(..)
                | Event::OpenTableSource(_)
                | Event::Close
                | Event::FocusReader
                | Event::TextSection(_) => {}
                _ => return FocusChange::Keep,
            }
        }
        #[cfg(feature = "plant-link-check")]
        if self.image.panel.visible() {
            match &event {
                Event::CloseImage(revision) if *revision == self.image_revision.get() => {
                    self.close_image();
                    return FocusChange::Reader;
                }
                Event::ReloadImage(revision)
                    if *revision == self.image_revision.get() && self.image.reload.active_r() =>
                {
                    self.reload_image();
                    return FocusChange::Reader;
                }
                Event::Close
                | Event::Open(_)
                | Event::FindReferences
                | Event::OpenCatalogRecord(..)
                | Event::OpenProjectFile(..)
                | Event::OpenSourceRecord(..) => self.close_image(),
                _ => return FocusChange::Keep,
            }
        }
        #[cfg(feature = "plant-link-check")]
        if self.stale {
            match &event {
                Event::ToggleSource => {
                    self.refresh_snapshot();
                    return FocusChange::Keep;
                }
                Event::Close | Event::TextSection(_) | Event::FocusReader => {}
                Event::Find(..) => {}
                Event::FindReferences
                | Event::Open(_)
                | Event::OpenCatalogRecord(..)
                | Event::OpenProjectFile(..)
                | Event::OpenSourceRecord(..)
                    if self.refresh_allowed =>
                {
                    self.stale = false;
                    self.reread_with_records = false;
                    self.refreshing = false;
                }
                _ => return FocusChange::Keep,
            }
        }
        if matches!(event, Event::Open(_) | Event::FindReferences) {
            self.doc_summary = (None, None);
            #[cfg(feature = "plant-link-check")]
            self.remember_document();
            self.set_find_available(false);
            self.clear_outline();
            self.set_source_window(None, false);
            self.outline_button.hide();
            #[cfg(feature = "plant-link-check")]
            {
                self.tables_button.hide();
                self.fixture_history_back = false;
                self.show_document_history(false, false, false);
            }
        }
        #[cfg(feature = "plant-link-check")]
        if matches!(
            event,
            Event::OpenCatalogRecord(..) | Event::OpenSourceRecord(..) | Event::OpenProjectFile(..)
        ) {
            self.doc_summary = (None, None);
            self.remember_document();
            self.tables_button.hide();
            self.set_find_available(false);
            self.clear_outline();
            self.set_source_window(None, false);
            self.outline_button.hide();
            self.show_document_history(false, false, false);
        }
        match event {
            Event::FindReferences => {}
            // Handled before the document-state gates in `handle`.
            Event::Collapse
            | Event::Expand
            | Event::CopyPath
            | Event::OpenExternal
            | Event::RefreshProject
            | Event::BrowseRecords => {}
            // Resolved at the top of `handle_document`.
            Event::SelectTab(_) => {}
            #[cfg(feature = "plant-link-check")]
            Event::ToggleTables(revision) => return self.toggle_tables(revision),
            #[cfg(feature = "plant-link-check")]
            Event::OpenTableSource(revision) => {
                if revision == self.tables_revision.get() {
                    return self.open_table_source();
                }
            }
            #[cfg(feature = "plant-link-check")]
            Event::MoveTable(movement, revision) => {
                if revision == self.tables_revision.get() {
                    if let TablesPane::Ready(view) = &mut self.tables {
                        view.step(movement);
                        self.render_tables();
                    }
                }
            }
            Event::Find(action, revision) => return self.handle_find(action, revision),
            #[cfg(feature = "plant-link-check")]
            Event::DocumentHistory(movement, revision) => {
                if revision != self.document_history_revision.get() {
                    return FocusChange::Keep;
                }
                if self.document_history_fixture() {
                    self.fixture_history_back =
                        matches!(movement, crate::link_demo::DocumentMovement::Back);
                    self.render();
                    let _ = self.surface.display.take_focus();
                    return FocusChange::Reader;
                }
                let position = self.surface.display.insert_position();
                if let Backend::ReadOnly(demo) = &mut self.backend {
                    if demo.move_document_history(movement, position) {
                        self.set_find_available(false);
                        self.clear_outline();
                        self.search_offset = None;
                        self.bump_text_revision();
                        self.clear_link_choice(false);
                        self.show_document_history(false, false, true);
                        self.status.set_label("Opening document history…");
                        self.status.set_tooltip("");
                        let _ = self.surface.display.take_focus();
                        return FocusChange::Reader;
                    }
                }
            }
            #[cfg(feature = "plant-link-check")]
            Event::CloseImage(_) | Event::ReloadImage(_) => {}
            #[cfg(feature = "plant-link-check")]
            Event::NextLocalLink => self.advance_link_choice(),
            #[cfg(feature = "plant-link-check")]
            Event::OpenSelectedLink(revision) => {
                if self.link_choice_revision.get() == revision {
                    if let Some((_, hit)) = self.chosen_link.as_ref() {
                        return self.activate_link(hit.clone());
                    }
                }
            }
            #[cfg(feature = "plant-link-check")]
            Event::LocalLink {
                pressed,
                released,
                revision,
            } => {
                if revision == self.text_revision.get() {
                    if let Some(view) = &self.outline {
                        let pressed = view.row_at(pressed);
                        if let Some(row) = pressed.filter(|row| Some(*row) == view.row_at(released))
                        {
                            return self.open_outline_row(row);
                        }
                        return FocusChange::Keep;
                    }
                }
                return self.follow_link(pressed, released, revision);
            }
            #[cfg(feature = "plant-link-check")]
            Event::OpenCatalogRecord(path, version, origin) => {
                if let Some(ticket) = self.state.open() {
                    self.clear_picker();
                    self.search_offset = None;
                    if let Backend::ReadOnly(demo) = &mut self.backend {
                        self.active_read = Some(ticket);
                        self.shown.set(Some(ticket));
                        let filename = path
                            .file_name()
                            .unwrap_or(path.as_os_str())
                            .to_string_lossy()
                            .replace(char::is_control, " ");
                        demo.begin_catalog_record(
                            ticket.context.project.reader_index(),
                            path,
                            version,
                            origin,
                        );
                        self.set_heading(filename);
                        self.status.set_label("Loading read-only source…");
                        self.status.set_tooltip("");
                        self.source.deactivate();
                        self.source.set_label("Source");
                        self.set_text("");
                        self.panel.show();
                        let _ = self.surface.display.take_focus();
                        return FocusChange::Reader;
                    }
                }
            }
            #[cfg(feature = "plant-link-check")]
            #[cfg(feature = "plant-link-check")]
            Event::OpenProjectFile(path, line) => {
                if let Some(ticket) = self.state.open() {
                    self.clear_picker();
                    self.search_offset = None;
                    self.token = String::new();
                    if let Backend::ReadOnly(demo) = &mut self.backend {
                        self.active_read = Some(ticket);
                        self.shown.set(Some(ticket));
                        let filename = path
                            .file_name()
                            .unwrap_or(path.as_os_str())
                            .to_string_lossy()
                            .replace(char::is_control, " ");
                        demo.begin_project_file(
                            ticket.context.project.reader_index(),
                            path,
                            line,
                        );
                        self.set_heading(filename);
                        self.status.set_label("Opening project file…");
                        self.status.set_tooltip("");
                        self.source.deactivate();
                        self.source.set_label("Source");
                        self.set_text("");
                        self.panel.show();
                        let _ = self.surface.display.take_focus();
                        return FocusChange::Reader;
                    }
                }
            }
            #[cfg(feature = "plant-link-check")]
            Event::OpenSourceRecord(hit, query) => {
                if let Some(ticket) = self.state.open() {
                    self.clear_picker();
                    if let Backend::ReadOnly(demo) = &mut self.backend {
                        self.active_read = Some(ticket);
                        self.search_offset = query.as_ref().map(|_| hit.offset);
                        self.shown.set(Some(ticket));
                        let filename = hit
                            .path
                            .file_name()
                            .unwrap_or(hit.path.as_os_str())
                            .to_string_lossy()
                            .replace(char::is_control, " ");
                        let project = ticket.context.project.reader_index();
                        let status = if let Some(query) = query {
                            demo.begin_search_match(project, hit, query);
                            "Opening search match…"
                        } else {
                            demo.begin_source_position(project, hit);
                            "Opening authored source…"
                        };
                        self.set_heading(filename);
                        self.status.set_label(status);
                        self.status.set_tooltip("");
                        self.source.deactivate();
                        self.source.set_label("Source");
                        self.set_text("");
                        self.panel.show();
                        let _ = self.surface.display.take_focus();
                        return FocusChange::Reader;
                    }
                }
            }
            Event::Open(token) => {
                if let Some(ticket) = self.state.open() {
                    self.clear_picker();
                    self.token = token;
                    self.shown.set(Some(ticket));
                    #[cfg(feature = "plant-link-check")]
                    if let Backend::ReadOnly(demo) = &mut self.backend {
                        self.search_offset = None;
                        self.active_read = Some(ticket);
                        let status =
                            demo.begin(ticket.context.project.reader_index(), self.token.clone());
                        self.set_heading(self.token.clone());
                        self.status.set_label("Searching read-only plant…");
                        self.status.set_tooltip("");
                        self.choosing.set(false);
                        self.source.deactivate();
                        self.source.set_label("Source");
                        self.set_text(&status);
                        self.panel.show();
                        let _ = self.surface.display.take_focus();
                        return FocusChange::Reader;
                    }
                    debug_assert!(fixture_reference(&self.token));
                    // A fixture delay allows a pane switch while the result is pending.
                    let delay = Duration::from_secs(2);
                    app::remove_timeout2(wake_reader);
                    self.pending = Some((ticket, Instant::now() + delay));
                    app::add_timeout2(delay.as_secs_f64(), wake_reader);
                    self.render();
                    let _ = self.close.take_focus();
                    return FocusChange::Reader;
                }
            }
            Event::ToggleOutline => {
                if self.outline.is_some() {
                    return self.close_outline();
                }
                if let Page::Ready { ticket, .. } = self.state.page {
                    #[cfg(feature = "plant-link-check")]
                    if let Backend::ReadOnly(demo) = &self.backend {
                        if let Some(outline) = demo.authored_outline() {
                            return self.show_outline(outline.entries.clone(), outline.incomplete);
                        }
                    }
                    if matches!(self.backend, Backend::Synthetic) && self.token == SPEC_REFERENCE {
                        let entries = self.fixture_outline(ticket);
                        if !entries.is_empty() {
                            return self.show_outline(entries, false);
                        }
                    }
                }
            }
            Event::OutlineMove(amount) => {
                if let Some(view) = &mut self.outline {
                    view.move_by(amount);
                    self.render_outline();
                    return FocusChange::Reader;
                }
            }
            Event::OutlineFilter(query) => {
                let query = outline::bounded_filter(&query);
                if let Some(view) = &mut self.outline {
                    view.filter(query);
                    if self.outline_filter.value() != query {
                        self.outline_filter.set_value(query);
                    }
                    self.render_outline();
                }
            }
            Event::OutlineScope => {
                if let Some(view) = &mut self.outline {
                    view.scope = view.scope.next();
                    view.filter(&self.outline_filter.value());
                    self.render_outline();
                }
            }
            Event::OutlineOpen(row) => {
                if let Some(view) = &self.outline {
                    if view.range().contains(&row) {
                        return self.open_outline_row(row);
                    }
                }
            }
            Event::SourceMove(movement, window) => return self.move_source(movement, window),
            Event::SourceGo(value, window) => {
                if self.source_window.get() == Some(window) && !self.source_waiting {
                    if let Some(byte) = value
                        .trim()
                        .parse::<u64>()
                        .ok()
                        .and_then(|byte| byte.checked_sub(1))
                        .filter(|byte| *byte < window.total)
                    {
                        return self.move_source(SourceMove::Byte(byte), window);
                    }
                    self.status
                        .set_label("Enter a byte number within this document.");
                }
            }
            Event::ToggleSource => {
                if let Some(view) = &self.outline {
                    return self.open_outline_row(view.selected);
                }

                #[cfg(feature = "plant-link-check")]
                if let Backend::ReadOnly(demo) = &mut self.backend {
                    if let Some(update) = demo.toggle_source() {
                        self.apply_read_only_update(update);
                    }
                    return FocusChange::Reader;
                }
                if let Page::Ready { source, .. } = &mut self.state.page {
                    *source = !*source;
                    self.render();
                }
                return FocusChange::Reader;
            }
            Event::FocusReader if self.is_open() => return FocusChange::Reader,
            Event::FocusReader => {}
            Event::Choose(delta) if self.picker.is_some() => {
                if let Some(picker) = &mut self.picker {
                    picker.move_by(delta);
                    self.render_picker();
                }
            }
            #[cfg(feature = "plant-link-check")]
            Event::Choose(delta) if self.choosing.get() => {
                if let Backend::ReadOnly(demo) = &mut self.backend {
                    if let Some(label) = demo.step(delta) {
                        self.set_text(&label);
                    }
                }
            }
            #[cfg(feature = "plant-link-check")]
            Event::OpenChoice if self.choosing.get() => {
                if let Backend::ReadOnly(demo) = &mut self.backend {
                    if let Some(label) = demo.open() {
                        self.choosing.set(false);
                        self.status.set_label("Loading selected source…");
                        self.set_text(&label);
                    }
                }
            }
            Event::Choose(_) | Event::OpenChoice => {}
            Event::TextSection(delta) => {
                if let Some(view) = &mut self.outline {
                    let page = view.page().saturating_add_signed(delta);
                    view.selected = (page * view.page_size).min(view.len().saturating_sub(1));
                    self.render_outline();
                    let _ = self.surface.display.take_focus();
                    return FocusChange::Reader;
                }
                if let Some(sections) = &self.sections {
                    if let Ok(index) = i32::try_from(sections.index as isize + delta) {
                        if index >= 0 && index < sections.count {
                            self.set_section(index, true);
                        }
                    }
                }
                return FocusChange::Reader;
            }
            Event::Close => {
                if self.is_open() {
                    #[cfg(feature = "plant-link-check")]
                    self.remember_document();
                    self.state.close();
                    self.clear_read();
                    self.clear_picker();
                    self.render();
                    return FocusChange::Console;
                }
            }
        }
        FocusChange::Keep
    }

    fn clear_picker(&mut self) {
        self.picker = None;
        self.choosing.set(false);
    }

    fn render_picker(&mut self) {
        #[cfg(feature = "plant-link-check")]
        {
            self.reset_tables();
            self.tables_button.hide();
        }
        self.set_find_available(false);
        self.clear_outline();
        self.set_heading("Terminal references".into());
        let Some(picker) = &self.picker else {
            self.refresh_doc_header();
            return;
        };
        self.status.set_tooltip("");
        self.source.deactivate();
        self.outline_button.hide();
        let instructions = if picker.stale {
            "Reference is no longer visible. Reopen Terminal references to refresh."
        } else if picker.choices.tokens.is_empty() {
            "No visible ADR or specification identifiers."
        } else if picker.choices.incomplete {
            "First 32 references · Up/Down to choose · Enter to open"
        } else {
            "Up/Down to choose · Enter to open"
        };
        self.status.set_label(instructions);
        let mut lines = String::new();
        for (index, token) in picker.choices.tokens.iter().enumerate() {
            use std::fmt::Write as _;
            let prefix = if picker.index == index { "› " } else { "  " };
            let _ = writeln!(lines, "{prefix}{token}");
        }
        let selected = picker.index as i32;
        self.set_text(&lines);
        let position = self.surface.display.skip_lines(0, selected, true);
        self.surface.display.set_insert_position(position);
        self.surface.display.show_insert_position();
        self.panel.show();
        // The picker page is open for the header too: it gets its Back to console.
        self.refresh_doc_header();
    }

    fn clear_read(&mut self) {
        self.doc_summary = (None, None);
        #[cfg(feature = "plant-link-check")]
        self.close_image();
        #[cfg(feature = "plant-link-check")]
        {
            self.reset_tables();
            self.tables_button.hide();
        }
        self.clear_outline();
        self.set_find_available(false);
        self.fixture_page = None;
        self.fixture_pending_page = None;
        self.fixture_failed_page = false;
        self.set_source_window(None, false);
        self.outline_button.hide();
        #[cfg(feature = "plant-link-check")]
        if let Backend::ReadOnly(demo) = &mut self.backend {
            self.active_read = None;
            self.search_offset = None;
            self.stale = false;
            self.reread_with_records = false;
            self.refreshing = false;
            self.choosing.set(false);
            demo.clear();
        }
    }

    #[cfg(feature = "plant-link-check")]
    /// Replace the link layer's terse failure text with an actionable state for
    /// a clicked reference: what was sought, in which plant, why it failed and
    /// what to do. Only references clicked in a terminal get this; a record
    /// chosen in the sidebar keeps its own wording.
    fn actionable(&self, ticket: Ticket, update: &mut crate::link_demo::ReaderUpdate) {
        if self.origin != binding::Origin::Terminal || self.token.is_empty() {
            return;
        }
        let headline = update.status.lines().next().unwrap_or_default();
        let Some(failure) = binding::classify(headline, &update.text) else {
            return;
        };
        let detail = match failure {
            binding::Failure::Unreadable => update
                .text
                .rsplit_once(": ")
                .map_or(update.text.as_str(), |(_, reason)| reason)
                .to_owned(),
            // Keep the link layer's own explanation and candidate list, minus
            // its experiment banner and project line (the plant is named above).
            _ => update
                .text
                .lines()
                .filter(|line| {
                    !line.starts_with("READ-ONLY LINK EXPERIMENT") && !line.starts_with("Project: ")
                })
                .collect::<Vec<_>>()
                .join("\n")
                .trim()
                .to_owned(),
        };
        let plant = self.backend.project_label(ticket.context.project);
        update.text = binding::failure_text(failure, &self.token, plant, &detail);
    }

    #[cfg(feature = "plant-link-check")]
    fn apply_read_only_update(&mut self, mut update: crate::link_demo::ReaderUpdate) {
        let Backend::ReadOnly(demo) = &self.backend else {
            return;
        };
        let Some(ticket) = self.active_read else {
            return;
        };
        self.reference_missing = self.origin == binding::Origin::Terminal
            && !self.token.is_empty()
            && matches!(
                binding::classify(update.status.lines().next().unwrap_or_default(), &update.text),
                Some(binding::Failure::Missing { .. })
            );
        self.actionable(ticket, &mut update);
        if binding::is_failure_headline(update.status.lines().next().unwrap_or_default())
            && update.text.starts_with("READ-ONLY LINK EXPERIMENT")
        {
            update.text = binding::without_banner(&update.text);
        }
        self.choosing.set(demo.can_choose());
        if demo.authored_outline().is_some() {
            self.outline_button.show();
        } else {
            self.outline_button.hide();
        }
        let source_window = demo.source_window();
        let evidence = demo.is_evidence();
        let headline = binding::plain_headline(update.status.lines().next().unwrap_or_default());
        let heading = if evidence {
            demo.current_path()
                .and_then(|path| path.parent())
                .and_then(|path| path.file_name())
                .map(|unit| {
                    format!(
                        "Evidence · {}",
                        unit.to_string_lossy().replace(char::is_control, " ")
                    )
                })
        } else {
            demo.shown_path()
                .and_then(|path| path.file_name())
                .map(|name| name.to_string_lossy().replace(char::is_control, " "))
        };
        let location = if let Some(path) = demo.shown_path() {
            format!(
                "{} · {headline} · {}",
                demo.name(ticket.context.project.reader_index()),
                path.display()
            )
        } else {
            format!(
                "{} · {headline}",
                demo.name(ticket.context.project.reader_index())
            )
        };
        let tooltip = if let Some(detail) = &update.status_tooltip {
            if update.preserve_view || source_window.is_some() {
                format!("{location}\n{detail}")
            } else {
                location.clone()
            }
        } else {
            location.clone()
        };
        let has_links = demo.formatted_link_count() > 0;
        let tables_available = demo.tables_available() && !self.stale && self.outline.is_none();
        let find_available = demo.current_path().is_some() && self.outline.is_none();
        let (back, forward) = demo.document_history_available();
        let document_path = demo
            .shown_path()
            .map(|path| path.display().to_string().replace(char::is_control, " "));
        let doc_summary = demo
            .document_summary()
            .map(|(title, status)| (title.map(str::to_owned), status.map(str::to_owned)))
            .unwrap_or_default();
        self.document_path = document_path;
        if let Some(heading) = heading {
            self.set_heading(heading);
        }
        self.showing_source = update.source_mode || source_window.is_some();
        self.doc_summary = doc_summary;
        self.set_source_window(source_window, false);
        if tables_available {
            self.tables_button.show();
        } else {
            self.tables_button.hide();
        }
        self.set_find_available(find_available);
        self.show_document_history(back, forward, false);
        if evidence {
            self.source
                .set_tooltip("Toggle between recorded fields and raw JSONL for this page.");
        } else if source_window.is_some() {
            self.source.set_tooltip(
                "This document uses paged Source. Formatted view and outline are unavailable.",
            );
        } else {
            self.source.set_tooltip("");
        }
        // The plant and the path are in the header now; the row keeps what the
        // header does not say (the snapshot state, a search match), and the
        // tooltip keeps the full location.
        let compact = match self.search_offset {
            Some(offset) if update.source_available || source_window.is_some() => {
                format!("{headline} · Match at byte {offset}")
            }
            _ => headline.to_owned(),
        };
        self.status.set_tooltip(&tooltip);
        self.status.set_label(&compact);
        if update.source_available {
            self.source.activate();
        } else {
            self.source.deactivate();
        }
        self.source.set_label(if update.source_mode && evidence {
            "Records"
        } else if update.source_mode && source_window.is_none() {
            "Formatted"
        } else {
            "Source"
        });
        crate::show_reader_update(&mut self.surface, &update);
        self.clear_link_choice(has_links);
        if !update.preserve_view {
            self.bump_text_revision();
            self.revise_tables();
            let section = update.focus_byte.map_or(0, |position| {
                ax::TextSections::section_at(&self.surface, position)
            });
            self.set_section(section, false);
            self.find_text_changed();
        }
        self.present_whole_source_find();
        self.refresh_doc_header();
    }

    #[cfg(feature = "plant-link-check")]
    fn present_whole_source_find(&mut self) {
        use crate::link_demo::WholeSourceFind;
        if !self.find.whole_source() {
            return;
        }
        let Backend::ReadOnly(demo) = &self.backend else {
            return;
        };
        match demo.whole_source_find() {
            WholeSourceFind::Idle | WholeSourceFind::Searching => {}
            WholeSourceFind::Failed(error) => {
                self.find
                    .source_match(&mut self.surface, "Search unavailable", error, None);
            }
            WholeSourceFind::Matches {
                selected: None,
                incomplete,
                ..
            } => {
                let status = if incomplete {
                    "No match · limited"
                } else {
                    "No matches · source"
                };
                let detail = if incomplete {
                    "No matches within the source scan limit"
                } else {
                    "No matches in the source file"
                };
                self.find
                    .source_match(&mut self.surface, status, detail, None);
            }
            WholeSourceFind::Matches {
                selected: Some((index, offset)),
                width,
                count,
                incomplete,
            } => {
                let partial = if incomplete { "+" } else { "" };
                let status = format!("{}/{count}{partial} · source", index + 1);
                let limit = if incomplete { " · Scan limited" } else { "" };
                let detail = format!("Match at source byte {}{limit}", offset + 1);
                let range = demo
                    .source_window()
                    .filter(|window| window.start == offset)
                    .map(|_| 0..width as i32);
                self.find
                    .source_match(&mut self.surface, &status, &detail, range);
            }
        }
    }

    #[cfg(feature = "plant-link-check")]
    fn document_history_fixture(&self) -> bool {
        matches!(&self.backend, Backend::Synthetic)
            && self.token == REFERENCE
            && matches!(self.state.page, Page::Ready { .. })
            && std::env::var("CYPRESS_DYNAMIC_READER_HISTORY_FIXTURE").as_deref() == Ok("1")
    }

    /// What the panel shows with no document open: its empty state when the
    /// inspector is expanded, nothing when it is collapsed.
    fn render_empty_state(&mut self) {
        self.shown.set(None);
        self.document_path = None;
        self.reference_missing = false;
        if self.panel_visible() {
            self.set_heading("No document open".into());
            // The header carries the hint and its icon.
            self.status.set_label("");
            self.status.set_tooltip("");
            self.source.deactivate();
            self.outline_button.hide();
            self.set_text("");
            self.panel.show();
        } else {
            self.set_text("");
            self.panel.hide();
        }
        self.refresh_doc_header();
    }

    fn render(&mut self) {
        #[cfg(feature = "plant-link-check")]
        if matches!(&self.backend, Backend::Synthetic)
            && self.token == SPEC_REFERENCE
            && std::env::var("CYPRESS_DYNAMIC_SOURCE_PAGING_FIXTURE").as_deref() != Ok("1")
            && matches!(self.state.page, Page::Ready { .. })
            && self.outline.is_none()
        {
            self.tables_button.show();
        } else {
            self.tables_button.hide();
        }
        self.set_find_available(
            matches!(self.state.page, Page::Ready { .. }) && self.outline.is_none(),
        );
        #[cfg(feature = "plant-link-check")]
        if self.document_history_fixture() {
            let back = self.fixture_history_back;
            let (name, body) = if back {
                (
                    "Console project identity",
                    "Source of the link to Terminal focus ownership.",
                )
            } else {
                (
                    "Terminal focus ownership",
                    "Destination of the local Markdown link.",
                )
            };
            self.set_heading(name.into());
            self.status.set_label("Document history · Fixture");
            self.source.deactivate();
            self.outline_button.hide();
            self.set_text(body);
            self.show_document_history(!back, back, false);
            self.panel.show();
            return;
        }
        #[cfg(feature = "plant-link-check")]
        self.show_document_history(false, false, false);
        let (ticket, source) = match self.state.page {
            Page::Closed => {
                self.render_empty_state();
                return;
            }
            Page::Picking => {
                self.render_picker();
                return;
            }
            Page::Loading(ticket) => (ticket, None),
            Page::Ready { ticket, source } => (ticket, Some(source)),
        };
        if source.is_some() && self.token == USAGE_FIXTURE {
            self.set_heading("changelog.md · fixture".into());
            self.status.set_label("Authored source · Fixture");
            self.source.deactivate();
            self.source.set_label("Source");
            self.set_text(USAGE_FIXTURE_RAW);
            self.panel.show();
            return;
        }
        if source.is_some() && self.token == EVIDENCE_FIXTURE {
            self.set_heading("Recorded evidence · fixture".into());
            self.status.set_label("Synthetic record · Malformed line");
            let raw = source == Some(true);
            self.source.activate();
            self.source
                .set_label(if raw { "Records" } else { "Source" });
            self.set_text(if raw {
                EVIDENCE_FIXTURE_RAW
            } else {
                "Recorded values. Freshness and acceptance are not evaluated.\n\nCommand: check --fixture\nResult: fail\nBy: tester\nAt: 2026-01-02T03:04:05+00:00\nInputs: [\"check.fixture\"]\nEnvironment: fixture environment\nFresh for (recorded seconds): 900\nExternal: false\nID: fixture-001\n\nMalformed record. See Source."
            });
            self.panel.show();
            return;
        }
        if source.is_some()
            && self.token == SPEC_REFERENCE
            && std::env::var("CYPRESS_DYNAMIC_SOURCE_PAGING_FIXTURE").as_deref() == Ok("1")
        {
            self.set_heading("Synthetic large source".into());
            self.set_fixture_source_page(0);
            self.panel.show();
            return;
        }
        let (title, path) = match self.token.as_str() {
            SPEC_REFERENCE => (
                "Terminal reference selection",
                "docs/graph/specs/spec-0007.md",
            ),
            CONTRACT_REFERENCE => (
                "Authored contract candidate",
                "docs/graph/specs/spec-0007.md",
            ),
            NODE_REFERENCE => (
                "Authored node-file candidate",
                "docs/graph/nodes/subsystem.fixture.md",
            ),
            PLAN_REFERENCE => (
                "Authored plan file",
                "docs/graph/plans/grill/increment-02-fixture.md",
            ),
            SESSION_REFERENCE => (
                "Authored session handoff",
                "docs/graph/plans/sessions/2026-01-02-fixture.md",
            ),
            _ => (
                "Console project identity",
                "docs/graph/decisions/adr-034.md",
            ),
        };
        self.document_path = Some(path.to_owned());
        self.set_heading(format!("{} · {title}", self.token));
        if source.is_some() && self.token == SPEC_REFERENCE {
            self.outline_button.show();
        } else {
            self.outline_button.hide();
        }
        self.source.set_label(if source == Some(true) {
            "Formatted"
        } else {
            "Source"
        });
        if let Some(source) = source {
            self.status
                .set_label(&format!("{} · {path}", ticket.context.project.label()));
            self.source.activate();
            self.set_text(&document(
                ticket.context.project,
                &self.token,
                title,
                source,
            ));
        } else {
            self.status.set_label(&format!(
                "{} · Loading synthetic record…",
                ticket.context.project.label()
            ));
            self.source.deactivate();
            self.set_text("");
        }
        self.panel.show();
        self.refresh_doc_header();
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        if self.pending.is_some() {
            app::remove_timeout2(wake_reader);
        }
    }
}

/// Whether the event FLTK is dispatching right now is the Escape key (as a key
/// press or as a shortcut). A mouse click never is.
fn escape_is_being_dispatched() -> bool {
    matches!(
        app::event(),
        NativeEvent::KeyDown | NativeEvent::Shortcut | NativeEvent::KeyUp
    ) && app::event_key() == Key::Escape
}

fn wake_reader() {
    app::awake();
}

/// FLTK's text margin on each side of the text area.
const TEXT_MARGIN: i32 = 3;
/// A comfortable reading line: about this many characters of the body face.
const READING_COLUMNS: i32 = 80;

/// The pixel width of the reading measure in the body face.
fn reading_measure_px() -> i32 {
    fltk::draw::set_font(theme::fonts::chrome_font(), crate::READER_BODY_SIZE);
    (fltk::draw::measure("n", false).0 * READING_COLUMNS).max(480)
}

/// Whether the text area is wide enough that lines would run past the reading
/// measure (with some slack so a slightly wider area does not wrap early).
fn caps_measure(available: i32, measure: i32) -> bool {
    available > measure + 48
}

pub(super) fn fit_heading(heading: &str, width: i32, measure: impl Fn(&str) -> i32) -> String {
    if measure(heading) <= width {
        return heading.to_owned();
    }
    let ellipsis = "…";
    let remaining = width - measure(ellipsis);
    if remaining < 0 {
        return String::new();
    }
    let end = heading
        .char_indices()
        .map(|(index, ch)| index + ch.len_utf8())
        .take_while(|&end| measure(&heading[..end]) <= remaining)
        .last()
        .unwrap_or(0);
    format!("{}{ellipsis}", &heading[..end])
}

fn document(project: ProjectId, token: &str, title: &str, source: bool) -> String {
    use std::fmt::Write as _;
    let mut document = if source {
        format!("# {token}: {title}\n\n")
    } else {
        String::new()
    };
    if token == SESSION_REFERENCE {
        let prefix = if source { "## " } else { "" };
        let _ = write!(document, "{prefix}Paused state\n\nThe recorded handoff notes identify the synthetic rollout checkpoint.\n");
        return document;
    }
    if token == PLAN_REFERENCE {
        document
            .push_str("The recorded rollout plan describes the synthetic fixture increment.\n\n");
    }
    let decision = if token == SPEC_REFERENCE {
        "Selecting a visible specification identifier opens its reader record."
    } else {
        match project {
            ProjectId::Alpha => {
                "Alpha records keep the project selected when the console was created."
            }
            ProjectId::Beta => {
                "Beta records stay bound to the Beta console when other panes gain focus."
            }
            ProjectId::Registered(_) => unreachable!("Fixture reader requires a synthetic project"),
        }
    };
    for (heading, text) in CHAPTERS.into_iter().zip([
        "Several consoles can remain active while the reader shows one project.",
        decision,
        "Entering the reader releases terminal input focus. The displayed project and path identify the current record.",
        "Switch console while a record is loading. The previous console's result must not replace this reader.",
    ]) {
        let prefix = if source { "## " } else { "" };
        let _ = writeln!(document, "{prefix}{heading}\n\n{text}\n");
    }
    if token == SPEC_REFERENCE {
        let _ = writeln!(
            document,
            "| Increment | Authored status | Evidence |\n| --- | --- | --- |\n| 2 | Proposed | Review note |\n| 3 | Waiting | Test evidence |\n"
        );
        for label in [
            "Contract: PROJECT_IDENTITY",
            "Contract: SOURCE_OPEN",
            "Failure: REFERENCE_STALE",
            "Verification mapping",
            "Development notes",
            "Increment index",
            "Review notes",
            "Unresolved questions",
        ] {
            let prefix = if source { "### " } else { "" };
            let _ = writeln!(document, "{prefix}{label}\n\nSynthetic authored section.\n");
        }
    }
    for line in 1..=140 {
        let _ = writeln!(document, "Synthetic record appendix, line {line:02}.");
    }
    document.push_str("\nEnd of synthetic record.");
    document
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pane_layout::{Axis, Layout};

    /// The text of every span the production recogniser marks on a screen of
    /// `lines`, as a program such as Claude Code draws them.
    fn marked(lines: &[&str], alternate_screen: bool) -> Vec<String> {
        marked_in(110, lines, alternate_screen)
    }

    fn marked_in(columns: usize, lines: &[&str], alternate_screen: bool) -> Vec<String> {
        use alacritty_terminal::{
            event::VoidListener,
            grid::Dimensions,
            index::{Column, Line, Point},
            term::{Config, Term},
            vte::ansi::Processor,
        };
        struct Size(usize, usize);
        impl Dimensions for Size {
            fn total_lines(&self) -> usize {
                self.1
            }
            fn screen_lines(&self) -> usize {
                self.1
            }
            fn columns(&self) -> usize {
                self.0
            }
        }
        let mut term = Term::new(Config::default(), &Size(columns, lines.len() + 3), VoidListener);
        let mut parser: Processor = Processor::new();
        let mut text = String::new();
        if alternate_screen {
            text.push_str("\x1b[?1049h\x1b[?1000h\x1b[?1006h\x1b[2J");
        }
        for (row, line) in lines.iter().enumerate() {
            text.push_str(&format!("\x1b[{};1H{line}", row + 1));
        }
        parser.advance(&mut term, text.as_bytes());
        crate::hit_test::reference_spans(&term, plant_reference)
            .iter()
            .map(|span| {
                (span.start..span.end)
                    .map(|column| term.grid()[Point::new(Line(span.line), Column(column))].c)
                    .collect()
            })
            .collect()
    }

    #[test]
    fn claude_code_output_shapes_mark_their_references_and_nothing_else() {
        let lines = [
            "\x1b[32m\u{23fa}\x1b[0m Read(docs/graph/specs/SPEC-0007-prompt-token-estimate-accuracy.md)",
            "  \u{23bf}  Read 120 lines",
            "  \u{23bf}  docs/graph/decisions/adr-0001-target-architecture.md",
            "\u{23fa} I read **ADR-0001** and `\x1b[48;5;238mSPEC-0034\x1b[0m` (see ADR-0002).",
            "  - SPEC-0040 covers growth, so",
            "    ADR-0001 wraps here",
            "  1. see ADR-0001 and SPEC-0007 in prose",
            "\u{2502} SPEC-0007 \u{2502} active \u{2502}",
            "\u{256d}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{256e}",
            "\u{2502} > try the thing \u{2502}",
            "\u{2570}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{256f}",
            "  ? for shortcuts            Opus 4.1 \u{b7} 12% context",
        ];
        let expected = [
            // A full owner-record path is one reference (see the test below).
            "docs/graph/specs/SPEC-0007-prompt-token-estimate-accuracy.md",
            "docs/graph/decisions/adr-0001-target-architecture.md",
            "ADR-0001",
            "SPEC-0034",
            "ADR-0002",
            "SPEC-0040",
            "ADR-0001",
            "ADR-0001",
            "SPEC-0007",
            "SPEC-0007",
        ];
        for alternate in [false, true] {
            assert_eq!(marked(&lines, alternate), expected, "alternate={alternate}");
        }
    }

    #[test]
    fn owner_record_paths_are_one_reference_and_every_near_miss_is_not() {
        for accepted in [
            "docs/graph/specs/SPEC-0007-prompt-token-estimate-accuracy.md",
            "docs/graph/specs/spec-0012-account-settings.md",
            "docs/graph/decisions/adr-0001-target-architecture.md",
            "docs/graph/decisions/ADR-0002-q4-native-mtp-training.md",
            // The bare file name stays a reference of its own.
            "SPEC-0007-prompt-token-estimate-accuracy.md",
            "adr-0001-target-architecture.md",
        ] {
            assert!(plant_reference(accepted), "{accepted}");
        }
        for rejected in [
            "README.md",
            "src/main.rs",
            "docs/graph/README.md",
            "docs/graph/specs/README.md",
            "docs/graph/specs/",
            "docs/graph/specs",
            "docs/graph/specs/SPEC-0007.md",
            "docs/graph/specs/../x.md",
            "docs/graph/specs/../SPEC-0007-x.md",
            "docs/graph/specs/archive/SPEC-0007-x.md",
            "docs/graph/specs/adr-0001-x.md",
            "docs/graph/decisions/SPEC-0007-x.md",
            "docs/graph/decisions/archive/adr-0001-x.md",
            "docs/graph/nodes/SPEC-0007-x.md",
            "docs/other/specs/SPEC-0007-x.md",
            "./docs/graph/specs/SPEC-0007-x.md",
            "/docs/graph/specs/SPEC-0007-x.md",
            "/etc/docs/graph/specs/SPEC-0007-x.md",
            "C:/docs/graph/specs/SPEC-0007-x.md",
            "C:\\docs\\graph\\specs\\SPEC-0007-x.md",
            "\\\\host\\share\\docs/graph/specs/SPEC-0007-x.md",
            "docs/graph/specs/SPEC-0007-x.md.bak",
            "docs/graph/specs/SPEC-0007-x.txt",
            "docs/graph/specs/.SPEC-0007-x.md",
            "docs/graph/specs/SPEC-0007-%2e%2e.md",
            "docs/graph//specs/SPEC-0007-x.md",
            "Docs/graph/specs/SPEC-0007-x.md",
            "docs/graph/Specs/SPEC-0007-x.md",
        ] {
            assert!(!plant_reference(rejected), "{rejected}");
        }
    }

    #[test]
    fn owner_record_paths_are_marked_whole_in_every_terminal_decoration() {
        let path = "docs/graph/specs/spec-0012-account-settings.md";
        let lines = [
            format!("\u{23fa} Read({path})"),
            format!("see {path}, then"),
            format!("`{path}`"),
            format!("**{path}**"),
            format!("\u{2502} {path} \u{2502} active \u{2502}"),
            format!("{path}:123"),
            format!("{path}:12:3"),
            format!("({path}:7)"),
            format!("{path}: failed"),
        ];
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        for alternate in [false, true] {
            assert_eq!(
                marked(&lines, alternate),
                vec![path; lines.len()],
                "alternate={alternate}"
            );
        }
        // Near misses next to a path mark only what they did before.
        assert_eq!(
            marked(&["docs/graph/specs/../x.md", "docs/graph/specs/", "src/main.rs:12"], false),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_path_that_wraps_across_rows_is_marked_only_when_the_grid_proves_it_whole() {
        // A soft wrap in the middle of a path joins the rows: the whole path is
        // marked, as one span on each row it covers.
        let path = "docs/graph/specs/spec-0012-account-settings.md";
        let wrapped = format!("read {path}");
        assert_eq!(marked_in(30, &[wrapped.as_str()], false).concat(), path);
        // The same path on a row of its own is marked.
        assert_eq!(marked_in(70, &[wrapped.as_str()], false), vec![path]);
    }

    #[test]
    fn the_reading_measure_caps_only_a_wide_panel() {
        assert!(!caps_measure(445, 640));
        assert!(!caps_measure(680, 640));
        assert!(caps_measure(1700, 640));
        assert!(caps_measure(3000, 640));
    }

    #[test]
    fn long_titles_fit_without_splitting_utf8() {
        let measure = |value: &str| value.chars().count() as i32;
        assert_eq!(fit_heading("SPEC-0007 · αβ", 12, measure), "SPEC-0007 ·…");
        assert_eq!(fit_heading("ADR", 4, measure), "ADR");
        assert_eq!(fit_heading("ADR", 0, measure), "");
    }

    #[test]
    fn terminal_picker_preserves_the_observed_token() {
        let mut picker = ReferencePicker {
            choices: VisibleReferences {
                tokens: vec!["ADR-034".into(), "spec-0007".into()],
                incomplete: false,
            },
            index: 0,
            stale: false,
        };
        picker.move_by(-1);
        assert_eq!(picker.index, 0);
        picker.move_by(2);
        assert_eq!(picker.choices.tokens[picker.index], "spec-0007");
        assert!(plant_reference("spec-0007"));
        assert!(!plant_reference("ADR-../../record"));
        assert!(!plant_reference("source.md"));
    }

    #[test]
    fn results_belong_to_the_original_console_and_request() {
        let mut layout = Layout::default();
        let alpha = Context {
            console: layout.open_first().unwrap(),
            project: ProjectId::Alpha,
            selection_epoch: 0,
        };
        let second_alpha = Context {
            console: layout.split(alpha.console, Axis::Vertical).unwrap().0,
            project: ProjectId::Alpha,
            selection_epoch: 1,
        };
        let mut state = State::default();
        assert!(state.open().is_none());
        assert!(state.select(Some(alpha)));
        let old = state.open().unwrap();
        // The loading document survives the focus change; opening again
        // replaces it, so the old ticket can no longer complete.
        assert!(!state.select(Some(second_alpha)));
        let current = state.open().unwrap();
        assert!(!state.loaded(old));
        assert!(state.loaded(current));
        state.close();
        assert!(!state.loaded(current));
        assert!(matches!(state.page, Page::Closed));

        // A document being loaded is bound to its own ticket: a later change of
        // the focused console does not close or invalidate it.
        let pending = state.open().unwrap();
        assert!(!state.select(Some(Context {
            selection_epoch: second_alpha.selection_epoch + 2,
            ..second_alpha
        })));
        assert!(state.loaded(pending));
        assert_eq!(state.document_context(), Some(second_alpha));
    }

    #[test]
    fn an_open_document_keeps_its_source_context_through_focus_changes() {
        let mut layout = Layout::default();
        let first = Context {
            console: layout.open_first().unwrap(),
            project: ProjectId::Alpha,
            selection_epoch: 1,
        };
        let second = Context {
            console: layout.split(first.console, Axis::Vertical).unwrap().0,
            project: ProjectId::Beta,
            selection_epoch: 2,
        };
        let mut state = State::default();
        state.select(Some(first));
        let document = state.open().unwrap();
        assert!(state.loaded(document));

        // Focus moves to the other console (and another plant): the document
        // stays, bound to the first console; the live selection moves on.
        assert!(!state.select(Some(second)));
        assert!(state.is_current(document));
        assert_eq!(state.document_context(), Some(first));
        assert_eq!(state.context, Some(second));

        // Losing the selection entirely (every console closed) also keeps it.
        assert!(!state.select(None));
        assert!(state.is_current(document));
        assert_eq!(state.document_context(), Some(first));

        // A newly opened reference replaces the document and binds to the
        // console that was focused when it was opened.
        state.select(Some(second));
        let replacement = state.open().unwrap();
        assert!(state.loaded(replacement));
        assert!(!state.is_current(document));
        assert_eq!(state.document_context(), Some(second));
    }

    #[test]
    fn the_reference_chooser_does_not_outlive_the_console_it_listed() {
        let mut layout = Layout::default();
        let first = Context {
            console: layout.open_first().unwrap(),
            project: ProjectId::Alpha,
            selection_epoch: 1,
        };
        let second = Context {
            console: layout.split(first.console, Axis::Vertical).unwrap().0,
            project: ProjectId::Alpha,
            selection_epoch: 2,
        };
        let mut state = State::default();
        state.select(Some(first));
        state.page = Page::Picking;
        assert!(state.select(Some(second)));
        assert!(matches!(state.page, Page::Closed));
    }

    /// Needs a display. FLTK is not safe to initialise from several display
    /// tests in one process, so the real work runs in a child copy of this test
    /// executable (the same pattern as the top bar's focus test).
    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn the_inspector_binds_its_document_to_the_source_console() {
        const CHILD: &str = "CYPRESS_READER_BINDING_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args([
                    "--ignored",
                    "--exact",
                    "dynamic_panes::reader::tests::the_inspector_binds_its_document_to_the_source_console",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env(CHILD, "1")
                .output()
                .expect("run the binding child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "binding child failed:\n{log}");
            assert!(log.contains("reader-binding-ok"), "child did not finish:\n{log}");
            return;
        }
        let _app = app::App::default();
        let mut window = fltk::window::Window::new(0, 0, 900, 700, "reader binding");
        let mut reader = Reader::new(Backend::Synthetic, false, 320, || {}, |_, _| {});
        window.end();
        window.show();
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let second = layout.split(first, Axis::Vertical).unwrap().0;
        let on_first = Context { console: first, project: ProjectId::Alpha, selection_epoch: 1 };
        let on_second = Context { console: second, project: ProjectId::Beta, selection_epoch: 2 };
        let source = |reader: &Reader| reader.doc_header.state.borrow().source.clone();

        reader.sync_sources(&[(first, 1), (second, 2)]);
        reader.select(Some(on_first));
        // As in the reference, the inspector starts hidden.
        assert!(!reader.panel_visible() && !reader.is_open());

        // A click on a reference in the first console reveals it and binds the
        // document to that console.
        reader.handle(Event::Open("ADR-034".into()));
        assert!(reader.is_open() && reader.panel_visible());
        assert!(source(&reader).ends_with("/ Console 01"), "{}", source(&reader));

        // Switching plants clears the document without hiding the panel.
        // Synthetic documents lack the versioned visits of ReadOnly.
        #[cfg(feature = "plant-link-check")]
        {
            reader.select(Some(on_second));
            assert!(!reader.is_open() && reader.panel_visible());
            reader.select(Some(on_first));
            assert!(!reader.is_open() && reader.panel_visible());
            reader.handle(Event::Open("ADR-034".into()));
        }
        // Focusing another console on the same plant keeps the source binding.
        let on_second = Context { project: on_first.project, ..on_second };
        reader.select(Some(on_second));
        assert!(reader.is_open() && reader.panel_visible());
        assert!(source(&reader).ends_with("/ Console 01"), "{}", source(&reader));
        assert_eq!(reader.open_ticket().map(|t| t.context), Some(on_first));

        // Closing the source console keeps the document and says so.
        reader.sync_sources(&[(second, 2)]);
        assert!(reader.is_open());
        assert!(source(&reader).ends_with("/ Console closed"), "{}", source(&reader));
        assert_eq!(reader.open_ticket().map(|t| t.context), Some(on_first));

        // Collapsing hides the panel, not the document; expanding brings it back.
        reader.handle(Event::Collapse);
        assert!(!reader.panel_visible() && reader.is_open());
        reader.handle(Event::Expand);
        assert!(reader.panel_visible() && reader.is_open());
        // The user's own collapse and expand are saved...
        assert!(reader.take_layout_to_save().is_some());

        assert!(!reader.hides_on_terminal_click());
        assert!(!reader.hide_for_terminal_click(false, false));
        reader.set_hide_on_terminal_click(true);
        assert!(reader.take_layout_to_save().is_some());
        // With the preference on, a click only hides a docked inspector: the
        // document stays open and bound, and nothing is saved as the user's
        // choice. The toggle brings it back unchanged.
        assert!(reader.hide_for_terminal_click(false, false));
        assert!(!reader.panel_visible() && reader.is_open());
        assert_eq!(reader.open_ticket().map(|t| t.context), Some(on_first));
        assert!(reader.take_layout_to_save().is_none());
        reader.handle(Event::Expand);
        assert!(reader.panel_visible());
        assert_eq!(reader.open_ticket().map(|t| t.context), Some(on_first));
        assert!(source(&reader).ends_with("/ Console closed"), "{}", source(&reader));
        let _ = reader.take_layout_to_save();

        // Not while it covers the terminals, not while its handle is dragged,
        // and not with the preference off.
        assert!(!reader.hide_for_terminal_click(true, false));
        assert!(!reader.hide_for_terminal_click(false, true));
        reader.set_hide_on_terminal_click(false);
        assert!(!reader.hide_for_terminal_click(false, false));
        assert!(reader.panel_visible());
        // Turning the preference off is itself saved.
        assert_eq!(reader.take_layout_to_save(), Some((false, binding::DEFAULT_WIDTH, false)));
        reader.set_hide_on_terminal_click(true);
        let _ = reader.take_layout_to_save();

        // A newly clicked reference replaces the document and binds to the
        // console that was focused when it was clicked.
        reader.handle(Event::Open("SPEC-0007".into()));
        assert_eq!(reader.open_ticket().map(|t| t.context), Some(on_second));
        assert!(source(&reader).ends_with("/ Console 02"), "{}", source(&reader));

        // Closing the document (the chip's close) keeps an inspector the user
        // expanded and shows its empty state.
        reader.handle(Event::Close);
        assert!(!reader.is_open() && reader.panel_visible());
        assert!(reader.doc_header.state.borrow().chip.is_none());

        // A workspace switch: a document from a console the shown workspace
        // does not hold is closed, not presented as live; one from a console
        // that is shown stays.
        reader.handle(Event::Open("SPEC-0007".into()));
        assert!(reader.is_open());
        reader.leave_foreign_document(|console| console == second);
        assert!(reader.is_open());
        reader.leave_foreign_document(|console| console == first);
        assert!(!reader.is_open());
        window.hide();
        eprintln!("reader-binding-ok");
    }

    /// The Terminal references picker, opened with no document, shows Back to
    /// console and Escape (the same button) cancels it. Needs a display, so the
    /// work runs in a child executable.
    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn the_reference_picker_keeps_its_back_to_console() {
        const CHILD: &str = "CYPRESS_READER_PICKER_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args([
                    "--ignored",
                    "--exact",
                    "dynamic_panes::reader::tests::the_reference_picker_keeps_its_back_to_console",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env(CHILD, "1")
                .output()
                .expect("run the picker child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "picker child failed:\n{log}");
            assert!(log.contains("reader-picker-ok"), "child did not finish:\n{log}");
            return;
        }
        let _app = app::App::default();
        let mut window = fltk::window::Window::new(0, 0, 900, 900, "reader picker");
        let mut reader = Reader::new(Backend::Synthetic, false, 320, || {}, |_, _| {});
        window.end();
        window.show();
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let context = Context { console: first, project: ProjectId::Alpha, selection_epoch: 1 };
        reader.sync_sources(&[(first, 1)]);
        reader.select(Some(context));
        let back_row = |reader: &Reader| reader.close.parent().map_or(0, |row| row.h());

        // The reported order: a document was open and closed (so the header has
        // been refreshed with no document), then the picker opens.
        reader.handle(Event::Open("ADR-034".into()));
        reader.handle(Event::Close);
        assert!(!reader.is_open());
        assert!(!reader.back_row_shown && back_row(&reader) <= ABSENT);

        let change = reader.pick(VisibleReferences {
            tokens: vec!["ADR-034".into(), "SPEC-0007".into()],
            incomplete: false,
        });
        assert!(matches!(change, FocusChange::Reader));
        assert!(matches!(reader.state.page, Page::Picking));
        // Back to console is on screen: visible, labelled, with a real row.
        assert!(reader.back_row_shown && reader.close.visible());
        assert_eq!(reader.close.label(), "Back to console");
        assert_eq!(reader.close.label_type(), fltk::enums::LabelType::Normal);
        assert!(back_row(&reader) >= 24, "row is {} high", back_row(&reader));
        // No document: no strip, no chip, no footer note.
        assert!(!reader.tabs.widget.visible() && reader.doc_header.state.borrow().chip.is_none());

        // Moving the choice re-renders the picker and keeps the control.
        reader.handle(Event::Choose(1));
        assert!(reader.back_row_shown && reader.close.visible());

        // The button's own event (Escape arrives as the same `Close`) cancels the
        // picker and the row goes away again.
        reader.handle(Event::Close);
        assert!(reader.picker.is_none() && !matches!(reader.state.page, Page::Picking));
        assert!(!reader.back_row_shown && back_row(&reader) <= ABSENT);
        assert_eq!(reader.close.label_type(), fltk::enums::LabelType::None);
        window.hide();
        eprintln!("reader-picker-ok");
    }

    /// The Rendered / Source / Outline strip is a view of the reader's state: a
    /// click maps onto the reader's own toggles, and the strip follows whatever
    /// the reader shows. Needs a display, so the work runs in a child executable.
    #[test]
    #[ignore = "requires a display: run under xvfb-run"]
    fn the_view_tabs_follow_and_drive_the_reader() {
        const CHILD: &str = "CYPRESS_READER_TABS_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args([
                    "--ignored",
                    "--exact",
                    "dynamic_panes::reader::tests::the_view_tabs_follow_and_drive_the_reader",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env(CHILD, "1")
                .output()
                .expect("run the tabs child");
            let log = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "tabs child failed:\n{log}");
            assert!(log.contains("reader-tabs-ok"), "child did not finish:\n{log}");
            return;
        }
        use tabs::Tab;
        let _app = app::App::default();
        let mut window = fltk::window::Window::new(0, 0, 900, 900, "reader tabs");
        let mut reader = Reader::new(Backend::Synthetic, false, 320, || {}, |_, _| {});
        window.end();
        window.show();
        let mut layout = Layout::default();
        let first = layout.open_first().unwrap();
        let context = Context { console: first, project: ProjectId::Alpha, selection_epoch: 1 };
        reader.sync_sources(&[(first, 1)]);
        reader.select(Some(context));
        let strip = |reader: &Reader| reader.tabs.state.borrow().clone();

        // No document: no strip. A synthetic fixture document finishes after its
        // fixture delay; make the delay already past.
        assert_eq!(reader.tabs.widget.h(), reader.tabs.widget.h().min(tabs::HEIGHT));
        reader.handle(Event::Open(SPEC_REFERENCE.into()));
        let ticket = reader.open_ticket().expect("ticket");
        reader.pending = Some((ticket, Instant::now()));
        reader.complete_due();
        reader.handle(Event::FocusReader);
        assert!(matches!(reader.state.page, Page::Ready { .. }));
        assert_eq!(strip(&reader).mode, Tab::Rendered);
        assert!(strip(&reader).rendered_enabled && strip(&reader).source_enabled);
        assert!(reader.tabs.widget.visible());

        // Rendered -> Source -> Rendered through the strip's own event.
        reader.handle(Event::SelectTab(Tab::Source));
        assert_eq!(reader.tab_mode(), Tab::Source);
        assert_eq!(strip(&reader).mode, Tab::Source);
        // Selecting the tab already showing changes nothing.
        reader.handle(Event::SelectTab(Tab::Source));
        assert_eq!(reader.tab_mode(), Tab::Source);
        reader.handle(Event::SelectTab(Tab::Rendered));
        assert_eq!(reader.tab_mode(), Tab::Rendered);
        assert_eq!(strip(&reader).mode, Tab::Rendered);

        // Outline: the fixture has one, so the tab opens it; Rendered closes it.
        reader.handle(Event::SelectTab(Tab::Outline));
        assert_eq!(reader.tab_mode(), Tab::Outline);
        assert!(strip(&reader).outline_enabled);
        assert_eq!(strip(&reader).mode, Tab::Outline);
        reader.handle(Event::SelectTab(Tab::Rendered));
        assert!(reader.outline.is_none());
        assert_eq!(reader.tab_mode(), Tab::Rendered);
        // From the outline, Source opens the source (the outline row's source).
        reader.handle(Event::SelectTab(Tab::Outline));
        reader.handle(Event::SelectTab(Tab::Source));
        assert!(reader.outline.is_none());
        assert_eq!(reader.tab_mode(), Tab::Source);

        // Closing the document removes the strip and the footer note, and the
        // header keeps no title.
        reader.handle(Event::Close);
        assert!(!reader.is_open());
        assert!(!reader.tabs.widget.visible() && !reader.doc_note.visible());
        assert!(reader.doc_header.state.borrow().title.is_none());
        window.hide();
        eprintln!("reader-tabs-ok");
    }

    #[test]
    fn two_plants_with_the_same_identifier_resolve_each_to_its_own_document() {
        use super::super::SyntheticProjects;
        use crate::{link_demo::LinkDemo, plant::Plant};
        use std::{fs, path::Path, thread};

        let fixtures = SyntheticProjects::create_in(&std::env::temp_dir()).unwrap();
        let record = Path::new("docs/graph/decisions/adr-034.md");
        let make_plant = |project, title: &str, with_record: bool| {
            let root = fixtures.path(project).unwrap();
            fs::create_dir_all(root.join(record.parent().unwrap())).unwrap();
            fs::create_dir(root.join(".cypress")).unwrap();
            fs::write(root.join(".cypress/seed.json"), r#"{"seed":"cypress"}"#).unwrap();
            if with_record {
                fs::write(root.join(record), format!("# ADR-034\n\n{title}\n")).unwrap();
            }
            Plant::open(root).unwrap()
        };
        let wait = |demo: &mut LinkDemo| {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                if let Some(update) = demo.poll() {
                    return update;
                }
                assert!(Instant::now() < deadline, "reader worker timed out");
                thread::sleep(Duration::from_millis(5));
            }
        };
        // Alpha and Beta both carry ADR-034 with different titles; a third
        // lookup on a plant that lacks it must not borrow another plant's file.
        let mut demo = LinkDemo::new([
            make_plant(ProjectId::Alpha, "Cursor ownership", true),
            make_plant(ProjectId::Beta, "Account state ownership", true),
        ]);
        demo.begin(ProjectId::Alpha.reader_index(), REFERENCE.into());
        let alpha = wait(&mut demo);
        assert!(alpha.text.contains("Cursor ownership"));
        assert!(!alpha.text.contains("Account state ownership"));
        demo.clear();
        demo.begin(ProjectId::Beta.reader_index(), REFERENCE.into());
        let beta = wait(&mut demo);
        assert!(beta.text.contains("Account state ownership"));
        assert!(!beta.text.contains("Cursor ownership"));

        fs::remove_file(fixtures.path(ProjectId::Beta).unwrap().join(record)).unwrap();
        demo.clear();
        demo.begin(ProjectId::Beta.reader_index(), REFERENCE.into());
        let missing = wait(&mut demo);
        assert!(
            !missing.text.contains("Cursor ownership"),
            "a missing reference must not open another plant's document: {}",
            missing.text
        );
        assert_eq!(demo.current_path(), None);

        for project in [ProjectId::Alpha, ProjectId::Beta] {
            let root = fixtures.path(project).unwrap();
            fs::remove_dir_all(root.join(".cypress")).unwrap();
            fs::remove_dir_all(root.join("docs")).unwrap();
        }
    }

    #[cfg(feature = "plant-link-check")]
    #[test]
    fn read_only_reader_replaces_a_pending_plant_without_crossing_projects() {
        use super::super::SyntheticProjects;
        use crate::{link_demo::LinkDemo, plant::Plant};
        use std::{fs, path::Path, thread};

        let fixtures = SyntheticProjects::create_in(&std::env::temp_dir()).unwrap();
        let record = Path::new("docs/graph/decisions/adr-034.md");
        let make_plant = |project, marker| {
            let root = fixtures.path(project).unwrap();
            fs::create_dir_all(root.join(record.parent().unwrap())).unwrap();
            fs::create_dir(root.join(".cypress")).unwrap();
            fs::write(root.join(".cypress/seed.json"), r#"{"seed":"cypress"}"#).unwrap();
            fs::write(root.join(record), format!("# ADR-034\n\n{marker}\n")).unwrap();
            Plant::open(root).unwrap()
        };
        let mut demo = LinkDemo::new([
            make_plant(ProjectId::Alpha, "unique Alpha record"),
            make_plant(ProjectId::Beta, "unique Beta record"),
        ]);
        let mut layout = Layout::default();
        let alpha = Context {
            console: layout.open_first().unwrap(),
            project: ProjectId::Alpha,
            selection_epoch: 2,
        };
        let beta = Context {
            console: layout.split(alpha.console, Axis::Vertical).unwrap().0,
            project: ProjectId::Beta,
            selection_epoch: 1,
        };
        let mut state = State::default();
        state.select(Some(beta));
        let stale = state.open().unwrap();
        demo.begin(beta.project.reader_index(), REFERENCE.into());
        state.select(Some(alpha));
        demo.clear();
        let current = state.open().unwrap();
        demo.begin(alpha.project.reader_index(), REFERENCE.into());

        let deadline = Instant::now() + Duration::from_secs(3);
        let update = loop {
            if let Some(update) = demo.poll() {
                break update;
            }
            assert!(Instant::now() < deadline, "reader worker timed out");
            thread::sleep(Duration::from_millis(5));
        };
        assert!(!state.loaded(stale));
        assert!(state.loaded(current));
        assert_eq!(demo.current_path(), Some(record));
        assert!(update.text.contains("unique Alpha record"));
        assert!(!update.text.contains("unique Beta record"));
        assert!(demo.toggle_source().unwrap().text.starts_with("# ADR-034"));

        // The temporary shell root owner intentionally retains nonempty data.
        // These files belong only to this synthetic test fixture.
        for project in [ProjectId::Alpha, ProjectId::Beta] {
            let root = fixtures.path(project).unwrap();
            fs::remove_dir_all(root.join(".cypress")).unwrap();
            fs::remove_dir_all(root.join("docs")).unwrap();
        }
    }
}

/// Width of a reader footer button: the footers sit at the right and no longer
/// stretch with the panel.
const FOOTER_BUTTON: i32 = 120;
const FOOTER_ICON_BUTTON: i32 = 40;

/// A reader footer button in the outlined look, with its hover repaint.
/// The thin separators of the table look: one border-token line under every
/// visible line the renderer styled as a table row (`Q` header, `R` body).
fn draw_table_rules(display: &fltk::text::TextDisplay) {
    let (Some(text), Some(styles)) = (display.buffer(), display.style_buffer()) else {
        return;
    };
    let length = text.length();
    if length == 0 || styles.length() != length {
        return;
    }
    fltk::draw::set_font(theme::fonts::chrome_font(), crate::READER_LINE_PITCH_SIZE);
    let pitch = fltk::draw::height();
    let top = display.xy_to_position(
        display.x() + 4,
        display.y() + 1,
        fltk::text::PositionType::Cursor,
    );
    let mut position = text.line_start(top.clamp(0, length));
    fltk::draw::push_clip(display.x(), display.y(), display.w(), display.h());
    fltk::draw::set_draw_color(theme::color(theme::tokens::tokens().border));
    // A page holds a few dozen lines; the cap guards a pathological buffer.
    for _ in 0..512 {
        if position >= length {
            break;
        }
        let (_, y) = display.position_to_xy(position);
        if y > display.y() + display.h() {
            break;
        }
        if matches!(styles.byte_at(position), b'Q' | b'R') {
            let left = display.x() + 3;
            fltk::draw::draw_line(left, y + pitch - 1, display.x() + display.w() - 3, y + pitch - 1);
        }
        position = text.line_end(position) + 1;
    }
    fltk::draw::pop_clip();
}

/// A footer button drawn as one chevron or icon. Its label stays the accessible
/// name and the tooltip says the same words.
fn footer_icon_button(button: &mut Button, icon: Icon) {
    theme::outlined::style(button, theme::outlined::Face::Icon(icon));
    button.handle(|button, event| {
        theme::outlined::hover(button, event);
        false
    });
    let label = button.label();
    button.set_tooltip(&label);
}

fn set_footer_label(button: &mut Button, label: &str) {
    button.set_label(label);
    button.set_tooltip(label);
}

fn footer_button(button: &mut Button) {
    theme::outlined::style(button, theme::outlined::Face::Label);
    button.handle(|button, event| {
        theme::outlined::hover(button, event);
        false
    });
}
