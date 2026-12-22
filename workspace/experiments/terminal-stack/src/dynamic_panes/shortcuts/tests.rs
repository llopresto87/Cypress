use super::*;

fn chord(c: char, mods: Mods) -> Binding {
    Binding::new(Key::from_char(c), mods).unwrap()
}

fn named(key: Key, mods: Mods) -> Binding {
    Binding::new(key, mods).unwrap()
}

const ANY: Context = Context { arrangement_enabled: true, arranging: true };

#[test]
fn ids_are_unique_and_every_default_is_distinct_and_canonical() {
    for (index, spec) in SPECS.iter().enumerate() {
        assert!(SPECS[index + 1..].iter().all(|other| other.id != spec.id), "{}", spec.id);
        assert!(
            spec.default.is_none() || SPECS[index + 1..].iter().all(|other| other.default != spec.default),
            "{} shares its default",
            spec.id
        );
        if let Some(default) = spec.default {
            assert_eq!(Binding::parse(&default.text()), Some(default), "{}", spec.id);
        }
    }
    // Every customizable default passes the rules it will be held to.
    let table = Table::default();
    for spec in SPECS.iter().filter(|spec| customizable(spec)) {
        if let Some(default) = spec.default {
            assert_eq!(validate(default, spec.id, &table), Ok(()), "{}", spec.id);
        }
    }
}

#[test]
fn every_group_has_rows_and_every_command_row_resolves_to_its_command() {
    for group in Group::ALL {
        assert!(SPECS.iter().any(|spec| spec.group == group), "{group:?}");
    }
    let table = Table::default();
    for spec in SPECS {
        if let Target::Command(command, _) = spec.target {
            let Some(b) = spec.default else { continue };
            assert_eq!(table.resolve(b.key(), b.mods.to_state(), ANY), Some(command), "{}", spec.id);
        }
    }
}

#[test]
fn ctrl_shift_v_is_the_paste_row_on_linux_unless_a_command_holds_it() {
    // STOPPED_PANE_ANSWERS_BUILT_IN_CHORDS: a stopped pane says why from this row.
    let v = chord('v', Mods::CTRL_SHIFT);
    let row = |table: &Table| table.builtin_row(v.key(), v.mods.to_state()).map(|spec| spec.id);
    assert_eq!(row(&Table::default()), LINUX.then_some("clipboard.paste"));
    let bound = Table { overrides: vec![("console.split-vertical", Some(v))] };
    assert_eq!(row(&bound), None);
}

/// Every class the rules refuse, one test each, on both platforms where the
/// rule differs.
mod validation {
    use super::*;

    fn check(binding: Binding, mac: bool) -> Result<(), Reason> {
        rules::validate_on(binding, "console.close", &Table::default(), mac)
    }

    #[test]
    fn a_bare_key_or_shift_with_a_key_types_text() {
        for mac in [false, true] {
            assert_eq!(check(chord('k', Mods::NONE), mac), Err(Reason::Typing));
            assert_eq!(check(chord('K', Mods::SHIFT), mac), Err(Reason::Typing));
            assert_eq!(check(named(Key::Home, Mods::SHIFT), mac), Err(Reason::Typing));
            assert_eq!(check(named(Key::F5, Mods::NONE), mac), Err(Reason::Typing));
        }
    }

    #[test]
    fn plain_ctrl_is_a_control_code() {
        for c in ['c', 'd', 'z', 'r', 'a', 'e', 'l', 'w', 'u', 'k'] {
            assert_eq!(check(chord(c, Mods::CTRL), false), Err(Reason::ControlCode), "{c}");
            assert_eq!(check(chord(c, Mods::CTRL), true), Err(Reason::ControlCode), "{c}");
        }
        assert_eq!(check(named(Key::Left, Mods::CTRL), false), Err(Reason::ControlCode));
    }

    #[test]
    fn alt_or_option_is_meta() {
        for mac in [false, true] {
            assert_eq!(check(chord('b', Mods::ALT), mac), Err(Reason::Meta));
            assert_eq!(check(chord('b', Mods::ALT.with(Mods::SHIFT)), mac), Err(Reason::Meta));
            assert_eq!(check(named(Key::F4, Mods::ALT), mac), Err(Reason::Meta));
        }
    }

    #[test]
    fn ctrl_alt_is_altgr() {
        assert_eq!(check(chord('q', Mods::CTRL.with(Mods::ALT)), false), Err(Reason::CtrlAlt));
        assert_eq!(check(named(Key::F2, Mods::CTRL.with(Mods::ALT)), false), Err(Reason::CtrlAlt));
        assert_eq!(check(chord('q', Mods::CTRL.with(Mods::ALT).with(Mods::SHIFT)), false), Err(Reason::CtrlAlt));
    }

    #[test]
    fn editing_keys_stay_with_the_terminal_with_any_modifier() {
        for key in [Key::Escape, Key::Enter, Key::KPEnter, Key::Tab, Key::BackSpace, Key::from_char(' ')] {
            for mods in [Mods::CTRL_SHIFT, Mods::CMD, Mods::SHIFT, Mods::CTRL] {
                assert_eq!(check(named(key, mods), true), Err(Reason::EditingKey), "{key:?} {mods:?}");
            }
        }
    }

    #[test]
    fn the_clipboard_chords_are_refused() {
        let (copy, paste) = if cfg!(target_os = "macos") {
            (chord('c', Mods::CMD), chord('v', Mods::CMD))
        } else {
            (chord('c', Mods::CTRL_SHIFT), named(Key::Insert, Mods::SHIFT))
        };
        let mac = cfg!(target_os = "macos");
        assert_eq!(check(copy, mac), Err(Reason::Clipboard));
        assert_eq!(check(paste, mac), Err(Reason::Clipboard));
        // The registry lists the same chords main.rs acts on.
        for (id, b) in [("clipboard.copy", copy), ("clipboard.paste", paste)] {
            assert_eq!(spec(id).unwrap().default, Some(b));
            assert!(
                crate::clipboard_copy_shortcut(b.key(), b.mods.to_state())
                    || crate::clipboard_paste_shortcut(b.key(), b.mods.to_state()),
                "{id}"
            );
        }
    }

    #[test]
    fn the_system_keeps_its_chords() {
        // Elsewhere Super belongs to the desktop.
        assert_eq!(check(chord('k', Mods::CMD), false), Err(Reason::System));
        // macOS: quit, hide, minimize, Spotlight, screenshots, lock screen.
        for (c, mods) in [
            ('q', Mods::CMD),
            ('h', Mods::CMD),
            ('m', Mods::CMD),
            ('`', Mods::CMD),
            ('4', Mods::CMD.with(Mods::SHIFT)),
            ('q', Mods::CMD.with(Mods::CTRL)),
        ] {
            assert_eq!(check(chord(c, mods), true), Err(Reason::System), "{c} {mods:?}");
        }
        assert_eq!(check(named(Key::from_char(' '), Mods::CMD), true), Err(Reason::EditingKey));
    }

    #[test]
    fn safe_chords_are_accepted() {
        for mac in [false, true] {
            assert_eq!(check(chord('j', Mods::CTRL_SHIFT), mac), Ok(()));
            assert_eq!(check(named(Key::Home, Mods::CTRL_SHIFT), mac), Ok(()));
            assert_eq!(check(named(Key::F3, Mods::CTRL), mac), Ok(()));
            assert_eq!(check(named(Key::F3, Mods::SHIFT), mac), Ok(()));
        }
        assert_eq!(check(chord('j', Mods::CMD), true), Ok(()));
        assert_eq!(check(chord('w', Mods::CMD), true), Ok(()));
        assert_eq!(check(chord('j', Mods::CMD.with(Mods::ALT)), true), Ok(()));
    }

    #[test]
    fn a_chord_another_row_holds_names_that_row() {
        let table = Table::default();
        assert_eq!(
            rules::validate_on(chord('z', Mods::CTRL_SHIFT), "console.close", &table, false),
            Err(Reason::Taken("Zoom console"))
        );
        assert_eq!(
            rules::validate_on(named(Key::F11, Mods::CTRL_SHIFT), "console.close", &table, false),
            Err(Reason::Taken("Find in terminal")),
            "a built-in key is held too"
        );
        assert_eq!(
            rules::validate_on(chord('7', Mods::CTRL_SHIFT), "console.close", &table, false),
            Err(Reason::Taken("Show workspace 1 to 9"))
        );
        assert_eq!(
            rules::validate_on(chord('&', Mods::CTRL_SHIFT), "console.close", &table, false),
            Err(Reason::Taken("Show workspace 1 to 9")),
            "the shifted symbol is the same chord"
        );
        // Its own chord is not a conflict.
        assert_eq!(rules::validate_on(chord('w', Mods::CTRL_SHIFT), "console.close", &table, false), Ok(()));
    }

    #[test]
    fn every_message_names_the_chord_or_the_key() {
        let b = chord('d', Mods::CTRL);
        for reason in [Reason::Typing, Reason::ControlCode, Reason::Meta, Reason::CtrlAlt, Reason::Clipboard, Reason::System, Reason::Taken("Zoom console")] {
            assert!(reason.message(b, false).contains("Ctrl+D"), "{reason:?}");
        }
        assert!(Reason::EditingKey.message(named(Key::Tab, Mods::CTRL), false).starts_with("Tab"));
        assert!(Reason::Taken("Zoom console").message(b, false).contains("Zoom console"));
    }
}

#[test]
fn edits_rebind_clear_reset_and_refuse_without_changing_anything() {
    let mut table = Table::default();
    let close = spec("console.close").unwrap();
    let new_chord = chord('j', Mods::CTRL_SHIFT);
    table.apply(Edit::Set("console.close", new_chord)).unwrap();
    assert_eq!(table.binding(close), Some(new_chord));
    assert!(table.is_overridden("console.close"));
    assert_eq!(table.resolve(Key::from_char('j'), Shortcut::Ctrl | Shortcut::Shift, ANY), Some(Command::Close));
    assert_eq!(table.resolve(Key::from_char('w'), Shortcut::Ctrl | Shortcut::Shift, ANY), None, "the old chord is free");

    // Zoom moves onto the freed default; then a reset of Close is refused.
    table.apply(Edit::Set("console.zoom", chord('w', Mods::CTRL_SHIFT))).unwrap();
    let before = table.clone();
    let refused = table.apply(Edit::Reset("console.close")).unwrap_err();
    assert_eq!(refused.reason, Reason::Taken("Zoom console"));
    assert!(refused.message().contains("Ctrl+Shift+W"));
    assert_eq!(table, before, "a refused edit changes nothing");

    let refused = table.apply(Edit::Set("console.close", chord('c', Mods::CTRL))).unwrap_err();
    assert_eq!(refused.reason, Reason::ControlCode);
    assert_eq!(table, before);
    assert_eq!(table.apply(Edit::Set("terminal.find", new_chord)).unwrap_err().reason, Reason::Fixed);
    assert_eq!(table.apply(Edit::Clear("workspace.show")).unwrap_err().reason, Reason::Fixed);

    table.apply(Edit::Clear("console.zoom")).unwrap();
    assert_eq!(table.binding(spec("console.zoom").unwrap()), None);
    table.apply(Edit::Reset("console.close")).unwrap();
    assert!(!table.is_overridden("console.close"), "back to the default is no override");
    // Setting a row to its own default stores nothing either.
    table.apply(Edit::Set("console.new", chord('n', Mods::CTRL_SHIFT))).unwrap();
    assert!(!table.is_overridden("console.new"));

    table.apply(Edit::ResetAll).unwrap();
    assert_eq!(table, Table::default());
}

#[test]
fn released_defaults_and_swaps_survive_reload_in_either_order() {
    let mut table = Table::default();
    table.apply(Edit::Clear("console.zoom")).unwrap();
    table.apply(Edit::Set("console.close", chord('z', Mods::CTRL_SHIFT))).unwrap();

    let check = |table: &Table| {
        let mut saved = table.stored();
        for _ in 0..2 {
            let (loaded, ignored) = Table::install(&saved);
            assert!(ignored.is_empty(), "{ignored:?}");
            assert_eq!(&loaded, table);
            saved.reverse();
        }
    };
    check(&table);
    table.apply(Edit::Set("console.zoom", chord('w', Mods::CTRL_SHIFT))).unwrap();
    check(&table);
}

#[test]
fn rejected_remaps_restore_defaults_through_a_chain_of_claims() {
    let saved = [
        ("console.close".into(), "Ctrl+Shift+Z".into()),
        ("console.zoom".into(), "Ctrl+Shift+D".into()),
        ("console.minimize".into(), "Ctrl+Shift+F11".into()),
        ("console.rename".into(), "Ctrl+Shift+J".into()),
    ];
    let (loaded, ignored) = Table::install(&saved);
    assert_eq!(ignored.len(), 3, "{ignored:?}");
    let mut expected = Table::default();
    expected.apply(Edit::Set("console.rename", chord('j', Mods::CTRL_SHIFT))).unwrap();
    assert_eq!(loaded, expected);
}

#[test]
fn stored_overrides_round_trip_and_bad_entries_fall_back_to_the_default() {
    let mut table = Table::default();
    table.apply(Edit::Set("console.close", chord('j', Mods::CTRL_SHIFT))).unwrap();
    table.apply(Edit::Clear("console.zoom")).unwrap();
    let stored = table.stored();
    assert_eq!(
        stored,
        [
            ("console.zoom".to_owned(), "None".to_owned()),
            ("console.close".to_owned(), "Ctrl+Shift+J".to_owned()),
        ]
    );
    let (loaded, ignored) = Table::install(&stored);
    assert_eq!(loaded, table);
    assert!(ignored.is_empty());

    let saved: Vec<(String, String)> = [
        ("console.minimize", "Ctrl+Shift+Y"),
        ("no.such.command", "Ctrl+Shift+U"),
        ("terminal.find", "Ctrl+Shift+U"),
        ("console.rename", "Ctrl+R"),
        ("console.menu", "garbage+++"),
        ("panel.projects", "Ctrl+Shift+Y"),
        ("console.minimize", "Ctrl+Shift+I"),
        ("console.split-vertical", "Ctrl+Shift+F11"),
    ]
    .iter()
    .map(|(id, text)| ((*id).to_owned(), (*text).to_owned()))
    .collect();
    let (loaded, ignored) = Table::install(&saved);
    assert_eq!(ignored.len(), 7, "{ignored:?}");
    assert_eq!(loaded.binding(spec("console.minimize").unwrap()), Some(chord('y', Mods::CTRL_SHIFT)));
    for (id, default) in [
        ("console.rename", 'r'),
        ("console.menu", 'm'),
        ("panel.projects", 'p'),
    ] {
        assert_eq!(loaded.binding(spec(id).unwrap()), Some(chord(default, Mods::CTRL_SHIFT)), "{id}");
    }
    // A stored chord that conflicts with a default is ignored too.
    let (loaded, ignored) = Table::install(&[("console.close".to_owned(), "Ctrl+Shift+Z".to_owned())]);
    assert_eq!(ignored.len(), 1);
    assert_eq!(loaded, Table::default());
}

/// Dispatch precedence: a registered chord runs its command and never reaches
/// the encoder; every chord the rules refuse is not registered and reaches the
/// terminal's encoder as it always did.
#[test]
fn registered_chords_are_intercepted_and_everything_else_reaches_the_terminal() {
    use alacritty_terminal::term::TermMode;
    let table = Table::default();
    let ctrl_shift = Shortcut::Ctrl | Shortcut::Shift;
    assert_eq!(table.resolve(Key::from_char('w'), ctrl_shift, ANY), Some(Command::Close));
    for (key, state, text) in [
        (Key::from_char('c'), Shortcut::Ctrl, ""),
        (Key::from_char('d'), Shortcut::Ctrl, ""),
        (Key::from_char('r'), Shortcut::Ctrl, ""),
        (Key::from_char('w'), Shortcut::Ctrl, ""),
        (Key::from_char('b'), Shortcut::Alt, "b"),
        (Key::from_char('k'), Shortcut::None, "k"),
        (Key::from_char('k'), Shortcut::Shift, "K"),
        (Key::Escape, Shortcut::None, ""),
        (Key::Enter, Shortcut::Shift, ""),
        (Key::Tab, Shortcut::None, ""),
        (Key::BackSpace, Shortcut::Ctrl, ""),
        (Key::Left, Shortcut::Ctrl, ""),
        (Key::F5, Shortcut::None, ""),
        (Key::from_char('q'), Shortcut::Ctrl | Shortcut::Alt, ""),
    ] {
        assert_eq!(table.resolve(key, state, ANY), None, "{key:?} {state:?} must not be intercepted");
        assert!(
            crate::encode_terminal_key(key, state, text, TermMode::empty()).is_some(),
            "{key:?} {state:?} reaches the encoder"
        );
        if let Some(binding) = Binding::from_event(key, state) {
            assert!(validate(binding, "console.close", &table).is_err(), "{key:?} {state:?} can never be bound");
        }
    }
}

#[test]
fn the_recorder_swallows_every_key_from_commands() {
    std::thread::spawn(|| {
        let ctrl_shift = Shortcut::Ctrl | Shortcut::Shift;
        assert_eq!(resolve(Key::from_char('w'), ctrl_shift, ANY), Some(Command::Close));
        set_recording(true);
        assert_eq!(resolve(Key::from_char('w'), ctrl_shift, ANY), None);
        set_recording(false);
        assert_eq!(resolve(Key::from_char('w'), ctrl_shift, ANY), Some(Command::Close));
    })
    .join()
    .unwrap();
}

#[test]
fn display_follows_the_live_binding() {
    std::thread::spawn(|| {
        assert_eq!(display(Command::Close).as_deref(), Some("Ctrl+Shift+W"));
        assert_eq!(with_chord("Close this console", Command::Close), "Close this console (Ctrl+Shift+W)");
        apply(Edit::Clear("console.close")).unwrap();
        assert_eq!(display(Command::Close), None);
        assert_eq!(with_chord("Close this console", Command::Close), "Close this console");
        assert_eq!(intern("Ctrl+Shift+J".into()).as_ptr(), intern("Ctrl+Shift+J".into()).as_ptr());
        assert_eq!(intern_c("a (b)".into()).to_str(), Ok("a (b)"));
    })
    .join()
    .unwrap();
}
