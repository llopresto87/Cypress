use crate::plant::Preview;
use serde::Deserialize;
use std::fmt::Write as _;

const INTRO: &str = "Recorded values. Freshness and acceptance are not evaluated.\n";

// The seed omits this field on old records and on non-test runs.
// Unknown formats must still fall back to the original source.
#[derive(Default)]
enum Proof {
    #[default]
    Absent,
    BehavioralTest,
}

impl<'de> Deserialize<'de> for Proof {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match String::deserialize(deserializer)?.as_str() {
            "behavioral-test:v1" => Ok(Self::BehavioralTest),
            _ => Err(serde::de::Error::custom("unknown execution proof")),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    id: String,
    command: String,
    env: String,
    inputs: Vec<String>,
    result: String,
    by: String,
    fresh_for: i64,
    external: bool,
    at: String,
    #[serde(default)]
    proof: Proof,
}

enum RecordLine {
    Known(Record),
    Unfamiliar,
    Truncated,
    Malformed,
}

fn decode(line: &str) -> RecordLine {
    if line
        .trim_start_matches([' ', '\t', '\r', '\n'])
        .starts_with('{')
    {
        // Derived struct deserialization also accepts positional arrays.
        match serde_json::from_str::<Record>(line) {
            Ok(record) => return RecordLine::Known(record),
            Err(error) if !error.is_data() => return invalid_record(line, error),
            Err(_) => {}
        }
    }

    // A typed error can stop at an unfamiliar field before reading the rest.
    // Syntax validation alone cannot turn a rejected shape into a record.
    match serde_json::from_str::<serde_json::Value>(line) {
        Ok(_) => RecordLine::Unfamiliar,
        Err(error) => invalid_record(line, error),
    }
}

fn invalid_record(line: &str, error: serde_json::Error) -> RecordLine {
    if error.is_eof() && !line.ends_with('\n') {
        RecordLine::Truncated
    } else {
        RecordLine::Malformed
    }
}

fn excerpt(value: &str) -> String {
    const FIELD_BYTES: usize = 256;
    let end = value.floor_char_boundary(value.len().min(FIELD_BYTES - '…'.len_utf8()));
    let mut preview: String = value[..end]
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    if end < value.len() {
        preview.push('…');
    }
    preview
}

pub(crate) fn row_preview(line: &str) -> (String, String) {
    let issue = match decode(line) {
        RecordLine::Known(record) => {
            let id = excerpt(&record.id);
            let proof = match record.proof {
                Proof::Absent => "",
                Proof::BehavioralTest => "\nRecorded proof · behavioral-test:v1",
            };
            return (
                format!("Evidence ID · {id}"),
                format!(
                    "ID · {id}\nCommand · {}\nResult · {}\nBy · {}\nAt · {}{proof}",
                    excerpt(&record.command),
                    excerpt(&record.result),
                    excerpt(&record.by),
                    excerpt(&record.at),
                ),
            );
        }
        RecordLine::Unfamiliar => "Unfamiliar record fields",
        RecordLine::Truncated => "Truncated JSON record",
        RecordLine::Malformed => "Malformed JSON record",
    };
    (
        format!("{issue} · See source"),
        excerpt(line.trim_end_matches(['\r', '\n'])),
    )
}

pub(crate) struct Projection {
    pub(crate) text: String,
    pub(crate) issues: Vec<&'static str>,
}

pub(crate) fn project(preview: &Preview) -> Projection {
    let mut text = String::from(INTRO);
    let mut issues = Vec::new();
    if preview.lossy || preview.text.contains('\0') {
        text.push_str("\nInvalid text on this page. See Source.");
        issues.push("Invalid text");
        return Projection { text, issues };
    }
    if preview.text.is_empty() {
        text.push_str("\nThe ledger is empty.");
        issues.push("Empty ledger");
        return Projection { text, issues };
    }

    let mut partial = false;
    let mut malformed = false;
    let mut unfamiliar = false;
    for (index, line) in preview.text.split_inclusive('\n').enumerate() {
        let terminated = line.ends_with('\n');
        if (index == 0 && !preview.evidence_starts_on_line)
            || (!terminated && preview.end < preview.total)
        {
            partial = true;
            text.push_str("\nPartial record. See Source.\n");
            continue;
        }
        match decode(line) {
            RecordLine::Known(record) => {
                let _ = write!(
                    text,
                    "\nCommand: {:?}\nResult: {:?}\nBy: {:?}\nAt: {:?}\nInputs: {:?}\nEnvironment: {:?}\nFresh for (recorded seconds): {}\nExternal: {}\nID: {:?}\n",
                    record.command, record.result, record.by, record.at, record.inputs,
                    record.env, record.fresh_for, record.external, record.id,
                );
                if matches!(record.proof, Proof::BehavioralTest) {
                    text.push_str("Recorded proof · behavioral-test:v1\n");
                }
            }
            RecordLine::Unfamiliar => {
                unfamiliar = true;
                text.push_str("\nUnfamiliar record fields. See Source.\n");
            }
            RecordLine::Truncated => {
                partial = true;
                text.push_str("\nTruncated JSON record. See Source.\n");
            }
            RecordLine::Malformed => {
                malformed = true;
                text.push_str("\nMalformed JSON record. See Source.\n");
            }
        }
    }
    if malformed {
        issues.push("Malformed JSON");
    }
    if unfamiliar {
        issues.push("Unfamiliar fields");
    }
    if partial {
        issues.push("Partial record");
    }
    Projection { text, issues }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::{
        link_demo::LinkDemo,
        plant::{Collection, Plant},
        source_pages::Move,
    };
    use std::{
        fs,
        path::{Path, PathBuf},
        sync::atomic::AtomicBool,
        time::{Duration, Instant},
    };

    const LEDGER: &str = "docs/graph/plans/unit-a/evidence.jsonl";
    const VALID: &str = "{\"id\":\"a\",\"command\":\"check ▪\",\"env\":\"local\",\"inputs\":[\"file\"],\"result\":\"fail\",\"by\":\"tester\",\"fresh_for\":900,\"external\":false,\"at\":\"2026-01-02T03:04:05+00:00\"}\n";

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(label: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("cypress-evidence-{label}-{}", std::process::id()));
            fs::create_dir(&path).unwrap();
            fs::create_dir(path.join(".cypress")).unwrap();
            fs::write(path.join(".cypress/seed.json"), br#"{"seed":"cypress"}"#).unwrap();
            fs::create_dir_all(path.join("docs/graph/plans/unit-a")).unwrap();
            Self(path)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn discovers_only_owned_direct_unit_ledgers_and_rechecks_version() {
        use std::os::unix::fs::symlink;
        let scratch = Scratch::new("scope");
        let plant = Plant::open(&scratch.0).unwrap();
        let stop = AtomicBool::new(false);
        let collection = Collection::RecordedEvidence;
        let empty = plant.list_versioned_cancellable(collection, &stop).unwrap();
        assert!(empty.records.is_empty() && !empty.incomplete);
        fs::write(scratch.0.join(LEDGER), VALID).unwrap();
        for unit in ["unit-b", "unit-c", "unit-d/deeper", "nested/.cypress"] {
            fs::create_dir_all(scratch.0.join("docs/graph/plans").join(unit)).unwrap();
        }
        fs::write(
            scratch.0.join("docs/graph/plans/nested/.cypress/seed.json"),
            "{}",
        )
        .unwrap();
        for relative in [
            "docs/graph/plans/nested/evidence.jsonl",
            "docs/graph/plans/unit-d/deeper/evidence.jsonl",
            "docs/graph/plans/evidence.jsonl",
        ] {
            fs::write(scratch.0.join(relative), VALID).unwrap();
            assert!(plant.read(Path::new(relative)).is_err());
        }
        let linked = scratch.0.join("docs/graph/plans/unit-b/evidence.jsonl");
        symlink(scratch.0.join("docs/graph/plans/evidence.jsonl"), &linked).unwrap();
        let hardlink = scratch.0.join("docs/graph/plans/unit-c/evidence.jsonl");
        fs::hard_link(scratch.0.join("docs/graph/plans/evidence.jsonl"), &hardlink).unwrap();
        let list = plant.list_versioned_cancellable(collection, &stop).unwrap();
        assert!(list.incomplete);
        assert_eq!(list.records.len(), 1);
        let record = &list.records[0];
        assert_eq!(record.path, Path::new(LEDGER));
        assert_eq!(plant.read(&record.path).unwrap().text, VALID);
        fs::write(scratch.0.join(LEDGER), "replacement\n").unwrap();
        assert!(plant
            .read_segment(&record.path, 0, None, Some(record.version))
            .is_err());
        assert!(plant
            .list_versioned_cancellable(collection, &AtomicBool::new(true))
            .is_err());
    }

    #[test]
    fn behavioral_proof_is_literal_in_both_views_and_optional_on_older_records() {
        let scratch = Scratch::new("execution-proof");
        let plant = Plant::open(&scratch.0).unwrap();
        let path = Path::new(LEDGER);
        let pass = VALID.replace("\"fail\"", "\"pass\"");
        let proof = pass.replace("}\n", ",\"proof\":\"behavioral-test:v1\"}\n");
        let raw = format!("{pass}{proof}");
        fs::write(scratch.0.join(path), &raw).unwrap();
        let preview = plant.read(path).unwrap();
        assert_eq!(preview.text, raw);
        let projection = project(&preview);
        assert!(projection.issues.is_empty(), "{:?}", projection.issues);
        assert_eq!(projection.text.matches("behavioral-test:v1").count(), 1);
        assert!(row_preview(&proof).1.contains("behavioral-test:v1"));
        assert!(!row_preview(&pass).1.contains("behavioral-test:v1"));
        for bad in [
            "null",
            "true",
            r#"{"behavioral-test:v1":null}"#,
            "\"unrecognized\"",
            "\"behavioral-test:v1\",\"proof\":\"behavioral-test:v1\"",
        ] {
            let unfamiliar = proof.replace("\"behavioral-test:v1\"", bad);
            assert!(
                matches!(decode(&unfamiliar), RecordLine::Unfamiliar),
                "{bad}"
            );
        }
    }

    #[test]
    fn decoder_requires_an_object_and_checks_the_entire_rejected_line() {
        let scratch = Scratch::new("decode");
        let plant = Plant::open(&scratch.0).unwrap();
        let path = Path::new(LEDGER);
        let array = r#"["a","check","local",["file"],"fail","tester",900,false,"2026-01-02T03:04:05+00:00"]"#;
        let duplicate = VALID.replace(r#""id":"a","#, r#""id":"a","id":"b","#);
        for (line, issue, label) in [
            (
                format!("{array}\n"),
                "Unfamiliar fields",
                "Unfamiliar record fields",
            ),
            (duplicate, "Unfamiliar fields", "Unfamiliar record fields"),
            (
                "{\"unknown\":[1,]}\n".into(),
                "Malformed JSON",
                "Malformed JSON record",
            ),
            (
                "{\"unknown\":true} trailing\n".into(),
                "Malformed JSON",
                "Malformed JSON record",
            ),
            (
                "{\"unknown\":".into(),
                "Partial record",
                "Truncated JSON record",
            ),
        ] {
            fs::write(scratch.0.join(path), &line).unwrap();
            let projected = project(&plant.read(path).unwrap());
            assert_eq!(projected.issues, [issue]);
            assert_eq!(row_preview(&line).0, format!("{label} · See source"));
            assert!(!projected.text.contains("Command:"));
        }
    }

    #[test]
    fn pages_preserve_raw_bytes_and_distinguish_partial_and_unknown_rows() {
        let scratch = Scratch::new("pages");
        let unknown = VALID.replace("\"id\":\"a\",", "\"unknown\":true,\"id\":\"a\",");
        let huge = "x".repeat(9000);
        let raw = format!(
            "{}{{malformed\n{unknown}{huge}\n{VALID}{}",
            VALID.repeat(61),
            VALID.trim_end()
        );
        fs::write(scratch.0.join(LEDGER), &raw).unwrap();
        let plant = Plant::open(&scratch.0).unwrap();
        let path = Path::new(LEDGER);
        let first = plant.read(path).unwrap();
        let mut start = 0;
        let mut reconstructed = String::new();
        let mut issues = Vec::new();
        while start < raw.len() as u64 {
            let preview = plant
                .read_segment(path, start, Some(false), Some(first.version))
                .unwrap();
            assert_eq!(preview.start, start);
            assert!(preview.end > start && preview.end - start <= 8192);
            assert_eq!(
                preview.text,
                raw[preview.start as usize..preview.end as usize]
            );
            if preview.evidence_starts_on_line && start != 0 {
                assert_eq!(raw.as_bytes()[start as usize - 1], b'\n');
            }
            issues.extend(project(&preview).issues);
            reconstructed.push_str(&preview.text);
            start = preview.end;
        }
        assert_eq!(reconstructed, raw);
        for issue in ["Malformed JSON", "Unfamiliar fields", "Partial record"] {
            assert!(issues.contains(&issue), "missing {issue}");
        }
        assert!(project(&first)
            .text
            .contains("Fresh for (recorded seconds): 900"));
        let last = plant
            .read_segment(
                path,
                (raw.len() - VALID.trim_end().len()) as u64,
                None,
                Some(first.version),
            )
            .unwrap();
        let last = project(&last);
        assert!(last.issues.is_empty());
        assert!(last.text.contains("Result: \"fail\""));
        fs::write(scratch.0.join(LEDGER), "{\"command\":").unwrap();
        let unfinished = project(&plant.read(path).unwrap());
        assert_eq!(unfinished.issues, ["Partial record"]);
        assert!(unfinished.text.contains("Truncated JSON record"));
    }

    #[test]
    fn existing_reader_switches_records_and_raw_and_keeps_version_on_next_page() {
        let scratch = Scratch::new("reader");
        let body = VALID.repeat(81);
        fs::write(scratch.0.join(LEDGER), &body).unwrap();
        let plant = Plant::open(&scratch.0).unwrap();
        let ledger = plant
            .list_versioned_cancellable(Collection::RecordedEvidence, &AtomicBool::new(false))
            .unwrap()
            .records
            .pop()
            .unwrap();
        let mut demo = LinkDemo::new([plant]);
        let wait = |demo: &mut LinkDemo| {
            let deadline = Instant::now() + Duration::from_secs(2);
            loop {
                if let Some(update) = demo.poll() {
                    break update;
                }
                assert!(Instant::now() < deadline, "evidence worker did not finish");
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        demo.begin_catalog_record(0, ledger.path, ledger.version, None);
        let rows = wait(&mut demo);
        assert!(rows.source_available && !rows.source_mode);
        assert!(rows.text.contains("Result: \"fail\""));
        let window = demo.source_window().unwrap();
        assert_eq!(
            demo.toggle_source().unwrap().text,
            body[..window.end as usize]
        );
        assert!(demo.request_source_page(Move::Next, window));
        let next = wait(&mut demo);
        assert!(next.source_mode && next.source_available);
        let next_window = demo.source_window().unwrap();
        assert_eq!(next_window.start, window.end);
        assert_eq!(
            next.text,
            body[next_window.start as usize..next_window.end as usize]
        );
        assert!(demo.request_source_page(Move::Previous, next_window));
        assert_eq!(wait(&mut demo).text, body[..window.end as usize]);
        assert_eq!(demo.source_window(), Some(window));
        fs::write(scratch.0.join(LEDGER), "changed\n").unwrap();
        assert!(demo.request_source_page(Move::Next, window));
        let unavailable = wait(&mut demo);
        assert!(unavailable.preserve_view);
        assert!(unavailable.status.contains("unavailable"));
    }
}
