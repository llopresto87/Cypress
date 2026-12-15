//! Search project result labels across pages (SPEC-0002 §4.6, §6.8).

use super::catalog::{self, CatalogView, Row};
use crate::document_search::DocumentHit;
use crate::plant::FileVersion;

/// The id-and-number part of a match label: `SPEC-0002 #10 · Title` reads
/// `SPEC-0002 #10`.
fn numbered(label: &str) -> &str {
    label.split(" \u{b7} ").next().unwrap_or(label)
}

#[test]
fn page_two_continues_the_match_numbers() {
    let version = FileVersion {
        size: 4096,
        modified: None,
        change_time: None,
        device: 1,
        inode: 2,
    };
    // One file, 30 matches of `valve` (SPEC-0002 §8), nine to a page.
    let rows = (0..30)
        .map(|nth| {
            Row::from(DocumentHit {
                path: "docs/graph/specs/SPEC-0002-irrigation-schedule.md".into(),
                offset: 100 + nth * 40,
                version,
            })
        })
        .collect();
    let old = catalog::set_page_size(9);
    let mut results = CatalogView::ready(rows, false);
    results.turn(1);

    let labels = results.visible_labels();
    if let Some(old) = old {
        catalog::set_page_size(old);
    }
    assert_eq!(labels.len(), 9, "page 2 holds a full page of matches");
    assert_eq!(
        (numbered(&labels[0].0), numbered(&labels[8].0)),
        ("SPEC-0002 #10", "SPEC-0002 #18"),
        "page 2 of a one-file result numbers its matches over the whole result: {labels:?}"
    );
}
