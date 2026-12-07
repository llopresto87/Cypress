//! Display a bounded subset of authored graph node frontmatter.

use super::catalog::{CatalogView, GraphField, GraphOrigin, Row};
use crate::plant::{Collection, Plant};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

const NODE_LIMIT: usize = 512;
const FIELD_LIMIT: usize = 128;
const RELATION_LIMIT: usize = 24;
const PREFIX_LIMIT: usize = 8192;

#[derive(Default)]
struct Node<'a> {
    id: &'a str,
    kind: &'a str,
    status: Option<&'a str>,
    details: Vec<Detail<'a>>,
}

struct Detail<'a> {
    field: &'a str,
    value: &'a str,
}

impl Detail<'_> {
    fn is_relationship(&self) -> bool {
        self.field != "owns"
    }
}

pub(super) fn display_atom(value: &str) -> Option<&str> {
    // All displayed fields are identifiers, status words, or owned fact keys.
    // Leave unfamiliar notation to the raw record instead of interpreting it.
    let value = value.trim();
    let value = if value.starts_with('"') || value.starts_with('\'') {
        value
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
            .or_else(|| {
                value
                    .strip_prefix('\'')
                    .and_then(|value| value.strip_suffix('\''))
            })?
    } else {
        value
            .split_once("  #")
            .map_or(value, |(value, _)| value)
            .trim_end()
    };
    (!value.is_empty()
        && value.len() <= FIELD_LIMIT
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_')))
    .then_some(value)
}

fn header_lines(prefix: &str) -> Option<impl Iterator<Item = &str>> {
    let source = &prefix[..prefix.floor_char_boundary(PREFIX_LIMIT.min(prefix.len()))];
    let mut lines = source.split_inclusive('\n');
    if lines.next()?.strip_suffix('\n')?.trim_end_matches('\r') != "---" {
        return None;
    }
    Some(lines)
}

pub(super) fn field(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.split_once(':')?;
    if !(value.is_empty() || value.starts_with(' '))
        || key.is_empty()
        || !key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        return None;
    }
    Some((key, value.trim()))
}

fn declared_identity(prefix: &str) -> Option<&str> {
    let mut id = None;
    let mut block_list = false;
    for line in header_lines(prefix)? {
        let line = line.strip_suffix('\n')?.trim_end_matches('\r');
        if line == "---" {
            return id;
        }
        if line.contains('\t') {
            return None;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if line.starts_with(' ') {
            if !block_list || !line.starts_with("  - ") {
                return None;
            }
            continue;
        }
        // Every top-level key must use the flat mapping syntax. Quoted,
        // explicit and merge keys could otherwise introduce a second ID.
        let (key, value) = field(line)?;
        block_list = value.is_empty();
        if key == "id" {
            if id.is_some() {
                return None;
            }
            id = display_atom(value).filter(|id| id.bytes().any(|byte| byte.is_ascii_alphabetic()));
            id?;
        }
    }
    None
}

fn in_node_scope(path: &Path) -> bool {
    path.parent() == Some(Path::new("docs/graph/nodes"))
        && path.extension().is_some_and(|extension| extension == "md")
        && path
            .file_name()
            .is_some_and(|name| name != "index.md" && !name.as_encoded_bytes().starts_with(b"_"))
}

fn parse(prefix: &str) -> Option<Node<'_>> {
    let mut node = Node::default();
    let mut seen = BTreeSet::new();
    let mut list_key = None;
    for line in header_lines(prefix)? {
        let line = line.strip_suffix('\n')?.trim_end_matches('\r');
        if line == "---" {
            return (!node.id.is_empty() && !node.kind.is_empty()).then_some(node);
        }
        if line.contains('\t') {
            return None;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if line.starts_with(char::is_whitespace) {
            let item = line.strip_prefix("  - ")?;
            let field = list_key?;
            if matches!(field, "owns" | "requires" | "peers" | "composes") {
                if node.details.len() >= RELATION_LIMIT {
                    return None;
                }
                node.details.push(Detail {
                    field,
                    value: display_atom(item)?,
                });
            }
            continue;
        }
        let (key, value) = field(line)?;
        if !seen.insert(key) {
            return None;
        }
        list_key = None;
        match key {
            "id" => node.id = display_atom(value)?,
            "kind" => node.kind = display_atom(value)?,
            "status" => node.status = Some(display_atom(value)?),
            "superseded_by" => {
                if node.details.len() >= RELATION_LIMIT {
                    return None;
                }
                node.details.push(Detail {
                    field: key,
                    value: display_atom(value)?,
                });
            }
            "owns" | "requires" | "peers" | "composes" => {
                if value.is_empty() {
                    list_key = Some(key);
                } else if value != "[]" {
                    return None;
                }
            }
            _ if value.is_empty() => list_key = Some(key),
            _ if value.starts_with(['&', '*', '{', '|', '>', '!']) => return None,
            _ => {}
        }
    }
    None
}

fn check_active(cancel: &AtomicBool) -> io::Result<()> {
    if cancel.load(Ordering::Acquire) {
        return Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "Graph catalog cancelled",
        ));
    }
    Ok(())
}

pub(super) fn load(plant: &Plant, cancel: &AtomicBool) -> io::Result<CatalogView> {
    let catalog = plant.list_versioned_cancellable(Collection::Nodes, cancel)?;
    let records = catalog.records;
    let mut identity_incomplete = catalog.incomplete;
    let mut inputs = Vec::new();
    let mut inspected = 0;
    for record in &records {
        check_active(cancel)?;
        if !in_node_scope(&record.path) {
            inputs.push(None);
            continue;
        }
        if inspected >= NODE_LIMIT {
            inputs.push(None);
            identity_incomplete = true;
            continue;
        }
        inspected += 1;
        let segment = plant.read_segment(&record.path, 0, None, Some(record.version));
        let input = segment.ok().filter(|preview| {
            plant
                .validate_document_version(&record.path, record.version)
                .is_ok()
                && preview.text.is_char_boundary(preview.valid_prefix_bytes)
        });
        inputs.push(input.map(|mut preview| {
            // Invalid bytes in the document body do not hide an already
            // complete, valid UTF-8 header.
            preview.text.truncate(preview.valid_prefix_bytes);
            preview.text
        }));
    }
    let mut nodes = Vec::new();
    let mut targets = BTreeMap::new();
    let mut incomplete = catalog.incomplete;
    for (index, input) in inputs.iter().enumerate() {
        check_active(cancel)?;
        if !in_node_scope(&records[index].path) {
            nodes.push((None, None));
            continue;
        }
        let identity = input.as_deref().and_then(declared_identity);
        let node = input.as_deref().and_then(parse);
        if let Some(id) = identity {
            targets
                .entry(id)
                .and_modify(|entry| *entry = None)
                .or_insert(Some(index));
        } else {
            identity_incomplete = true;
        }
        incomplete |= node.is_none();
        nodes.push((identity, node));
    }
    incomplete |= identity_incomplete;
    let can_resolve = !identity_incomplete;
    let mut rows = Vec::new();
    for (index, record) in records.iter().enumerate() {
        check_active(cancel)?;
        let (identity, node) = &nodes[index];
        let duplicate = identity.is_some_and(|id| targets.get(id) == Some(&None));
        incomplete |= duplicate;
        let Some(node) = node.as_ref() else {
            let name = record.path.file_name().unwrap_or(record.path.as_os_str());
            let name = name.to_string_lossy().replace(char::is_control, " ");
            let reason = if duplicate {
                "duplicate ID · metadata unavailable"
            } else if in_node_scope(&record.path) {
                "metadata unavailable"
            } else {
                "reference file"
            };
            rows.push(Row::graph(
                record.path.clone(),
                format!("{name} · {reason}"),
                Some(record.version),
            ));
            continue;
        };
        let mut label = format!("{} · {}", node.id, node.kind);
        if let Some(status) = node.status {
            label.push_str(" · ");
            label.push_str(status);
        }
        if duplicate {
            label.push_str(" · duplicate ID");
        }
        rows.push(Row::graph(record.path.clone(), label, Some(record.version)));
        let mut occurrences = BTreeMap::new();
        for detail in &node.details {
            let occurrence = occurrences.entry((detail.field, detail.value)).or_insert(0);
            *occurrence += 1;
            let mut label = format!("  {} · {}", detail.field, detail.value);
            let mut target = None;
            if detail.is_relationship() {
                match (can_resolve, targets.get(detail.value)) {
                    (_, Some(None)) => label.push_str(" (ambiguous target)"),
                    (true, Some(Some(index))) => target = records.get(*index),
                    (true, None) => label.push_str(" (outside loaded nodes)"),
                    (false, _) => label.push_str(" (identity scope incomplete)"),
                }
            }
            let (path, version) = target.map_or_else(
                || (Default::default(), None),
                |record| (record.path.clone(), Some(record.version)),
            );
            let mut row = Row::graph(path, label, version);
            row.graph_field = match detail.field {
                "requires" => Some(GraphField::Requires),
                "peers" => Some(GraphField::Peers),
                "composes" => Some(GraphField::Composes),
                "superseded_by" => Some(GraphField::SupersededBy),
                "owns" => Some(GraphField::Owns),
                _ => None,
            };
            row.graph_origin = Some(GraphOrigin {
                path: record.path.clone(),
                version: record.version,
                occurrence: *occurrence,
            });
            rows.push(row);
        }
    }
    Ok(CatalogView::ready(rows, incomplete))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    #[test]
    fn reads_only_recorded_scalar_and_list_fields() {
        let authored = "---\r\nid: subsystem.work\r\nkind: subsystem\r\nstatus: 'active'\r\n\
            owns:\r\n  - terminal.focus\r\nrequires:\r\n  - platform.terminal\r\n\
            peers: []\r\ncomposes:\r\n  - expertise.rust\r\nsuperseded_by: subsystem.next\r\n\
            load_when:\r\n  - \"editing crates/**\"\r\n---\r\nstatus: rejected\r\n";
        let node = parse(authored).unwrap();
        assert_eq!(
            (node.id, node.kind, node.status),
            ("subsystem.work", "subsystem", Some("active"))
        );
        let details = node
            .details
            .iter()
            .map(|detail| (detail.field, detail.value))
            .collect::<Vec<_>>();
        assert_eq!(
            details,
            [
                ("owns", "terminal.focus"),
                ("requires", "platform.terminal"),
                ("composes", "expertise.rust"),
                ("superseded_by", "subsystem.next"),
            ]
        );
    }

    #[test]
    fn unsupported_metadata_stays_unavailable() {
        for unsupported in [
            "id: another",
            "status:active",
            "requires:# unsupported",
            "title:\tambiguous",
            "owns: [work.focus]",
            "owns: # owned facts\n  - terminal.focus",
            "requires:\n  - *outside",
            "status: >\n  open",
            "title: >\n  title",
            "title:\n  nested: title",
            "id: bad\u{202e}",
            "requires:\n - bad.indent",
        ] {
            let text = format!("---\nid: work\nkind: root\n{unsupported}\n---\n");
            assert!(parse(&text).is_none(), "{unsupported}");
        }
        let oversized = format!(
            "---\nid: work\nkind: root\n# {}\n---\n",
            "x".repeat(PREFIX_LIMIT)
        );
        assert!(parse(&oversized).is_none());
        let oversized = format!(
            "---\nid: work\nkind: root\nrequires:\n{}---\n",
            "  - work\n".repeat(RELATION_LIMIT + 1)
        );
        assert!(parse(&oversized).is_none());
    }

    #[test]
    fn quoted_identifiers_do_not_accept_trailing_comments() {
        for authored in ["'node'  # comment", "\"node\"  # comment"] {
            let input = format!("---\nid: {authored}\nkind: root\n---\n");
            assert!(declared_identity(&input).is_none());
            assert!(parse(&input).is_none());
        }
        for authored in ["'node'", "\"node\"", "node  # comment"] {
            let input = format!("---\nid: {authored}\nkind: root\n---\n");
            assert_eq!(declared_identity(&input), Some("node"));
            assert_eq!(parse(&input).unwrap().id, "node");
        }
    }

    #[test]
    fn identity_scan_refuses_hidden_or_malformed_ids() {
        for lines in [
            "id: another",
            "'id': another",
            "id:another",
            "  id: another",
            "<<: *hidden",
            "? id\n: another",
            "title:\tbad",
        ] {
            let input = format!("---\nid: first\nkind: root\n{lines}\n---\n");
            assert!(declared_identity(&input).is_none());
        }
        let raw_only = "---\nid: declared\nkind: root\nrequires: [unsupported]\n---\n";
        assert!(parse(raw_only).is_none());
        assert_eq!(declared_identity(raw_only), Some("declared"));
    }

    #[test]
    fn relationship_targets_are_version_bound_and_ambiguity_fails_closed() {
        let base = std::env::temp_dir().canonicalize().unwrap();
        let fixture = crate::dynamic_panes::SyntheticProjects::create_in(&base).unwrap();
        let root = fixture
            .path(crate::dynamic_panes::ProjectId::Alpha)
            .unwrap();
        let directory = root.join("docs/graph/nodes");
        fs::create_dir_all(&directory).unwrap();
        fs::create_dir_all(root.join(".cypress")).unwrap();
        fs::write(root.join(".cypress/seed.json"), r#"{"seed":"cypress"}"#).unwrap();
        fs::write(
            directory.join("a.md"),
            "---\nid: a\nkind: root\nrequires:\n  - b\n---\n",
        )
        .unwrap();
        let target_path = Path::new("docs/graph/nodes/b.md");
        let target = root.join(target_path);
        fs::write(&target, "---\nid: b\nkind: subsystem\n---\n").unwrap();
        let plant = Plant::open(root).unwrap();
        let cancel = AtomicBool::new(false);
        let catalog = load(&plant, &cancel).unwrap();
        let focused = catalog.focus_graph(0).unwrap();
        let edge = &focused.visible()[2];
        assert_eq!(
            focused.visible()[1].graph_label.as_deref(),
            Some("requires")
        );
        assert!(!edge.detail_only);
        assert_eq!(edge.path, target_path);
        let version = edge.version.unwrap();
        let origin = edge.graph_origin.clone().unwrap();
        let mut reader = crate::link_demo::LinkDemo::new([plant.clone()]);
        fn receive(reader: &mut crate::link_demo::LinkDemo) -> crate::link_demo::ReaderUpdate {
            use std::time::{Duration, Instant};
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                if let Some(update) = reader.poll() {
                    return update;
                }
                assert!(Instant::now() < deadline, "Reader did not complete");
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        let source = Some((origin.path.clone(), origin.version));
        reader.begin_catalog_record(0, edge.path.clone(), version, source.clone());
        assert!(!receive(&mut reader)
            .status
            .contains("Relationship source changed"));
        fs::write(root.join(&origin.path), "---\nid: a\nkind: root\n---\n").unwrap();
        reader.begin_catalog_record(0, edge.path.clone(), version, source);
        let rejected = receive(&mut reader);
        assert!(
            rejected.text.contains("Relationship source changed")
                || rejected.status.contains("Relationship source changed")
        );
        fs::write(
            root.join(&origin.path),
            "---\nid: a\nkind: root\nrequires:\n  - b\n---\n",
        )
        .unwrap();
        fs::write(&target, "---\nid: b\nkind: subsystem\nstatus: open\n---\n").unwrap();
        assert!(plant
            .read_segment(target_path, 0, None, Some(version))
            .is_err());

        fs::write(
            directory.join("duplicate.md"),
            "---\nid: unrelated\nkind: subsystem\nrequires: [unsupported]\n---\n",
        )
        .unwrap();
        fs::write(directory.join("_reference.md"), "Outside identity scope").unwrap();
        let display = load(&plant, &cancel).unwrap();
        let edge = display
            .visible()
            .iter()
            .find(|row| row.graph_origin.is_some())
            .unwrap();
        assert_eq!(edge.path, target_path);
        assert!(edge.version.is_some());
        fs::remove_file(directory.join("_reference.md")).unwrap();

        fs::write(
            directory.join("duplicate.md"),
            "---\nid: b\nkind: subsystem\nrequires: [unsupported]\n---\n",
        )
        .unwrap();
        let catalog = load(&plant, &cancel).unwrap();
        assert!(catalog.visible()[1].detail_only);
        assert!(catalog.visible()[1]
            .graph_label
            .as_deref()
            .unwrap()
            .contains("ambiguous"));

        fs::write(directory.join("duplicate.md"), "unsupported frontmatter").unwrap();
        let catalog = load(&plant, &cancel).unwrap();
        assert!(catalog.visible()[1].detail_only);
        let raw = &catalog.visible()[3];
        assert!(!raw.detail_only);
        assert!(raw
            .graph_label
            .as_deref()
            .unwrap()
            .contains("metadata unavailable"));
        cancel.store(true, Ordering::Release);
        assert!(
            matches!(load(&plant, &cancel), Err(error) if error.kind() == io::ErrorKind::Interrupted)
        );
        fs::remove_dir_all(root.join("docs")).unwrap();
        fs::remove_dir_all(root.join(".cypress")).unwrap();
    }
}
