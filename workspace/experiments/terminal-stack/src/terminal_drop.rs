//! Files dropped onto a terminal pane become typed text, like a paste.
//!
//! FLTK delivers a drag as `DndEnter`, `DndDrag`, `DndLeave` and `DndRelease`,
//! then the dropped text as an `Event::Paste`. Everything that decides what is
//! inserted lives in the pure functions here: the URI list is parsed, each
//! `file:` URI is decoded to a path, the path is quoted for the pane's shell,
//! and the result goes through the normal paste path. Nothing is executed, no
//! dropped file is opened, and no network is used.

use std::cell::Cell;

/// The most bytes of drop payload considered at all (the paste limit).
pub const MAX_PAYLOAD_BYTES: usize = crate::terminal_paste::MAX_PASTE_BYTES;
/// The most paths one drop may carry.
pub const MAX_PATHS: usize = 256;

/// How a pane's shell wants a path written.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Shell {
    /// sh, bash, zsh, fish and every program that is not a Windows shell.
    #[default]
    Posix,
    PowerShell,
    Cmd,
}

impl Shell {
    /// The shell for a launched program (`/bin/zsh`, `C:\...\pwsh.exe`).
    pub fn for_program(program: &str, windows: bool) -> Self {
        let base = program
            .rsplit(['/', '\\'])
            .find(|part| !part.is_empty())
            .unwrap_or(program)
            .to_ascii_lowercase();
        let stem = base.strip_suffix(".exe").unwrap_or(&base);
        match stem {
            "powershell" | "pwsh" => Self::PowerShell,
            "cmd" => Self::Cmd,
            // Any other program on Windows is an agent started from a Windows
            // shell: a double-quoted path is understood by both of them.
            _ if windows => Self::Cmd,
            _ => Self::Posix,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum Reject {
    Empty,
    TooLarge,
    TooManyPaths,
    /// A control character or NUL in a path, or text that is not UTF-8.
    Unsafe,
}

impl Reject {
    pub fn notice(&self) -> &'static str {
        match self {
            Self::Empty => "Nothing usable was dropped",
            Self::TooLarge => "Dropped data is too large to insert",
            Self::TooManyPaths => "Too many files dropped at once",
            Self::Unsafe => "Dropped data contains unsupported characters",
        }
    }
}

/// The text to insert for a drop payload. File URIs win: when any line is a
/// `file:` URI only those become paths; otherwise the payload is plain text.
pub fn prepare(payload: &str, shell: Shell, windows: bool) -> Result<String, Reject> {
    prepare_with(payload, shell, windows, cfg!(target_os = "macos"))
}

/// Cocoa hands dropped files over as plain absolute paths, one per line, not as
/// `file:` URIs (FLTK's `performDragOperation` writes `fileSystemRepresentation`
/// of each URL). With `native_paths`, a payload whose every line is an absolute
/// path is read that way, so the paths are quoted and joined like URIs are.
pub fn prepare_with(
    payload: &str,
    shell: Shell,
    windows: bool,
    native_paths: bool,
) -> Result<String, Reject> {
    if payload.len() > MAX_PAYLOAD_BYTES {
        return Err(Reject::TooLarge);
    }
    if payload.contains('\0') {
        return Err(Reject::Unsafe);
    }
    let lines: Vec<&str> = payload
        .split(['\r', '\n'])
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let uris: Vec<&str> = lines.iter().copied().filter(|line| is_file_uri(line)).collect();
    if uris.is_empty() && native_paths {
        let paths: Vec<&str> = payload.split(['\r', '\n']).filter(|line| !line.is_empty()).collect();
        if !paths.is_empty() && paths.iter().all(|line| line.starts_with('/')) {
            if paths.len() > MAX_PATHS {
                return Err(Reject::TooManyPaths);
            }
            if paths.iter().any(|path| path.chars().any(|c| c.is_control() || c == '\u{2028}' || c == '\u{2029}')) {
                return Err(Reject::Unsafe);
            }
            return Ok(paths.iter().map(|path| quote(path, shell)).collect::<Vec<_>>().join(" "));
        }
    }
    if uris.is_empty() {
        let text = payload.trim_end_matches(['\r', '\n']);
        return if text.is_empty() {
            Err(Reject::Empty)
        } else {
            Ok(text.to_owned())
        };
    }
    if uris.len() > MAX_PATHS {
        return Err(Reject::TooManyPaths);
    }
    let mut paths = Vec::with_capacity(uris.len());
    for uri in uris {
        // A path that cannot be decoded, is not local, or holds a control
        // character is refused as a whole: never half of a drop.
        let path = decode_file_uri(uri, windows).ok_or(Reject::Unsafe)?;
        paths.push(quote(&path, shell));
    }
    Ok(paths.join(" "))
}

fn is_file_uri(line: &str) -> bool {
    line.len() >= 5 && line.is_char_boundary(5) && line[..5].eq_ignore_ascii_case("file:")
}

/// `file:///a/b%20c` to `/a/b c`. `windows` selects drive and UNC handling.
/// `None` for a host other than this machine on Unix, bad escapes, invalid
/// UTF-8 or any control character.
pub fn decode_file_uri(uri: &str, windows: bool) -> Option<String> {
    let rest = &uri[5..];
    let (host, path) = match rest.strip_prefix("//") {
        Some(authority) => {
            let split = authority.find('/').unwrap_or(authority.len());
            (&authority[..split], &authority[split..])
        }
        None => ("", rest),
    };
    let host = percent_decode(host)?;
    let path = percent_decode(path)?;
    if path.is_empty() && host.is_empty() {
        return None;
    }
    let local = host.is_empty() || host.eq_ignore_ascii_case("localhost");
    let decoded = if windows {
        let bytes = path.as_bytes();
        let drive = bytes.len() >= 3
            && bytes[0] == b'/'
            && bytes[1].is_ascii_alphabetic()
            && bytes[2] == b':'
            && bytes.get(3).is_none_or(|b| *b == b'/');
        if local && drive {
            path[1..].replace('/', "\\")
        } else if local {
            path.replace('/', "\\")
        } else {
            format!("\\\\{host}{}", path.replace('/', "\\"))
        }
    } else if local {
        path
    } else {
        return None;
    };
    let clean = !decoded.is_empty()
        && !decoded
            .chars()
            .any(|c| c.is_control() || c == '\u{2028}' || c == '\u{2029}');
    clean.then_some(decoded)
}

/// Percent-decode to UTF-8. `None` for a malformed escape or invalid UTF-8.
pub fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = bytes.get(index + 1..index + 3)?;
            let value = u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok()?;
            out.push(value);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// One path written for `shell`, quoted only when it needs it.
pub fn quote(path: &str, shell: Shell) -> String {
    match shell {
        Shell::Posix => {
            let plain = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.' | '/' | ':' | ',' | '@' | '+' | '-');
            if !path.is_empty() && !path.starts_with('-') && path.chars().all(plain) {
                path.to_owned()
            } else {
                format!("'{}'", path.replace('\'', "'\\''"))
            }
        }
        Shell::PowerShell => {
            let plain = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.' | '/' | '\\' | ':' | '-');
            if !path.is_empty() && path.chars().all(plain) {
                path.to_owned()
            } else {
                // PowerShell also reads the typographic single quotes as quotes.
                let mut out = String::with_capacity(path.len() + 2);
                out.push('\'');
                for c in path.chars() {
                    out.push(c);
                    if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{201b}') {
                        out.push(c);
                    }
                }
                out.push('\'');
                out
            }
        }
        Shell::Cmd => {
            let plain = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.' | '/' | '\\' | ':' | '-');
            if !path.is_empty() && path.chars().all(plain) {
                path.to_owned()
            } else {
                format!("\"{}\"", path.replace('"', "\"\""))
            }
        }
    }
}

// Event glue state. One drag exists at a time, so the toolkit-thread state is
// two cells: which pane the drag hovers, and which pane accepted the release
// and now expects the `Paste` that carries the data.
thread_local! {
    static HOVER: Cell<Option<u64>> = const { Cell::new(None) };
    static ARMED: Cell<Option<(u64, std::time::Instant)>> = const { Cell::new(None) };
    static PANEL_OPEN: Cell<bool> = const { Cell::new(false) };
}

/// Whether the drag hovers pane `id` (it paints the quiet drop outline).
pub fn hovering(id: u64) -> bool {
    HOVER.with(|hover| hover.get() == Some(id))
}

/// Move the hover to `id`; true when it changed (the pane then repaints).
pub fn set_hover(id: Option<u64>) -> bool {
    HOVER.with(|hover| hover.replace(id) != id)
}

/// The pane that accepted the release now expects the dropped text.
pub fn arm(id: u64) {
    ARMED.set(Some((id, std::time::Instant::now())));
}

pub fn disarm() {
    ARMED.with(|armed| armed.set(None));
}

/// True once for the pane that accepted the release.
pub fn take_armed(id: u64) -> bool {
    take_at(id, std::time::Instant::now())
}

fn take_at(id: u64, now: std::time::Instant) -> bool {
    let Some((owner, started)) = ARMED.get() else { return false };
    if now.saturating_duration_since(started) >= std::time::Duration::from_secs(2) {
        disarm();
        return false;
    }
    owner == id && ARMED.take().is_some()
}

/// A panel (Settings, Projects, Bookmarks, registration) is open over panes.
pub fn set_panel_open(open: bool) {
    PANEL_OPEN.with(|panel| panel.set(open));
}

pub fn panel_open() -> bool {
    PANEL_OPEN.with(Cell::get)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unix(payload: &str) -> Result<String, Reject> {
        prepare(payload, Shell::Posix, false)
    }

    #[test]
    fn cocoa_plain_paths_are_quoted_and_joined_like_uris() {
        let mac = |payload| prepare_with(payload, Shell::Posix, false, true);
        assert_eq!(
            mac("/Users/me/My Shot.png\n/Users/me/b.png").unwrap(),
            "'/Users/me/My Shot.png' /Users/me/b.png"
        );
        // Text that is not all absolute paths stays text; off macOS, always text.
        assert_eq!(mac("echo /tmp").unwrap(), "echo /tmp");
        assert_eq!(
            prepare_with("/a b", Shell::Posix, false, false).unwrap(),
            "/a b"
        );
    }

    #[test]
    fn a_plain_safe_path_stays_unquoted() {
        assert_eq!(unix("file:///home/u/a.png\r\n").unwrap(), "/home/u/a.png");
    }

    #[test]
    fn spaces_quotes_and_shell_characters_are_quoted() {
        assert_eq!(unix("file:///home/u/my%20shot.png").unwrap(), "'/home/u/my shot.png'");
        assert_eq!(unix("file:///a/it%27s.png").unwrap(), "'/a/it'\\''s.png'");
        assert_eq!(unix("file:///a/%24HOME%60id%60.png").unwrap(), "'/a/$HOME`id`.png'");
        assert_eq!(unix("file:///a/x%3By%26z").unwrap(), "'/a/x;y&z'");
        assert_eq!(unix("file:///a/~tilde").unwrap(), "'/a/~tilde'");
    }

    #[test]
    fn unicode_is_kept_and_unquoted_when_plain() {
        assert_eq!(unix("file:///a/%C3%A8%E6%97%A5.png").unwrap(), "/a/è日.png");
        assert_eq!(unix("file:///a/%C3%A8%20x").unwrap(), "'/a/è x'");
    }

    #[test]
    fn newlines_and_controls_in_a_path_reject_the_drop() {
        assert_eq!(unix("file:///a/b%0Ac"), Err(Reject::Unsafe));
        assert_eq!(unix("file:///a/b%00c"), Err(Reject::Unsafe));
        assert_eq!(unix("file:///a/b%1B%5B31m"), Err(Reject::Unsafe));
        assert_eq!(unix("file:///a/b%0D"), Err(Reject::Unsafe));
        assert_eq!(unix("file:///a/%C2%85"), Err(Reject::Unsafe));
        assert_eq!(unix("file:///a\0b"), Err(Reject::Unsafe));
    }

    #[test]
    fn malformed_escapes_and_invalid_utf8_reject_the_drop() {
        assert_eq!(unix("file:///a/%zz"), Err(Reject::Unsafe));
        assert_eq!(unix("file:///a/%4"), Err(Reject::Unsafe));
        assert_eq!(unix("file:///a/%FF%FE"), Err(Reject::Unsafe));
    }

    #[test]
    fn several_files_join_with_one_space_and_no_newline() {
        let out = unix("file:///a/one.png\r\nfile:///a/two%20b.png\r\n").unwrap();
        assert_eq!(out, "/a/one.png '/a/two b.png'");
        assert!(!out.contains(['\n', '\r']));
        assert_eq!(unix("file:///a/x\nfile:///a/y\n").unwrap(), "/a/x /a/y");
    }

    #[test]
    fn comment_lines_and_blank_lines_are_skipped() {
        let list = "# from the file manager\r\n\r\nfile:///a/x.png\r\n# end\r\n";
        assert_eq!(unix(list).unwrap(), "/a/x.png");
    }

    #[test]
    fn an_empty_list_inserts_nothing_and_a_comment_without_uris_is_text() {
        assert_eq!(unix(""), Err(Reject::Empty));
        assert_eq!(unix("\r\n\r\n"), Err(Reject::Empty));
        assert_eq!(unix("# only a comment\r\n").unwrap(), "# only a comment");
    }

    #[test]
    fn localhost_and_single_slash_forms_decode() {
        assert_eq!(unix("file://localhost/a/b.png").unwrap(), "/a/b.png");
        assert_eq!(unix("FILE://LocalHost/a/b.png").unwrap(), "/a/b.png");
        assert_eq!(unix("file:/a/b.png").unwrap(), "/a/b.png");
    }

    #[test]
    fn a_remote_host_is_not_a_local_path_on_unix() {
        assert_eq!(unix("file://server/share/f.png"), Err(Reject::Unsafe));
    }

    #[test]
    fn other_schemes_are_text_only_when_no_file_uri_is_present() {
        assert_eq!(unix("https://example.com/a b").unwrap(), "https://example.com/a b");
        assert_eq!(
            unix("https://example.com/x\r\nfile:///a/y.png\r\n").unwrap(),
            "/a/y.png"
        );
    }

    #[test]
    fn dropped_plain_text_passes_through_without_its_trailing_break() {
        assert_eq!(unix("echo hi\n").unwrap(), "echo hi");
        assert_eq!(unix("two\nlines").unwrap(), "two\nlines");
    }

    #[test]
    fn payload_and_path_limits() {
        let many: String = (0..300).map(|n| format!("file:///a/{n}.png\r\n")).collect();
        assert_eq!(unix(&many), Err(Reject::TooManyPaths));
        let exact: String = (0..MAX_PATHS).map(|n| format!("file:///a/{n}.png\r\n")).collect();
        assert!(unix(&exact).is_ok());
        let huge = "x".repeat(MAX_PAYLOAD_BYTES + 1);
        assert_eq!(unix(&huge), Err(Reject::TooLarge));
    }

    #[test]
    fn windows_drive_and_unc_forms() {
        let win = |p: &str| prepare(p, Shell::Cmd, true);
        assert_eq!(win("file:///C:/x/y.png").unwrap(), "C:\\x\\y.png");
        assert_eq!(win("file:///c:/My%20Files/y.png").unwrap(), "\"c:\\My Files\\y.png\"");
        assert_eq!(win("file://host/share/f.png").unwrap(), "\\\\host\\share\\f.png");
        assert_eq!(win("file://localhost/C:/x.png").unwrap(), "C:\\x.png");
        assert_eq!(win("file:///C:").unwrap(), "C:");
    }

    #[test]
    fn powershell_quotes_with_doubled_single_quotes() {
        let ps = |p: &str| prepare(p, Shell::PowerShell, true);
        assert_eq!(ps("file:///C:/x/y.png").unwrap(), "C:\\x\\y.png");
        assert_eq!(ps("file:///C:/it%27s%20a.png").unwrap(), "'C:\\it''s a.png'");
        assert_eq!(ps("file:///C:/a$b").unwrap(), "'C:\\a$b'");
        assert_eq!(quote("a\u{2019}b", Shell::PowerShell), "'a\u{2019}\u{2019}b'");
    }

    #[test]
    fn cmd_uses_double_quotes_only_when_needed() {
        assert_eq!(quote("C:\\a b\\c.png", Shell::Cmd), "\"C:\\a b\\c.png\"");
        assert_eq!(quote("C:\\a&b", Shell::Cmd), "\"C:\\a&b\"");
        assert_eq!(quote("C:\\ab.png", Shell::Cmd), "C:\\ab.png");
    }

    #[test]
    fn posix_quoting_rules() {
        assert_eq!(quote("/a/b.png", Shell::Posix), "/a/b.png");
        assert_eq!(quote("", Shell::Posix), "''");
        assert_eq!(quote("-rf", Shell::Posix), "'-rf'");
        assert_eq!(quote("a'b", Shell::Posix), "'a'\\''b'");
        assert_eq!(quote("a\tb", Shell::Posix), "'a\tb'");
    }

    #[test]
    fn the_shell_follows_the_launched_program() {
        assert_eq!(Shell::for_program("/bin/zsh", false), Shell::Posix);
        assert_eq!(Shell::for_program("claude", false), Shell::Posix);
        assert_eq!(Shell::for_program("C:\\Windows\\System32\\cmd.exe", true), Shell::Cmd);
        assert_eq!(Shell::for_program("pwsh.exe", true), Shell::PowerShell);
        assert_eq!(Shell::for_program("PowerShell", true), Shell::PowerShell);
        assert_eq!(Shell::for_program("claude.exe", true), Shell::Cmd);
    }

    #[test]
    fn quoted_output_survives_a_real_posix_shell() {
        // Round-trips awkward names through /bin/sh printf: nothing executes.
        if !cfg!(unix) {
            return;
        }
        for name in ["a b", "it's", "$HOME", "`id`", "x;y", "tab\there", "é 日", "a\\b", "*"] {
            let line = format!("printf %s {}", quote(&format!("/t/{name}"), Shell::Posix));
            let out = std::process::Command::new("/bin/sh").args(["-c", &line]).output().unwrap();
            assert_eq!(String::from_utf8(out.stdout).unwrap(), format!("/t/{name}"), "{name}");
        }
    }

    #[test]
    fn glue_state_follows_one_drag() {
        assert!(set_hover(Some(7)));
        assert!(hovering(7));
        assert!(!set_hover(Some(7)));
        assert!(set_hover(None));
        assert!(!hovering(7));
        arm(3);
        assert!(!take_armed(4));
        assert!(take_armed(3));
        assert!(!take_armed(3));
        arm(3);
        assert!(!take_at(3, std::time::Instant::now() + std::time::Duration::from_secs(2)));
        assert!(!take_armed(3));
        arm(3);
        disarm();
        assert!(!take_armed(3));
    }
}
