use super::*;
use alacritty_terminal::{
    index::{Column, Line, Point},
    term::TermMode,
    vte::ansi::CursorShape,
};
use std::os::unix::fs::DirBuilderExt;
use terminal_input::{Key, Modifiers};

struct Fixture(std::path::PathBuf);

impl Fixture {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "cypress-terminal-app-{name}-{}",
            std::process::id()
        ));
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&path)
            .unwrap();
        Self(path)
    }

    fn session(&self, app: &str, args: &[&str]) -> Session {
        let mut command = CommandBuilder::new("/bin/sh");
        command.args([
            "-c",
            "printf 'PRIMARY_READY\\r\\n'; \"$@\"; status=$?; printf '\\r\\nAPP_STATUS_%s\\r\\n' \"$status\"",
            "cypress-pty-test", app,
        ]);
        command.args(args);
        for var in [
            "HOME",
            "TMPDIR",
            "XDG_CONFIG_HOME",
            "XDG_DATA_HOME",
            "XDG_STATE_HOME",
        ] {
            command.env(var, &self.0);
        }
        for var in [
            "VIMINIT",
            "EXINIT",
            "VIM",
            "VIMRUNTIME",
            "LESS",
            "LESSOPEN",
            "LESSCLOSE",
            "LESSKEY",
            "TERMINFO",
            "TERMINFO_DIRS",
        ] {
            command.env_remove(var);
        }
        command.env("LESSSECURE", "1");
        command.env("LC_ALL", "C");
        Session::open_command_in(command, &self.0, true, TerminalSize::new(80, 24)).unwrap()
    }

    fn source(&self) {
        let lines: String = (1..=200)
            .map(|row| format!("Fixture line {row:03}\n"))
            .collect();
        std::fs::write(self.0.join("lines.txt"), lines).unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn wait_for(session: &mut Session, label: &str, ready: impl Fn(&Session) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !ready(session) {
        session.receive();
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {label}: {}\n{}",
            session.status_label(),
            session.rows().join("\n"),
        );
        thread::sleep(Duration::from_millis(5));
    }
}

fn has(session: &Session, text: &str) -> bool {
    session.rows().iter().any(|row| row.contains(text))
}

fn key(session: &mut Session, key: Key, text: &str, control: bool) {
    let modifiers = Modifiers {
        control,
        ..Modifiers::default()
    };
    let bytes = terminal_input::encode(key, modifiers, text, *session.term.mode()).unwrap();
    session.write(&bytes).unwrap();
}

fn assert_restored(session: &mut Session) {
    wait_for(
        session,
        "clean exit and restored primary screen",
        |session| {
            !session.term.mode().contains(TermMode::ALT_SCREEN)
                && has(session, "PRIMARY_READY")
                && has(session, "APP_STATUS_0")
                && session.term.renderable_content().cursor.shape != CursorShape::Hidden
        },
    );
}

#[test]
#[ignore = "requires installed macOS Vim and access to a disposable PTY"]
fn vim_uses_application_keys_mouse_cursor_and_resized_pty() {
    let fixture = Fixture::new("vim");
    fixture.source();
    let mut session = fixture.session(
        "/usr/bin/vim",
        &[
            "-Nu",
            "NONE",
            "-i",
            "NONE",
            "-n",
            "--noplugin",
            "+set mouse=a ttymouse=sgr clipboard=",
            "lines.txt",
        ],
    );
    wait_for(
        &mut session,
        "Vim alternate screen, keyboard, and SGR mode",
        |session| {
            session
                .term
                .mode()
                .contains(TermMode::ALT_SCREEN | TermMode::APP_CURSOR | TermMode::SGR_MOUSE)
                && has(session, "Fixture line 001")
        },
    );
    let cursor = session.term.renderable_content().cursor.point;
    key(&mut session, Key::Down, "", false);
    wait_for(&mut session, "Vim moves down", |session| {
        let point = session.term.renderable_content().cursor.point;
        point.line == cursor.line + 1
    });
    let resized = TerminalSize::new(91, 29);
    assert!(session.resize(resized));
    key(&mut session, Key::Character('l'), "", true);
    wait_for(&mut session, "Vim recognizes new size", |session| {
        session.geometry.actual == resized && has(session, "Fixture line 026")
    });
    let mouse = terminal_mouse::encode(
        *session.term.mode(),
        Point::new(Line(9), Column(10)),
        terminal_mouse::MouseEvent::Wheel(terminal_mouse::WheelDirection::Down),
        Modifiers::default(),
    )
    .unwrap();
    session.write(&mouse).unwrap();
    wait_for(
        &mut session,
        "Vim SGR wheel scrolls its alternate screen",
        |session| !has(session, "Fixture line 001") && has(session, "Fixture line 030"),
    );
    assert_eq!(session.term.grid().display_offset(), 0);
    key(&mut session, Key::Character('v'), "", true);
    wait_for(&mut session, "Vim block selection", |session| {
        has(session, "VISUAL BLOCK")
    });
    key(&mut session, Key::Escape, "", false);
    session.write(b":q!\r").unwrap();
    assert_restored(&mut session);
}

#[test]
#[ignore = "requires installed macOS less and access to a disposable PTY"]
fn less_pages_searches_and_restores_the_primary_screen() {
    let fixture = Fixture::new("less");
    fixture.source();
    let mut session = fixture.session("/usr/bin/less", &["--", "lines.txt"]);
    wait_for(&mut session, "less alternate screen", |session| {
        session.term.mode().contains(TermMode::ALT_SCREEN) && has(session, "Fixture line 001")
    });
    key(&mut session, Key::PageDown, "", false);
    wait_for(&mut session, "less pages down", |session| {
        !has(session, "Fixture line 001") && has(session, "Fixture line 035")
    });
    session.write(b"/Fixture line 080\r").unwrap();
    wait_for(&mut session, "less search hits expected row", |session| {
        has(session, "Fixture line 080")
    });
    key(&mut session, Key::Character('q'), "q", false);
    assert_restored(&mut session);
}

#[test]
#[ignore = "requires a disposable PTY"]
fn osc_color_queries_round_trip_with_other_terminal_replies() {
    let fixture = Fixture::new("color-query");
    let expected = b"\x1b]11;rgb:1212/3434/5656\x07\x1b[?6c\x1b]11;rgb:a1a1/b2b2/c3c3\x1b\\";
    let size = expected.len().to_string();
    let expected_hex: String = expected.iter().map(|byte| format!("{byte:02x}")).collect();
    let mut session = fixture.session(
        "/bin/sh",
        &[
            "-c",
            r#"/bin/stty raw -echo min 0 time 10
printf '\033]11;#123456\007\033]11;?\007\033[c\033]11;#a1b2c3\007\033]11;?\033\\'
actual=$(/bin/dd bs=1 count="$1" 2>/dev/null | /usr/bin/od -An -tx1 | /usr/bin/tr -d ' \n')
if [ "$actual" != "$2" ]; then
    printf '\r\nUNEXPECTED_REPLY %s\r\n' "$actual"
    exit 1
fi
printf '\r\nOSC_COLOR_REPLY_OK\r\n'"#,
            "color-query-fixture",
            &size,
            &expected_hex,
        ],
    );
    wait_for(&mut session, "exact ordered PTY color replies", |session| {
        has(session, "OSC_COLOR_REPLY_OK") && has(session, "APP_STATUS_0")
    });
}

#[test]
#[ignore = "requires a disposable PTY"]
fn oversized_osc_palette_reports_the_specific_limit() {
    let fixture = Fixture::new("color-query-limit");
    let mut session = fixture.session(
        "/bin/sh",
        &[
            "-c",
            r#"printf 'BEFORE_COLOR_LIMIT\r\n\033]4;1;#ff0000'
count=0
while [ "$count" -lt 16 ]; do
    printf ';1;?'
    count=$((count + 1))
done
printf '\007AFTER_COLOR_LIMIT\r\n'"#,
        ],
    );
    wait_for(&mut session, "explicit OSC 4 limit", |session| {
        session
            .status_label()
            .contains("OSC 4 exceeded 16 indexed color pairs")
    });
    assert!(has(&session, "BEFORE_COLOR_LIMIT"));
    assert!(!has(&session, "AFTER_COLOR_LIMIT"));
    assert_eq!(session.term.colors()[1], None);
}
