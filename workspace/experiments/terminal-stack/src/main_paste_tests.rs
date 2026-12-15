//! The paste chords and the blocked-submission recovery of the main module
//! (SPEC-0002 §4.3 CTRL_SHIFT_V_PASTES_ON_LINUX, §6.5 `queue_full_rejection`).

use super::*;

#[test]
fn paste_shortcuts_follow_each_platforms_convention() {
    let v = Key::from_char('v');
    let none = Shortcut::None;
    let ctrl_shift = Shortcut::Ctrl | Shortcut::Shift;
    // macOS: Command+V only.
    assert!(paste_shortcut_for(true, v, Shortcut::Meta));
    assert!(paste_shortcut_for(true, Key::from_char('V'), Shortcut::Meta));
    assert!(!paste_shortcut_for(true, v, ctrl_shift));
    assert!(!paste_shortcut_for(true, Key::Insert, Shortcut::Shift));
    let copy = if cfg!(target_os = "macos") { Shortcut::Meta } else { ctrl_shift };
    assert!(clipboard_copy_shortcut(Key::from_char('C'), copy));
    if cfg!(target_os = "macos") {
        return;
    }
    // Elsewhere Shift+Insert pastes. On Linux Ctrl+Shift+V pastes as well, as
    // in most Linux terminals; Windows keeps it for Split vertical.
    assert!(clipboard_paste_shortcut(Key::Insert, Shortcut::Shift));
    let linux = cfg!(target_os = "linux");
    assert_eq!(clipboard_paste_shortcut(v, ctrl_shift), linux, "Ctrl+Shift+V");
    assert_eq!(clipboard_paste_shortcut(Key::from_char('V'), ctrl_shift), linux, "Ctrl+Shift+V (V)");
    // Plain Ctrl+V and the Super key stay with the terminal program.
    assert!(!clipboard_paste_shortcut(v, Shortcut::Ctrl));
    assert!(!clipboard_paste_shortcut(v, none));
    assert!(!clipboard_paste_shortcut(v, Shortcut::Meta));
    assert!(!clipboard_paste_shortcut(Key::Insert, Shortcut::Shift | Shortcut::Alt));
    assert!(!clipboard_paste_shortcut(Key::Insert, Shortcut::Ctrl));
    assert!(!clipboard_paste_shortcut(Key::Insert, none));
    assert!(!clipboard_paste_shortcut(Key::from_char('b'), ctrl_shift));
}

#[test]
#[ignore = "requires PTY access outside the macOS build sandbox"]
fn a_blocked_submission_needs_a_new_paste_before_enter() {
    let scratch = dynamic_panes::SyntheticProjects::create().unwrap();
    let mut command = portable_pty::CommandBuilder::new("/bin/sh");
    command.args([
        "-c",
        r#"IFS= read -r line; printf 'OBSERVED=[%s]\r\n' "$line""#,
    ]);
    let mut session = Session::open_command_in(
        command,
        scratch.working_directory(false).unwrap(),
        true,
        TerminalSize::new(80, 24),
    )
    .unwrap();
    let paste = ClipboardPaste::default();
    session.write(b"existing-").unwrap();
    session.block_paste_submission();
    assert!(paste.write_key(1, &mut session, b"\r".to_vec()));
    assert!(session.paste_submission_blocked());
    assert!(session.paste_clipboard(Ok(Some("retry".into())), session.paste_rejection_epoch));
    assert!(!session.paste_submission_blocked());
    paste.write_key(1, &mut session, b"\r".to_vec());
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        session.receive();
        if session
            .rows()
            .iter()
            .any(|row| row.contains("OBSERVED=[existing-retry]"))
        {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "premature Enter or missing PTY confirmation"
        );
        thread::sleep(Duration::from_millis(5));
    }
}
