//! The recogniser for printed project paths, read off a terminal grid the way
//! the marking and the click read it. The project is a scratch folder of
//! invented names; a path is a link only where it names a file in it.
use crate::{
    hit_test::{candidate_at, reference_spans_with, Include, ReferencesOrPaths},
    project_paths::Probe,
};
use alacritty_terminal::{
    event::VoidListener,
    grid::Dimensions,
    index::{Column, Line, Point},
    term::{Config, Term},
    vte::ansi::Processor,
};
use std::{fs, path::PathBuf};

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

fn term(columns: usize, lines: usize, text: &str) -> Term<VoidListener> {
    let mut term = Term::new(Config::default(), &Size(columns, lines), VoidListener);
    let mut parser: Processor = Processor::new();
    parser.advance(&mut term, text.as_bytes());
    term
}

fn adr(token: &str) -> bool {
    token
        .split_once('-')
        .is_some_and(|(kind, name)| kind.eq_ignore_ascii_case("adr") && !name.is_empty())
}

struct Project {
    root: PathBuf,
}

impl Project {
    fn new() -> Self {
        static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "cypress-path-links-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        for path in [
            "benchmarks/results/run-20260101/report.md",
            "reports/summary.md",
            "src/app/main.rs",
            "src/lib.rs",
            "docs/notes/todo.txt",
            "docs/a.md",
            "scripts/run.sh",
            "src/with space/a b.md",
        ] {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "x\n").unwrap();
        }
        Self { root }
    }

    fn probe(&self) -> Probe {
        Probe::new(&self.root).unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn links(probe: &Probe) -> impl Include + '_ {
    ReferencesOrPaths {
        references: adr,
        paths: move |text: &str| probe.accepts(text),
    }
}

/// The text under every span, per row, joined row after row.
fn marked(term: &Term<VoidListener>, probe: &Probe) -> Vec<String> {
    let spans = reference_spans_with(term, &links(probe));
    let mut texts: Vec<String> = Vec::new();
    let mut previous_end_of_row = false;
    for span in spans {
        let text: String = (span.start..span.end)
            .map(|column| term.grid()[Point::new(Line(span.line), Column(column))].c)
            .collect();
        if previous_end_of_row && span.start == 0 {
            texts.last_mut().unwrap().push_str(&text);
        } else {
            texts.push(text);
        }
        previous_end_of_row = span.end == term.columns();
    }
    texts
}

/// One printed line after a prompt row (the first row proves no token start).
fn line(text: &str) -> String {
    format!("$\r\n{text}\r\n$ ")
}

#[track_caller]
fn assert_marks(project: &Project, printed: &str, expected: &[&str]) {
    let probe = project.probe();
    let term = term(100, 6, &line(printed));
    assert_eq!(marked(&term, &probe), expected, "{printed:?}");
}

#[test]
fn the_path_the_owner_could_not_click_is_marked_without_its_sentence_period() {
    let project = Project::new();
    assert_marks(
        &project,
        "The run wrote benchmarks/results/run-20260101/report.md.",
        &["benchmarks/results/run-20260101/report.md"],
    );
}

#[test]
fn every_printed_shape_of_a_project_path() {
    let project = Project::new();
    let root = crate::project_paths::without_verbatim(project.root.canonicalize().unwrap());
    let inside = format!("{}/src/lib.rs", root.display());
    for (printed, expected) in [
        ("see reports/summary.md,", "reports/summary.md"),
        ("(src/app/main.rs)", "src/app/main.rs"),
        ("\"docs/notes/todo.txt\"", "docs/notes/todo.txt"),
        ("'docs/notes/todo.txt'", "docs/notes/todo.txt"),
        ("<docs/a.md>", "docs/a.md"),
        ("{docs/a.md}", "docs/a.md"),
        ("[docs/a.md]", "docs/a.md"),
        ("docs/a.md:", "docs/a.md"),
        ("(see docs/a.md).", "docs/a.md"),
        ("src/lib.rs:123", "src/lib.rs:123"),
        ("src/lib.rs:123:9", "src/lib.rs:123:9"),
        ("at src/lib.rs:123.", "src/lib.rs:123"),
        ("error in src/lib.rs:12:3: bad", "src/lib.rs:12:3"),
        ("./scripts/run.sh", "./scripts/run.sh"),
        ("[x](docs/a.md)", "docs/a.md"),
        ("`src/lib.rs`", "src/lib.rs"),
        ("**src/lib.rs**", "src/lib.rs"),
        ("- docs/a.md", "docs/a.md"),
        ("\u{2022} docs/a.md", "docs/a.md"),
        ("1. docs/a.md", "docs/a.md"),
        ("\u{2502} docs/a.md \u{2502}", "docs/a.md"),
        ("\u{256d}\u{2500} docs/a.md \u{2500}\u{256e}", "docs/a.md"),
        ("\u{2514}\u{2500}docs/a.md", "docs/a.md"),
        ("Read(src/lib.rs)", "src/lib.rs"),
        ("README.md src/lib.rs", "src/lib.rs"),
        (inside.as_str(), inside.as_str()),
    ] {
        assert_marks(&project, printed, &[expected]);
    }
}

#[test]
fn what_is_not_a_file_of_the_project_is_not_marked() {
    let project = Project::new();
    let outside = std::env::temp_dir().join(format!("cypress-outside-{}", std::process::id()));
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("file.md"), "x").unwrap();
    let absolute_outside = format!("{}/file.md", outside.display());
    for printed in [
        "../outside/file.md",
        "docs/../src/lib.rs",
        "src/missing.rs",
        "src/missing.rs:12",
        "benchmarks/results/run-20260101",
        "/home/u/proj/src/a.rs",
        absolute_outside.as_str(),
        "/etc/hostname",
        "and/or either",
        "the quick brown fox.",
        "https://example.com/docs/a.md",
        "src/app/",
        // A space ends a token, whatever escapes or quotes the shell used.
        "src/with\\ space/a\\ b.md",
        "\"src/with space/a b.md\"",
    ] {
        assert_marks(&project, printed, &[]);
    }
    let _ = fs::remove_dir_all(outside);
}

#[test]
fn a_home_path_is_marked_only_inside_the_project() {
    let project = Project::new();
    let mut probe = project.probe();
    probe = probe.with_home(project.root.clone());
    let printed = term(100, 6, &line("~/src/lib.rs and ~/docs/missing.md"));
    assert_eq!(marked(&printed, &probe), ["~/src/lib.rs"]);
    let elsewhere = project.probe().with_home(std::env::temp_dir());
    assert!(marked(&printed, &elsewhere).is_empty());
}

#[test]
fn a_wrapped_path_is_one_mark_across_its_rows() {
    let project = Project::new();
    let probe = project.probe();
    let path = "benchmarks/results/run-20260101/report.md";
    for width in 10..=24usize {
        let term = term(width, 10, &line(&format!("wrote {path} today")));
        assert_eq!(marked(&term, &probe), [path], "width {width}");
    }
    // A hard wrap by the program (a newline inside the path) is two tokens and
    // neither is a file.
    let broken = term(100, 6, "$\r\nbenchmarks/results/run-2026\r\n0101/report.md\r\n$ ");
    assert!(marked(&broken, &probe).is_empty());
}

#[test]
fn the_click_reads_the_whole_path_from_any_cell_of_it() {
    let project = Project::new();
    let probe = project.probe();
    let term = term(100, 6, &line("open src/lib.rs:12, then"));
    let include = links(&probe);
    // `src/lib.rs:12` is columns 5..18 of row 1.
    for column in 5..18 {
        let candidate = candidate_at(&term, 1, column, 100).expect("a token here");
        let accepted = candidate.accepted_with(column, &include).expect("accepted");
        assert_eq!(accepted.text, "src/lib.rs:12", "column {column}");
    }
    for column in [0, 3, 4, 18, 19, 25] {
        let accepted = candidate_at(&term, 1, column, 100)
            .and_then(|candidate| candidate.accepted_with(column, &include));
        assert!(accepted.is_none(), "column {column}");
    }
}

#[test]
fn a_part_of_an_unknown_path_is_never_the_root_file_of_that_name() {
    let project = Project::new();
    fs::write(project.root.join("report.md"), "x").unwrap();
    let probe = project.probe();
    let term = term(100, 6, &line("elsewhere/deeper/report.md"));
    assert!(marked(&term, &probe).is_empty());
}

#[test]
fn a_record_reference_next_to_a_path_is_still_marked() {
    let project = Project::new();
    let probe = project.probe();
    let term = term(100, 6, &line("ADR-0024 and docs/a.md"));
    assert_eq!(marked(&term, &probe), ["ADR-0024", "docs/a.md"]);
}

#[test]
fn a_rescan_of_an_unchanged_screen_asks_the_file_system_once_per_token() {
    let project = Project::new();
    let probe = project.probe();
    let term = term(100, 6, &line("docs/a.md docs/missing.md src/lib.rs"));
    let first = marked(&term, &probe);
    assert_eq!(first, ["docs/a.md", "src/lib.rs"]);
    let lookups = probe.lookups();
    assert!(lookups >= 3);
    assert_eq!(marked(&term, &probe), first);
    assert_eq!(probe.lookups(), lookups);
}

#[test]
fn a_screenful_of_path_like_words_costs_a_bounded_number_of_lookups() {
    let project = Project::new();
    let probe = project.probe();
    let words: Vec<String> = (0..400).map(|index| format!("dir{index}/file{index}.txt")).collect();
    let term = term(100, 40, &format!("$\r\n{}\r\n$ ", words.join(" ")));
    probe.begin_scan();
    assert!(marked(&term, &probe).is_empty());
    assert!(probe.lookups() <= u64::from(crate::project_paths::LOOKUPS_PER_SCAN));
}

#[test]
fn a_path_longer_than_the_identifier_cap_is_read_up_to_the_path_cap() {
    let project = Project::new();
    let deep = format!("{}/{}/leaf.txt", "a".repeat(80), "b".repeat(80));
    let file = project.root.join(&deep);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "x").unwrap();
    assert!(deep.len() > 128 && deep.len() <= 256);
    assert_marks(&project, &deep, &[deep.as_str()]);
    let too_long = format!("{}/{}", "c".repeat(200), "d".repeat(100));
    assert_marks(&project, &too_long, &[]);
}

#[test]
fn a_plain_terminal_runs_no_detection() {
    // A console without a project has no probe: the same tokens that are links
    // in a project console are plain text.
    let project = Project::new();
    let term = term(100, 6, &line("docs/a.md src/lib.rs ADR-0024"));
    let without = ReferencesOrPaths {
        references: adr,
        paths: |_: &str| false,
    };
    let spans = reference_spans_with(&term, &without);
    assert_eq!(spans.len(), 1, "only the record reference");
    drop(project);
}
