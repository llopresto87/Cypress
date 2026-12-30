//! Preference round trips for SSH targets (SPEC-0003) and the two
//! optional settings SPEC-0002 adds to `appearance`: the
//! multiline-paste warning (`confirm_multiline_paste`, PASTE_WARNING_CHOICE_IS_KEPT_ACROSS_A_RESTART)
//! and the terminal bars' height (`pane_bar_height`, PANE_BAR_HEIGHT_CHOICE_IS_KEPT_ACROSS_A_RESTART).
//! Each is written only while it differs from the default, every other
//! writer keeps it, and only its one exact value reads as set (§7.4
//! PASTE_WARNING_CHOICE_LOST_ON_A_REWRITE, classes 2 and 6).

use super::super::Registry;
use super::*;
use std::fs;

fn store(name: &str) -> io::Result<(crate::dynamic_panes::SyntheticProjects, PathBuf, Preferences)> {
    let scratch = crate::dynamic_panes::SyntheticProjects::create_in(&std::env::temp_dir().canonicalize()?)?;
    let directory = scratch.working_directory(false)?.join(name);
    let store = Preferences::open_at(&directory)?;
    store.save_window((1180, 800), None)?;
    Ok((scratch, directory, store))
}

fn raw(directory: &Path) -> io::Result<Value> {
    serde_json::from_slice(&fs::read(directory.join(NAME))?).map_err(io::Error::other)
}

/// Put `value` under `appearance.<key>` in the saved file, as a build that
/// writes it (or a hand edit) would leave it.
fn seed(directory: &Path, key: &str, value: Value) -> io::Result<()> {
    let mut document = raw(directory)?;
    document["appearance"][key] = value;
    fs::write(directory.join(NAME), serde_json::to_vec(&document)?)
}

#[test]
fn ssh_preferences_preserve_remote_identity() -> io::Result<()> {
    let (_scratch, directory, store) = store("ssh-folders")?;
    let other = Preferences::open_at(&directory)?;
    let before = other.load()?;
    assert!(before.schema_version < 9);
    let target = json!({
        "kind": "bookmark", "destination": "dev@build-box",
        "folder": "/srv/team's $draft/é", "program": "codex"
    });
    let mut pane = target.clone();
    pane["session"] = json!("cw-0123456789abcdef0123456789abcdef");
    let leaf = json!({"ssh": pane});
    let layout = json!({
        "revision": 0, "nodes": [leaf], "selected": 0,
        "cwds": [[0, directory]], "sessions": [[0, {"harness": "codex", "continue": true}]]
    });

    // Saving the first remote pane upgrades a local file, even without a list row.
    let remote = LayoutRevision::decode(&layout).expect("a valid SSH pane must be restorable");
    store.save_window(None, Some(LayoutEdit {
        expected_revision: before.layout.revision, saved: remote.saved,
    }))?;
    let saved = raw(&directory)?;
    assert_eq!(saved["version"], 9);
    assert!(supported_version(&saved, 8).is_err());
    let restored = other.load()?.layout.saved.restore()?;
    assert_eq!(restored.consoles.len(), 1);
    assert!(restored.terminals.is_empty() && restored.cwds.is_empty() && restored.sessions.is_empty());
    assert!(other.save_window(None, Some(LayoutEdit {
        expected_revision: before.layout.revision, saved: before.layout.saved,
    })).is_err(), "a stale window replaced the SSH pane");
    assert_eq!(raw(&directory)?["layout"]["nodes"], json!([leaf]));

    let write = |document: &Value| fs::write(directory.join(NAME), serde_json::to_vec(document)?);
    let mut document = saved.clone();
    let mut row = target.clone();
    row["program"] = json!("shell"); // A changed row cannot retarget the saved pane.
    row["name"] = json!("Orchard");
    row["pinned"] = json!(true);
    row["last_opened"] = json!(1_700_000_000);
    let mut invalid = Vec::new();
    for (field, bad) in [
        ("destination", "-oProxyCommand=x"), ("destination", "dev@@host"),
        ("destination", "host:2222"), ("destination", "a\u{2028}b\u{2029}c"),
        ("folder", "relative"), ("folder", "/a\r\nb"), ("folder", "/a\u{85}b"),
        ("kind", "Project"), ("program", "Codex"), ("program", "xcodex"),
        ("program", "codex --help"),
    ] {
        let mut bad_row = target.clone();
        bad_row[field] = json!(bad);
        invalid.push(bad_row);
    }
    let mut missing = target.clone();
    missing.as_object_mut().unwrap().remove("program");
    invalid.push(missing);
    for (field, value) in [("destination", "x".repeat(256)), ("folder", format!("/{}", "é".repeat(512)))] {
        let mut too_long = target.clone();
        too_long[field] = json!(value);
        invalid.push(too_long);
    }
    let mut rows = invalid.clone();
    rows.extend([row.clone(), row.clone()]);
    document["ssh_folders"] = json!(rows);
    write(&document)?;
    other.save_window((1000, 700), None)?;
    let merged = raw(&directory)?;
    assert_eq!(merged["ssh_folders"], json!([row]), "keep only the valid, distinct row");
    assert_eq!(merged["layout"]["nodes"], json!([leaf]));

    // Invalid leaves quarantine the layout. Never reinterpret one as a local pane.
    for bad in invalid {
        let mut broken = bad;
        broken["session"] = pane["session"].clone();
        document["layout"]["nodes"] = json!([{"ssh": broken}]);
        write(&document)?;
        assert!(store.load()?.layout_damaged, "accepted SSH pane {broken}");
    }
    for session in ["cw-ABCDEF0123456789abcdef0123456789", "cw-1234", "cw-0123456789abcdef0123456789abcdef0"] {
        document["layout"]["nodes"] = json!([leaf]);
        document["layout"]["nodes"][0]["ssh"]["session"] = json!(session);
        write(&document)?;
        assert!(store.load()?.layout_damaged, "accepted session {session}");
    }
    for nodes in [
        json!([{"ssh": pane, "terminal": true}]),
        json!([{"ssh": pane, "project": null}]),
        json!([{"ssh": target}]),
        json!([{"split": "vertical", "ratio": 5000}, leaf, leaf]),
    ] {
        document["layout"]["nodes"] = nodes.clone();
        write(&document)?;
        assert!(store.load()?.layout_damaged, "accepted ambiguous layout {nodes}");
    }
    document["layout"] = json!({
        "revision": 2, "nodes": [leaf], "selected": 0,
        "workspaces": [{"name": "Second", "nodes": [leaf], "selected": 0}]
    });
    write(&document)?;
    assert!(store.load()?.layout_damaged, "reused a pane session across workspaces");
    other.save_appearance(AppearanceEdit::Theme(Theme::Light))?;
    assert_eq!(raw(&directory)?["layout"]["unavailable"], true);
    assert_eq!(raw(&directory)?["ssh_folders"], json!([row]));

    let mut empty = saved;
    empty["layout"] = json!({"revision": 3, "nodes": [], "selected": null});
    write(&empty)?;
    store.save_window((1100, 700), None)?;
    assert_eq!(raw(&directory)?["version"], 9, "downgraded after the last SSH pane closed");
    Ok(())
}

#[test]
fn ssh_regression_stale_edits_cannot_restore_a_removed_or_replaced_row() -> io::Result<()> {
    use ssh::{Edit, Kind, Program, Row, Target};

    let (_scratch, directory, first) = store("ssh-stale")?;
    let second = Preferences::open_at(&directory)?;
    let target = Target {
        kind: Kind::Bookmark,
        destination: "dev@build-box".into(),
        folder: "/srv/orchard".into(),
        program: Program::Shell,
    };
    first.save_ssh(Edit::Add(Row::new(target.clone())))?;
    let stale = second.load()?.ssh_folders.remove(0).target;
    first.save_ssh(Edit::Remove(target.clone()))?;
    let replacement = Row::new(Target { program: Program::Codex, ..target });
    for expected in [vec![], vec![replacement]] {
        if let Some(row) = expected.first() {
            first.save_ssh(Edit::Add(row.clone()))?;
        }
        for edit in [
            Edit::Touch(stale.clone(), 42),
            Edit::Rename(stale.clone(), "Old orchard".into()),
            Edit::Pin(stale.clone(), true),
            Edit::Remove(stale.clone()),
        ] {
            // Either refusal or a no-op is safe, provided the disk state survives.
            let _ = second.save_ssh(edit.clone());
            assert_eq!(first.load()?.ssh_folders, expected, "stale {edit:?}");
        }
    }
    Ok(())
}

#[test]
fn ssh_regression_changes_from_two_windows_merge_by_field() -> io::Result<()> {
    use ssh::{Edit, Kind, Program, Row, Target};

    let (_scratch, directory, first) = store("ssh-merge")?;
    let second = Preferences::open_at(&directory)?;
    let row = Row::new(Target {
        kind: Kind::Project,
        destination: "dev@build-box".into(),
        folder: "/srv/orchard".into(),
        program: Program::Shell,
    });
    first.save_ssh(Edit::Add(row.clone()))?;
    let stale = second.load()?.ssh_folders.remove(0).target;
    let name = "New orchard".to_owned();
    first.save_ssh(Edit::Rename(row.target.clone(), name.clone()))?;
    second.save_ssh(Edit::Pin(stale, true))?;
    first.save_ssh(Edit::Touch(row.target.clone(), 42))?;
    assert_eq!(
        second.load()?.ssh_folders,
        [Row { name, pinned: true, last_opened: 42, ..row }]
    );
    Ok(())
}

#[test]
fn the_paste_warning_is_saved_true_while_on_omitted_while_off_and_only_json_true_reads_on() -> io::Result<()> {
    let (_scratch, directory, store) = store("paste-warning")?;
    assert!(!store.load()?.appearance.confirm_multiline_paste, "a fresh file reads the warning on");
    store.save_appearance(AppearanceEdit::ConfirmMultilinePaste(true))?;
    assert_eq!(raw(&directory)?["appearance"]["confirm_multiline_paste"], json!(true),
        "switching the warning on did not save `true`");
    assert!(Preferences::open_at(&directory)?.load()?.appearance.confirm_multiline_paste,
        "the saved warning did not read as on after a restart");
    store.save_appearance(AppearanceEdit::ConfirmMultilinePaste(false))?;
    assert!(raw(&directory)?["appearance"].get("confirm_multiline_paste").is_none(),
        "switching the warning off left the key in the file");
    for (value, on) in [(json!(true), true), (json!("true"), false), (json!(1), false),
                        (json!(null), false), (json!(false), false), (json!([true]), false)] {
        seed(&directory, "confirm_multiline_paste", value.clone())?;
        assert_eq!(store.load()?.appearance.confirm_multiline_paste, on,
            "`confirm_multiline_paste: {value}` read as {}", if on { "off" } else { "on" });
    }
    Ok(())
}

#[test]
fn the_terminal_bar_is_saved_half_while_half_omitted_while_full_and_only_half_reads_half() -> io::Result<()> {
    let (_scratch, directory, store) = store("pane-bar-height")?;
    assert!(!store.load()?.appearance.pane_bar_half, "a fresh file reads the terminal bar as Half");
    store.save_appearance(AppearanceEdit::PaneBarHalf(true))?;
    assert_eq!(raw(&directory)?["appearance"]["pane_bar_height"], json!("half"),
        "choosing Half did not save \"half\"");
    assert!(Preferences::open_at(&directory)?.load()?.appearance.pane_bar_half,
        "the saved Half did not read as Half after a restart");
    store.save_appearance(AppearanceEdit::PaneBarHalf(false))?;
    assert!(raw(&directory)?["appearance"].get("pane_bar_height").is_none(),
        "choosing Full left the key in the file");
    for (value, half) in [(json!("half"), true), (json!("Half"), false), (json!("full"), false),
                          (json!(true), false), (json!(29), false), (json!(null), false)] {
        seed(&directory, "pane_bar_height", value.clone())?;
        assert_eq!(store.load()?.appearance.pane_bar_half, half,
            "`pane_bar_height: {value}` read as {}", if half { "Full" } else { "Half" });
    }
    // The retired top bar height means nothing to the terminal bars.
    store.save_appearance(AppearanceEdit::PaneBarHalf(false))?;
    seed(&directory, "top_bar_height", json!("half"))?;
    assert!(!store.load()?.appearance.pane_bar_half, "a saved `top_bar_height` read as a terminal bar height");
    Ok(())
}

#[test]
fn every_other_preference_writer_keeps_the_paste_warning_and_the_pane_bar_height() -> io::Result<()> {
    let (scratch, directory, store) = store("other-writers")?;
    let folder = scratch.working_directory(false)?.join("orchard-demo");
    fs::create_dir(&folder)?;
    let mut registry = Registry::default();
    registry.register(&folder, |_, _| Ok(()))?;
    let writers: [(&str, &dyn Fn() -> io::Result<()>); 6] = [
        ("save_window", &|| store.save_window((1000, 700), None)),
        ("save_project", &|| store.save_project(registry.get(0).unwrap())),
        ("save_launcher", &|| store.save_launcher(LauncherRecord::new(folder.clone()))),
        ("save_bookmark", &|| store.save_bookmark(BookmarkEdit::Upsert(
            bookmark_prefs::BookmarkRecord::new(folder.join("notes.md"), 1_700_000_000)))),
        ("save_shortcuts", &|| store.save_shortcuts(vec![("console.split-right".into(), "Ctrl+Alt+R".into())])),
        ("save_appearance (another edit)", &|| store.save_appearance(AppearanceEdit::Theme(Theme::Light))),
    ];
    let mut dropped = Vec::new();
    for (writer, write) in writers {
        seed(&directory, "confirm_multiline_paste", json!(true))?;
        seed(&directory, "pane_bar_height", json!("half"))?;
        write()?;
        let appearance = &raw(&directory)?["appearance"];
        if appearance["confirm_multiline_paste"] != json!(true) {
            dropped.push(format!("{writer} dropped confirm_multiline_paste"));
        }
        if appearance["pane_bar_height"] != json!("half") {
            dropped.push(format!("{writer} dropped pane_bar_height"));
        }
    }
    assert!(dropped.is_empty(), "a preference write lost a saved choice:\n{}", dropped.join("\n"));
    Ok(())
}

/// The paste half of the row above on its own, so the terminal bar's height
/// cannot hide a writer that drops the warning, and with
/// the two forget writers that row leaves out (security's re-check of GREEN
/// 51, class 2). Each writer runs on a freshly seeded file after its own
/// precondition; a forget writer that removes nothing never writes, so it
/// counts as failed rather than as keeping the key.
#[test]
fn every_other_preference_writer_keeps_the_paste_warning() -> io::Result<()> {
    let (scratch, directory, store) = store("paste-writers")?;
    let folder = scratch.working_directory(false)?.join("orchard-demo");
    let gone = scratch.working_directory(false)?.join("orchard-gone");
    fs::create_dir(&folder)?;
    fs::create_dir(&gone)?;
    let mut registry = Registry::default();
    let (kept, _) = registry.register(&folder, |_, _| Ok(()))?;
    let (lost, _) = registry.register(&gone, |_, _| Ok(()))?;
    let (kept, lost) = (registry.get(kept).unwrap(), registry.get(lost).unwrap());
    let ready = || -> io::Result<()> { Ok(()) };
    let removed_one = |removed: usize| if removed == 1 { Ok(()) } else {
        Err(io::Error::other(format!("removed {removed} projects, not the one it was given")))
    };
    let writers: [(&str, &dyn Fn() -> io::Result<()>, &dyn Fn() -> io::Result<()>); 8] = [
        ("save_window", &ready, &|| store.save_window((1000, 700), None)),
        ("save_project", &ready, &|| store.save_project(kept)),
        ("save_launcher", &ready, &|| store.save_launcher(LauncherRecord::new(folder.clone()))),
        ("save_bookmark", &ready, &|| store.save_bookmark(BookmarkEdit::Upsert(
            bookmark_prefs::BookmarkRecord::new(folder.join("notes.md"), 1_700_000_000)))),
        ("save_shortcuts", &ready, &|| store.save_shortcuts(vec![("console.split-right".into(), "Ctrl+Alt+R".into())])),
        ("save_appearance (another edit)", &ready, &|| store.save_appearance(AppearanceEdit::Theme(Theme::Light))),
        ("forget_unavailable", &|| { store.save_project(lost)?; fs::remove_dir(&gone) },
            &|| removed_one(store.forget_unavailable()?)),
        ("forget_project", &|| store.save_project(kept),
            &|| store.forget_project(store.prepare_forget(kept.path.clone(), kept.persistent_identity()?)?, None)
                .map(drop)),
    ];
    let mut dropped = Vec::new();
    for (writer, prepare, write) in writers {
        prepare()?;
        seed(&directory, "confirm_multiline_paste", json!(true))?;
        if let Err(error) = write() {
            dropped.push(format!("{writer} did not write: {error}"));
        } else if raw(&directory)?["appearance"]["confirm_multiline_paste"] != json!(true) {
            dropped.push(format!("{writer} dropped confirm_multiline_paste"));
        }
    }
    assert!(dropped.is_empty(), "a preference write lost the paste warning:\n{}", dropped.join("\n"));
    Ok(())
}
