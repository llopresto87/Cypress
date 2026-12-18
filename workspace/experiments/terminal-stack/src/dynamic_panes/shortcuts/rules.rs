//! Which chords a shortcut may use. One pure check, [`validate`], run when a
//! chord is recorded, when a reset would bring a default back, and when a saved
//! file is loaded; nothing it refuses is ever bound, so nothing it refuses is
//! ever taken from a terminal.
//!
//! How each class meets `terminal_input::encode` (the bytes a key would send):
//!
//! * no modifier, or Shift alone: the key's text. Refused ([`Reason::Typing`]).
//! * Ctrl (no Shift): a control code, `Ctrl+C` 0x03, `Ctrl+D` 0x04, `Ctrl+R`
//!   0x12 and the rest. Refused ([`Reason::ControlCode`]).
//! * Alt, or Option on macOS: Escape before the key (Meta), and on macOS Option
//!   composes characters. Refused ([`Reason::Meta`]).
//! * Ctrl+Alt: Escape before a control code, and on Windows and many Linux
//!   layouts the AltGr key, which types characters. Refused ([`Reason::CtrlAlt`]).
//! * Ctrl+Shift with a letter, digit or symbol: the same control code as Ctrl
//!   with the key, so a program loses nothing it could not get from plain Ctrl.
//!   Allowed. With an arrow, Page Up/Down, Home, End, Insert, Delete or an F
//!   key, xterm's modifier-6 sequence (`ESC [1;6A`), which few programs bind.
//!   Allowed: the workspace's defaults have used these since the start.
//! * Ctrl or Shift with an F key (no Alt): xterm's modified F-key sequence.
//!   Allowed, as the brief for this page asks.
//! * Cmd on macOS: `encode` returns nothing for Meta, so the terminal never
//!   sees it. Allowed, except the chords macOS itself takes ([`Reason::System`]).
//!   Elsewhere the same key is Super, which the desktop takes: refused.
//! * Escape, Enter, Tab, Backspace and Space, with any modifier: they stay with
//!   the terminal and with keyboard focus ([`Reason::EditingKey`]).
//! * The clipboard chords (`main.rs`: `clipboard_copy_shortcut`,
//!   `clipboard_paste_shortcut`) ([`Reason::Clipboard`]), except Linux's
//!   Ctrl+Shift+V, which a shortcut may take from paste
//!   (`main.rs`: `linux_paste_chord`), and any chord another
//!   command or a built-in key already holds ([`Reason::Taken`]).
use super::binding::{Binding, Mods};
use super::{Spec, Table, Target};
use fltk::enums::Key;

/// Why a chord cannot be a shortcut. The message names the chord and says what
/// the key would do instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::dynamic_panes) enum Reason {
    /// A modifier on its own, or a key no shortcut can carry.
    Unsupported,
    /// No modifier, or Shift alone: the key types text.
    Typing,
    /// Ctrl without Shift: a control code for the program in the terminal.
    ControlCode,
    /// Alt or Option: the terminal's Meta prefix; Option also composes text.
    Meta,
    /// Ctrl+Alt: AltGr on many layouts, and an Escape-prefixed control code.
    CtrlAlt,
    /// Escape, Enter, Tab, Backspace or Space.
    EditingKey,
    /// The copy or paste chord.
    Clipboard,
    /// The operating system or the desktop takes it.
    System,
    /// Another command, or a built-in key, already holds it.
    Taken(&'static str),
    /// The row is a fixed key and cannot be changed.
    Fixed,
}

impl Reason {
    /// The note shown under the row, naming `binding`.
    pub(in crate::dynamic_panes) fn message(self, binding: Binding, mac: bool) -> String {
        let chord = binding.display(mac);
        let key = binding.key_name();
        match self {
            Reason::Unsupported => "That key cannot be part of a shortcut.".to_owned(),
            Reason::Typing => format!(
                "{chord} types into the terminal. Add {}.",
                if mac { "Cmd, or Ctrl+Shift" } else { "Ctrl+Shift" }
            ),
            Reason::ControlCode => format!(
                "{chord} sends a control code to the program in the terminal (as Ctrl+C or Ctrl+D do). Ctrl+Shift+{key} is free for shortcuts."
            ),
            Reason::Meta => format!(
                "{chord} reaches the terminal as Meta (Escape, then the key){}.",
                if mac { ", and Option types characters" } else { "" }
            ),
            Reason::CtrlAlt => format!(
                "{chord}: Ctrl+Alt is AltGr on many keyboards, which types characters, and the terminal reads it as a control code."
            ),
            Reason::EditingKey => {
                format!("{key} stays with the terminal and the keyboard, with any modifier.")
            }
            Reason::Clipboard => format!("{chord} is the copy or paste shortcut."),
            Reason::System => format!(
                "{chord} belongs to {}.",
                if mac { "macOS" } else { "the desktop (the Super key)" }
            ),
            Reason::Taken(label) => format!("{chord} is already used by {label}."),
            Reason::Fixed => "This key is fixed and cannot be changed here.".to_owned(),
        }
    }
}

/// The chords macOS takes before an application sees them, or that every Mac
/// user expects to keep (quit, hide, minimize, the app switcher, Spotlight, the
/// screenshots, lock screen, full screen, log out, the Dock).
const MAC_SYSTEM: [(char, Mods); 21] = [
    ('q', Mods::CMD),
    ('h', Mods::CMD),
    ('h', Mods::CMD.with(Mods::ALT)),
    ('m', Mods::CMD),
    ('m', Mods::CMD.with(Mods::ALT)),
    ('`', Mods::CMD),
    ('`', Mods::CMD.with(Mods::SHIFT)),
    (' ', Mods::CMD),
    (' ', Mods::CMD.with(Mods::ALT)),
    (' ', Mods::CMD.with(Mods::CTRL)),
    ('3', Mods::CMD.with(Mods::SHIFT)),
    ('4', Mods::CMD.with(Mods::SHIFT)),
    ('5', Mods::CMD.with(Mods::SHIFT)),
    ('3', Mods::CMD.with(Mods::SHIFT).with(Mods::CTRL)),
    ('4', Mods::CMD.with(Mods::SHIFT).with(Mods::CTRL)),
    ('q', Mods::CMD.with(Mods::CTRL)),
    ('f', Mods::CMD.with(Mods::CTRL)),
    ('q', Mods::CMD.with(Mods::SHIFT)),
    ('q', Mods::CMD.with(Mods::SHIFT).with(Mods::ALT)),
    ('d', Mods::CMD.with(Mods::ALT)),
    ('/', Mods::CMD.with(Mods::SHIFT)),
];

fn editing_key(binding: Binding) -> bool {
    binding.char() == Some(' ')
        || [Key::Escape, Key::Enter, Key::Tab, Key::BackSpace].contains(&binding.key())
}

/// The class rule alone: whether a terminal could need `binding`.
fn safe_chord(binding: Binding, mac: bool) -> Result<(), Reason> {
    let mods = binding.mods;
    if mods.has(Mods::CMD) {
        if !mac {
            return Err(Reason::System);
        }
        let system = MAC_SYSTEM
            .iter()
            .any(|(key, held)| binding.char() == Some(*key) && mods == *held);
        return if system { Err(Reason::System) } else { Ok(()) };
    }
    if mods.has(Mods::CTRL) && mods.has(Mods::ALT) {
        return Err(Reason::CtrlAlt);
    }
    if mods.has(Mods::ALT) {
        return Err(Reason::Meta);
    }
    if mods == Mods::CTRL_SHIFT {
        return Ok(());
    }
    if binding.is_function_key() && (mods == Mods::CTRL || mods == Mods::SHIFT) {
        return Ok(());
    }
    if mods.has(Mods::CTRL) {
        return Err(Reason::ControlCode);
    }
    Err(Reason::Typing)
}

/// The clipboard chords, from the functions that act on them.
fn clipboard(binding: Binding, mac: bool, table: &Table) -> bool {
    let host = mac == cfg!(target_os = "macos");
    let (key, state) = (binding.key(), binding.mods.to_state());
    let paste = crate::clipboard_paste_shortcut(key, state) && !crate::linux_paste_chord(key, state);
    (host && (crate::clipboard_copy_shortcut(key, state) || paste))
        || table.owner(binding, "").is_some_and(|spec| spec.id.starts_with("clipboard."))
}

/// Whether `binding` may be the shortcut of the command `id`, given every other
/// shortcut in `table`, on macOS (`mac`) or elsewhere.
pub(in crate::dynamic_panes) fn validate_on(
    binding: Binding,
    id: &str,
    table: &Table,
    mac: bool,
) -> Result<(), Reason> {
    if binding.char().is_none() && binding.key_name() == "?" {
        return Err(Reason::Unsupported);
    }
    if editing_key(binding) {
        return Err(Reason::EditingKey);
    }
    if clipboard(binding, mac, table) {
        return Err(Reason::Clipboard);
    }
    safe_chord(binding, mac)?;
    match table.owner(binding, id) {
        Some(spec) => Err(Reason::Taken(spec.label)),
        None => Ok(()),
    }
}

/// [`validate_on`] for this platform.
pub(in crate::dynamic_panes) fn validate(binding: Binding, id: &str, table: &Table) -> Result<(), Reason> {
    validate_on(binding, id, table, cfg!(target_os = "macos"))
}

/// Whether a spec can be rebound at all.
pub(in crate::dynamic_panes) fn customizable(spec: &Spec) -> bool {
    matches!(spec.target, Target::Command(..))
}
