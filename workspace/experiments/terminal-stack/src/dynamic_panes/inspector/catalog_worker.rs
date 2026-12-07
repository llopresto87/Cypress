//! Single active read-only catalog or search with one latest pending context.

use super::{
    catalog::CatalogView, record_metadata, CatalogDetail, Context, ProjectId, SearchScope, Section,
};
use crate::plant::{Collection, DocumentCursor, DocumentPage, GitHead, Plant};
use std::{
    io,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
        Arc,
    },
    thread,
};

type Loaded = (CatalogView, Option<GitHead>);

pub(super) enum Completion {
    List(Loaded),
    Documents(Option<DocumentPage>),
    SourceOutline(CatalogView),
    Metadata(Vec<record_metadata::Record>, Vec<String>),
    /// The recorded HEAD alone: the sidebar and status bar show the branch
    /// without the collection browser being open.
    Head(Option<GitHead>),
}
type Outcome = (u64, io::Result<Completion>, Option<DocumentCursor>);

fn read_overview(plant: &Plant, cancel: &AtomicBool) -> io::Result<Loaded> {
    let mut records = Vec::new();
    let mut incomplete = false;
    for collection in [Collection::Index, Collection::Changelog] {
        match plant.list_versioned_cancellable(collection, cancel) {
            Ok(catalog) => {
                records.extend(catalog.records.into_iter().map(Into::into));
                incomplete |= catalog.incomplete;
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => return Err(error),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => incomplete = true,
        }
    }
    if cancel.load(Ordering::Acquire) {
        return Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "Overview cancelled",
        ));
    }
    let head = plant.read_git_head().ok();
    let view = if records.is_empty() && !incomplete {
        CatalogView::Unavailable
    } else {
        CatalogView::ready(records, incomplete)
    };
    Ok((view, head))
}

#[derive(Clone, PartialEq, Eq)]
pub(super) enum SourceOutline {
    DocumentStructure(Collection),
    DecisionReferences,
    DecisionRecord,
    SessionHandoff,
    PlanHandoff,
    PlanChecks,
    PlanDecisions,
    PlanDesign,
    PlanIssues,
    VerificationGates,
    VerificationRecords,
    SpecificationContracts,
    ContractMappings(String, u64),
    SpecificationCriteria,
    SpecificationRelated,
    SpecificationValues,
    RecordedBatchRows,
    CycleReadiness,
    EvidenceRecords,
}

impl SourceOutline {
    pub(super) fn for_section(section: Section, detail: CatalogDetail) -> Option<Self> {
        Some(match section {
            Section::Api => Self::DocumentStructure(Collection::Api),
            Section::Architecture => Self::DocumentStructure(Collection::Architecture),
            Section::Data => Self::DocumentStructure(Collection::Data),
            Section::Evaluations => Self::DocumentStructure(Collection::Evaluations),
            Section::Decisions if detail == CatalogDetail::DecisionRecord => Self::DecisionRecord,
            Section::Decisions => Self::DecisionReferences,
            Section::Sessions => Self::SessionHandoff,
            Section::DefaultPlan if detail == CatalogDetail::PlanChecks => Self::PlanChecks,
            Section::DefaultPlan if detail == CatalogDetail::PlanDecisions => Self::PlanDecisions,
            Section::DefaultPlan if detail == CatalogDetail::PlanDesign => Self::PlanDesign,
            Section::DefaultPlan if detail == CatalogDetail::PlanIssues => Self::PlanIssues,
            Section::DefaultPlan => Self::PlanHandoff,
            Section::Verification if detail == CatalogDetail::VerificationRecords => {
                Self::VerificationRecords
            }
            Section::Verification => Self::VerificationGates,
            Section::Specifications if detail == CatalogDetail::SpecRelated => {
                Self::SpecificationRelated
            }
            Section::Specifications if detail == CatalogDetail::SpecCriteria => {
                Self::SpecificationCriteria
            }
            Section::Specifications if detail == CatalogDetail::SpecValues => {
                Self::SpecificationValues
            }
            Section::Specifications => Self::SpecificationContracts,
            Section::RecordedBatchRows => Self::RecordedBatchRows,
            Section::CycleReadiness => Self::CycleReadiness,
            Section::RecordedEvidence => Self::EvidenceRecords,
            _ => return None,
        })
    }

    fn load(
        self,
        plant: &Plant,
        record: &record_metadata::Record,
        cancel: &AtomicBool,
    ) -> io::Result<CatalogView> {
        match self {
            Self::DocumentStructure(collection) => {
                super::document_structure::load(plant, collection, record, cancel)
            }
            Self::DecisionReferences => super::decision_refs::load(
                plant,
                record,
                super::decision_refs::Outline::References,
                cancel,
            ),
            Self::DecisionRecord => super::decision_refs::load(
                plant,
                record,
                super::decision_refs::Outline::Record,
                cancel,
            ),
            Self::SessionHandoff => super::session_handoff::load(plant, record, cancel),
            Self::PlanHandoff => super::plan_handoff::load(
                plant,
                record,
                super::plan_handoff::Outline::Handoff,
                cancel,
            ),
            Self::PlanChecks => super::plan_handoff::load(
                plant,
                record,
                super::plan_handoff::Outline::Checks,
                cancel,
            ),
            Self::PlanDesign => super::plan_handoff::load(
                plant,
                record,
                super::plan_handoff::Outline::Design,
                cancel,
            ),
            Self::PlanDecisions => super::plan_decisions::load(plant, record, cancel),
            Self::PlanIssues => super::plan_issues::load(plant, record, cancel),
            Self::VerificationGates => super::verification_gates::load(plant, record, cancel),
            Self::VerificationRecords => super::verification_records::load(plant, record, cancel),
            Self::ContractMappings(slug, offset) => {
                super::contract_mappings::load(plant, record, &slug, offset, cancel)
            }
            Self::SpecificationContracts => super::spec_contracts::load(plant, record, cancel),
            Self::SpecificationCriteria => super::spec_criteria::load(plant, record, cancel),
            Self::SpecificationRelated => super::spec_related::load(plant, record, cancel),
            Self::SpecificationValues => super::spec_values::load(plant, record, cancel),
            Self::RecordedBatchRows => super::recorded_batch::load(plant, record, cancel),
            Self::CycleReadiness => super::cycle_readiness::load(plant, record, cancel),
            Self::EvidenceRecords => super::evidence_records::load(plant, record, cancel),
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(super) enum Request {
    Collection(Context, Section),
    Documents(Context, u64),
    SourceOutline(Context, SourceOutline, record_metadata::Record),
    Search(Context, String, SearchScope),
    Metadata(Context, Section, Vec<record_metadata::Record>),
    Head(Context),
}

pub(super) struct Loader {
    plants: std::collections::BTreeMap<usize, Plant>,
    context: Option<Request>,
    revision: u64,
    running: Option<Arc<AtomicBool>>,
    pending: Option<Request>,
    document_cursor: Option<DocumentCursor>,
    send: SyncSender<Outcome>,
    receive: Receiver<Outcome>,
}

impl Loader {
    pub(super) fn new(plants: impl IntoIterator<Item = Plant>) -> Self {
        let (send, receive) = mpsc::sync_channel(1);
        Self {
            plants: plants.into_iter().enumerate().collect(),
            context: None,
            revision: 0,
            running: None,
            pending: None,
            document_cursor: None,
            send,
            receive,
        }
    }

    pub(super) fn register_plant(&mut self, project: ProjectId, plant: Plant) {
        self.plants.insert(project.index(), plant);
    }

    pub(super) fn remove_plant(&mut self, project: ProjectId) {
        self.plants.remove(&project.index());
    }

    pub(super) fn plant(&self, context: Context) -> Option<&Plant> {
        self.plants.get(&context.project.index())
    }

    pub(super) fn select(&mut self, context: Option<Request>) -> bool {
        if self.context == context {
            return false;
        }
        if !matches!(
            (&self.context, &context),
            (Some(Request::Documents(previous, _)), Some(Request::Documents(next, _))) if previous == next
        ) {
            self.document_cursor = None;
        }
        self.context = context.clone();
        self.revision = self.revision.wrapping_add(1);
        if let Some(cancel) = &self.running {
            cancel.store(true, Ordering::Release);
        }
        self.pending = context;
        if self.running.is_none() {
            self.start_pending();
        }
        true
    }

    fn start_pending(&mut self) {
        let Some(request) = self.pending.take() else {
            return;
        };
        let context = match &request {
            Request::Collection(context, _)
            | Request::Documents(context, _)
            | Request::SourceOutline(context, _, _)
            | Request::Search(context, _, _)
            | Request::Metadata(context, _, _)
            | Request::Head(context) => *context,
        };
        let Some(plant) = self.plant(context).cloned() else {
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        self.running = Some(cancel.clone());
        let revision = self.revision;
        let mut document_cursor = self.document_cursor.take();
        let send = self.send.clone();
        let result = thread::Builder::new()
            .name("workspace-catalog".into())
            .spawn(move || {
                let result = match request {
                    Request::Head(_) => Ok(Completion::Head(plant.read_git_head().ok())),
                    Request::Documents(_, _) => {
                        let outcome = document_cursor
                            .take()
                            .map_or_else(|| DocumentCursor::start(plant), Ok)
                            .and_then(|mut cursor| {
                                let page = cursor.next(&cancel)?;
                                if page.more {
                                    document_cursor = Some(cursor);
                                }
                                Ok(page)
                            });
                        outcome.map(|page| Completion::Documents(Some(page)))
                    }
                    Request::Collection(_, Section::Overview) => {
                        read_overview(&plant, &cancel).map(Completion::List)
                    }
                    Request::Collection(_, Section::RecordedUsage) => {
                        super::recorded_usage::load(&plant, &cancel)
                            .map(|view| Completion::List((view, None)))
                    }
                    Request::Collection(_, Section::AuthoredPlanRows) => {
                        super::authored_plan_rows::load(&plant, &cancel)
                            .map(|view| Completion::List((view, None)))
                    }
                    Request::SourceOutline(_, outline, record) => outline
                        .load(&plant, &record, &cancel)
                        .map(Completion::SourceOutline),
                    Request::Metadata(_, section, records) => {
                        record_metadata::read_page(&plant, section, &records, &cancel)
                            .map(|labels| Completion::Metadata(records, labels))
                    }
                    Request::Collection(_, Section::KnowledgeGraph) => {
                        super::knowledge_graph::load(&plant, &cancel)
                            .map(|view| Completion::List((view, None)))
                    }
                    Request::Collection(_, section) => {
                        let collection = section.collection().expect("catalog section validated");
                        plant
                            .list_versioned_cancellable(collection, &cancel)
                            .map(|catalog| {
                                Completion::List((
                                    CatalogView::ready(
                                        catalog.records.into_iter().map(Into::into).collect(),
                                        catalog.incomplete,
                                    ),
                                    None,
                                ))
                            })
                    }
                    Request::Search(_, query, scope) => {
                        let result = if let Some(collection) = scope.collection() {
                            crate::document_search::find_collection(
                                &plant, collection, &query, &cancel,
                            )
                        } else {
                            crate::document_search::find_project(&plant, &query, &cancel)
                        };
                        result.map(|result| {
                            Completion::List((
                                CatalogView::ready(
                                    result.hits.into_iter().map(Into::into).collect(),
                                    result.incomplete,
                                ),
                                None,
                            ))
                        })
                    }
                };
                let _ = send.send((revision, result, document_cursor));
                fltk::app::awake();
            });
        if let Err(error) = result {
            let _ = self.send.try_send((revision, Err(error), None));
            fltk::app::awake();
        }
    }

    pub(super) fn poll(&mut self) -> Option<Completion> {
        let (revision, outcome, cursor) = self.receive.try_recv().ok()?;
        self.running = None;
        self.start_pending();
        if self.revision != revision || self.context.is_none() {
            return None;
        }
        self.document_cursor = cursor;
        Some(match outcome {
            Ok(view) => view,
            Err(error) => {
                if let Some(Request::Metadata(_, _, records)) = self.context.as_ref() {
                    let labels = records
                        .iter()
                        .map(|(path, _)| record_metadata::unavailable(path))
                        .collect();
                    Completion::Metadata(records.clone(), labels)
                } else if matches!(self.context, Some(Request::SourceOutline(_, _, _))) {
                    Completion::SourceOutline(CatalogView::Failed)
                } else if matches!(self.context, Some(Request::Documents(_, _))) {
                    Completion::Documents(None)
                } else if error.kind() == io::ErrorKind::NotFound {
                    Completion::List((CatalogView::Unavailable, None))
                } else {
                    Completion::List((CatalogView::Failed, None))
                }
            }
        })
    }
}

impl Drop for Loader {
    fn drop(&mut self) {
        if let Some(cancel) = &self.running {
            cancel.store(true, Ordering::Release);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dynamic_panes::{ProjectId, SyntheticProjects},
        pane_layout::{Axis, Layout},
    };
    use std::{
        fs,
        time::{Duration, Instant},
    };

    #[test]
    fn overview_reports_head_and_existing_records_independently() {
        let fixtures = SyntheticProjects::create_in(&std::env::temp_dir()).unwrap();
        let root = fixtures.path(ProjectId::Alpha).unwrap();
        fs::create_dir(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::write(root.join("docs/graph/changelog.md"), "# Authored changes").unwrap();
        fs::create_dir(root.join(".git")).unwrap();
        fs::write(root.join(".git/HEAD"), b"ref: refs/heads/fixture\n").unwrap();
        let plant = Plant::open(root).unwrap();
        let cancel = AtomicBool::new(false);
        let (view, head) = read_overview(&plant, &cancel).unwrap();
        let [row] = view.visible() else {
            panic!("expected changelog even when graph index is missing");
        };
        assert_eq!(row.path, std::path::Path::new("docs/graph/changelog.md"));
        assert!(row.version.is_some());
        assert_eq!(head, Some(GitHead::Branch("fixture".into())));
        cancel.store(true, Ordering::Release);
        assert!(read_overview(&plant, &cancel).is_err());
        for subdir in [".cypress", ".git", "docs"] {
            fs::remove_dir_all(root.join(subdir)).unwrap();
        }
    }

    #[test]
    fn document_requests_resume_one_cursor_and_drop_it_on_context_change() {
        let fixtures = SyntheticProjects::create_in(&std::env::temp_dir()).unwrap();
        let make = |project, prefix: &str| {
            let root = fixtures.path(project).unwrap();
            fs::create_dir(root.join(".cypress")).unwrap();
            fs::write(root.join(".cypress/seed.json"), r#"{"seed":"cypress"}"#).unwrap();
            fs::create_dir_all(root.join("docs/graph")).unwrap();
            for index in 0..10 {
                fs::write(
                    root.join("docs/graph").join(format!("{prefix}-{index}.md")),
                    "",
                )
                .unwrap();
            }
            Plant::open(root).unwrap()
        };
        let mut loader = Loader::new([
            make(ProjectId::Alpha, "alpha"),
            make(ProjectId::Beta, "beta"),
        ]);
        let mut layout = Layout::default();
        let alpha = Context {
            console: layout.open_first().unwrap(),
            project: ProjectId::Alpha,
            selection_epoch: 0,
        };
        let beta = Context {
            console: layout.split(alpha.console, Axis::Vertical).unwrap().0,
            project: ProjectId::Beta,
            selection_epoch: 1,
        };
        let page = |loader: &mut Loader| {
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                match loader.poll() {
                    Some(Completion::Documents(result)) => break result.unwrap(),
                    Some(_) => panic!("unexpected worker completion"),
                    None => assert!(Instant::now() < deadline),
                }
                thread::sleep(Duration::from_millis(5));
            }
        };
        loader.select(Some(Request::Documents(alpha, 0)));
        let first = page(&mut loader);
        assert!(loader.document_cursor.is_some());
        loader.select(Some(Request::Documents(alpha, 1)));
        let next = page(&mut loader);
        assert_eq!(first.records.len(), 8);
        assert_eq!(next.records.len(), 2);
        assert!(!next.more);
        assert!(next
            .records
            .iter()
            .all(|row| !first.records.iter().any(|first| first.path == row.path)));

        loader.select(Some(Request::Documents(beta, 0)));
        let beta_page = page(&mut loader);
        assert_eq!(beta_page.records.len(), 8);
        assert!(beta_page.records.iter().all(|row| {
            row.path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("beta-")
        }));
        assert!(loader.document_cursor.is_some());
        loader.select(None);
        assert!(loader.document_cursor.is_none());

        for project in [ProjectId::Alpha, ProjectId::Beta] {
            let root = fixtures.path(project).unwrap();
            fs::remove_dir_all(root.join(".cypress")).unwrap();
            fs::remove_dir_all(root.join("docs")).unwrap();
        }
    }

    #[test]
    fn decision_references_drop_an_older_console_result() {
        let fixtures = SyntheticProjects::create_in(&std::env::temp_dir()).unwrap();
        let decision = std::path::Path::new("docs/graph/decisions/adr.md");
        let make = |project, marker| {
            let root = fixtures.path(project).unwrap();
            fs::create_dir(root.join(".cypress")).unwrap();
            fs::write(root.join(".cypress/seed.json"), r#"{"seed":"cypress"}"#).unwrap();
            fs::create_dir_all(root.join(decision.parent().unwrap())).unwrap();
            fs::write(root.join(decision), format!("## Amendment — {marker}\n")).unwrap();
            let plant = Plant::open(root).unwrap();
            let record = (
                decision.to_owned(),
                plant.single_link_document_version(decision).unwrap(),
            );
            (plant, record)
        };
        let (alpha_plant, alpha_record) = make(ProjectId::Alpha, "Alpha");
        let (beta_plant, beta_record) = make(ProjectId::Beta, "Beta");
        let mut loader = Loader::new([alpha_plant, beta_plant]);
        let mut layout = Layout::default();
        let alpha = Context {
            console: layout.open_first().unwrap(),
            project: ProjectId::Alpha,
            selection_epoch: 0,
        };
        let beta = Context {
            console: layout.split(alpha.console, Axis::Vertical).unwrap().0,
            project: ProjectId::Beta,
            selection_epoch: 1,
        };

        loader.select(Some(Request::SourceOutline(
            alpha,
            SourceOutline::DecisionReferences,
            alpha_record,
        )));
        loader.select(Some(Request::SourceOutline(
            beta,
            SourceOutline::DecisionReferences,
            beta_record,
        )));
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            if let Some(result) = loader.poll() {
                let Completion::SourceOutline(view) = result else {
                    panic!("expected decision references");
                };
                assert_eq!(
                    view.visible()[1].graph_label.as_deref(),
                    Some("Amendment — Beta"),
                );
                break;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(5));
        }
        for project in [ProjectId::Alpha, ProjectId::Beta] {
            let path = fixtures.path(project).unwrap();
            fs::remove_dir_all(path.join(".cypress")).unwrap();
            fs::remove_dir_all(path.join("docs")).unwrap();
        }
    }

    #[test]
    fn a_new_project_and_collection_replace_a_queued_result() {
        let fixtures = SyntheticProjects::create_in(&std::env::temp_dir()).unwrap();
        let make = |project, directory, filename| {
            let root = fixtures.path(project).unwrap();
            fs::create_dir(root.join(".cypress")).unwrap();
            fs::write(root.join(".cypress/seed.json"), r#"{"seed":"cypress"}"#).unwrap();
            let collection = root.join("docs/graph").join(directory);
            fs::create_dir_all(&collection).unwrap();
            fs::write(collection.join(filename), "# Synthetic fixture").unwrap();
            Plant::open(root).unwrap()
        };
        let mut loader = Loader::new([
            make(ProjectId::Alpha, "decisions", "alpha.md"),
            make(ProjectId::Beta, "specs", "beta.md"),
        ]);
        let mut layout = Layout::default();
        let alpha = Context {
            console: layout.open_first().unwrap(),
            project: ProjectId::Alpha,
            selection_epoch: 0,
        };
        let beta = Context {
            console: layout.split(alpha.console, Axis::Vertical).unwrap().0,
            project: ProjectId::Beta,
            selection_epoch: 1,
        };
        loader.select(Some(Request::Collection(alpha, Section::Decisions)));
        loader.select(Some(Request::Collection(beta, Section::Specifications)));
        let deadline = Instant::now() + Duration::from_secs(3);
        let view = loop {
            if let Some(Completion::List((view, head))) = loader.poll() {
                assert!(head.is_none());
                break view;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(5));
        };
        assert_eq!(
            view.visible()
                .iter()
                .map(|row| row.path.clone())
                .collect::<Vec<_>>(),
            [std::path::PathBuf::from("docs/graph/specs/beta.md")]
        );
        loader.select(Some(Request::Collection(alpha, Section::Decisions)));
        loader.select(Some(Request::Search(
            beta,
            "Synthetic".into(),
            SearchScope::Decisions,
        )));
        loader.select(Some(Request::Search(
            beta,
            "Synthetic".into(),
            SearchScope::Specifications,
        )));
        let deadline = Instant::now() + Duration::from_secs(3);
        let view = loop {
            if let Some(Completion::List((view, head))) = loader.poll() {
                assert!(head.is_none());
                break view;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(5));
        };
        assert_eq!(
            view.visible()[0].path,
            std::path::Path::new("docs/graph/specs/beta.md")
        );
        assert_eq!(view.visible()[0].offset, Some(2));
        for project in [ProjectId::Alpha, ProjectId::Beta] {
            let path = fixtures.path(project).unwrap();
            fs::remove_dir_all(path.join(".cypress")).unwrap();
            fs::remove_dir_all(path.join("docs")).unwrap();
        }
    }
}
