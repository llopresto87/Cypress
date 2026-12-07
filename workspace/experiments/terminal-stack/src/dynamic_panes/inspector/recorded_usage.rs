//! Bounded source navigation for authored Session metrics headings.

pub(super) const FIXTURE_HEADING: &str = "Line 3 · Session metrics · Fixture delivery";
pub(crate) const INTERPRETATION: &str = "Canonical usage interpretation unavailable";

#[cfg(feature = "plant-link-check")]
mod source {
    use super::super::catalog::{CatalogView, Row};
    use super::super::source_prefix::{self, active};
    use crate::plant::{Collection, Plant};
    use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
    use std::{io, sync::atomic::AtomicBool};

    const SCAN_BYTES: usize = 512 * 1024;
    const ROW_LIMIT: usize = 160;
    const LABEL_BYTES: usize = 160;

    fn is_metrics(label: &str) -> bool {
        let mut words = label.trim().trim_end_matches(':').split_whitespace();
        matches!((words.next(), words.next(), words.next()), (Some(a), Some(b), None)
            if a.eq_ignore_ascii_case("session") && b.eq_ignore_ascii_case("metrics"))
    }

    fn headings(text: &str, cancel: &AtomicBool) -> io::Result<(Vec<(u64, String)>, bool)> {
        let mut parents: Vec<(u8, String)> = Vec::new();
        let mut heading = None;
        let mut depth = 0usize;
        let mut rows = Vec::new();
        let mut line = 1;
        let mut previous_offset = 0;
        for (event, range) in Parser::new_ext(text, Options::empty()).into_offset_iter() {
            active(cancel)?;
            match event {
                Event::Start(Tag::Heading { level, .. }) if depth == 0 => {
                    heading = Some((level as u8, range.start, String::new()));
                    depth += 1;
                }
                Event::Start(_) => depth += 1,
                Event::End(TagEnd::Heading(_)) if depth == 1 => {
                    depth -= 1;
                    let Some((level, offset, title)) = heading.take() else {
                        continue;
                    };
                    parents.retain(|(parent, _)| *parent < level);
                    if is_metrics(&title) {
                        if rows.len() == ROW_LIMIT {
                            return Ok((rows, true));
                        }
                        let bytes = text.as_bytes();
                        line += bytes[previous_offset..offset]
                            .iter()
                            .enumerate()
                            .filter(|&(relative, byte)| {
                                *byte == b'\n'
                                    || (*byte == b'\r'
                                        && bytes.get(previous_offset + relative + 1)
                                            != Some(&b'\n'))
                            })
                            .count();
                        previous_offset = offset;
                        let label = match parents.last() {
                            Some((_, parent)) => {
                                format!("Line {line} · Session metrics · {parent}")
                            }
                            None => format!("Line {line} · Session metrics"),
                        };
                        rows.push((offset as u64, label));
                    }
                    let mut title = title.trim().replace(char::is_control, " ");
                    if title.len() > LABEL_BYTES {
                        title.truncate(title.floor_char_boundary(LABEL_BYTES));
                        title.push('…');
                    }
                    if !title.is_empty() {
                        parents.push((level, title));
                    }
                }
                Event::End(_) => depth -= 1,
                Event::Text(text) | Event::Code(text) => {
                    if let Some((_, _, title)) = heading.as_mut() {
                        title.push_str(&text);
                    }
                }
                Event::SoftBreak | Event::HardBreak => {
                    if let Some((_, _, title)) = heading.as_mut() {
                        title.push(' ');
                    }
                }
                _ => {}
            }
        }
        Ok((rows, false))
    }

    pub(in super::super) fn load(plant: &Plant, cancel: &AtomicBool) -> io::Result<CatalogView> {
        let entry = match plant.list_versioned_cancellable(Collection::Changelog, cancel) {
            Ok(catalog) => match catalog.records.into_iter().next() {
                Some(entry) => entry,
                None => return Ok(CatalogView::ready(Vec::new(), true)),
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(CatalogView::Unavailable);
            }
            Err(error) => return Err(error),
        };
        let (text, incomplete) = source_prefix::read(plant, &entry, SCAN_BYTES, cancel)?;
        let (headings, overflow) = headings(&text, cancel)?;
        plant.validate_document_version(&entry.path, entry.version)?;
        active(cancel)?;
        let rows = headings
            .into_iter()
            .map(|(offset, label)| {
                let mut row = Row::graph(entry.path.clone(), label, Some(entry.version));
                row.offset = Some(offset);
                row
            })
            .collect();
        Ok(CatalogView::ready(rows, incomplete || overflow))
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::{document_search::DocumentHit, link_demo::LinkDemo, source_pages::Move};
        use std::{
            fs,
            path::{Path, PathBuf},
            time::{Duration, Instant},
        };

        const CHANGELOG: &str = "docs/graph/changelog.md";

        struct Scratch(PathBuf);

        impl Scratch {
            fn open(label: &str) -> (Self, Plant) {
                let path = std::env::temp_dir()
                    .join(format!("cypress-usage-{label}-{}", std::process::id()));
                fs::create_dir(&path).unwrap();
                let scratch = Self(path);
                fs::create_dir(scratch.0.join(".cypress")).unwrap();
                fs::write(
                    scratch.0.join(".cypress/seed.json"),
                    br#"{"seed":"cypress"}"#,
                )
                .unwrap();
                fs::create_dir_all(scratch.0.join("docs/graph")).unwrap();
                let plant = Plant::open(&scratch.0).unwrap();
                (scratch, plant)
            }
        }

        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        #[cfg(unix)]
        #[test]
        fn distinguishes_missing_empty_cut_off_and_redirected_changelogs() {
            use std::os::unix::fs::symlink;
            let (scratch, plant) = Scratch::open("scope");
            let stop = AtomicBool::new(false);
            assert!(matches!(
                load(&plant, &stop).unwrap(),
                CatalogView::Unavailable
            ));
            let changelog = scratch.0.join(CHANGELOG);
            fs::write(&changelog, "# Changes\n\nNo authored heading\n").unwrap();
            assert!(matches!(load(&plant, &stop).unwrap(),
                CatalogView::Ready { paths, incomplete: false, .. } if paths.is_empty()));

            let prefix = "## Release\r\r### Session metrics\r- Counts: authored text only\r\r";
            let near_end = "### Session metrics";
            let padding = "x".repeat(SCAN_BYTES - prefix.len() - near_end.len() - 2);
            fs::write(
                &changelog,
                format!("{prefix}{padding}\r\r{near_end} draft\r"),
            )
            .unwrap();
            assert!(matches!(load(&plant, &stop).unwrap(),
                CatalogView::Ready { paths, incomplete: true, .. } if paths.len() == 1));

            let mut invalid = prefix.as_bytes().to_vec();
            invalid.extend_from_slice(b"### Session metrics\xff\n");
            fs::write(&changelog, invalid).unwrap();
            assert!(matches!(load(&plant, &stop).unwrap(),
                CatalogView::Ready { paths, incomplete: true, .. } if paths.len() == 1));

            fs::rename(&changelog, scratch.0.join("docs/graph/other.md")).unwrap();
            symlink("other.md", &changelog).unwrap();
            assert!(load(&plant, &stop).is_err());
            fs::remove_file(&changelog).unwrap();
            let ordinary = Path::new("docs/graph/ordinary.md");
            fs::write(scratch.0.join(ordinary), prefix).unwrap();
            fs::write(&changelog, prefix).unwrap();
            let prior_version = load(&plant, &stop).unwrap().visible()[0].version;
            fs::hard_link(&changelog, scratch.0.join("docs/graph/shared.md")).unwrap();
            let blocked = load(&plant, &stop).err().unwrap();
            assert_eq!(blocked.kind(), io::ErrorKind::PermissionDenied);
            assert_eq!(blocked.to_string(), "Hard-linked changelog is unavailable");
            assert!(plant
                .read_segment(Path::new(CHANGELOG), 0, None, prior_version)
                .is_err());
            fs::hard_link(
                scratch.0.join(ordinary),
                scratch.0.join("docs/graph/ordinary-copy.md"),
            )
            .unwrap();
            assert_eq!(plant.read(ordinary).unwrap().text, prefix);
            assert_eq!(
                load(&plant, &AtomicBool::new(true)).err().unwrap().kind(),
                io::ErrorKind::Interrupted
            );
        }

        #[test]
        fn opens_exact_raw_source_offset_and_rejects_stale_rows() {
            let (scratch, plant) = Scratch::open("reader");
            let changelog = scratch.0.join(CHANGELOG);
            let raw = format!(
                "## Release · Δ\n\n### Session metrics\n\n- Tokens: ?\n\n{}",
                "tail\n".repeat(2000)
            );
            fs::write(&changelog, &raw).unwrap();
            let catalog = load(&plant, &AtomicBool::new(false)).unwrap();
            let row = &catalog.visible()[0];
            assert_eq!(row.path, Path::new(CHANGELOG));
            let hit = DocumentHit {
                path: row.path.clone(),
                offset: row.offset.unwrap(),
                version: row.version.unwrap(),
            };
            let mut demo = LinkDemo::new([plant]);
            let wait = |demo: &mut LinkDemo| {
                let deadline = Instant::now() + Duration::from_secs(2);
                loop {
                    if let Some(update) = demo.poll() {
                        break update;
                    }
                    assert!(
                        Instant::now() < deadline,
                        "usage source worker did not finish"
                    );
                    std::thread::sleep(Duration::from_millis(5));
                }
            };
            demo.begin_source_position(0, hit.clone());
            let update = wait(&mut demo);
            let window = demo.source_window().unwrap();
            assert!(update.source_mode && !update.source_available);
            assert_eq!(window.start, hit.offset);
            assert_eq!(update.text, raw[window.start as usize..window.end as usize]);
            assert!(update
                .text
                .starts_with("### Session metrics\n\n- Tokens: ?"));
            assert!(demo.request_source_page(Move::Next, window));
            assert!(wait(&mut demo)
                .text
                .starts_with(&raw[window.end as usize..]));
            fs::write(&changelog, "# Replacement\n").unwrap();
            demo.begin_source_position(0, hit);
            let stale = wait(&mut demo);
            assert_eq!(stale.status, "INSPECTION FAILED");
            assert!(stale.text.contains("changed"));
        }

        #[test]
        fn finds_authored_headings_only_and_preserves_exact_source_positions() {
            let fixture = "# Changes\r\n\r\n## Release · Δ\r\n\r\n~~~md\r\n### Session metrics\r\n~~~\r\n\r\n> ### Session metrics\r\n\r\n### Session *metrics*:\r\n- Tokens: 200\r\n\r\n## Notes\r\n\r\n### Session metrics\r\n";
            let (rows, incomplete) = headings(fixture, &AtomicBool::new(false)).unwrap();
            assert!(!incomplete);
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].1, "Line 11 · Session metrics · Release · Δ");
            assert_eq!(rows[1].1, "Line 16 · Session metrics · Notes");
            assert!(fixture[rows[0].0 as usize..].starts_with("### Session *metrics*:"));
            assert!(fixture[rows[1].0 as usize..].starts_with("### Session metrics\r\n"));
        }

        #[test]
        fn reports_row_limit_and_honors_cancellation() {
            let fixture = "### Session metrics\n\n".repeat(ROW_LIMIT + 1);
            let (rows, incomplete) = headings(&fixture, &AtomicBool::new(false)).unwrap();
            assert_eq!(rows.len(), ROW_LIMIT);
            assert!(incomplete);
            assert_eq!(rows[0].1, "Line 1 · Session metrics");
            assert_eq!(rows[1].1, "Line 3 · Session metrics");
            assert_eq!(
                headings(&fixture, &AtomicBool::new(true))
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::Interrupted,
            );
        }

        #[test]
        fn counts_cr_crlf_and_lf_terminators_once_each() {
            let fixture = "## Release\r\n\r### Session metrics\n\r### Session metrics\r";
            let (rows, incomplete) = headings(fixture, &AtomicBool::new(false)).unwrap();
            assert!(!incomplete);
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].1, "Line 3 · Session metrics · Release");
            assert_eq!(rows[1].1, "Line 5 · Session metrics · Release");
        }
    }
}

#[cfg(feature = "plant-link-check")]
pub(super) use source::load;
