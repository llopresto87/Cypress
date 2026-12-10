//! One key chord in a canonical form: what a key event, a stored text and a
//! default all reduce to, so that comparing two bindings is comparing two values.
//!
//! The canonical form:
//!
//! * a letter is lowercase, whatever the Shift or Caps Lock state reported;
//! * a US shifted symbol (`!` to `(`, `>`, `<`, `{`, `}` and the rest) reported
//!   with Shift held becomes its unshifted key with Shift: X11 reports the
//!   unshifted key, other backends the symbol, and both must be the same chord;
//! * a key code outside printable ASCII is accepted only when it is one of the
//!   named keys below. FLTK's `to_char` truncates X11 keysyms to one byte, so a
//!   non-ASCII key such as Page Down would otherwise alias a letter.
//!
//! The text form is platform neutral and stable ("Ctrl+Shift+W", "Cmd+K",
//! "Ctrl+Shift+Page Down"): modifiers in the macOS order Ctrl, Alt, Shift, Cmd,
//! then the key. It is what the preferences file stores.
use fltk::enums::{Key, Shortcut};

/// The modifiers of a chord, as bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(in crate::dynamic_panes) struct Mods(u8);

impl Mods {
    pub(in crate::dynamic_panes) const NONE: Mods = Mods(0);
    pub(in crate::dynamic_panes) const CTRL: Mods = Mods(1);
    pub(in crate::dynamic_panes) const ALT: Mods = Mods(2);
    pub(in crate::dynamic_panes) const SHIFT: Mods = Mods(4);
    /// Command on macOS; the Super (Windows) key elsewhere. FLTK calls it Meta.
    pub(in crate::dynamic_panes) const CMD: Mods = Mods(8);
    pub(in crate::dynamic_panes) const CTRL_SHIFT: Mods = Mods(1 | 4);

    pub(in crate::dynamic_panes) const fn with(self, other: Mods) -> Mods {
        Mods(self.0 | other.0)
    }

    pub(in crate::dynamic_panes) const fn has(self, other: Mods) -> bool {
        self.0 & other.0 == other.0 && other.0 != 0
    }

    pub(in crate::dynamic_panes) fn from_state(state: Shortcut) -> Mods {
        let mut mods = Mods::NONE;
        for (flag, bit) in [
            (Shortcut::Ctrl, Mods::CTRL),
            (Shortcut::Alt, Mods::ALT),
            (Shortcut::Shift, Mods::SHIFT),
            (Shortcut::Meta, Mods::CMD),
        ] {
            if state.contains(flag) {
                mods = mods.with(bit);
            }
        }
        mods
    }

    pub(in crate::dynamic_panes) fn to_state(self) -> Shortcut {
        let mut state = Shortcut::None;
        for (flag, bit) in [
            (Shortcut::Ctrl, Mods::CTRL),
            (Shortcut::Alt, Mods::ALT),
            (Shortcut::Shift, Mods::SHIFT),
            (Shortcut::Meta, Mods::CMD),
        ] {
            if self.has(bit) {
                state |= flag;
            }
        }
        state
    }
}

/// A key and its modifiers, canonical (see the module notes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::dynamic_panes) struct Binding {
    /// FLTK key bits: a printable ASCII code (letters lowercase) or a named key.
    key: i32,
    pub(in crate::dynamic_panes) mods: Mods,
}

/// The named keys a binding may carry beyond printable ASCII, with their text.
const NAMED: [(Key, &str); 26] = [
    (Key::Left, "Left"),
    (Key::Right, "Right"),
    (Key::Up, "Up"),
    (Key::Down, "Down"),
    (Key::Home, "Home"),
    (Key::End, "End"),
    (Key::PageUp, "Page Up"),
    (Key::PageDown, "Page Down"),
    (Key::Insert, "Insert"),
    (Key::Delete, "Delete"),
    (Key::Escape, "Escape"),
    (Key::Enter, "Enter"),
    (Key::Tab, "Tab"),
    (Key::BackSpace, "Backspace"),
    (Key::F1, "F1"),
    (Key::F2, "F2"),
    (Key::F3, "F3"),
    (Key::F4, "F4"),
    (Key::F5, "F5"),
    (Key::F6, "F6"),
    (Key::F7, "F7"),
    (Key::F8, "F8"),
    (Key::F9, "F9"),
    (Key::F10, "F10"),
    (Key::F11, "F11"),
    (Key::F12, "F12"),
];

/// Other spellings `parse` accepts for a named key.
const KEY_ALIASES: [(&str, Key); 9] = [
    ("pageup", Key::PageUp),
    ("pgup", Key::PageUp),
    ("pagedown", Key::PageDown),
    ("pgdn", Key::PageDown),
    ("esc", Key::Escape),
    ("return", Key::Enter),
    ("del", Key::Delete),
    ("ins", Key::Insert),
    ("back space", Key::BackSpace),
];

/// US shifted symbols and the key that types them.
const SHIFTED: [(char, char); 21] = [
    ('!', '1'),
    ('@', '2'),
    ('#', '3'),
    ('$', '4'),
    ('%', '5'),
    ('^', '6'),
    ('&', '7'),
    ('*', '8'),
    ('(', '9'),
    (')', '0'),
    ('_', '-'),
    ('+', '='),
    ('{', '['),
    ('}', ']'),
    ('|', '\\'),
    (':', ';'),
    ('"', '\''),
    ('<', ','),
    ('>', '.'),
    ('?', '/'),
    ('~', '`'),
];

impl Binding {
    /// A binding from parts, normalized. `None` for a key no binding can carry
    /// (a modifier alone, a keypad key, a non-ASCII keysym).
    pub(in crate::dynamic_panes) fn new(key: Key, mods: Mods) -> Option<Binding> {
        let bits = key.bits();
        if bits == Key::KPEnter.bits() {
            return Some(Binding { key: Key::Enter.bits(), mods });
        }
        if (32..=126).contains(&bits) {
            let mut c = bits as u8 as char;
            if c.is_ascii_uppercase() {
                c = c.to_ascii_lowercase();
            } else if mods.has(Mods::SHIFT) {
                if let Some((_, base)) = SHIFTED.iter().find(|(symbol, _)| *symbol == c) {
                    c = *base;
                }
            }
            // A shifted symbol is only folded when Shift is held, so Ctrl with a
            // reported `>` stays a chord of its own, as before.
            return Some(Binding { key: c as i32, mods });
        }
        NAMED
            .iter()
            .any(|(named, _)| *named == key)
            .then_some(Binding { key: bits, mods })
    }

    /// The binding a key event is, if any.
    pub(in crate::dynamic_panes) fn from_event(key: Key, state: Shortcut) -> Option<Binding> {
        Binding::new(key, Mods::from_state(state))
    }

    /// Ctrl+Shift with `key`: the workspace's default chord family.
    pub(in crate::dynamic_panes) const fn ctrl_shift(key: Key) -> Binding {
        Binding { key: key.bits(), mods: Mods::CTRL_SHIFT }
    }

    /// `key` (already canonical) with `mods`.
    pub(in crate::dynamic_panes) const fn of(key: Key, mods: Mods) -> Binding {
        Binding { key: key.bits(), mods }
    }

    pub(in crate::dynamic_panes) fn key(self) -> Key {
        Key::from_i32(self.key)
    }

    /// The key as a character, for a printable key.
    pub(in crate::dynamic_panes) fn char(self) -> Option<char> {
        (32..=126).contains(&self.key).then_some(self.key as u8 as char)
    }

    pub(in crate::dynamic_panes) fn is_function_key(self) -> bool {
        (Key::F1.bits()..=Key::F12.bits()).contains(&self.key)
    }

    /// The key's own name: "W", "1", ".", "Plus", "Space", "Page Down", "F5".
    pub(in crate::dynamic_panes) fn key_name(self) -> String {
        match self.char() {
            Some(' ') => "Space".to_owned(),
            Some('+') => "Plus".to_owned(),
            Some(c) => c.to_ascii_uppercase().to_string(),
            None => NAMED
                .iter()
                .find(|(key, _)| key.bits() == self.key)
                .map_or_else(|| "?".to_owned(), |(_, name)| (*name).to_owned()),
        }
    }

    /// The stable stored form: "Ctrl+Alt+Shift+Cmd+K", modifiers in that order.
    pub(in crate::dynamic_panes) fn text(self) -> String {
        let mut parts: Vec<String> = modifier_words(self.mods)
            .into_iter()
            .map(str::to_owned)
            .collect();
        parts.push(self.key_name());
        parts.join("+")
    }

    /// The form shown in a tooltip or a hint: the stored form, with the macOS
    /// names "Option" for Alt on macOS and "Super" for Meta elsewhere.
    pub(in crate::dynamic_panes) fn display(self, mac: bool) -> String {
        let mut parts: Vec<String> = modifier_words(self.mods)
            .into_iter()
            .map(|word| match word {
                "Alt" if mac => "Option",
                "Cmd" if !mac => "Super",
                other => other,
            })
            .map(str::to_owned)
            .collect();
        parts.push(self.key_name());
        parts.join("+")
    }

    /// The keycaps a row draws, in platform order: on macOS the modifier glyphs
    /// ⌃ ⌥ ⇧ ⌘; elsewhere the words.
    pub(in crate::dynamic_panes) fn caps(self, mac: bool) -> Vec<String> {
        let mut caps: Vec<String> = modifier_words(self.mods)
            .into_iter()
            .map(|word| {
                if mac {
                    match word {
                        "Ctrl" => "\u{2303}",
                        "Alt" => "\u{2325}",
                        "Shift" => "\u{21e7}",
                        _ => "\u{2318}",
                    }
                } else if word == "Cmd" {
                    "Super"
                } else {
                    word
                }
                .to_owned()
            })
            .collect();
        caps.push(self.key_name());
        caps
    }

    /// Parse the stored form. Case and the common other spellings ("Control",
    /// "Option", "Command", "Esc", "PageUp") are accepted; the result is
    /// canonical, so `parse(b.text()) == Some(b)`.
    pub(in crate::dynamic_panes) fn parse(text: &str) -> Option<Binding> {
        let parts: Vec<&str> = text.split('+').map(str::trim).collect();
        let (key, modifiers) = parts.split_last()?;
        let mut mods = Mods::NONE;
        for word in modifiers {
            let bit = match word.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => Mods::CTRL,
                "alt" | "option" | "opt" => Mods::ALT,
                "shift" => Mods::SHIFT,
                "cmd" | "command" | "meta" | "super" => Mods::CMD,
                _ => return None,
            };
            mods = mods.with(bit);
        }
        Binding::new(parse_key(key)?, mods)
    }
}

/// The modifier words of `mods`, in Ctrl, Alt, Shift, Cmd order.
fn modifier_words(mods: Mods) -> Vec<&'static str> {
    [
        (Mods::CTRL, "Ctrl"),
        (Mods::ALT, "Alt"),
        (Mods::SHIFT, "Shift"),
        (Mods::CMD, "Cmd"),
    ]
    .into_iter()
    .filter(|(bit, _)| mods.has(*bit))
    .map(|(_, word)| word)
    .collect()
}

fn parse_key(word: &str) -> Option<Key> {
    if word.is_empty() {
        return None;
    }
    let lower = word.to_ascii_lowercase();
    if lower == "plus" {
        return Some(Key::from_char('+'));
    }
    if lower == "space" {
        return Some(Key::from_char(' '));
    }
    let mut chars = word.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return (c.is_ascii_graphic()).then(|| Key::from_char(c));
    }
    NAMED
        .iter()
        .find(|(_, name)| name.eq_ignore_ascii_case(word))
        .map(|(key, _)| *key)
        .or_else(|| {
            KEY_ALIASES
                .iter()
                .find(|(alias, _)| *alias == lower)
                .map(|(_, key)| *key)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cs(c: char) -> Binding {
        Binding::new(Key::from_char(c), Mods::CTRL_SHIFT).unwrap()
    }

    #[test]
    fn letters_are_lowercase_and_shifted_symbols_fold_to_their_key() {
        assert_eq!(cs('W'), cs('w'));
        assert_eq!(cs('>'), cs('.'));
        assert_eq!(cs('@'), cs('2'));
        assert_eq!(cs('{'), cs('['));
        // Without Shift a symbol is a key of its own, never folded.
        let ctrl_gt = Binding::new(Key::from_char('>'), Mods::CTRL).unwrap();
        assert_ne!(ctrl_gt, Binding::new(Key::from_char('.'), Mods::CTRL).unwrap());
        assert_eq!(
            Binding::new(Key::KPEnter, Mods::CTRL_SHIFT),
            Binding::new(Key::Enter, Mods::CTRL_SHIFT)
        );
    }

    #[test]
    fn truncated_keysyms_and_modifier_keys_are_not_bindings() {
        // 0xff56 (Page Down) truncated to one byte is 'V'; it must not alias.
        assert_eq!(Key::PageDown.bits() as u8 as char, 'V');
        assert_ne!(Binding::new(Key::PageDown, Mods::CTRL_SHIFT), Some(cs('v')));
        for key in [Key::ShiftL, Key::ControlR, Key::MetaL, Key::AltL, Key::CapsLock, Key::Menu, Key::KP, Key::from_i32(0x00e9)] {
            assert_eq!(Binding::new(key, Mods::CTRL_SHIFT), None, "{key:?}");
        }
    }

    #[test]
    fn the_text_form_is_stable_and_round_trips() {
        let cases = [
            (cs('w'), "Ctrl+Shift+W"),
            (Binding::new(Key::PageDown, Mods::CTRL_SHIFT).unwrap(), "Ctrl+Shift+Page Down"),
            (Binding::new(Key::from_char('k'), Mods::CMD).unwrap(), "Cmd+K"),
            (Binding::new(Key::from_char('+'), Mods::CMD).unwrap(), "Cmd+Plus"),
            (Binding::new(Key::F5, Mods::CTRL.with(Mods::ALT).with(Mods::SHIFT).with(Mods::CMD)).unwrap(), "Ctrl+Alt+Shift+Cmd+F5"),
            (cs('.'), "Ctrl+Shift+."),
        ];
        for (binding, text) in cases {
            assert_eq!(binding.text(), text);
            assert_eq!(Binding::parse(text), Some(binding), "{text}");
            assert_eq!(Binding::parse(&binding.text()).unwrap().text(), text);
        }
        // Other spellings and case parse to the same canonical chord.
        assert_eq!(Binding::parse("control+SHIFT+w"), Some(cs('w')));
        assert_eq!(Binding::parse("Shift + Ctrl + PageDown"), Binding::new(Key::PageDown, Mods::CTRL_SHIFT));
        assert_eq!(Binding::parse("Command+k"), Binding::new(Key::from_char('k'), Mods::CMD));
        assert_eq!(Binding::parse("Ctrl+Shift+>"), Some(cs('.')));
    }

    #[test]
    fn damaged_text_does_not_parse() {
        for text in ["", "+", "Ctrl+", "Ctrl++", "Hyper+K", "Ctrl+Shift+F13", "Ctrl+Shift+é", "Ctrl+Shift+WW", "None"] {
            assert_eq!(Binding::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn display_follows_the_platform_names_and_glyph_order() {
        let chord = Binding::new(Key::from_char('k'), Mods::CMD.with(Mods::SHIFT).with(Mods::ALT).with(Mods::CTRL)).unwrap();
        assert_eq!(chord.display(true), "Ctrl+Option+Shift+Cmd+K");
        assert_eq!(chord.display(false), "Ctrl+Alt+Shift+Super+K");
        assert_eq!(chord.caps(true), ["\u{2303}", "\u{2325}", "\u{21e7}", "\u{2318}", "K"]);
        assert_eq!(cs('w').caps(false), ["Ctrl", "Shift", "W"]);
        assert_eq!(cs('w').display(true), "Ctrl+Shift+W");
    }

    #[test]
    fn modifier_state_round_trips_through_fltk_flags() {
        let all = Mods::CTRL.with(Mods::ALT).with(Mods::SHIFT).with(Mods::CMD);
        assert_eq!(Mods::from_state(all.to_state()), all);
        // Lock and button bits are not modifiers.
        let noisy = Shortcut::Ctrl | Shortcut::Shift | Shortcut::from_i32(0x0001_0000 | 0x0010_0000);
        assert_eq!(Mods::from_state(noisy), Mods::CTRL_SHIFT);
    }
}
