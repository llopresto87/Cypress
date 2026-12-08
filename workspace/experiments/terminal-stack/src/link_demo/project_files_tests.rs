//! Opening a project file that a terminal printed a path to: Markdown as a
//! rendered document, other text as paged Source (at its line), and a binary or
//! too large file as a plain message. Every name here is invented.
use super::*;
use std::{
    fs,
    time::{Duration, Instant},
};

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("cypress-project-files-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::create_dir_all(root.join("docs/graph")).unwrap();
        fs::write(root.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
        fs::create_dir_all(root.join("reports")).unwrap();
        fs::write(root.join("reports/summary.md"), "# Quarterly summary\n\nAll **good**.\n").unwrap();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/lib.rs"), "pub fn answer() -> u32 {\n    42\n}\n").unwrap();
        let long: String = (1..=500).map(|line| format!("line {line}\n")).collect();
        fs::write(root.join("src/long.txt"), long).unwrap();
        fs::write(root.join("src/blob.bin"), [0x7f, b'E', b'L', b'F', 0, 1, 2, 3]).unwrap();
        fs::write(root.join("src/latin1.txt"), [b'a', 0xE9, 0xFF, b'b']).unwrap();
        Self { root }
    }

    fn demo(&self) -> LinkDemo {
        let mut demo = LinkDemo::new([plant::Plant::open(&self.root).unwrap()]);
        demo.enable_source_paging();
        demo
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn wait(demo: &mut LinkDemo) -> ReaderUpdate {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(update) = demo.poll() {
            return update;
        }
        assert!(Instant::now() < deadline, "the project file did not open");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn open(demo: &mut LinkDemo, path: &str, line: Option<u32>) -> ReaderUpdate {
    demo.begin_project_file(0, PathBuf::from(path), line);
    wait(demo)
}

#[test]
fn a_markdown_file_opens_in_the_rendered_view() {
    let fixture = Fixture::new("markdown");
    let mut demo = fixture.demo();
    let update = open(&mut demo, "reports/summary.md", None);
    assert!(update.source_available, "Rendered and Source are both offered");
    assert!(!update.source_mode);
    assert!(update.text.contains("All good"), "{:?}", update.text);
    assert!(!update.text.contains("**"));
    assert!(update.styles.is_some());
    assert_eq!(demo.shown_path(), Some(Path::new("reports/summary.md")));
    // The same document toggles to its Source.
    let source = demo.toggle_source().unwrap();
    assert!(source.source_mode);
    assert!(source.text.contains("All **good**."));
}

#[test]
fn a_text_file_opens_as_source_with_its_whole_text() {
    let fixture = Fixture::new("text");
    let mut demo = fixture.demo();
    let update = open(&mut demo, "src/lib.rs", None);
    assert!(update.source_mode);
    assert!(!update.source_available, "no Rendered view of a source file");
    assert!(update.styles.is_none());
    assert_eq!(update.text, "pub fn answer() -> u32 {\n    42\n}\n");
    assert_eq!(demo.shown_path(), Some(Path::new("src/lib.rs")));
    let window = demo.source_window().unwrap();
    assert_eq!((window.start, window.end), (0, window.total));
}

#[test]
fn a_line_suffix_opens_the_source_at_that_line_with_a_little_context() {
    let fixture = Fixture::new("line");
    let mut demo = fixture.demo();
    let update = open(&mut demo, "src/long.txt", Some(300));
    assert!(update.source_mode);
    let focus = update.focus_byte.unwrap() as usize;
    assert!(update.text[focus..].starts_with("line 300\n"), "{focus}");
    assert!(update.text.starts_with("line 297\n"), "context above the line");
    // Line 1 and 2 have no room for context; a line past the end shows the start.
    let first = open(&mut demo, "src/long.txt", Some(1));
    assert!(first.text.starts_with("line 1\n"));
    assert_eq!(first.focus_byte, Some(0));
    let past = open(&mut demo, "src/long.txt", Some(100_000));
    assert!(past.text.starts_with("line 1\n"));
    assert_eq!(past.focus_byte, Some(0));
}

#[test]
fn a_binary_file_shows_a_message_and_no_content() {
    let fixture = Fixture::new("binary");
    let mut demo = fixture.demo();
    for path in ["src/blob.bin", "src/latin1.txt"] {
        let update = open(&mut demo, path, None);
        assert_eq!(update.text, "Binary file", "{path}");
        assert_eq!(update.status, "Binary file");
        assert!(!update.source_available);
        assert!(demo.source.is_none());
        assert_eq!(demo.shown_path(), Some(Path::new(path)));
        // Binary content is neither shown nor admitted to the reader.
        assert!(demo.plant(0).read(Path::new(path)).is_err());
    }
}

#[test]
fn a_file_over_the_limit_shows_a_message_with_its_size() {
    let fixture = Fixture::new("large");
    let big = fs::File::create(fixture.root.join("src/big.log")).unwrap();
    big.set_len(plant::MAX_PROJECT_TEXT_BYTES + 3 * 1024 + 1).unwrap();
    let mut demo = fixture.demo();
    let update = open(&mut demo, "src/big.log", None);
    let kb = (plant::MAX_PROJECT_TEXT_BYTES + 3 * 1024 + 1).div_ceil(1024);
    assert_eq!(update.text, format!("File too large to preview: {kb} KB"));
    assert!(demo.source.is_none());
    assert!(demo.plant(0).read(Path::new("src/big.log")).is_err());
}

#[test]
fn the_plant_reads_a_text_file_only_after_its_path_was_clicked() {
    let fixture = Fixture::new("admission");
    let plant = plant::Plant::open(&fixture.root).unwrap();
    assert!(plant.read(Path::new("src/lib.rs")).is_err());
    assert!(plant.read(Path::new("src/long.txt")).is_err());
    assert_eq!(
        plant.admit_project_file(Path::new("src/lib.rs")).unwrap(),
        plant::ProjectFile::Text { size: 34 }
    );
    assert!(plant.read(Path::new("src/lib.rs")).is_ok());
    assert!(plant.read(Path::new("src/long.txt")).is_err(), "only the clicked file");
    // A clone shares the admission (the worker thread holds a clone).
    assert!(plant.clone().read(Path::new("src/lib.rs")).is_ok());
}

#[test]
fn paths_the_plant_must_refuse_open_nothing() {
    let fixture = Fixture::new("refused");
    fs::create_dir_all(fixture.root.join("node_modules/pkg")).unwrap();
    fs::write(fixture.root.join("node_modules/pkg/index.js"), "x").unwrap();
    let outside = std::env::temp_dir().join(format!("cypress-project-files-outside-{}", std::process::id()));
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("secret.txt"), "secret").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        symlink(outside.join("secret.txt"), fixture.root.join("src/link.txt")).unwrap();
        symlink(&outside, fixture.root.join("src/linkdir")).unwrap();
        symlink(fixture.root.join("src/lib.rs"), fixture.root.join("src/inner.rs")).unwrap();
        let fifo = fixture.root.join("src/pipe.txt");
        let _ = std::process::Command::new("mkfifo").arg(&fifo).status();
    }
    let plant = plant::Plant::open(&fixture.root).unwrap();
    let mut refused = vec![
        "../outside.txt".to_owned(),
        "src/../../escape.txt".to_owned(),
        "/etc/hostname".to_owned(),
        "node_modules/pkg/index.js".to_owned(),
        "src".to_owned(),
        "src/missing.rs".to_owned(),
        format!("{}/secret.txt", outside.display()),
    ];
    #[cfg(unix)]
    refused.extend(
        ["src/link.txt", "src/linkdir/secret.txt", "src/inner.rs", "src/pipe.txt"].map(String::from),
    );
    for path in &refused {
        assert!(
            plant.admit_project_file(Path::new(path)).is_err(),
            "{path} was admitted"
        );
        assert!(plant.read(Path::new(path)).is_err(), "{path} was read");
    }
    let mut demo = fixture.demo();
    let update = open(&mut demo, "src/link.txt", None);
    assert_eq!(update.status, "INSPECTION FAILED");
    assert!(!update.text.contains("secret"));
    let _ = fs::remove_dir_all(outside);
}

#[test]
fn a_text_document_is_refreshed_and_resumed_as_source() {
    let fixture = Fixture::new("history");
    let mut demo = fixture.demo();
    open(&mut demo, "src/long.txt", Some(200));
    let visit = demo.document_visit(None).unwrap();
    // Refresh reads the file again, as paged Source.
    assert!(demo.refresh_document());
    let refreshed = wait(&mut demo);
    assert!(refreshed.source_mode);
    assert!(refreshed.text.starts_with("line 1\n"));
    // A new run (nothing admitted yet) resumes the saved visit from its window.
    let mut fresh = fixture.demo();
    assert!(fresh.resume_document(0, visit));
    let resumed = wait(&mut fresh);
    assert!(resumed.source_mode);
    let focus = resumed.focus_byte.unwrap() as usize;
    assert!(resumed.text[focus..].starts_with("line 200\n"), "{:?}", &resumed.text[focus..focus + 10]);
}

#[test]
fn opening_a_second_file_replaces_the_first_and_keeps_history_separate() {
    let fixture = Fixture::new("two");
    let mut demo = fixture.demo();
    open(&mut demo, "src/lib.rs", None);
    let second = open(&mut demo, "reports/summary.md", None);
    assert!(second.source_available);
    assert_eq!(demo.shown_path(), Some(Path::new("reports/summary.md")));
    let third = open(&mut demo, "src/blob.bin", None);
    assert_eq!(third.text, "Binary file");
    assert_eq!(demo.current_path(), None);
    assert_eq!(demo.shown_path(), Some(Path::new("src/blob.bin")));
    // The next open clears the message.
    open(&mut demo, "src/lib.rs", None);
    assert_eq!(demo.shown_path(), Some(Path::new("src/lib.rs")));
}
