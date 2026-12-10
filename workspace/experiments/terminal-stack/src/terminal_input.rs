//! Keyboard encoding for the terminal experiment.
//!
//! This is intentionally independent of widget focus and PTY routing. The UI
//! must only call it for the explicitly focused console, use that console's
//! current terminal mode, and reserve application shortcuts before encoding.
//! The caller remains responsible for sending the returned bytes unchanged.

use alacritty_terminal::term::TermMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub alt: bool,
    pub control: bool,
    /// Super/Command shortcuts are reserved for the application or OS.
    pub meta: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// The logical, unmodified ASCII key, used for control combinations.
    Character(char),
    /// A composed text event without a corresponding ASCII key.
    Text,
    Keypad(char),
    Enter,
    Backspace,
    Tab,
    Escape,
    Up,
    Down,
    Right,
    Left,
    Home,
    End,
    Insert,
    Delete,
    PageUp,
    PageDown,
    Function(u8),
    Unknown,
}

fn xterm_modifier(modifiers: Modifiers) -> u8 {
    1 + u8::from(modifiers.shift) + 2 * u8::from(modifiers.alt) + 4 * u8::from(modifiers.control)
}

fn cursor(final_byte: char, modifiers: Modifiers, application_cursor: bool) -> Vec<u8> {
    let parameter = xterm_modifier(modifiers);
    if parameter != 1 {
        format!("\x1b[1;{parameter}{final_byte}").into_bytes()
    } else if application_cursor {
        format!("\x1bO{final_byte}").into_bytes()
    } else {
        format!("\x1b[{final_byte}").into_bytes()
    }
}

fn tilde(code: u8, modifiers: Modifiers) -> Vec<u8> {
    let parameter = xterm_modifier(modifiers);
    if parameter == 1 {
        format!("\x1b[{code}~").into_bytes()
    } else {
        format!("\x1b[{code};{parameter}~").into_bytes()
    }
}

fn control_character(character: char) -> Option<u8> {
    match character.to_ascii_lowercase() {
        'a'..='z' => Some(character.to_ascii_lowercase() as u8 - b'a' + 1),
        '@' | ' ' | '2' => Some(0),
        '[' | '3' => Some(27),
        '\\' | '4' => Some(28),
        ']' | '5' => Some(29),
        '^' | '6' => Some(30),
        '_' | '7' | '/' => Some(31),
        '?' | '8' => Some(127),
        _ => None,
    }
}

/// Encode one key event using common xterm sequences.
///
/// `text` is the toolkit's composed text, not a reconstruction from the key
/// code. An unknown or unsupported event returns `None`; it is never guessed.
/// Cursor and keypad modes come from this console's terminal state.
/// Alt prefixes ASCII text/control keys with Escape; non-ASCII composed text
/// stays intact so macOS Option composition is not corrupted. Extended
/// keyboard protocols, platform shortcut policies, and paste are not
/// implemented here and require separate verified integration.
pub fn encode(key: Key, modifiers: Modifiers, text: &str, mode: TermMode) -> Option<Vec<u8>> {
    if modifiers.meta {
        return None;
    }
    let application_cursor = mode.contains(TermMode::APP_CURSOR);
    let special = match key {
        Key::Up => Some(cursor('A', modifiers, application_cursor)),
        Key::Down => Some(cursor('B', modifiers, application_cursor)),
        Key::Right => Some(cursor('C', modifiers, application_cursor)),
        Key::Left => Some(cursor('D', modifiers, application_cursor)),
        Key::Home => Some(cursor('H', modifiers, application_cursor)),
        Key::End => Some(cursor('F', modifiers, application_cursor)),
        Key::Insert => Some(tilde(2, modifiers)),
        Key::Delete => Some(tilde(3, modifiers)),
        Key::PageUp => Some(tilde(5, modifiers)),
        Key::PageDown => Some(tilde(6, modifiers)),
        Key::Function(n @ 1..=4) => {
            let final_byte = (b'P' + n - 1) as char;
            let parameter = xterm_modifier(modifiers);
            Some(if parameter == 1 {
                format!("\x1bO{final_byte}").into_bytes()
            } else {
                format!("\x1b[1;{parameter}{final_byte}").into_bytes()
            })
        }
        Key::Function(n @ 5..=12) => Some(tilde(
            [15, 17, 18, 19, 20, 21, 23, 24][usize::from(n - 5)],
            modifiers,
        )),
        Key::Tab if modifiers.shift && !modifiers.alt && !modifiers.control => {
            Some(b"\x1b[Z".to_vec())
        }
        Key::Tab if modifiers.shift || modifiers.control => return None,
        Key::Keypad(character)
            if mode.contains(TermMode::APP_KEYPAD) && modifiers == Modifiers::default() =>
        {
            let code = match character {
                ' ' => b' ',
                '\t' => b'I',
                '\r' => b'M',
                '=' => b'X',
                '*'..='9' => character as u8 - b'*' + b'j',
                _ => return None,
            };
            Some(vec![27, b'O', code])
        }
        _ => None,
    };
    if special.is_some() {
        return special;
    }

    let mut bytes = match key {
        // Shift+Enter is "newline without submitting" for line editors that
        // can tell it from Enter (Claude Code, many REPLs). Without an extended
        // keyboard protocol the portable spelling is Escape + CR, the same bytes
        // as Alt+Enter; a plain shell reads it as a harmless Meta-Return.
        Key::Enter if modifiers.shift && !modifiers.alt && !modifiers.control => {
            vec![27, b'\r']
        }
        Key::Enter if !modifiers.control => vec![b'\r'],
        Key::Backspace => vec![if modifiers.control { 8 } else { 127 }],
        Key::Tab => vec![b'\t'],
        Key::Escape if !modifiers.control => vec![27],
        Key::Character('/') if modifiers.control => vec![if modifiers.shift { 127 } else { 31 }],
        Key::Character(character) if modifiers.control => vec![control_character(character)?],
        Key::Keypad('\r') if !modifiers.control => vec![b'\r'],
        Key::Keypad(character) if !modifiers.control => {
            if text.is_empty() {
                character.to_string().into_bytes()
            } else {
                text.as_bytes().to_vec()
            }
        }
        Key::Character(_) | Key::Text if !modifiers.control && !text.is_empty() => {
            text.as_bytes().to_vec()
        }
        _ => return None,
    };
    if modifiers.alt && bytes.is_ascii() && !option_composed(key, text) {
        bytes.insert(0, 27);
    }
    Some(bytes)
}

/// macOS: Option is how a layout reaches characters its keys do not print, and
/// some of them are ASCII (`@` is Option+ò on the Italian layout, `#`
/// Option+à, `[` Option+è). When the composed text is not the key's own
/// character the Option press was composition, not Meta, and the text goes
/// through as typed; an Escape prefix would hand the shell `ESC @` instead of
/// `@`. Elsewhere Alt+Shift legitimately changes the text, so the rule is
/// macOS-only.
fn option_composed(key: Key, text: &str) -> bool {
    if !cfg!(target_os = "macos") {
        return false;
    }
    match key {
        Key::Character(own) => {
            let mut chars = text.chars();
            !matches!((chars.next(), chars.next()), (Some(typed), None) if typed.eq_ignore_ascii_case(&own))
        }
        Key::Text => !text.is_empty(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_enter_is_escape_return_so_line_editors_can_insert_a_newline() {
        let shift = Modifiers { shift: true, ..Modifiers::default() };
        assert_eq!(
            encode(Key::Enter, shift, "", TermMode::empty()).as_deref(),
            Some(b"\x1b\r".as_slice())
        );
        assert_eq!(
            encode(Key::Enter, Modifiers::default(), "", TermMode::empty()).as_deref(),
            Some(b"\r".as_slice())
        );
    }

    #[test]
    fn keypad_reports_application_codes_without_reclassifying_normal_keys() {
        let plain = Modifiers::default();
        let app = TermMode::APP_KEYPAD;
        for (key, numeric, application) in [
            ('0', b"0".as_slice(), b"\x1bOp".as_slice()),
            ('9', b"9".as_slice(), b"\x1bOy".as_slice()),
            ('*', b"*".as_slice(), b"\x1bOj".as_slice()),
            ('.', b".".as_slice(), b"\x1bOn".as_slice()),
            ('=', b"=".as_slice(), b"\x1bOX".as_slice()),
            ('\r', b"\r".as_slice(), b"\x1bOM".as_slice()),
        ] {
            assert_eq!(
                encode(Key::Keypad(key), plain, "", TermMode::empty()).as_deref(),
                Some(numeric)
            );
            assert_eq!(
                encode(Key::Keypad(key), plain, "", app).as_deref(),
                Some(application)
            );
        }
        assert_eq!(
            encode(Key::Character('9'), plain, "9", app).as_deref(),
            Some(b"9".as_slice())
        );
        assert_eq!(
            encode(Key::Enter, plain, "", app).as_deref(),
            Some(b"\r".as_slice())
        );
        assert_eq!(
            encode(Key::Keypad('.'), plain, ",", TermMode::empty()).as_deref(),
            Some(b",".as_slice())
        );
        let ctrl = Modifiers {
            control: true,
            ..plain
        };
        assert_eq!(encode(Key::Character('/'), ctrl, "", app), Some(vec![31]));
        assert_eq!(
            encode(
                Key::Character('/'),
                Modifiers {
                    shift: true,
                    ..ctrl
                },
                "",
                app
            ),
            Some(vec![127])
        );
    }

    #[test]
    fn terminal_modes_and_navigation_modifiers_are_reflected() {
        let plain = Modifiers::default();
        assert_eq!(
            encode(Key::Up, plain, "", TermMode::empty()).unwrap(),
            b"\x1b[A"
        );
        assert_eq!(
            encode(Key::Up, plain, "", TermMode::APP_CURSOR).unwrap(),
            b"\x1bOA"
        );
        let ctrl_shift = Modifiers {
            shift: true,
            control: true,
            ..plain
        };
        assert_eq!(
            encode(Key::Left, ctrl_shift, "", TermMode::APP_CURSOR).unwrap(),
            b"\x1b[1;6D"
        );
        assert_eq!(
            encode(Key::Delete, ctrl_shift, "", TermMode::empty()).unwrap(),
            b"\x1b[3;6~"
        );
        assert_eq!(
            encode(
                Key::Tab,
                Modifiers {
                    shift: true,
                    ..plain
                },
                "",
                TermMode::empty()
            )
            .unwrap(),
            b"\x1b[Z"
        );
    }

    #[test]
    fn control_and_composed_unicode_do_not_depend_on_ascii_event_text() {
        let ctrl = Modifiers {
            control: true,
            ..Modifiers::default()
        };
        assert_eq!(
            encode(Key::Character('c'), ctrl, "", TermMode::empty()).unwrap(),
            [3]
        );
        assert_eq!(
            encode(Key::Character(' '), ctrl, "", TermMode::empty()).unwrap(),
            [0]
        );
        assert_eq!(
            encode(Key::Character('['), ctrl, "", TermMode::empty()).unwrap(),
            [27]
        );
        assert_eq!(
            encode(
                Key::Text,
                Modifiers::default(),
                "界e\u{301}",
                TermMode::empty()
            )
            .unwrap(),
            "界e\u{301}".as_bytes()
        );
        assert_eq!(
            encode(
                Key::Text,
                Modifiers {
                    alt: true,
                    ..Modifiers::default()
                },
                "é",
                TermMode::empty()
            )
            .unwrap(),
            "é".as_bytes()
        );
    }

    #[test]
    fn function_keys_and_unsupported_or_reserved_events_are_explicit() {
        let plain = Modifiers::default();
        assert_eq!(
            encode(Key::Function(1), plain, "", TermMode::empty()).unwrap(),
            b"\x1bOP"
        );
        assert_eq!(
            encode(
                Key::Function(12),
                Modifiers { alt: true, ..plain },
                "",
                TermMode::empty()
            )
            .unwrap(),
            b"\x1b[24;3~"
        );
        assert_eq!(
            encode(Key::Function(13), plain, "", TermMode::empty()),
            None
        );
        assert_eq!(
            encode(
                Key::Character('c'),
                Modifiers {
                    meta: true,
                    ..plain
                },
                "c",
                TermMode::empty()
            ),
            None
        );
        assert_eq!(
            encode(
                Key::Character('x'),
                Modifiers { alt: true, ..plain },
                "x",
                TermMode::empty()
            )
            .unwrap(),
            b"\x1bx"
        );
        assert_eq!(
            encode(
                Key::Text,
                Modifiers {
                    control: true,
                    ..plain
                },
                "x",
                TermMode::empty()
            ),
            None
        );
    }

    #[test]
    fn option_composition_of_ascii_is_typed_and_option_on_the_key_itself_stays_meta() {
        let option = Modifiers {
            alt: true,
            ..Modifiers::default()
        };
        // The Italian layout's ò key: FLTK reports the US keysym of its
        // position (';'), and Option composes '@'.
        let at = encode(Key::Character(';'), option, "@", TermMode::empty()).unwrap();
        // Option+x typing x itself, and Option+Backspace, are Meta everywhere.
        assert_eq!(encode(Key::Character('x'), option, "x", TermMode::empty()).unwrap(), b"\x1bx");
        assert_eq!(encode(Key::Backspace, option, "", TermMode::empty()).unwrap(), b"\x1b\x7f");
        if cfg!(target_os = "macos") {
            assert_eq!(at, b"@");
            assert_eq!(encode(Key::Character('\''), option, "#", TermMode::empty()).unwrap(), b"#");
        } else {
            assert_eq!(at, b"\x1b@");
        }
    }
}
