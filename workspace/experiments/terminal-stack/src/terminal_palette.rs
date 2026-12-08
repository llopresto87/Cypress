//! The terminal palette: the colours a terminal draws when a program has not
//! chosen its own, independent of the interface theme.
//!
//! Two axes are separate settings. The interface theme (`theme.rs`) colours
//! the chrome; this module colours the terminal grid. `Mode::MatchInterface`
//! (the default) follows the interface theme, so a light interface with a dark
//! terminal and the reverse both work by choosing `Dark` or `Light` here.
//!
//! Colour sources, highest priority first, are unchanged from before:
//! 1. a colour the program set itself (OSC 4, 10, 11, 12), kept by the
//!    terminal engine and read in `render.rs` before this palette;
//! 2. an explicit truecolor cell colour, passed through untouched;
//! 3. the fixed xterm values for indexed colours 16 to 255;
//! 4. this palette (the sixteen ANSI colours, the default foreground and
//!    background, the cursor), after the user's per-token overrides.
//!
//! State is in memory only. A later phase persists the mode and the overrides.

// The Settings phase consumes the mode, token, override and check API; until
// then only the renderer reads `current()`.
#![allow(dead_code)]

use crate::theme::Rgb;
use std::sync::Mutex;

/// The resolved colours the renderer uses. Small and `Copy`, so a draw pass
/// reads it once and never takes a lock per cell.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TerminalPalette {
    pub(crate) foreground: Rgb,
    pub(crate) background: Rgb,
    pub(crate) cursor: Rgb,
    pub(crate) selection_background: Rgb,
    /// Derived from the selection background unless a preset names it.
    pub(crate) selection_text: Rgb,
    /// The colour for a recognised reference in terminal output. Derived so it
    /// stays readable on the effective background.
    pub(crate) link: Rgb,
    pub(crate) ansi: [Rgb; 16],
}

/// Dark terminal, identical to the colours the dark interface theme carried
/// before the axes were split, so the default render is unchanged.
pub(crate) const DARK: TerminalPalette = TerminalPalette {
    foreground: (225, 231, 227),
    background: (24, 28, 27),
    cursor: (134, 189, 155),
    selection_background: (154, 195, 166),
    selection_text: (22, 30, 24),
    link: (151, 211, 172),
    ansi: [
        (26, 30, 29),
        (196, 91, 91),
        (111, 168, 122),
        (199, 170, 98),
        (105, 145, 193),
        (174, 123, 181),
        (105, 175, 177),
        (215, 223, 216),
        (103, 115, 107),
        (233, 122, 120),
        (145, 204, 154),
        (228, 203, 127),
        (142, 181, 228),
        (206, 156, 214),
        (142, 210, 210),
        (247, 250, 247),
    ],
};

/// Light terminal, identical to the light interface theme's former colours.
pub(crate) const LIGHT: TerminalPalette = TerminalPalette {
    foreground: (32, 42, 37),
    background: (247, 249, 247),
    cursor: (56, 106, 74),
    selection_background: (44, 94, 64),
    selection_text: (255, 255, 255),
    link: (41, 96, 62),
    ansi: [
        (23, 31, 27),
        (149, 40, 47),
        (32, 107, 60),
        (119, 86, 24),
        (38, 77, 148),
        (124, 54, 133),
        (26, 96, 104),
        (73, 89, 80),
        (83, 99, 91),
        (170, 43, 52),
        (37, 120, 66),
        (133, 87, 22),
        (41, 87, 161),
        (140, 62, 149),
        (27, 105, 116),
        (40, 60, 48),
    ],
};

/// The terminal colours drawn in the owner's visual reference
/// (`workspace/design/visual-reference-v2`). The background, foreground,
/// cursor, bright black, green, yellow and blue are read from the mockup's
/// SVG (#0e1519, #d7e3e1, #a1cdb1, #54686c, #85be9d, #dbb584, #90bdcf). The
/// mockup shows no red, magenta or cyan, so those, the bright variants and
/// the selection colour are this module's own choices in the same muted range.
/// It is what "Match interface theme" draws under the dark interface; the
/// "Dark" preset keeps the earlier colours for anyone who prefers them.
pub(crate) const REFERENCE: TerminalPalette = TerminalPalette {
    foreground: (215, 227, 225),
    background: (14, 21, 25),
    cursor: (161, 205, 177),
    selection_background: (58, 81, 70),
    selection_text: (237, 244, 240),
    link: (161, 205, 177),
    ansi: [
        (24, 34, 39),
        (214, 117, 117),
        (133, 190, 157),
        (219, 181, 132),
        (144, 189, 207),
        (190, 150, 205),
        (130, 200, 200),
        (215, 227, 225),
        (84, 104, 108),
        (236, 142, 140),
        (161, 205, 177),
        (234, 205, 156),
        (172, 210, 226),
        (214, 178, 226),
        (160, 218, 218),
        (237, 244, 240),
    ],
};

/// The black of the High contrast terminal palette: exactly #000000. The renderer
/// converts every colour through `theme::color`, which maps pure black to FLTK's
/// own black (`Color::from_rgb(0, 0, 0)` would be colour 0, the foreground).
pub(crate) const HC_BLACK: Rgb = (0, 0, 0);

/// The terminal under the High contrast interface: black, white text, and
/// bright ANSI colours that each read at 7:1 or better on it (colour 0 is the
/// black itself, by definition). The cursor is cyan, the selection is white on a
/// saturated blue, and links are the interface's bright green.
pub(crate) const HIGH_CONTRAST: TerminalPalette = TerminalPalette {
    foreground: (255, 255, 255),
    background: HC_BLACK,
    cursor: (26, 235, 255),
    selection_background: (0, 40, 208),
    selection_text: (255, 255, 255),
    link: (63, 242, 63),
    ansi: [
        HC_BLACK,
        (255, 102, 102),
        (63, 242, 63),
        (255, 255, 0),
        (120, 160, 255),
        (255, 119, 255),
        (26, 235, 255),
        (230, 230, 230),
        (154, 154, 154),
        (255, 140, 140),
        (130, 255, 130),
        (255, 255, 120),
        (150, 185, 255),
        (255, 160, 255),
        (120, 245, 255),
        (255, 255, 255),
    ],
};

/// Which preset the terminal draws with before overrides.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Mode {
    /// Follow the interface theme: dark interface, dark terminal; light, light.
    MatchInterface,
    Dark,
    Light,
    /// The visual reference's colours.
    Reference,
}

impl Mode {
    pub(crate) const ALL: [Mode; 4] = [
        Mode::MatchInterface,
        Mode::Dark,
        Mode::Light,
        Mode::Reference,
    ];

    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "match" => Some(Self::MatchInterface),
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            "reference" => Some(Self::Reference),
            _ => None,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::MatchInterface => "match",
            Self::Dark => "dark",
            Self::Light => "light",
            Self::Reference => "reference",
        }
    }

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::MatchInterface => "Match interface theme",
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::Reference => "Cypress default",
        }
    }

    /// The preset this mode draws, given the active interface theme.
    pub(crate) fn preset(self, interface: crate::theme::Theme) -> &'static TerminalPalette {
        match self {
            Self::MatchInterface => match interface {
                // The dark interface's terminal is the reference's own colours.
                crate::theme::Theme::Dark => &REFERENCE,
                crate::theme::Theme::Light => &LIGHT,
                crate::theme::Theme::HighContrast => &HIGH_CONTRAST,
            },
            Self::Dark => &DARK,
            Self::Light => &LIGHT,
            Self::Reference => &REFERENCE,
        }
    }
}

/// One editable palette colour.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Token {
    Foreground,
    Background,
    Cursor,
    SelectionBackground,
    /// The colour of a recognised reference in terminal output.
    Link,
    /// ANSI colour 0 to 15.
    Ansi(u8),
}

/// The user's per-token overrides over the chosen preset.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Overrides {
    pub(crate) foreground: Option<Rgb>,
    pub(crate) background: Option<Rgb>,
    pub(crate) cursor: Option<Rgb>,
    pub(crate) selection_background: Option<Rgb>,
    pub(crate) link: Option<Rgb>,
    pub(crate) ansi: [Option<Rgb>; 16],
}

impl Overrides {
    pub(crate) const NONE: Self = Self {
        foreground: None,
        background: None,
        cursor: None,
        selection_background: None,
        link: None,
        ansi: [None; 16],
    };

    pub(crate) fn is_empty(&self) -> bool {
        *self == Self::NONE
    }

    pub(crate) fn get(&self, token: Token) -> Option<Rgb> {
        match token {
            Token::Foreground => self.foreground,
            Token::Background => self.background,
            Token::Cursor => self.cursor,
            Token::SelectionBackground => self.selection_background,
            Token::Link => self.link,
            Token::Ansi(index) => self.ansi.get(usize::from(index)).copied().flatten(),
        }
    }

    /// Set or clear one token. An ANSI index above 15 is ignored.
    pub(crate) fn set(&mut self, token: Token, value: Option<Rgb>) {
        match token {
            Token::Foreground => self.foreground = value,
            Token::Background => self.background = value,
            Token::Cursor => self.cursor = value,
            Token::SelectionBackground => self.selection_background = value,
            Token::Link => self.link = value,
            Token::Ansi(index) => {
                if let Some(slot) = self.ansi.get_mut(usize::from(index)) {
                    *slot = value;
                }
            }
        }
    }
}

/// Parse `#rrggbb` (and only that form: seven bytes, hexadecimal digits).
pub(crate) fn parse_hex(text: &str) -> Option<Rgb> {
    let bytes = text.as_bytes();
    if bytes.len() != 7 || bytes[0] != b'#' || !bytes[1..].iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&text[at..at + 2], 16).ok();
    Some((channel(1)?, channel(3)?, channel(5)?))
}

pub(crate) fn hex((red, green, blue): Rgb) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn linear(channel: u8) -> f64 {
    let value = f64::from(channel) / 255.0;
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

pub(crate) fn luminance((red, green, blue): Rgb) -> f64 {
    0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)
}

/// WCAG contrast ratio, 1.0 to 21.0.
pub(crate) fn contrast(first: Rgb, second: Rgb) -> f64 {
    let first = luminance(first);
    let second = luminance(second);
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

/// The most legible of the candidate colours on `surface`. Ties keep the
/// earlier candidate, so the result is deterministic.
fn most_legible(surface: Rgb, candidates: &[Rgb]) -> Rgb {
    let mut best = candidates[0];
    for &candidate in &candidates[1..] {
        if contrast(candidate, surface) > contrast(best, surface) {
            best = candidate;
        }
    }
    best
}

/// Bring `foreground` one third toward `background`, rounding to nearest. The
/// renderer uses this for faint (dim) text.
pub(crate) fn faint(foreground: Rgb, background: Rgb) -> Rgb {
    let mix = |fg: u8, bg: u8| ((2 * u16::from(fg) + u16::from(bg) + 1) / 3) as u8;
    (
        mix(foreground.0, background.0),
        mix(foreground.1, background.1),
        mix(foreground.2, background.2),
    )
}

/// The effective palette for a mode, interface theme and set of overrides.
/// Pure, so tests and the Settings preview can call it without global state.
pub(crate) fn resolve(
    mode: Mode,
    interface: crate::theme::Theme,
    overrides: &Overrides,
) -> TerminalPalette {
    let mut palette = *mode.preset(interface);
    let preset_selection_background = palette.selection_background;
    if let Some(value) = overrides.foreground {
        palette.foreground = value;
    }
    if let Some(value) = overrides.background {
        palette.background = value;
    }
    if let Some(value) = overrides.cursor {
        palette.cursor = value;
    }
    if let Some(value) = overrides.selection_background {
        palette.selection_background = value;
    }
    for (slot, value) in palette.ansi.iter_mut().zip(overrides.ansi) {
        if let Some(value) = value {
            *slot = value;
        }
    }
    // Selection text follows the selection background it sits on. A preset's
    // own choice stands until that background is edited.
    if palette.selection_background != preset_selection_background {
        palette.selection_text = most_legible(
            palette.selection_background,
            &[
                palette.foreground,
                palette.background,
                (0, 0, 0),
                (255, 255, 255),
            ],
        );
    }
    // A link is a reference on the terminal background: a colour the user chose
    // stands as it is; a preset's keeps while it reads, otherwise use whatever
    // reads best.
    if let Some(value) = overrides.link {
        palette.link = value;
    } else if contrast(palette.link, palette.background) < 4.5 {
        palette.link = most_legible(
            palette.background,
            &[
                palette.link,
                palette.ansi[10],
                palette.foreground,
                (0, 0, 0),
                (255, 255, 255),
            ],
        );
    }
    // A chosen pure black stays pure black: the renderer maps it to FLTK's black.
    let safe = |rgb: Rgb| rgb;
    palette.foreground = safe(palette.foreground);
    palette.background = safe(palette.background);
    palette.cursor = safe(palette.cursor);
    palette.selection_background = safe(palette.selection_background);
    palette.selection_text = safe(palette.selection_text);
    palette.link = safe(palette.link);
    palette.ansi = palette.ansi.map(safe);
    palette
}

/// A problem found while checking a proposed override.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Finding {
    /// Applied, with an advisory about how it reads.
    Warning(String),
    /// Not accepted: only an ANSI index outside 0 to 15, which no control sends.
    Rejected(&'static str),
}

/// Check what `value` would do to `token`. Every colour is accepted: the
/// findings are advisories ("Low contrast 2.1:1 (applied)") and never block.
pub(crate) fn check_override(
    mode: Mode,
    interface: crate::theme::Theme,
    overrides: &Overrides,
    token: Token,
    value: Rgb,
) -> Vec<Finding> {
    if matches!(token, Token::Ansi(index) if index > 15) {
        return vec![Finding::Rejected("ANSI colours are numbered 0 to 15")];
    }
    let mut proposed = *overrides;
    proposed.set(token, Some(value));
    let palette = resolve(mode, interface, &proposed);
    let mut findings = Vec::new();
    let low = |what: &str, ratio: f64| Finding::Warning(format!("Low contrast {ratio:.1}:1 for {what} (applied)"));
    let text = contrast(palette.foreground, palette.background);
    if text < 4.5 {
        findings.push(low("text on the background", text));
    }
    let cursor = contrast(palette.cursor, palette.background);
    if cursor < 3.0 {
        findings.push(low("the cursor", cursor));
    }
    let selected = contrast(palette.selection_text, palette.selection_background);
    if selected < 4.5 {
        findings.push(low("selected text", selected));
    }
    let link = contrast(palette.link, palette.background);
    if token == Token::Link && link < 4.5 {
        findings.push(low("links", link));
    }
    if let Token::Ansi(index) = token {
        // Entry 0 and 8 are the dark end and may sit close to the background.
        let floor = if matches!(index, 0 | 8) { 1.5 } else { 3.0 };
        let ratio = contrast(palette.ansi[usize::from(index)], palette.background);
        if ratio < floor {
            findings.push(low("this colour on the background", ratio));
        }
    }
    findings
}

struct State {
    mode: Mode,
    overrides: Overrides,
    initialised: bool,
}

static STATE: Mutex<State> = Mutex::new(State {
    mode: Mode::MatchInterface,
    overrides: Overrides::NONE,
    initialised: false,
});

fn with_state<T>(use_state: impl FnOnce(&mut State) -> T) -> T {
    let mut state = STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if !state.initialised {
        state.initialised = true;
        // Mirrors CYPRESS_WORKSPACE_THEME: a way to open a fixture or a trial
        // with a chosen terminal palette. Settings persistence replaces it.
        if let Some(mode) = std::env::var("CYPRESS_WORKSPACE_TERMINAL_PALETTE")
            .ok()
            .and_then(|value| Mode::parse(&value.to_ascii_lowercase()))
        {
            state.mode = mode;
        }
    }
    use_state(&mut state)
}

#[cfg(test)]
thread_local! {
    /// Lets a test choose a palette for its own thread without racing the
    /// parallel tests that read the process-wide state.
    static TEST_STATE: std::cell::Cell<Option<(Mode, Overrides)>> =
        const { std::cell::Cell::new(None) };
}

/// Run `body` with a thread-local mode and overrides (tests only).
#[cfg(test)]
pub(crate) fn with_test_state<T>(mode: Mode, overrides: Overrides, body: impl FnOnce() -> T) -> T {
    struct Restore(Option<(Mode, Overrides)>);
    impl Drop for Restore {
        fn drop(&mut self) {
            TEST_STATE.with(|cell| cell.set(self.0.take()));
        }
    }
    let _restore = Restore(TEST_STATE.with(|cell| cell.replace(Some((mode, overrides)))));
    body()
}

pub(crate) fn mode() -> Mode {
    #[cfg(test)]
    if let Some((mode, _)) = TEST_STATE.with(|cell| cell.get()) {
        return mode;
    }
    with_state(|state| state.mode)
}

pub(crate) fn overrides() -> Overrides {
    #[cfg(test)]
    if let Some((_, overrides)) = TEST_STATE.with(|cell| cell.get()) {
        return overrides;
    }
    with_state(|state| state.overrides)
}

/// The palette the terminal draws with right now.
pub(crate) fn current() -> TerminalPalette {
    resolve(mode(), crate::theme::Theme::current(), &overrides())
}

/// Choose the preset. The interface and the terminal update together on the
/// next draw; call `apply_slots` from the UI thread afterwards.
pub(crate) fn set_mode(mode: Mode) {
    with_state(|state| state.mode = mode);
    apply_slots();
}

/// Set or clear one override after checking it. A rejected value changes
/// nothing; warnings come back with the accepted change.
pub(crate) fn set_override(token: Token, value: Option<Rgb>) -> Result<Vec<Finding>, Finding> {
    let findings = match value {
        Some(value) => check_override(
            mode(),
            crate::theme::Theme::current(),
            &overrides(),
            token,
            value,
        ),
        None => Vec::new(),
    };
    if let Some(rejected) = findings
        .iter()
        .find(|finding| matches!(finding, Finding::Rejected(_)))
    {
        return Err(rejected.clone());
    }
    with_state(|state| state.overrides.set(token, value));
    apply_slots();
    Ok(findings)
}

/// Restore a saved mode and overrides (startup, and after a theme change). Every
/// saved colour is kept as chosen: nothing is dropped for being unreadable.
pub(crate) fn restore(mode: Option<Mode>, overrides: Overrides) {
    let mode = mode.unwrap_or(Mode::MatchInterface);
    with_state(|state| {
        state.mode = mode;
        state.overrides = overrides;
    });
    apply_slots();
}

/// Clear every override.
pub(crate) fn reset_overrides() {
    with_state(|state| state.overrides = Overrides::NONE);
    apply_slots();
}

/// Point FLTK's three terminal colour slots at the effective palette, so
/// widgets that read them (the console frame, the review display, the pane
/// header strip) follow it. `Theme::apply` rewrites these slots from the
/// interface theme, so call this after every `Theme::apply`. UI thread only.
pub(crate) fn apply_slots() {
    use crate::theme::Role;
    let palette = current();
    for (role, (red, green, blue)) in [
        (Role::TerminalBackground, palette.background),
        (Role::TerminalText, palette.foreground),
        (Role::SelectionBackground, palette.selection_background),
    ] {
        fltk::app::set_color(role.color(), red, green, blue);
    }
}

/// Keep the three slots equal to the effective palette without any caller
/// remembering to. `Theme::apply` rewrites them from the interface theme, and
/// the mode or an override can change at any time, so the grid draw calls this
/// first. It compares three colours and only repaints when one differs.
pub(crate) fn sync_slots() {
    use crate::theme::Role;
    let palette = current();
    let stale = [
        (Role::TerminalBackground, palette.background),
        (Role::TerminalText, palette.foreground),
        (Role::SelectionBackground, palette.selection_background),
    ]
    .into_iter()
    .any(|(role, wanted)| role.color().to_rgb() != wanted);
    if stale {
        apply_slots();
        fltk::app::redraw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;

    #[test]
    fn default_presets_keep_the_colours_the_interface_themes_carried() {
        // The terminal colours used to live in the interface palette. They are
        // pinned here so the default terminal pixels stay what they were.
        assert_eq!(DARK.foreground, (225, 231, 227));
        assert_eq!(DARK.background, (24, 28, 27));
        assert_eq!(DARK.selection_background, (154, 195, 166));
        assert_eq!(DARK.selection_text, (22, 30, 24));
        assert_eq!(DARK.ansi[1], (196, 91, 91));
        assert_eq!(DARK.ansi[15], (247, 250, 247));
        assert_eq!(LIGHT.foreground, (32, 42, 37));
        assert_eq!(LIGHT.background, (247, 249, 247));
        assert_eq!(LIGHT.selection_background, (44, 94, 64));
        assert_eq!(LIGHT.selection_text, (255, 255, 255));
        assert_eq!(LIGHT.ansi[1], (149, 40, 47));
        assert_eq!(LIGHT.ansi[15], (40, 60, 48));
        assert_ne!(DARK.ansi, LIGHT.ansi);
        // The cursor used to be the chrome focus colour and the link colour the
        // chrome link colour. The interface palette has since been re-based on the
        // reference tokens (P2), so these two are pinned to the values the terminal
        // presets carried, which keeps default terminal pixels unchanged.
        assert_eq!((DARK.cursor, DARK.link), ((134, 189, 155), (151, 211, 172)));
        assert_eq!((LIGHT.cursor, LIGHT.link), ((56, 106, 74), (41, 96, 62)));
    }

    #[test]
    fn match_interface_follows_the_interface_theme_and_the_others_do_not() {
        let none = Overrides::NONE;
        assert_eq!(resolve(Mode::MatchInterface, Theme::Dark, &none), REFERENCE);
        assert_eq!(resolve(Mode::MatchInterface, Theme::Light, &none), LIGHT);
        assert_eq!(
            resolve(Mode::MatchInterface, Theme::HighContrast, &none),
            HIGH_CONTRAST
        );
        for interface in Theme::ALL {
            assert_eq!(resolve(Mode::Dark, interface, &none), DARK);
            assert_eq!(resolve(Mode::Light, interface, &none), LIGHT);
            assert_eq!(resolve(Mode::Reference, interface, &none), REFERENCE);
        }
    }

    #[test]
    fn explicit_modes_and_overrides_never_depend_on_the_interface_theme() {
        let mut custom = Overrides::NONE;
        custom.set(Token::Background, Some((0, 0, 0)));
        custom.set(Token::Foreground, Some((0, 0, 0)));
        custom.set(Token::Ansi(3), Some((0, 0, 0)));
        for mode in [Mode::Dark, Mode::Light, Mode::Reference] {
            let first = resolve(mode, Theme::Dark, &custom);
            assert_eq!(first.background, (0, 0, 0), "pure black stays black");
            for interface in Theme::ALL {
                assert_eq!(resolve(mode, interface, &custom), first, "{mode:?}");
                assert_eq!(
                    resolve(mode, interface, &Overrides::NONE),
                    *mode.preset(Theme::Dark)
                );
            }
        }
        // Match is the one link, by name.
        assert_ne!(
            resolve(Mode::MatchInterface, Theme::Dark, &Overrides::NONE),
            resolve(Mode::MatchInterface, Theme::Light, &Overrides::NONE)
        );
    }

    #[test]
    fn hex_validation_accepts_only_rrggbb() {
        assert_eq!(parse_hex("#0e1519"), Some((14, 21, 25)));
        assert_eq!(parse_hex("#ABCDEF"), Some((171, 205, 239)));
        for bad in [
            "",
            "#",
            "0e1519",
            "#0e151",
            "#0e15190",
            "#0e15g9",
            "#+e1519",
            " #0e1519",
            "#0e1519 ",
            "#０e1519",
            "rgb(1,2,3)",
            "#0e-519",
        ] {
            assert_eq!(parse_hex(bad), None, "{bad:?}");
        }
        assert_eq!(hex((14, 21, 25)), "#0e1519");
        assert_eq!(parse_hex(&hex((255, 0, 128))), Some((255, 0, 128)));
    }

    #[test]
    fn overrides_apply_per_token_and_reset_cleanly() {
        let mut overrides = Overrides::NONE;
        assert!(overrides.is_empty());
        overrides.set(Token::Background, Some((10, 11, 12)));
        overrides.set(Token::Ansi(1), Some((255, 0, 0)));
        overrides.set(Token::Ansi(99), Some((1, 2, 3)));
        assert!(!overrides.is_empty());
        let palette = resolve(Mode::Dark, Theme::Light, &overrides);
        assert_eq!(palette.background, (10, 11, 12));
        assert_eq!(palette.ansi[1], (255, 0, 0));
        assert_eq!(palette.ansi[2], DARK.ansi[2]);
        assert_eq!(palette.foreground, DARK.foreground);
        assert_eq!(overrides.get(Token::Ansi(99)), None);
        overrides.set(Token::Background, None);
        overrides.set(Token::Ansi(1), None);
        assert_eq!(resolve(Mode::Dark, Theme::Light, &overrides), DARK);
    }

    #[test]
    fn selection_text_is_derived_only_when_the_selection_is_edited() {
        let none = Overrides::NONE;
        assert_eq!(
            resolve(Mode::Dark, Theme::Dark, &none).selection_text,
            DARK.selection_text
        );
        let mut overrides = Overrides::NONE;
        for edited in [(250, 250, 250), (5, 5, 5), (120, 120, 120), (30, 90, 200)] {
            overrides.set(Token::SelectionBackground, Some(edited));
            let palette = resolve(Mode::Dark, Theme::Dark, &overrides);
            assert!(
                contrast(palette.selection_text, palette.selection_background) >= 4.5
                    || edited == (120, 120, 120),
                "{edited:?} gave {:?}",
                palette.selection_text
            );
        }
        overrides.set(Token::SelectionBackground, Some((250, 250, 250)));
        let light_selection = resolve(Mode::Dark, Theme::Dark, &overrides);
        assert!(luminance(light_selection.selection_text) < 0.3);
        overrides.set(Token::SelectionBackground, Some((5, 5, 5)));
        let dark_selection = resolve(Mode::Dark, Theme::Dark, &overrides);
        assert!(luminance(dark_selection.selection_text) > 0.5);
    }

    #[test]
    fn a_link_that_cannot_be_read_is_replaced_by_one_that_can() {
        let mut overrides = Overrides::NONE;
        // The dark link colour on a near-identical background cannot be read.
        overrides.set(Token::Background, Some((150, 205, 170)));
        let palette = resolve(Mode::Dark, Theme::Dark, &overrides);
        assert!(contrast(palette.link, palette.background) >= 3.0);
        assert!(
            contrast(palette.link, palette.background) >= contrast(DARK.link, palette.background)
        );
    }

    #[test]
    fn faint_text_moves_one_third_toward_the_background() {
        assert_eq!(faint((255, 255, 255), (0, 0, 0)), (170, 170, 170));
        assert_eq!(faint((0, 0, 0), (255, 255, 255)), (85, 85, 85));
        assert_eq!(faint((10, 10, 10), (10, 10, 10)), (10, 10, 10));
        // A one-step difference stays distinct, as the renderer's checks need.
        assert_ne!(faint((100, 100, 100), (101, 101, 101)), (101, 101, 101));
    }

    #[test]
    fn checking_an_override_never_refuses_and_only_advises() {
        let none = Overrides::NONE;
        let check = |token, value| check_override(Mode::Dark, Theme::Dark, &none, token, value);
        // Text and background nearly equal: applied, with a quiet advisory.
        let findings = check(Token::Background, DARK.foreground);
        assert!(
            matches!(findings.as_slice(), [Finding::Warning(text), ..]
                if text.starts_with("Low contrast 1.0:1") && text.ends_with("(applied)")),
            "{findings:?}"
        );
        assert!(set_override_for_test(Token::Background, DARK.foreground));
        // Only an index no control sends is refused.
        assert!(matches!(
            check(Token::Ansi(16), (1, 2, 3)).as_slice(),
            [Finding::Rejected(_)]
        ));
        // A normal edit: accepted without findings.
        assert_eq!(check(Token::Ansi(2), (100, 200, 120)), Vec::new());
        // A cursor lost against the background warns, never rejects.
        assert!(matches!(
            check(Token::Cursor, DARK.background).as_slice(),
            [Finding::Warning(_), ..]
        ));
        // A link chosen by the user is used as chosen, even when it is unreadable.
        let mut chosen = Overrides::NONE;
        chosen.set(Token::Link, Some(DARK.background));
        assert_eq!(resolve(Mode::Dark, Theme::Dark, &chosen).link, DARK.background);
        // ... while a preset's own link is still brought to a readable colour.
        let mut light_bg = Overrides::NONE;
        light_bg.set(Token::Background, Some((250, 250, 250)));
        assert_ne!(resolve(Mode::Dark, Theme::Dark, &light_bg).link, DARK.link);
    }

    fn set_override_for_test(token: Token, value: Rgb) -> bool {
        with_test_state(Mode::Dark, Overrides::NONE, || {
            check_override(mode(), Theme::Dark, &overrides(), token, value)
                .iter()
                .all(|finding| matches!(finding, Finding::Warning(_)))
        })
    }

    #[test]
    fn high_contrast_terminal_colours_all_read_at_seven_to_one_on_black() {
        // Exactly black, painted through `theme::color` (never FLTK's colour 0).
        assert_eq!(HIGH_CONTRAST.background, (0, 0, 0));
        assert_eq!(HIGH_CONTRAST.background, HC_BLACK);
        // A black the user chooses stays exactly black as well.
        let mut chosen = Overrides::NONE;
        chosen.set(Token::Background, Some((0, 0, 0)));
        chosen.set(Token::Ansi(4), Some((0, 0, 0)));
        let palette = resolve(Mode::Dark, Theme::Dark, &chosen);
        assert_eq!((palette.background, palette.ansi[4]), ((0, 0, 0), (0, 0, 0)));
        assert_eq!(HIGH_CONTRAST.foreground, (255, 255, 255));
        assert_eq!(HIGH_CONTRAST.link, crate::theme::HIGH_CONTRAST_TOKENS.link);
        let on_black = |colour| contrast(colour, HIGH_CONTRAST.background);
        assert!(on_black(HIGH_CONTRAST.foreground) >= 21.0 - 0.01);
        assert!(on_black(HIGH_CONTRAST.cursor) >= 7.0);
        assert!(on_black(HIGH_CONTRAST.link) >= 7.0);
        // Colour 0 is black itself; every other ANSI colour reads.
        for (index, colour) in HIGH_CONTRAST.ansi.iter().enumerate().skip(1) {
            assert!(on_black(*colour) >= 7.0, "ansi {index}: {:.2}", on_black(*colour));
        }
        assert!(
            contrast(HIGH_CONTRAST.selection_text, HIGH_CONTRAST.selection_background) >= 7.0
        );
        // The explicit modes stay what they were under this theme.
        let none = Overrides::NONE;
        assert_eq!(resolve(Mode::Dark, Theme::HighContrast, &none), DARK);
        assert_eq!(resolve(Mode::Light, Theme::HighContrast, &none), LIGHT);
        assert_eq!(resolve(Mode::Reference, Theme::HighContrast, &none), REFERENCE);
    }

    #[test]
    fn unreadable_saved_colours_resolve_as_chosen() {
        // The old "unreadable overrides are dropped" rule is gone: the way back is
        // the Reset buttons and CYPRESS_WORKSPACE_RESET_COLORS=1. (Pure: `restore`
        // itself only stores what it is given, and is not run here because the
        // state it writes is process-wide.)
        let mut unreadable = Overrides::NONE;
        unreadable.set(Token::Background, Some(DARK.foreground));
        let palette = resolve(Mode::Dark, Theme::Dark, &unreadable);
        assert_eq!(palette.background, DARK.foreground);
        assert_eq!(palette.foreground, DARK.foreground);
    }

    /// Every interface theme against every terminal palette: the terminal and
    /// its chrome stay readable in all combinations.
    #[test]
    fn every_interface_and_terminal_pairing_stays_readable() {
        for interface in Theme::ALL {
            for mode in Mode::ALL {
                let palette = resolve(mode, interface, &Overrides::NONE);
                let name = format!("{interface:?} interface, {} terminal", mode.name());
                assert!(
                    contrast(palette.foreground, palette.background) >= 4.5,
                    "{name}: default text"
                );
                assert!(
                    contrast(palette.selection_text, palette.selection_background) >= 4.5,
                    "{name}: selected text"
                );
                assert!(
                    contrast(palette.cursor, palette.background) >= 3.0,
                    "{name}: cursor"
                );
                assert!(
                    contrast(palette.link, palette.background) >= 4.5,
                    "{name}: link"
                );
                // The focus ring around a terminal pane is two-tone: its inner
                // line is chosen against the terminal background, so it reads on
                // every pairing (the outer line is the interface focus colour).
                assert!(
                    contrast(
                        crate::theme::focus_ring_inner(palette.background),
                        palette.background
                    ) >= 3.0,
                    "{name}: focus ring"
                );
                // Block-cursor text is chosen by the renderer from the cursor,
                // the cell text and its background: it must stay legible.
                let text = crate::render::block_cursor_text_rgb(
                    palette.cursor,
                    palette.foreground,
                    palette.background,
                );
                assert!(
                    contrast(text, palette.cursor) >= 3.0,
                    "{name}: block cursor text"
                );
                // Faint default text is deliberately weaker but must stay
                // distinguishable from the background.
                let dim = faint(palette.foreground, palette.background);
                assert!(
                    contrast(dim, palette.background) >= 2.5,
                    "{name}: faint text"
                );
                // Coloured ANSI entries (1 to 6, 9 to 14) stay visible.
                for index in (1..=6).chain(9..=14) {
                    assert!(
                        contrast(palette.ansi[index], palette.background) >= 3.0,
                        "{name}: ansi {index}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_reference_palette_uses_the_mockup_colours() {
        assert_eq!(REFERENCE.background, parse_hex("#0e1519").unwrap());
        assert_eq!(REFERENCE.foreground, parse_hex("#d7e3e1").unwrap());
        assert_eq!(REFERENCE.cursor, parse_hex("#a1cdb1").unwrap());
        assert_eq!(REFERENCE.ansi[8], parse_hex("#54686c").unwrap());
        assert_eq!(REFERENCE.ansi[2], parse_hex("#85be9d").unwrap());
        assert_eq!(REFERENCE.ansi[3], parse_hex("#dbb584").unwrap());
        assert_eq!(REFERENCE.ansi[4], parse_hex("#90bdcf").unwrap());
    }

    #[test]
    fn the_test_state_is_per_thread_and_restores() {
        let before = mode();
        with_test_state(Mode::Reference, Overrides::NONE, || {
            assert_eq!(mode(), Mode::Reference);
            assert_eq!(current(), REFERENCE);
            std::thread::spawn(|| assert_eq!(mode(), Mode::MatchInterface))
                .join()
                .unwrap();
        });
        assert_eq!(mode(), before);
    }


}
