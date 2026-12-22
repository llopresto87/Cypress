//! Bounded list presentation for one catalog.

use std::path::PathBuf;

/// Rows a page holds when the list's height is not known.
pub(super) const PAGE_SIZE: usize = 8;
/// The fewest rows a fitted page holds: a short window gets a short page instead
/// of a list that overflows its room.
pub(super) const MIN_PAGE_SIZE: usize = 4;
/// The most rows a page holds: the accessibility node ids reserve this many.
pub(super) const MAX_PAGE_SIZE: usize = 40;

thread_local! {
    static PAGE_NOW: std::cell::Cell<usize> = const { std::cell::Cell::new(PAGE_SIZE) };
}

/// The rows a page holds now: the inspector fits it to the list's height.
pub(super) fn page_size() -> usize {
    PAGE_NOW.with(std::cell::Cell::get)
}

/// Sets the page size (clamped); returns the size it replaced when it changed.
pub(super) fn set_page_size(rows: usize) -> Option<usize> {
    let rows = rows.clamp(MIN_PAGE_SIZE, MAX_PAGE_SIZE);
    let old = PAGE_NOW.with(|now| now.replace(rows));
    (old != rows).then_some(old)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum GraphField {
    Requires,
    Peers,
    Composes,
    SupersededBy,
    Owns,
}

impl GraphField {
    const ORDER: [Self; 5] = [
        Self::Requires,
        Self::Peers,
        Self::Composes,
        Self::SupersededBy,
        Self::Owns,
    ];

    fn caption(self) -> &'static str {
        match self {
            Self::Requires => "requires",
            Self::Peers => "peers",
            Self::Composes => "composes",
            Self::SupersededBy => "superseded_by",
            Self::Owns => "owns · fact keys",
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct PlanDependencyCell {
    pub(super) table: usize,
    pub(super) id: Option<String>,
    pub(super) unsupported_id: bool,
    pub(super) authored: String,
    pub(super) shortened: bool,
    pub(super) lookup_complete: bool,
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) path: PathBuf,
    pub(super) graph_label: Option<String>,
    pub(super) graph_field: Option<GraphField>,
    pub(super) plan_dependency: Option<PlanDependencyCell>,
    pub(super) plan_status: Option<String>,
    pub(super) record_metadata: Option<String>,
    pub(super) contract_slug: Option<String>,
    pub(super) detail_only: bool,
    #[cfg(feature = "plant-link-check")]
    pub(crate) graph_origin: Option<GraphOrigin>,
    #[cfg(feature = "plant-link-check")]
    pub(crate) offset: Option<u64>,
    #[cfg(feature = "plant-link-check")]
    pub(crate) version: Option<crate::plant::FileVersion>,
}

#[cfg(feature = "plant-link-check")]
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct GraphOrigin {
    pub(crate) path: PathBuf,
    pub(crate) version: crate::plant::FileVersion,
    pub(super) occurrence: usize,
}

impl Row {
    #[cfg(feature = "plant-link-check")]
    fn graph_origin_key(&self) -> Option<(&std::path::Path, usize)> {
        self.graph_origin
            .as_ref()
            .map(|origin| (origin.path.as_path(), origin.occurrence))
    }

    pub(super) fn graph(
        path: PathBuf,
        label: String,
        #[cfg(feature = "plant-link-check")] version: Option<crate::plant::FileVersion>,
        #[cfg(not(feature = "plant-link-check"))] _version: Option<()>,
    ) -> Self {
        Self {
            detail_only: path.as_os_str().is_empty(),
            path,
            graph_label: Some(label),
            graph_field: None,
            plan_dependency: None,
            plan_status: None,
            record_metadata: None,
            contract_slug: None,
            #[cfg(feature = "plant-link-check")]
            graph_origin: None,
            #[cfg(feature = "plant-link-check")]
            version,
            #[cfg(feature = "plant-link-check")]
            offset: None,
        }
    }
}

#[cfg(feature = "plant-link-check")]
impl From<crate::plant::CatalogEntry> for Row {
    fn from(entry: crate::plant::CatalogEntry) -> Self {
        Self {
            path: entry.path,
            graph_label: None,
            graph_field: None,
            plan_dependency: None,
            plan_status: None,
            record_metadata: None,
            contract_slug: None,
            detail_only: false,
            #[cfg(feature = "plant-link-check")]
            graph_origin: None,
            offset: None,
            version: Some(entry.version),
        }
    }
}

#[cfg(feature = "plant-link-check")]
impl From<crate::document_search::DocumentHit> for Row {
    fn from(hit: crate::document_search::DocumentHit) -> Self {
        Self {
            path: hit.path,
            graph_label: None,
            graph_field: None,
            plan_dependency: None,
            plan_status: None,
            record_metadata: None,
            contract_slug: None,
            detail_only: false,
            #[cfg(feature = "plant-link-check")]
            graph_origin: None,
            offset: Some(hit.offset),
            version: Some(hit.version),
        }
    }
}

pub(super) fn plan_id(raw: &str) -> Option<&str> {
    let raw = raw.trim();
    let token = ["**", "`"]
        .into_iter()
        .find_map(|marker| raw.strip_prefix(marker)?.strip_suffix(marker))
        .unwrap_or(raw);
    let digits = token.strip_prefix("S-").unwrap_or(token);
    (!digits.is_empty() && token.len() <= 24 && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .then_some(token)
}

fn plan_dependency_ids(raw: &str) -> Option<Vec<&str>> {
    if matches!(raw, "" | "—") {
        return Some(Vec::new());
    }
    let ids = raw
        .split(',')
        .take(33)
        .map(plan_id)
        .collect::<Option<Vec<_>>>()?;
    (ids.len() <= 32).then_some(ids)
}

#[derive(Default, PartialEq, Eq)]
pub(super) enum CatalogView {
    #[default]
    Unavailable,
    Loading,
    Failed,
    Ready {
        paths: Vec<Row>,
        incomplete: bool,
        page: usize,
    },
}

#[derive(Clone, Copy)]
pub(super) enum Filter {
    Path,
    PlanCaption,
    PlanStatus,
}

impl CatalogView {
    pub(super) fn filter(&self, query: &str, field: Filter) -> Option<Self> {
        let Self::Ready {
            paths, incomplete, ..
        } = self
        else {
            return None;
        };
        let query = query.to_lowercase();
        let matches = paths
            .iter()
            .filter(|row| match field {
                Filter::Path => row.path.to_string_lossy().to_lowercase().contains(&query),
                Filter::PlanCaption => row
                    .graph_label
                    .as_ref()
                    .is_some_and(|label| label.to_lowercase().contains(&query)),
                Filter::PlanStatus => row
                    .plan_status
                    .as_ref()
                    .is_some_and(|status| status.to_lowercase() == query),
            })
            .cloned()
            .collect();
        Some(Self::ready(matches, *incomplete))
    }

    pub(super) fn filter_status(&self, field: Filter) -> String {
        if self.visible().is_empty() {
            let incomplete = matches!(
                self,
                Self::Ready {
                    incomplete: true,
                    ..
                }
            );
            match (field, incomplete) {
                (Filter::Path, true) => "No matches in loaded paths · Incomplete".into(),
                (Filter::Path, false) => "No matching paths".into(),
                (Filter::PlanCaption, true) => "No matches in scanned captions · Incomplete".into(),
                (Filter::PlanCaption, false) => "No matching captions".into(),
                (Filter::PlanStatus, true) => {
                    "No exact Status matches in scanned rows · Incomplete".into()
                }
                (Filter::PlanStatus, false) => "No exact authored Status matches".into(),
            }
        } else {
            self.status(match field {
                Filter::Path => "Path matches",
                Filter::PlanCaption => "Row matches",
                Filter::PlanStatus => "Authored Status matches",
            })
        }
    }

    pub(super) fn focus_plan_dependencies(&self, selected: &Row) -> Option<Self> {
        let Self::Ready {
            paths, incomplete, ..
        } = self
        else {
            return None;
        };
        let mut rows = vec![selected.clone()];
        let detail = |label: String| Row::graph(PathBuf::new(), label, None);
        if let Some(cell) = &selected.plan_dependency {
            rows.push(detail(if cell.authored.is_empty() {
                "Depends on · Empty authored cell".into()
            } else {
                format!("Depends on · {}", cell.authored)
            }));
            if cell.shortened {
                rows.push(detail("Cell preview incomplete · See source row".into()));
            } else if !matches!(cell.authored.as_str(), "" | "—") {
                if let Some(tokens) = plan_dependency_ids(&cell.authored) {
                    let unsupported_ids = paths.iter().any(|row| {
                        row.plan_dependency.as_ref().is_some_and(|candidate| {
                            candidate.table == cell.table && candidate.unsupported_id
                        })
                    });
                    for id in tokens {
                        let mut matches = paths.iter().filter(|row| {
                            row.plan_dependency.as_ref().is_some_and(|candidate| {
                                candidate.table == cell.table && candidate.id.as_deref() == Some(id)
                            })
                        });
                        let first = matches.next();
                        if matches.next().is_some() {
                            rows.push(detail(format!("{id} · Ambiguous in this table")));
                        } else if !cell.lookup_complete {
                            rows.push(detail(format!(
                                "{id} · Lookup unavailable in incomplete scan"
                            )));
                        } else if unsupported_ids {
                            rows.push(detail(format!(
                                "{id} · Lookup unavailable with unsupported row IDs"
                            )));
                        } else if let Some(target) = first {
                            let mut target = target.clone();
                            target.graph_label =
                                target.graph_label.map(|label| format!("{id} → {label}"));
                            rows.push(target);
                        } else {
                            rows.push(detail(format!("{id} · No matching row in this table")));
                        }
                    }
                } else {
                    rows.push(detail(
                        "Unsupported dependency text · See authored cell".into(),
                    ));
                }
            }
        } else {
            rows.push(detail(
                "No supported Depends on column · See source row".into(),
            ));
        }
        Some(Self::ready(rows, *incomplete))
    }

    pub(super) fn focus_plan_referrers(&self, selected: &Row) -> Option<Self> {
        let Self::Ready {
            paths, incomplete, ..
        } = self
        else {
            return None;
        };
        let mut rows = vec![selected.clone()];
        let detail = |label: &str| Row::graph(PathBuf::new(), label.into(), None);
        let Some((cell, id)) = selected
            .plan_dependency
            .as_ref()
            .and_then(|cell| cell.id.as_deref().map(|id| (cell, id)))
        else {
            rows.push(detail("No supported row ID · See source row"));
            return Some(Self::ready(rows, *incomplete));
        };
        let candidates = paths.iter().filter_map(|row| {
            let candidate = row.plan_dependency.as_ref()?;
            (row.path == selected.path && candidate.table == cell.table).then_some((row, candidate))
        });
        let problem = if !cell.lookup_complete {
            Some("Reference lookup unavailable in incomplete scan")
        } else if candidates
            .clone()
            .any(|(_, candidate)| candidate.unsupported_id)
        {
            Some("Reference lookup unavailable with unsupported row IDs")
        } else if candidates
            .clone()
            .filter(|(_, candidate)| candidate.id.as_deref() == Some(id))
            .count()
            != 1
        {
            Some("Selected row ID is ambiguous in this table")
        } else {
            None
        };
        if let Some(problem) = problem {
            rows.push(detail(problem));
            return Some(Self::ready(rows, true));
        }

        let mut omitted = false;
        for (row, candidate) in candidates {
            let ids = (!candidate.shortened)
                .then(|| plan_dependency_ids(&candidate.authored))
                .flatten();
            if let Some(ids) = ids {
                if ids.contains(&id) {
                    rows.push(row.clone());
                }
            } else {
                omitted = true;
            }
        }
        if omitted {
            rows.push(detail("Some Depends on values require source review"));
        } else if rows.len() == 1 {
            rows.push(detail("No Depends on cells name this ID in its table"));
        }
        Some(Self::ready(rows, *incomplete || omitted))
    }

    pub(super) fn focus_graph(&self, selected: usize) -> Option<Self> {
        if selected >= page_size() {
            return None;
        }
        let Self::Ready {
            paths,
            incomplete,
            page,
        } = self
        else {
            return None;
        };
        let selected = page.checked_mul(page_size())?.checked_add(selected)?;
        let node = paths
            .get(..=selected)?
            .iter()
            .rposition(|row| row.graph_field.is_none())?;
        let root = paths.get(node)?;
        if root.detail_only || root.graph_label.is_none() {
            return None;
        }
        let direct = paths[node + 1..]
            .iter()
            .take_while(|row| row.graph_field.is_some());
        let mut rows = vec![root.clone()];
        for field in GraphField::ORDER {
            let mut branches = direct
                .clone()
                .filter(|row| row.graph_field == Some(field))
                .peekable();
            if branches.peek().is_none() {
                continue;
            }
            rows.push(Row::graph(PathBuf::new(), field.caption().into(), None));
            while let Some(edge) = branches.next() {
                let mut row = edge.clone();
                let glyph = if branches.peek().is_none() {
                    "└"
                } else {
                    "├"
                };
                let label = row.graph_label.as_deref().unwrap_or_default().trim();
                let target = label.split_once(" · ").map_or(label, |(_, target)| target);
                row.graph_label = Some(format!("  {glyph}─ {target}"));
                rows.push(row);
            }
        }
        if rows.len() == 1 {
            rows.push(Row::graph(
                PathBuf::new(),
                "No direct relationships displayed".into(),
                None,
            ));
        }
        Some(Self::ready(rows, *incomplete))
    }

    pub(super) fn filter_graph(&self, query: &str) -> Option<Self> {
        let Self::Ready {
            paths, incomplete, ..
        } = self
        else {
            return None;
        };
        let query = query.to_lowercase();
        let mut rows = Vec::new();
        let mut matched_node = false;
        for row in paths {
            if row.graph_field.is_none() {
                matched_node = row
                    .graph_label
                    .as_deref()
                    .is_some_and(|label| label.to_lowercase().contains(&query))
                    || row.path.to_string_lossy().to_lowercase().contains(&query);
            }
            if matched_node {
                rows.push(row.clone());
            }
        }
        Some(Self::ready(rows, *incomplete))
    }

    pub(super) fn graph_root_label(&self) -> Option<&str> {
        let Self::Ready { paths, .. } = self else {
            return None;
        };
        paths.first()?.graph_label.as_deref()
    }

    pub(super) fn fixture_search(query: &str, scope: super::SearchScope) -> Self {
        use super::SearchScope;
        if query.eq_ignore_ascii_case("error") {
            return Self::Failed;
        }
        let rows = [
            (
                "console project identity",
                "docs/graph/decisions/ADR-034.md",
                SearchScope::Decisions,
            ),
            (
                "terminal reference selection",
                "docs/graph/specs/SPEC-0007.md",
                SearchScope::Specifications,
            ),
            (
                "recorded rollout plan",
                "docs/graph/plans/grill/increment-02-fixture.md",
                SearchScope::Development,
            ),
            (
                "recorded handoff notes",
                "docs/graph/plans/sessions/2026-01-02-fixture.md",
                SearchScope::Sessions,
            ),
        ]
        .into_iter()
        .filter(|(text, _, document_scope)| {
            (scope == SearchScope::All || scope == *document_scope) && text.contains(query)
        })
        .map(|(_, path, _)| Row {
            path: path.into(),
            graph_label: None,
            graph_field: None,
            plan_dependency: None,
            plan_status: None,
            record_metadata: None,
            contract_slug: None,
            detail_only: false,
            #[cfg(feature = "plant-link-check")]
            graph_origin: None,
            #[cfg(feature = "plant-link-check")]
            version: None,
            #[cfg(feature = "plant-link-check")]
            offset: None,
        })
        .collect();
        Self::ready(rows, false)
    }

    pub(super) fn ready(paths: Vec<Row>, incomplete: bool) -> Self {
        Self::Ready {
            paths,
            incomplete,
            page: 0,
        }
    }

    pub(super) fn synthetic(section: super::Section) -> Self {
        use super::Section;
        if section == Section::DefaultPlan {
            return Self::ready(
                vec![Row::graph(
                    "docs/graph/plans/grill.md".into(),
                    "grill.md".into(),
                    None,
                )],
                false,
            );
        }
        if section == Section::AuthoredPlanRows {
            return Self::ready(
                [
                    "Line 8 · # 1 · Subject Fixture baseline · Depends on — · Status done",
                    "Line 9 · # 2 · Subject Fixture follow-up · Depends on 1 · Status held",
                ]
                .into_iter()
                .enumerate()
                .map(|(index, caption)| {
                    let mut row =
                        Row::graph("docs/graph/plans/grill.md".into(), caption.into(), None);
                    row.plan_status = Some(if index == 0 { "done" } else { "held" }.into());
                    row.plan_dependency = Some(PlanDependencyCell {
                        table: 0,
                        id: Some((index + 1).to_string()),
                        authored: if index == 0 { "—".into() } else { "1".into() },
                        shortened: false,
                        unsupported_id: false,
                        lookup_complete: true,
                    });
                    row
                })
                .collect(),
                false,
            );
        }
        if section == Section::RecordedUsage {
            return Self::ready(
                vec![Row::graph(
                    "docs/graph/changelog.md".into(),
                    super::recorded_usage::FIXTURE_HEADING.into(),
                    None,
                )],
                false,
            );
        }
        if section == Section::RecordedBatchRows {
            return Self::ready(
                vec![Row::graph(
                    "docs/graph/plans/unit-fixture/batch-record.txt".into(),
                    "unit-fixture/batch-record.txt".into(),
                    None,
                )],
                false,
            );
        }
        if section == Section::CycleReadiness {
            return Self::ready(
                vec![Row::graph(
                    "docs/graph/plans/unit-fixture/batch-record.txt".into(),
                    "unit-fixture/batch-record.txt".into(),
                    None,
                )],
                false,
            );
        }
        if section == Section::RecordedEvidence {
            return Self::ready(
                vec![Row::graph(
                    "docs/graph/plans/fixture/evidence.jsonl".into(),
                    "fixture/evidence.jsonl".into(),
                    None,
                )],
                false,
            );
        }
        if section == Section::KnowledgeGraph {
            let path = "docs/graph/nodes/subsystem.console.md";
            let dependency = "docs/graph/nodes/platform.terminal.md";
            return Self::ready(
                [
                    (path, "subsystem.console · subsystem · open", None),
                    ("", "  owns · console.input", Some(GraphField::Owns)),
                    (
                        dependency,
                        "  requires · platform.terminal",
                        Some(GraphField::Requires),
                    ),
                    (
                        "",
                        "  peers · domain.layout (ambiguous target)",
                        Some(GraphField::Peers),
                    ),
                    (
                        "",
                        "  peers · domain.workspace (outside loaded nodes)",
                        Some(GraphField::Peers),
                    ),
                    (dependency, "platform.terminal · platform", None),
                    (
                        "docs/graph/nodes/legacy.md",
                        "legacy.md · metadata unavailable",
                        None,
                    ),
                ]
                .into_iter()
                .map(|(path, label, field)| {
                    let mut row = Row::graph(path.into(), label.into(), None);
                    row.graph_field = field;
                    row
                })
                .collect(),
                true,
            );
        }
        if matches!(section, Section::Specifications | Section::Decisions) {
            let (folder, prefix) = if section == Section::Specifications {
                ("specs", "SPEC")
            } else {
                ("decisions", "ADR")
            };
            let rows = (1..=12)
                .map(|index| {
                    let id = format!("{prefix}-{index:04}");
                    let title = match index {
                        1 if section == Section::Specifications => "Terminal focus ownership",
                        1 => "Keep panes attached to their projects",
                        2 => "Earlier terminal input contract",
                        3 => "legacy-note.md · metadata unavailable",
                        _ => "Workspace document processing",
                    };
                    let metadata = match index {
                        1 if section == Section::Specifications => {
                            format!("{id} · implemented · {title}")
                        }
                        1 => format!("{id} · accepted · {title}"),
                        2 => format!("{id} · status unavailable · {title}"),
                        3 => String::from(title),
                        _ => format!("{id} · open · {title}"),
                    };
                    let name = if index == 3 {
                        String::from("legacy-note.md")
                    } else {
                        format!("{id}.md")
                    };
                    let mut row = Row::graph(
                        format!("docs/graph/{folder}/{name}").into(),
                        metadata.clone(),
                        None,
                    );
                    row.graph_label = None;
                    row.record_metadata = Some(metadata);
                    row
                })
                .collect();
            return Self::ready(rows, false);
        }
        if section == Section::Overview {
            return Self::ready(
                ["docs/graph/index.md", "docs/graph/changelog.md"]
                    .into_iter()
                    .map(|path| Row {
                        path: path.into(),
                        graph_label: None,
                        graph_field: None,
                        plan_dependency: None,
                        plan_status: None,
                        record_metadata: None,
                        contract_slug: None,
                        detail_only: false,
                        #[cfg(feature = "plant-link-check")]
                        graph_origin: None,
                        #[cfg(feature = "plant-link-check")]
                        version: None,
                        #[cfg(feature = "plant-link-check")]
                        offset: None,
                    })
                    .collect(),
                false,
            );
        }
        let (prefix, count) = match section {
            Section::Verification => ("docs/graph/runbooks/verification", 1),
            Section::Evaluations => ("docs/graph/evaluations/fixture", 1),
            Section::Sessions => ("docs/graph/plans/sessions/fixture", 12),
            Section::Api => return Self::ready(Vec::new(), false),
            Section::Runbooks => ("docs/graph/runbooks/fixture", 1),
            _ => return Self::Unavailable,
        };
        Self::ready(
            (1..=count)
                .map(|index| Row {
                    path: if count == 1 {
                        PathBuf::from(format!("{prefix}.md"))
                    } else {
                        PathBuf::from(format!("{prefix}-{index:02}.md"))
                    },
                    graph_label: None,
                    graph_field: None,
                    plan_dependency: None,
                    plan_status: None,
                    record_metadata: None,
                    contract_slug: None,
                    detail_only: false,
                    #[cfg(feature = "plant-link-check")]
                    graph_origin: None,
                    #[cfg(feature = "plant-link-check")]
                    version: None,
                    #[cfg(feature = "plant-link-check")]
                    offset: None,
                })
                .collect(),
            section == Section::Evaluations,
        )
    }

    /// The rows before the visible page, and the page itself.
    fn split_at_page(&self) -> (&[Row], &[Row]) {
        let Self::Ready { paths, page, .. } = self else {
            return (&[], &[]);
        };
        // A page index left from a smaller page size never points past the rows.
        let start = (page * page_size()).min(paths.len());
        let (earlier, rest) = paths.split_at(start);
        (earlier, &rest[..rest.len().min(page_size())])
    }

    pub(super) fn visible(&self) -> &[Row] {
        self.split_at_page().1
    }

    /// The labels of the visible page (§6.8 of SPEC-0002): a later match in a
    /// file is numbered by its count over the whole result up to the end of the
    /// page, not over the page alone.
    pub(super) fn visible_labels(&self) -> Vec<(String, Option<String>)> {
        let (earlier, page) = self.split_at_page();
        super::row_texts_after(earlier, &page.iter().collect::<Vec<_>>())
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn page_records(&self) -> Vec<super::record_metadata::Record> {
        self.visible()
            .iter()
            .filter_map(|row| row.version.map(|version| (row.path.clone(), version)))
            .collect()
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn apply_page_metadata(
        &mut self,
        records: &[super::record_metadata::Record],
        labels: Vec<String>,
    ) -> bool {
        if records.len() != labels.len()
            || self.visible().len() != records.len()
            || !self
                .visible()
                .iter()
                .zip(records)
                .all(|(row, (path, version))| row.path == *path && row.version == Some(*version))
        {
            return false;
        }
        let Self::Ready { paths, page, .. } = self else {
            return false;
        };
        let start = *page * page_size();
        for (row, label) in paths[start..start + records.len()].iter_mut().zip(labels) {
            row.record_metadata = Some(label);
        }
        true
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn cache_metadata(
        &mut self,
        records: &[super::record_metadata::Record],
        labels: &[String],
    ) {
        if records.len() != labels.len() {
            return;
        }
        let Self::Ready { paths, .. } = self else {
            return;
        };
        for ((path, version), label) in records.iter().zip(labels) {
            if let Some(row) = paths
                .iter_mut()
                .find(|row| row.path == *path && row.version == Some(*version))
            {
                row.record_metadata = Some(label.clone());
            }
        }
    }

    #[cfg(feature = "plant-link-check")]
    pub(super) fn reveal(&mut self, selected: &Row) -> Option<i32> {
        let Self::Ready { paths, page, .. } = self else {
            return None;
        };
        let index = paths.iter().position(|row| {
            row.path == selected.path
                && row.offset == selected.offset
                && row.graph_label == selected.graph_label
                && row.graph_origin_key() == selected.graph_origin_key()
        })?;
        *page = index / page_size();
        Some((index % page_size() + 1) as i32)
    }

    /// Keeps the first row of the page on the page after the page size changed
    /// from `old` rows.
    pub(super) fn repage(&mut self, old: usize) {
        if let Self::Ready { paths, page, .. } = self {
            let first = *page * old;
            *page = (first / page_size()).min(paths.len().saturating_sub(1) / page_size());
        }
    }

    pub(super) fn turn(&mut self, amount: isize) {
        if let Self::Ready { paths, page, .. } = self {
            let next = page
                .saturating_add_signed(amount)
                .min(paths.len().saturating_sub(1) / page_size());
            #[cfg(feature = "plant-link-check")]
            if next != *page {
                let start = *page * page_size();
                let end = paths.len().min(start + page_size());
                for row in &mut paths[start..end] {
                    if row.version.is_some() {
                        row.record_metadata = None;
                    }
                }
            }
            *page = next;
        }
    }

    /// The 1-based page and the page count of a ready list.
    pub(super) fn page_position(&self) -> Option<(usize, usize)> {
        match self {
            Self::Ready { paths, page, .. } if !paths.is_empty() => {
                Some((page + 1, paths.len().div_ceil(page_size())))
            }
            _ => None,
        }
    }

    pub(super) fn paging(&self) -> (bool, bool) {
        match self {
            Self::Ready { paths, page, .. } => (*page > 0, (page + 1) * page_size() < paths.len()),
            _ => (false, false),
        }
    }

    pub(super) fn status(&self, name: &str) -> String {
        match self {
            Self::Unavailable => format!("{name} unavailable"),
            Self::Loading => format!("Loading {name}…"),
            Self::Failed => format!("Unable to load {name}"),
            Self::Ready {
                paths,
                incomplete: true,
                ..
            } if paths.is_empty() => format!("{name} listing incomplete"),
            Self::Ready { paths, .. } if paths.is_empty() => {
                if name == "Search" {
                    "No matches".into()
                } else {
                    format!("{name} · No records found")
                }
            }
            Self::Ready {
                paths,
                incomplete,
                page,
            } => {
                let limit = if *incomplete { " · Incomplete" } else { "" };
                format!(
                    "{name} · {}–{} of {}{limit}",
                    page * page_size() + 1,
                    paths.len().min((page + 1) * page_size()),
                    paths.len()
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_scoped_search_results_open_supported_reader_fixtures() {
        use super::super::SearchScope;
        use crate::dynamic_panes::reader::fixture_document_reference;

        let all = CatalogView::fixture_search("", SearchScope::All);
        assert_eq!(all.visible().len(), SearchScope::OPTIONS.len() - 1);
        for row in all.visible() {
            assert!(fixture_document_reference(&row.path).is_some());
        }
        for (scope, token) in [
            (
                SearchScope::Development,
                "plans/grill/increment-02-fixture.md",
            ),
            (
                SearchScope::Sessions,
                "plans/sessions/2026-01-02-fixture.md",
            ),
        ] {
            let results = CatalogView::fixture_search("recorded", scope);
            let [row] = results.visible() else {
                panic!("expected one fixture result");
            };
            assert_eq!(fixture_document_reference(&row.path), Some(token));
        }
        assert!(fixture_document_reference(std::path::Path::new(
            "docs/graph/plans/unsupported.md"
        ))
        .is_none());
    }

    #[cfg(feature = "plant-link-check")]
    #[test]
    fn filtered_metadata_is_reused_on_resubmit_and_clear() {
        let version = crate::plant::FileVersion {
            size: 2,
            modified: None,
            change_time: None,
            device: 1,
            inode: 2,
        };
        let row = |name: &str| {
            Row::from(crate::plant::CatalogEntry {
                path: name.into(),
                version,
            })
        };
        let mut base = CatalogView::ready(vec![row("first.md"), row("second.md")], false);

        let mut filtered = base.filter(".md", Filter::Path).unwrap();
        let records = filtered.page_records();
        let labels = vec!["First".into(), "Second".into()];
        assert_eq!(base.page_records(), records);
        base.cache_metadata(&records, &labels);
        assert!(filtered.apply_page_metadata(&records, labels));
        assert_eq!(base.visible()[1].record_metadata.as_deref(), Some("Second"));

        let mut subset = base.filter("second", Filter::Path).unwrap();
        let records = subset.page_records();
        let labels = vec!["Updated caption".into()];
        base.cache_metadata(&records, &labels);
        assert!(subset.apply_page_metadata(&records, labels));
        let resubmitted = base.filter("second", Filter::Path).unwrap();
        assert_eq!(resubmitted.page_records(), records);
        assert_eq!(
            resubmitted.visible()[0].record_metadata.as_deref(),
            Some("Updated caption")
        );

        let revised = crate::plant::FileVersion { size: 3, ..version };
        base.cache_metadata(&[("second.md".into(), revised)], &["Wrong version".into()]);
        assert_eq!(
            base.visible()[1].record_metadata.as_deref(),
            Some("Updated caption")
        );
    }

    #[test]
    fn focused_graph_groups_direct_edges_without_making_missing_targets_openable() {
        let catalog = CatalogView::synthetic(super::super::Section::KnowledgeGraph);
        let filtered = catalog.filter_graph("SUBSYSTEM.CONSOLE").unwrap();
        let tree = filtered.focus_graph(2).unwrap();
        assert_eq!(
            tree.graph_root_label(),
            Some("subsystem.console · subsystem · open")
        );
        let rows = tree.visible();
        assert_eq!(rows.len(), 8);
        assert_eq!(rows[1].graph_label.as_deref(), Some("requires"));
        assert_eq!(
            rows[2].path,
            PathBuf::from("docs/graph/nodes/platform.terminal.md")
        );
        assert!(!rows[2].detail_only);
        assert!(
            rows[4].detail_only
                && rows[4]
                    .graph_label
                    .as_deref()
                    .unwrap()
                    .contains("ambiguous")
        );
        assert!(
            rows[5].detail_only
                && rows[5]
                    .graph_label
                    .as_deref()
                    .unwrap()
                    .contains("outside loaded")
        );
        assert!(
            rows[7].detail_only
                && rows[7]
                    .graph_label
                    .as_deref()
                    .unwrap()
                    .contains("console.input")
        );
        assert!(catalog
            .filter_graph("domain.workspace")
            .unwrap()
            .visible()
            .is_empty());
        assert_eq!(
            catalog.filter_graph("legacy.md").unwrap().visible().len(),
            1
        );
        assert!(catalog.focus_graph(PAGE_SIZE).is_none());
    }

    #[test]
    fn focused_graph_keeps_the_anchor_when_the_selected_edge_is_on_a_later_page() {
        let mut rows = vec![Row::graph(
            "anchor.md".into(),
            "Anchor · subsystem".into(),
            None,
        )];
        rows.extend((1..=12).map(|edge| {
            let mut row = Row::graph(
                PathBuf::new(),
                format!("  peers · unresolved-{edge} (outside loaded nodes)"),
                None,
            );
            row.graph_field = Some(GraphField::Peers);
            row
        }));
        rows.push(Row::graph(
            "other.md".into(),
            "Other · platform".into(),
            None,
        ));
        let mut catalog = CatalogView::ready(rows, false);
        catalog.turn(1);
        let mut focused = catalog.focus_graph(0).unwrap();
        assert_eq!(focused.graph_root_label(), Some("Anchor · subsystem"));
        assert!(focused.paging().1);
        focused.turn(1);
        assert_eq!(focused.graph_root_label(), Some("Anchor · subsystem"));
        assert!(focused.visible().iter().all(|row| row.detail_only));
    }

    #[test]
    fn the_page_size_is_clamped_between_the_floor_and_the_node_id_ceiling() {
        assert_eq!(page_size(), PAGE_SIZE);
        // Above the ceiling and below the floor the size is clamped.
        assert_eq!(set_page_size(500), Some(PAGE_SIZE));
        assert_eq!(page_size(), MAX_PAGE_SIZE);
        assert_eq!(set_page_size(PAGE_SIZE), Some(MAX_PAGE_SIZE));
        assert_eq!(page_size(), PAGE_SIZE);
        // A short window shrinks the page below the default, down to the floor.
        assert_eq!(set_page_size(1), Some(PAGE_SIZE));
        assert_eq!(page_size(), MIN_PAGE_SIZE);
        set_page_size(PAGE_SIZE);
    }

    #[cfg(feature = "plant-link-check")]
    #[test]
    fn reveal_tracks_the_selected_record_across_reordering_and_version_changes() {
        let row = |name| Row {
            path: PathBuf::from(name),
            graph_label: None,
            graph_field: None,
            plan_dependency: None,
            plan_status: None,
            record_metadata: None,
            contract_slug: None,
            detail_only: false,
            #[cfg(feature = "plant-link-check")]
            graph_origin: None,
            offset: None,
            version: None,
        };
        let selected = row("selected.md");
        let mut updated = selected.clone();
        updated.version = Some(crate::plant::FileVersion {
            size: 2,
            modified: None,
            change_time: None,
            device: 1,
            inode: 2,
        });
        let mut rows = vec![row("other.md"); PAGE_SIZE + 1];
        rows.push(updated.clone());
        let mut view = CatalogView::ready(rows, false);
        assert_eq!(view.reveal(&selected), Some(2));
        assert!(view.visible()[1] == updated);
        assert_eq!(view.reveal(&row("removed.md")), None);
    }

    #[cfg(feature = "plant-link-check")]
    #[test]
    fn reveal_tracks_edge_origin_and_occurrence_when_destinations_match() {
        let version = crate::plant::FileVersion {
            size: 2,
            modified: None,
            change_time: None,
            device: 1,
            inode: 2,
        };
        let row = |origin: &str, occurrence| {
            let mut row = Row::graph(
                "target.md".into(),
                "requires · target".into(),
                Some(version),
            );
            row.graph_origin = Some(GraphOrigin {
                path: origin.into(),
                version,
                occurrence,
            });
            row
        };
        let selected = row("source.md", 2);
        let mut updated = selected.clone();
        updated.graph_origin.as_mut().unwrap().version.size = 3;
        let mut view = CatalogView::ready(
            vec![row("other.md", 2), row("source.md", 1), updated],
            false,
        );
        assert_eq!(view.reveal(&selected), Some(3));
    }

    #[cfg(feature = "plant-link-check")]
    #[test]
    fn page_metadata_cannot_move_to_a_different_page_or_version() {
        let version = crate::plant::FileVersion {
            size: 2,
            modified: None,
            change_time: None,
            device: 1,
            inode: 2,
        };
        let rows = (0..PAGE_SIZE + 2)
            .map(|index| {
                Row::from(crate::plant::CatalogEntry {
                    path: format!("record-{index}.md").into(),
                    version,
                })
            })
            .collect();
        let mut view = CatalogView::ready(rows, false);
        let first = view.page_records();
        assert_eq!(first.len(), PAGE_SIZE);
        assert!(view.apply_page_metadata(&first, vec!["loaded".into(); PAGE_SIZE]));
        view.turn(1);
        assert!(!view.apply_page_metadata(&first, vec!["stale".into(); PAGE_SIZE]));
        let second = view.page_records();
        let mut changed = second.clone();
        changed[0].1.size = 3;
        assert!(!view.apply_page_metadata(&changed, vec!["replaced".into(); 2]));
        assert!(view.apply_page_metadata(&second, vec!["loaded".into(); 2]));
        view.turn(-1);
        assert!(view
            .visible()
            .iter()
            .all(|row| row.record_metadata.is_none()));
    }

    #[test]
    fn catalog_pages_are_bounded_and_incomplete_empty_is_explicit() {
        let mut view = CatalogView::synthetic(super::super::Section::Decisions);
        assert_eq!(view.visible().len(), PAGE_SIZE);
        assert!(view.status("Fixture records").contains("Fixture records"));
        view.turn(1);
        assert_eq!(view.visible().len(), 4);
        view.turn(5);
        assert_eq!(view.visible().len(), 4);
        assert_eq!(
            CatalogView::ready(Vec::new(), true).status("Decisions"),
            "Decisions listing incomplete"
        );
        assert_eq!(
            CatalogView::ready(Vec::new(), false).status("Decisions"),
            "Decisions · No records found"
        );
    }
}
