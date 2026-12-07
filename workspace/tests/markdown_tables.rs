#[path = "../src/markdown_tables.rs"]
mod markdown_tables;

#[cfg(unix)]
#[allow(dead_code)]
#[path = "../src/plant.rs"]
mod plant;

#[cfg(unix)]
#[test]
#[ignore = "requires CYPRESS_READONLY_PLANT_QUICK to identify the first-plant plant"]
fn quick_default_plan_contains_substantial_authored_table() {
    use std::{path::Path, sync::atomic::AtomicBool};

    const MAX_TEST_BYTES: u64 = 4 * 1024 * 1024;
    let root = std::env::var_os("CYPRESS_READONLY_PLANT_QUICK")
        .expect("plant path must be explicitly supplied");
    let root = Path::new(&root);
    assert!(root.is_absolute(), "plant path must be absolute");
    let plant = plant::Plant::open(root).expect("open first-plant plant");
    let path = Path::new("docs/graph/plans/grill.md");
    let mut segment = plant.read(path).expect("open default plan through Plant");
    let version = segment.version;
    assert!(
        version.size <= MAX_TEST_BYTES,
        "plan exceeds test read limit"
    );
    let mut source = String::new();
    loop {
        assert!(!segment.lossy, "byte offsets require UTF-8 source");
        assert_eq!(segment.start, source.len() as u64);
        source.push_str(&segment.text);
        assert_eq!(segment.end, source.len() as u64);
        if segment.end == segment.total {
            break;
        }
        assert!(
            segment.end > segment.start,
            "plan source read did not advance"
        );
        segment = plant
            .read_segment(path, segment.end, Some(false), Some(version))
            .expect("read next segment of the same plan revision");
    }

    let extracted = markdown_tables::extract(&source, &AtomicBool::new(false)).unwrap();
    assert!(!extracted.incomplete, "plan table extraction hit a limit");
    let table = extracted
        .tables
        .iter()
        .max_by_key(|table| table.rows.len())
        .expect("default plan contains a Markdown pipe table");
    assert!(
        table.rows.len() >= 500,
        "expected at least 500 authored rows"
    );
    assert!(
        table.header.cells.len() > 1,
        "expected multiple authored columns"
    );

    let row = table.rows.last().unwrap();
    let cell = row
        .cells
        .iter()
        .find(|range| range.len() <= 8192 && !source[(*range).clone()].trim().is_empty())
        .expect("last row contains a nonempty authored cell");
    let at_cell = plant
        .read_segment(path, cell.start as u64, None, Some(version))
        .expect("reopen authored cell at extracted source offset");
    assert!(!at_cell.lossy);
    assert_eq!(at_cell.start, cell.start as u64);
    assert!(at_cell.text.starts_with(&source[cell.clone()]));
}
