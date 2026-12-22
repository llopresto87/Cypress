//! The rules that bind an open document to the console and plant it came from.
//!
//! The reference requires an open document to stay bound to its source plant
//! and console: a later change of the focused console updates the left sidebar
//! but never closes, reloads or reinterprets the document. Everything here is
//! pure so the rules are tested without a display.

/// What a selection change may do to the reader's current page.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PageKind {
    Closed,
    /// The reference chooser lists the *selected* console's visible references.
    Picking,
    Loading,
    Ready,
}

/// Whether the page survives the focused console changing.
///
/// A document being read or loaded is bound to its own ticket (plant root,
/// console, identifier, version) and survives. A closed page has nothing to
/// lose. The chooser belongs to the selected console and must not outlive it.
pub(super) fn survives_selection_change(page: PageKind) -> bool {
    matches!(page, PageKind::Loading | PageKind::Ready)
}

/// What the inspector does when the selected console's project changes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum ProjectSwitch<T> {
    /// Leave the page as it is.
    Keep,
    /// Show the project's own last remembered document.
    SwitchTo(T),
    /// Show the project's empty state: nothing was open for it.
    SwitchEmpty,
}

/// Decide how the inspector follows the selection across projects.
///
/// `shown` is the project of the document on screen (`None` when nothing is
/// open), `selected` the project of the new context (`None` for a plain
/// terminal or no selection: nothing changes). `saved` looks up a project's
/// remembered document. The same project keeps its page; another project never
/// leaves the previous project's document on screen.
pub(super) fn project_switch<ProjectKey: Copy + PartialEq, T>(
    shown: Option<ProjectKey>,
    selected: Option<ProjectKey>,
    saved: impl Fn(ProjectKey) -> Option<T>,
) -> ProjectSwitch<T> {
    let Some(selected) = selected else {
        return ProjectSwitch::Keep;
    };
    if shown == Some(selected) {
        return ProjectSwitch::Keep;
    }
    match saved(selected) {
        Some(document) => ProjectSwitch::SwitchTo(document),
        None if shown.is_some() => ProjectSwitch::SwitchEmpty,
        None => ProjectSwitch::Keep,
    }
}

/// How the open document reached the inspector.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Origin {
    /// An explicit click on a reference in a console's output.
    #[default]
    Terminal,
    /// A destination, search hit or catalog record chosen in the sidebar.
    Sidebar,
}

/// The source line under the "Document inspector" title.
///
/// `number` is the console's number while it is alive, `None` once it closed.
pub(super) fn source_line(plant: &str, origin: Origin, number: Option<u32>) -> String {
    match (origin, number) {
        (Origin::Terminal, Some(number)) => format!("{plant} / Console {number:02}"),
        (Origin::Terminal, None) => format!("{plant} / Console closed"),
        (Origin::Sidebar, _) => format!("{plant} / sidebar"),
    }
}

/// The caption under the source line.
pub(super) fn source_caption(origin: Origin, number: Option<u32>) -> &'static str {
    match (origin, number) {
        (Origin::Terminal, Some(_)) => "Resolved from the originating terminal",
        (Origin::Terminal, None) => "The originating terminal has closed; the document stays open",
        (Origin::Sidebar, _) => "Opened from plant navigation",
    }
}

/// Whether a click in a terminal pane hides the docked inspector.
///
/// The click must be in a terminal (callers only report those: a click on the
/// inspector, the sidebar or the top bar never reaches here). It only hides a
/// docked inspector that is showing, when the preference is on, and never while
/// the user is dragging the inspector's resize handle.
pub(super) fn hide_on_terminal_click(
    showing: bool,
    preference: bool,
    covers_work_area: bool,
    dragging: bool,
) -> bool {
    showing && preference && !covers_work_area && !dragging
}

/// The event an inspector dismissal sends. Escape dismisses the inspector and
/// leaves its document bound and re-openable; the "Back to console" button and
/// the document chip's × close the document itself.
pub(super) fn dismissal(escape_pressed: bool) -> super::Event {
    if escape_pressed {
        super::Event::Collapse
    } else {
        super::Event::Close
    }
}

/// Whether an event is the inspector's own layout change and needs no
/// document ticket: collapsing or expanding the panel. It needs no project
/// either, so it acts with a plain terminal or no console selected.
pub(in crate::dynamic_panes) fn needs_no_document(event: &super::Event) -> bool {
    matches!(event, super::Event::Collapse | super::Event::Expand)
}

/// Why a clicked reference did not open a document.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Failure {
    /// The plant has no record carrying the identifier.
    Missing { incomplete: bool },
    /// More than one record in the plant carries it and none was chosen yet.
    Ambiguous,
    /// The source exists but could not be read.
    Unreadable,
}

/// Recognise the link layer's three failure outcomes from its status headline
/// and text. Anything else is a normal document and returns `None`.
pub(super) fn classify(status_headline: &str, text: &str) -> Option<Failure> {
    match status_headline {
        "CHOOSE SOURCE" => Some(Failure::Ambiguous),
        "SOURCE UNAVAILABLE" | "INSPECTION FAILED" => Some(Failure::Unreadable),
        "READ-ONLY INSPECTOR" if text.contains("absence is not established") => {
            Some(Failure::Missing { incomplete: true })
        }
        "READ-ONLY INSPECTOR" if text.contains("No source occurrence found") => {
            Some(Failure::Missing { incomplete: false })
        }
        _ => None,
    }
}

/// The status headline the engine reports, in plain sentence case for the
/// status row. The engine's own words stay what `classify` reads.
pub(super) fn plain_headline(headline: &str) -> &str {
    match headline {
        "READ-ONLY INSPECTOR" => "No matching record",
        "INSPECTION FAILED" => "Could not read the records",
        "SOURCE UNAVAILABLE" => "Source unavailable",
        "CHOOSE SOURCE" => "Choose a source",
        other => other,
    }
}

/// Whether the headline names a failed or empty lookup whose body is plain text
/// carrying the engine's banner (no styles or offsets to keep in place).
pub(super) fn is_failure_headline(headline: &str) -> bool {
    matches!(
        headline,
        "READ-ONLY INSPECTOR" | "INSPECTION FAILED"
    )
}

/// A failure body without the engine's banner and project line (the plant is
/// named in the header).
pub(super) fn without_banner(text: &str) -> String {
    text.lines()
        .filter(|line| !line.starts_with("READ-ONLY LINK EXPERIMENT") && !line.starts_with("Project: "))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

/// The inspector's text for a failed reference: what was looked for, where,
/// why it failed and what the reader can do. It never suggests another plant.
pub(super) fn failure_text(failure: Failure, token: &str, plant: &str, detail: &str) -> String {
    let searched = format!(
        "Searched: {plant} only, the plant this terminal belongs to.\n"
    );
    let boundary = "CYPRESS never opens a similarly named file from another project and never \
                    runs a command from terminal output or a document.";
    match failure {
        Failure::Missing { incomplete } => {
            let why = if incomplete {
                "The search was incomplete, so the identifier may exist but was not found."
            } else {
                "No authored record in this plant carries this identifier."
            };
            format!(
                "No {token} in {plant}\n\nLooked for: {token}\n{searched}\nWhy: {why}\n\n\
                 What you can do:\n\
                 - Check the identifier's spelling in the terminal.\n\
                 - Browse this plant's records from the sidebar (Specifications, Decisions, All documents).\n\
                 - Refresh the inspector if the file was just created.\n\n{boundary}"
            )
        }
        Failure::Ambiguous => format!(
            "Choose a source for {token} in {plant}\n\nLooked for: {token}\n{searched}\n\
             {detail}\n\n{boundary}"
        ),
        Failure::Unreadable => format!(
            "{token} could not be read in {plant}\n\nLooked for: {token}\n{searched}\n\
             Why: {detail}\n\n\
             What you can do:\n\
             - Refresh the inspector and click the reference again.\n\
             - Open the record from the sidebar to see its current state.\n\n{boundary}"
        ),
    }
}

/// The inspector's default width at 1x, from the reference.
pub(super) const DEFAULT_WIDTH: i32 = 445;
/// The narrowest width a drag may reach.
pub(super) const MIN_WIDTH: i32 = 320;
/// Width of the draggable strip on the inspector's left edge.
pub(in crate::dynamic_panes) const GRIP_WIDTH: i32 = 4;

/// The widest the inspector may be for a window: half of it.
pub(super) fn max_width(window_width: i32) -> i32 {
    (window_width / 2).max(MIN_WIDTH)
}

pub(super) fn clamp_width(width: i32, window_width: i32) -> i32 {
    width.clamp(MIN_WIDTH, max_width(window_width))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_switch_follows_the_selected_project() {
        let saved = |project: u8| (project == 2).then_some("doc-b");
        // Same project, plain terminal or nothing selected: unchanged.
        assert_eq!(project_switch(Some(1), Some(1), saved), ProjectSwitch::Keep);
        assert_eq!(project_switch(Some(1), None, saved), ProjectSwitch::Keep);
        assert_eq!(project_switch(None, None, saved), ProjectSwitch::Keep);
        // Another project with a remembered document: that document.
        assert_eq!(
            project_switch(Some(1), Some(2), saved),
            ProjectSwitch::SwitchTo("doc-b")
        );
        // A closed page returns to the project's remembered document too.
        assert_eq!(
            project_switch(None, Some(2), saved),
            ProjectSwitch::SwitchTo("doc-b")
        );
        // Another project with nothing remembered: empty, never project 1's.
        assert_eq!(
            project_switch(Some(2), Some(3), saved),
            ProjectSwitch::SwitchEmpty
        );
        // Nothing shown and nothing saved: nothing to do.
        assert_eq!(project_switch(None, Some(3), saved), ProjectSwitch::Keep);
    }

    #[test]
    fn engine_banners_become_plain_words() {
        assert_eq!(plain_headline("READ-ONLY INSPECTOR"), "No matching record");
        assert_eq!(plain_headline("INSPECTION FAILED"), "Could not read the records");
        assert_eq!(plain_headline("Snapshot"), "Snapshot");
        assert_eq!(
            without_banner("READ-ONLY LINK EXPERIMENT\n\nProject: A\n\n\nNo source occurrence found."),
            "No source occurrence found."
        );
    }

    #[test]
    fn a_focus_change_never_closes_a_document_but_does_drop_the_chooser() {
        assert!(survives_selection_change(PageKind::Ready));
        assert!(survives_selection_change(PageKind::Loading));
        assert!(!survives_selection_change(PageKind::Picking));
        assert!(!survives_selection_change(PageKind::Closed));
    }

    #[test]
    fn the_source_line_names_the_plant_and_the_console_or_that_it_closed() {
        assert_eq!(
            source_line("Application", Origin::Terminal, Some(1)),
            "Application / Console 01"
        );
        assert_eq!(
            source_line("API service", Origin::Terminal, Some(12)),
            "API service / Console 12"
        );
        assert_eq!(
            source_line("Application", Origin::Terminal, None),
            "Application / Console closed"
        );
        assert_eq!(
            source_line("Application", Origin::Sidebar, Some(3)),
            "Application / sidebar"
        );
        assert_eq!(
            source_line("Application", Origin::Sidebar, None),
            "Application / sidebar"
        );
        assert!(source_caption(Origin::Terminal, None).contains("closed"));
        assert!(source_caption(Origin::Terminal, Some(2)).contains("originating terminal"));
    }

    #[test]
    fn a_terminal_click_hides_only_a_showing_docked_inspector_when_enabled() {
        // showing, preference on, docked, not dragging: hide.
        assert!(hide_on_terminal_click(true, true, false, false));
        // Nothing to hide when it is not showing.
        assert!(!hide_on_terminal_click(false, true, false, false));
        // The preference off keeps it.
        assert!(!hide_on_terminal_click(true, false, false, false));
        // An inspector that fills the work area covers the terminals, so a
        // "terminal click" cannot be a real click there.
        assert!(!hide_on_terminal_click(true, true, true, false));
        // Never while its resize handle is being dragged.
        assert!(!hide_on_terminal_click(true, true, false, true));
    }

    #[test]
    fn escape_dismisses_the_inspector_and_the_buttons_close_the_document() {
        assert!(matches!(dismissal(true), super::super::Event::Collapse));
        assert!(matches!(dismissal(false), super::super::Event::Close));
    }

    #[test]
    fn collapsing_needs_no_open_document_but_closing_one_does() {
        assert!(needs_no_document(&super::super::Event::Collapse));
        assert!(needs_no_document(&super::super::Event::Expand));
        assert!(!needs_no_document(&super::super::Event::Close));
    }

    #[test]
    fn the_link_layers_failures_are_recognised_and_ordinary_documents_are_not() {
        assert_eq!(
            classify(
                "READ-ONLY INSPECTOR",
                "READ-ONLY LINK EXPERIMENT\n\nProject: A\n\n\nNo source occurrence found."
            ),
            Some(Failure::Missing { incomplete: false })
        );
        assert_eq!(
            classify(
                "READ-ONLY INSPECTOR",
                "x\nSearch incomplete; absence is not established."
            ),
            Some(Failure::Missing { incomplete: true })
        );
        assert_eq!(classify("CHOOSE SOURCE", "owner"), Some(Failure::Ambiguous));
        assert_eq!(classify("SOURCE UNAVAILABLE", "e"), Some(Failure::Unreadable));
        assert_eq!(classify("INSPECTION FAILED", "e"), Some(Failure::Unreadable));
        // A real document that merely mentions the phrase in another status.
        assert_eq!(classify("Document · Active", "No source occurrence found."), None);
        assert_eq!(classify("READ-ONLY INSPECTOR", "# SPEC-0012\n\nBody"), None);
    }

    #[test]
    fn a_failure_names_what_was_sought_where_and_never_another_plant() {
        let missing = failure_text(
            Failure::Missing { incomplete: false },
            "SPEC-0012",
            "Application",
            "",
        );
        assert!(missing.starts_with("No SPEC-0012 in Application"));
        assert!(missing.contains("Searched: Application only"));
        assert!(missing.contains("What you can do:"));
        assert!(missing.contains("never opens a similarly named file from another project"));
        let incomplete = failure_text(
            Failure::Missing { incomplete: true },
            "ADR-0024",
            "API service",
            "",
        );
        assert!(incomplete.contains("incomplete"));
        let ambiguous = failure_text(Failure::Ambiguous, "ADR-0024", "API service", "Choose one.");
        assert!(ambiguous.starts_with("Choose a source for ADR-0024 in API service"));
        assert!(ambiguous.contains("Choose one."));
        let unreadable = failure_text(
            Failure::Unreadable,
            "ADR-0024",
            "API service",
            "permission denied",
        );
        assert!(unreadable.contains("Why: permission denied"));
    }

    #[test]
    fn the_width_stays_between_the_minimum_and_half_the_window() {
        assert_eq!(clamp_width(100, 1920), MIN_WIDTH);
        assert_eq!(clamp_width(445, 1920), 445);
        assert_eq!(clamp_width(5000, 1920), 960);
        // A narrow window never makes the maximum smaller than the minimum.
        assert_eq!(clamp_width(445, 500), MIN_WIDTH);
        assert_eq!(max_width(500), MIN_WIDTH);
    }
}
