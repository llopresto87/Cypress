//! Interface theme tokens for the redesigned chrome (visual reference, rev. 2).
//!
//! The reference palette is the Dark preset; Light is derived by hand with the
//! same roles. Three colours are user-editable: surface, text and accent. Every
//! other token is derived from them by fixed rules, so a single edit keeps the
//! layered surfaces, tints and contrast relationships of the preset:
//!
//! * surface group: the preset's per-channel offset from the preset window colour
//!   is added to the new surface colour (a fixed lightening or darkening step);
//! * text group: `text_strong` is an offset from text; `muted` and `faint` are
//!   blends between the new surface and the new text at the preset's own ratio;
//! * accent group: `link` is an offset from the accent; accent-tinted fills are
//!   blends between their (new) layer and the new accent at the preset's own
//!   ratio. A blend carries the preset's small per-channel remainder over
//!   unchanged, so an override equal to the preset's own value is an exact no-op.
//!
//! With no override the preset is returned verbatim. Status colours (warning,
//! info, danger) are never derived.
//!
//! Nothing here touches FLTK colour slots 16-31 (they are bound by `Palette`) or
//! slots 32-255 (FLTK's own grays and defaults). Custom-drawn surfaces read RGB
//! values from [`tokens`] at draw time.
//!
//! Consumed by later phases (chrome, headers, navigation, launcher, settings).
#![allow(dead_code)]

use super::{Rgb, Theme};
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Tokens {
    // Surfaces.
    pub(crate) window: Rgb,
    pub(crate) header: Rgb,
    pub(crate) sidebar: Rgb,
    pub(crate) pane_header: Rgb,
    pub(crate) status_bar: Rgb,
    pub(crate) input: Rgb,
    pub(crate) popover: Rgb,
    pub(crate) popover_shadow: Rgb,
    pub(crate) terminal_surface: Rgb,
    pub(crate) icon_tile: Rgb,
    // Lines.
    pub(crate) border: Rgb,
    pub(crate) border_input: Rgb,
    pub(crate) popover_border: Rgb,
    pub(crate) scrollbar: Rgb,
    // Text.
    pub(crate) text_strong: Rgb,
    pub(crate) text: Rgb,
    pub(crate) muted: Rgb,
    /// Decorative hints only (for example the Ctrl+K badge). Not for essential text.
    pub(crate) faint: Rgb,
    // Accent family.
    pub(crate) accent_bright: Rgb,
    pub(crate) link: Rgb,
    pub(crate) accent_fill: Rgb,
    pub(crate) accent_border: Rgb,
    pub(crate) pane_header_active: Rgb,
    pub(crate) row_selected: Rgb,
    // Status colours (fixed).
    pub(crate) warning: Rgb,
    pub(crate) info: Rgb,
    pub(crate) danger: Rgb,
}

/// The reference palette, read from the five mockups' SVG fills and strokes.
pub(crate) const DARK_TOKENS: Tokens = Tokens {
    window: (0x10, 0x17, 0x1b),
    header: (0x1b, 0x25, 0x2a),
    sidebar: (0x18, 0x22, 0x27),
    pane_header: (0x20, 0x2d, 0x32),
    status_bar: (0x1b, 0x2b, 0x26),
    input: (0x11, 0x1a, 0x1f),
    popover: (0x1b, 0x27, 0x2c),
    popover_shadow: (0x08, 0x0e, 0x10),
    terminal_surface: (0x0e, 0x15, 0x19),
    icon_tile: (0x2d, 0x40, 0x39),
    border: (0x2d, 0x3b, 0x40),
    border_input: (0x3e, 0x50, 0x48),
    popover_border: (0x50, 0x64, 0x5b),
    scrollbar: (0x47, 0x5f, 0x55),
    text_strong: (0xed, 0xf4, 0xf0),
    text: (0xd7, 0xe3, 0xe1),
    muted: (0x82, 0x96, 0x9a),
    faint: (0x54, 0x68, 0x6c),
    accent_bright: (0x85, 0xbe, 0x9d),
    link: (0xa1, 0xcd, 0xb1),
    accent_fill: (0x2a, 0x40, 0x36),
    accent_border: (0x42, 0x60, 0x4f),
    pane_header_active: (0x2a, 0x42, 0x37),
    row_selected: (0x26, 0x38, 0x31),
    warning: (0xdb, 0xb5, 0x84),
    info: (0x90, 0xbd, 0xcf),
    danger: (0xec, 0x94, 0x90),
};

/// Light preset: the same roles, hand-built for a light interface.
pub(crate) const LIGHT_TOKENS: Tokens = Tokens {
    window: (0xee, 0xf3, 0xf2),
    header: (0xe4, 0xeb, 0xea),
    sidebar: (0xe9, 0xef, 0xee),
    pane_header: (0xdd, 0xe6, 0xe5),
    status_bar: (0xe1, 0xeb, 0xe6),
    input: (0xf9, 0xfb, 0xfb),
    popover: (0xf9, 0xfb, 0xfb),
    popover_shadow: (0xaa, 0xb8, 0xb4),
    terminal_surface: (0xf7, 0xf9, 0xf7),
    icon_tile: (0xd5, 0xe2, 0xdc),
    border: (0xb7, 0xc7, 0xc4),
    border_input: (0xa0, 0xb3, 0xaf),
    popover_border: (0x9a, 0xaf, 0xa8),
    scrollbar: (0xa8, 0xba, 0xb5),
    text_strong: (0x0f, 0x1a, 0x17),
    text: (0x1f, 0x2b, 0x28),
    muted: (0x47, 0x5c, 0x59),
    faint: (0x78, 0x8b, 0x87),
    accent_bright: (0x25, 0x65, 0x43),
    link: (0x1d, 0x62, 0x3e),
    accent_fill: (0xcd, 0xe5, 0xd6),
    accent_border: (0x8d, 0xba, 0x9f),
    pane_header_active: (0xcf, 0xe4, 0xd8),
    row_selected: (0xd9, 0xea, 0xdf),
    warning: (0x7a, 0x4f, 0x0e),
    info: (0x1f, 0x5a, 0x78),
    danger: (0x95, 0x28, 0x2f),
};

impl Theme {
    /// The unmodified preset tokens for this theme.
    pub(crate) fn preset_tokens(self) -> &'static Tokens {
        match self {
            Self::Dark => &DARK_TOKENS,
            Self::Light => &LIGHT_TOKENS,
        }
    }
}

// ---------------------------------------------------------------- hex colours

/// Parses exactly `#rrggbb` (six hex digits, either case). Anything else is
/// refused: no shorthand, no alpha, no names, no surrounding space.
pub(crate) fn parse_hex(text: &str) -> Option<Rgb> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some((channel(0)?, channel(2)?, channel(4)?))
}

pub(crate) fn format_hex((red, green, blue): Rgb) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}

// ------------------------------------------------------------------ overrides

/// The three user-editable colours. `None` keeps the preset's value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct UiOverrides {
    pub(crate) surface: Option<Rgb>,
    pub(crate) text: Option<Rgb>,
    pub(crate) accent: Option<Rgb>,
}

impl UiOverrides {
    pub(crate) fn is_default(self) -> bool {
        self == Self::default()
    }
}

fn clamp(value: i32) -> u8 {
    value.clamp(0, 255) as u8
}

/// `token` moved by the same per-channel step as `from` -> `to`.
fn offset(token: Rgb, from: Rgb, to: Rgb) -> Rgb {
    (
        clamp(i32::from(token.0) + i32::from(to.0) - i32::from(from.0)),
        clamp(i32::from(token.1) + i32::from(to.1) - i32::from(from.1)),
        clamp(i32::from(token.2) + i32::from(to.2) - i32::from(from.2)),
    )
}

fn mix(a: Rgb, b: Rgb, amount: f32) -> Rgb {
    let channel = |a: u8, b: u8| {
        clamp((f32::from(a) + (f32::from(b) - f32::from(a)) * amount).round() as i32)
    };
    (channel(a.0, b.0), channel(a.1, b.1), channel(a.2, b.2))
}

/// How far `token` sits between `layer` and `target` in the preset, averaged
/// over the channels where the two ends differ enough to measure it.
fn tint_amount(layer: Rgb, target: Rgb, token: Rgb) -> f32 {
    let pairs = [
        (layer.0, target.0, token.0),
        (layer.1, target.1, token.1),
        (layer.2, target.2, token.2),
    ];
    let (mut sum, mut count) = (0.0_f32, 0.0_f32);
    for (layer, target, token) in pairs {
        let span = f32::from(target) - f32::from(layer);
        if span.abs() >= 16.0 {
            sum += (f32::from(token) - f32::from(layer)) / span;
            count += 1.0;
        }
    }
    if count == 0.0 {
        0.5
    } else {
        (sum / count).clamp(0.0, 1.0)
    }
}

/// A token that sits between a `layer` and a `target` colour in the preset
/// (a muted text, a tinted fill) re-derived for new layer and target colours:
/// the blend uses the preset's own ratio, and the preset's small per-channel
/// remainder (its hue bias) is carried over unchanged. With the preset's own
/// colours the preset token comes back exactly.
fn blend(
    layer_new: Rgb,
    layer_preset: Rgb,
    target_new: Rgb,
    target_preset: Rgb,
    token: Rgb,
) -> Rgb {
    let amount = tint_amount(layer_preset, target_preset, token);
    let base_preset = mix(layer_preset, target_preset, amount);
    let base_new = mix(layer_new, target_new, amount);
    offset(base_new, base_preset, token)
}

impl Tokens {
    /// The preset with the given overrides applied. With no overrides this is
    /// the preset itself, and an override equal to the preset's own value
    /// changes nothing.
    pub(crate) fn resolve(theme: Theme, overrides: UiOverrides) -> Tokens {
        let preset = *theme.preset_tokens();
        if overrides.is_default() {
            return preset;
        }
        let surface = overrides.surface.unwrap_or(preset.window);
        let text = overrides.text.unwrap_or(preset.text);
        let accent = overrides.accent.unwrap_or(preset.accent_bright);
        let step = |token: Rgb| offset(token, preset.window, surface);
        let mut out = preset;
        // Surface group: each layer keeps its preset step from the window colour.
        out.window = surface;
        out.header = step(preset.header);
        out.sidebar = step(preset.sidebar);
        out.pane_header = step(preset.pane_header);
        out.input = step(preset.input);
        out.popover = step(preset.popover);
        out.popover_shadow = step(preset.popover_shadow);
        out.terminal_surface = step(preset.terminal_surface);
        out.border = step(preset.border);
        out.border_input = step(preset.border_input);
        out.popover_border = step(preset.popover_border);
        out.scrollbar = step(preset.scrollbar);
        // Text group: muted and faint keep their place between surface and text.
        out.text = text;
        out.text_strong = offset(preset.text_strong, preset.text, text);
        out.muted = blend(out.window, preset.window, text, preset.text, preset.muted);
        out.faint = blend(out.window, preset.window, text, preset.text, preset.faint);
        // Accent group: link is a step from the accent; tinted fills follow their
        // own (possibly new) layer toward the new accent.
        out.accent_bright = accent;
        out.link = offset(preset.link, preset.accent_bright, accent);
        out.accent_fill = blend(
            out.window,
            preset.window,
            accent,
            preset.accent_bright,
            preset.accent_fill,
        );
        out.accent_border = blend(
            out.window,
            preset.window,
            accent,
            preset.accent_bright,
            preset.accent_border,
        );
        // The status bar and the icon tile are the interface's green-tinted surfaces:
        // they follow the accent as well as the surface, so a new accent does not
        // leave them green.
        out.status_bar = blend(
            out.window,
            preset.window,
            accent,
            preset.accent_bright,
            preset.status_bar,
        );
        out.icon_tile = blend(
            out.window,
            preset.window,
            accent,
            preset.accent_bright,
            preset.icon_tile,
        );
        out.pane_header_active = blend(
            out.pane_header,
            preset.pane_header,
            accent,
            preset.accent_bright,
            preset.pane_header_active,
        );
        out.row_selected = blend(
            out.sidebar,
            preset.sidebar,
            accent,
            preset.accent_bright,
            preset.row_selected,
        );
        out
    }

    /// Every surface a label can sit on, for contrast checks.
    pub(crate) fn surfaces(&self) -> [Rgb; 11] {
        [
            self.window,
            self.header,
            self.sidebar,
            self.pane_header,
            self.pane_header_active,
            self.status_bar,
            self.input,
            self.popover,
            self.row_selected,
            self.accent_fill,
            self.terminal_surface,
        ]
    }
}

// ------------------------------------------------------------------- contrast

pub(crate) fn luminance((red, green, blue): Rgb) -> f64 {
    fn linear(channel: u8) -> f64 {
        let value = f64::from(channel) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)
}

/// WCAG contrast ratio, 1.0 to 21.0.
pub(crate) fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Text below this against any surface is refused outright.
pub(crate) const REJECT_BELOW: f64 = 3.0;
/// Text below this is accepted with a warning.
pub(crate) const WARN_BELOW: f64 = 4.5;
/// Non-text accent marks (focus ring, active bar) below this draw a warning.
pub(crate) const ACCENT_WARN_BELOW: f64 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Warning {
    /// Text against its worst surface is between 3:1 and 4.5:1.
    TextBelowRecommended(f64),
    /// The accent is below 3:1 against the window, so marks drawn in it fade.
    AccentOnWindow(f64),
    /// Links in the accent family are below 4.5:1 against the sidebar.
    LinkOnSidebar(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Rejection {
    /// Text against its worst surface is below 3:1.
    TextOnSurface(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OverrideReport {
    pub(crate) rejected: Option<Rejection>,
    pub(crate) warnings: Vec<Warning>,
}

/// Judges overrides against the contrast rules without applying them.
pub(crate) fn check_overrides(theme: Theme, overrides: UiOverrides) -> OverrideReport {
    let tokens = Tokens::resolve(theme, overrides);
    let worst = |text: Rgb| {
        tokens
            .surfaces()
            .into_iter()
            .map(|surface| contrast_ratio(text, surface))
            .fold(f64::INFINITY, f64::min)
    };
    let mut warnings = Vec::new();
    let text_worst = worst(tokens.text);
    if text_worst < REJECT_BELOW {
        return OverrideReport {
            rejected: Some(Rejection::TextOnSurface(text_worst)),
            warnings,
        };
    }
    if text_worst < WARN_BELOW {
        warnings.push(Warning::TextBelowRecommended(text_worst));
    }
    let accent = contrast_ratio(tokens.accent_bright, tokens.window);
    if accent < ACCENT_WARN_BELOW {
        warnings.push(Warning::AccentOnWindow(accent));
    }
    let link = contrast_ratio(tokens.link, tokens.sidebar);
    if link < WARN_BELOW {
        warnings.push(Warning::LinkOnSidebar(link));
    }
    OverrideReport {
        rejected: None,
        warnings,
    }
}

/// The overrides that may actually be applied: all three, or none when the
/// combination is rejected (so a bad saved value can never make text unreadable).
pub(crate) fn effective_overrides(theme: Theme, overrides: UiOverrides) -> UiOverrides {
    if check_overrides(theme, overrides).rejected.is_some() {
        UiOverrides::default()
    } else {
        overrides
    }
}

// ---------------------------------------------------------------- live tokens

static OVERRIDES: Mutex<UiOverrides> = Mutex::new(UiOverrides {
    surface: None,
    text: None,
    accent: None,
});
static CACHE: Mutex<Option<(Theme, UiOverrides, Tokens)>> = Mutex::new(None);

/// Replaces the active overrides (the caller persists them). Takes effect for
/// the next [`tokens`] call; callers redraw.
pub(crate) fn set_ui_overrides(overrides: UiOverrides) {
    *OVERRIDES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = overrides;
}

pub(crate) fn ui_overrides() -> UiOverrides {
    *OVERRIDES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The tokens for the active theme and overrides, cached until either changes.
pub(crate) fn tokens() -> Tokens {
    let theme = Theme::current();
    let overrides = ui_overrides();
    let mut cache = CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((cached_theme, cached_overrides, tokens)) = *cache {
        if cached_theme == theme && cached_overrides == overrides {
            return tokens;
        }
    }
    let tokens = Tokens::resolve(theme, effective_overrides(theme, overrides));
    *cache = Some((theme, overrides, tokens));
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_parsing_is_strict() {
        assert_eq!(parse_hex("#85be9d"), Some((0x85, 0xbe, 0x9d)));
        assert_eq!(parse_hex("#85BE9D"), Some((0x85, 0xbe, 0x9d)));
        for bad in [
            "",
            "#",
            "85be9d",
            "#85be9",
            "#85be9d0",
            "#85be9dff",
            "#fff",
            "#gggggg",
            " #85be9d",
            "#85be9d ",
            "#85be9d\n",
            "#+5be9d",
            "#85be9é",
            "rgb(1,2,3)",
            "green",
        ] {
            assert_eq!(parse_hex(bad), None, "{bad:?}");
        }
        assert_eq!(format_hex((0x10, 0x17, 0x1b)), "#10171b");
        assert_eq!(parse_hex(&format_hex((1, 2, 3))), Some((1, 2, 3)));
    }

    #[test]
    fn dark_preset_matches_the_reference_mockups() {
        // Spot checks against the fills and strokes read from the SVG files.
        assert_eq!(format_hex(DARK_TOKENS.window), "#10171b");
        assert_eq!(format_hex(DARK_TOKENS.header), "#1b252a");
        assert_eq!(format_hex(DARK_TOKENS.sidebar), "#182227");
        assert_eq!(format_hex(DARK_TOKENS.terminal_surface), "#0e1519");
        assert_eq!(format_hex(DARK_TOKENS.accent_bright), "#85be9d");
        assert_eq!(format_hex(DARK_TOKENS.link), "#a1cdb1");
        assert_eq!(format_hex(DARK_TOKENS.text), "#d7e3e1");
        assert_eq!(format_hex(DARK_TOKENS.muted), "#82969a");
        assert_eq!(format_hex(DARK_TOKENS.popover_border), "#50645b");
    }

    #[test]
    fn no_override_returns_the_preset_unchanged() {
        for theme in [Theme::Dark, Theme::Light] {
            assert_eq!(
                Tokens::resolve(theme, UiOverrides::default()),
                *theme.preset_tokens()
            );
        }
    }

    #[test]
    fn overriding_a_colour_with_the_preset_value_changes_nothing() {
        for theme in [Theme::Dark, Theme::Light] {
            let preset = *theme.preset_tokens();
            let each = [
                UiOverrides {
                    surface: Some(preset.window),
                    ..UiOverrides::default()
                },
                UiOverrides {
                    text: Some(preset.text),
                    ..UiOverrides::default()
                },
                UiOverrides {
                    accent: Some(preset.accent_bright),
                    ..UiOverrides::default()
                },
                UiOverrides {
                    surface: Some(preset.window),
                    text: Some(preset.text),
                    accent: Some(preset.accent_bright),
                },
            ];
            for overrides in each {
                assert_eq!(
                    Tokens::resolve(theme, overrides),
                    preset,
                    "{theme:?} {overrides:?}"
                );
            }
        }
    }

    #[test]
    fn both_presets_keep_every_label_readable_on_every_surface() {
        for (name, tokens) in [("dark", DARK_TOKENS), ("light", LIGHT_TOKENS)] {
            for surface in tokens.surfaces() {
                for (role, colour) in [
                    ("text_strong", tokens.text_strong),
                    ("text", tokens.text),
                    ("link", tokens.link),
                    ("accent_bright", tokens.accent_bright),
                    ("warning", tokens.warning),
                    ("info", tokens.info),
                    ("danger", tokens.danger),
                ] {
                    let ratio = contrast_ratio(colour, surface);
                    assert!(ratio >= 4.5, "{name} {role} on {surface:?}: {ratio:.2}");
                }
                let muted = contrast_ratio(tokens.muted, surface);
                assert!(muted >= 3.0, "{name} muted on {surface:?}: {muted:.2}");
            }
            // Muted text is held to 4.5:1 on the surfaces body copy sits on.
            for surface in [
                tokens.window,
                tokens.header,
                tokens.sidebar,
                tokens.status_bar,
                tokens.input,
                tokens.popover,
                tokens.terminal_surface,
            ] {
                let ratio = contrast_ratio(tokens.muted, surface);
                assert!(ratio >= 4.5, "{name} muted on {surface:?}: {ratio:.2}");
            }
            // Borders are decoration: distinguishable from the window, nothing more.
            assert_ne!(tokens.border, tokens.window);
            // A drawn focus ring or active bar must stand out from the window.
            assert!(
                contrast_ratio(tokens.accent_bright, tokens.window) >= 3.0,
                "{name}"
            );
        }
    }

    #[test]
    fn faint_is_documented_decoration_and_still_differs_from_its_surface() {
        // The reference uses #54686c for hints such as the Ctrl+K badge; its
        // contrast is 1.8-3.1:1 on the dark surfaces, so it is never used for
        // essential text. Pin that it stays distinguishable at all.
        for tokens in [DARK_TOKENS, LIGHT_TOKENS] {
            for surface in tokens.surfaces() {
                assert!(contrast_ratio(tokens.faint, surface) >= 1.5);
            }
        }
    }

    #[test]
    fn a_surface_override_moves_the_layers_together() {
        let overrides = UiOverrides {
            surface: Some((0x20, 0x20, 0x30)),
            ..UiOverrides::default()
        };
        let tokens = Tokens::resolve(Theme::Dark, overrides);
        assert_eq!(tokens.window, (0x20, 0x20, 0x30));
        // Each layer keeps its preset step from the window colour.
        assert_eq!(tokens.header, (0x20 + 0x0b, 0x20 + 0x0e, 0x30 + 0x0f));
        assert!(luminance(tokens.header) > luminance(tokens.window));
        assert!(luminance(tokens.terminal_surface) < luminance(tokens.window));
        assert_eq!(tokens.text, DARK_TOKENS.text);
        assert_eq!(tokens.accent_bright, DARK_TOKENS.accent_bright);
        // Muted stays between the new surface and the text.
        let low = luminance(tokens.window);
        let high = luminance(tokens.text);
        assert!(luminance(tokens.muted) > low && luminance(tokens.muted) < high);
    }

    #[test]
    fn a_text_override_derives_the_whole_text_group() {
        let overrides = UiOverrides {
            text: Some((0xff, 0xf0, 0xd0)),
            ..UiOverrides::default()
        };
        let tokens = Tokens::resolve(Theme::Dark, overrides);
        assert_eq!(tokens.text, (0xff, 0xf0, 0xd0));
        assert!(luminance(tokens.text_strong) >= luminance(tokens.text) - 0.05);
        assert!(luminance(tokens.muted) < luminance(tokens.text));
        assert!(luminance(tokens.faint) < luminance(tokens.muted));
        assert_eq!(tokens.window, DARK_TOKENS.window);
    }

    #[test]
    fn an_accent_override_retints_the_accent_family_only() {
        let blue = (0x7a, 0xa8, 0xe0);
        let overrides = UiOverrides {
            accent: Some(blue),
            ..UiOverrides::default()
        };
        let tokens = Tokens::resolve(Theme::Dark, overrides);
        assert_eq!(tokens.accent_bright, blue);
        // Tinted fills lean toward the new accent: blue channel above red.
        for fill in [
            tokens.accent_fill,
            tokens.pane_header_active,
            tokens.row_selected,
        ] {
            assert!(fill.2 > fill.0, "{fill:?} should lean blue");
        }
        assert_eq!(tokens.window, DARK_TOKENS.window);
        assert_eq!(tokens.warning, DARK_TOKENS.warning);
        assert_eq!(tokens.text, DARK_TOKENS.text);
    }

    #[test]
    fn text_that_cannot_be_read_is_rejected() {
        // Near-surface text.
        let report = check_overrides(
            Theme::Dark,
            UiOverrides {
                text: Some((0x20, 0x28, 0x2c)),
                ..UiOverrides::default()
            },
        );
        assert!(matches!(report.rejected, Some(Rejection::TextOnSurface(r)) if r < 3.0));
        // A surface that swallows the preset text is rejected too.
        let report = check_overrides(
            Theme::Dark,
            UiOverrides {
                surface: Some((0xd0, 0xd8, 0xd8)),
                ..UiOverrides::default()
            },
        );
        assert!(report.rejected.is_some());
        // And a rejected set is never applied.
        assert_eq!(
            effective_overrides(
                Theme::Dark,
                UiOverrides {
                    text: Some((0x20, 0x28, 0x2c)),
                    ..UiOverrides::default()
                }
            ),
            UiOverrides::default()
        );
    }

    #[test]
    fn middling_contrast_is_accepted_with_a_warning() {
        // About 3.5:1 against the dark surfaces.
        let overrides = UiOverrides {
            text: Some((0x7c, 0x8a, 0x8e)),
            ..UiOverrides::default()
        };
        let report = check_overrides(Theme::Dark, overrides);
        assert_eq!(report.rejected, None);
        assert!(report
            .warnings
            .iter()
            .any(|warning| matches!(warning, Warning::TextBelowRecommended(_))));
        assert_eq!(effective_overrides(Theme::Dark, overrides), overrides);
    }

    #[test]
    fn presets_and_a_good_override_produce_no_warnings() {
        for theme in [Theme::Dark, Theme::Light] {
            let report = check_overrides(theme, UiOverrides::default());
            assert_eq!(report.rejected, None);
            assert!(
                report.warnings.is_empty(),
                "{theme:?}: {:?}",
                report.warnings
            );
        }
    }

    #[test]
    fn a_dim_accent_warns_and_an_invisible_one_still_resolves() {
        let report = check_overrides(
            Theme::Dark,
            UiOverrides {
                accent: Some((0x2a, 0x34, 0x38)),
                ..UiOverrides::default()
            },
        );
        assert_eq!(report.rejected, None);
        assert!(report
            .warnings
            .iter()
            .any(|warning| matches!(warning, Warning::AccentOnWindow(_))));
    }

    #[test]
    fn live_tokens_follow_theme_and_overrides_and_reset_cleanly() {
        // Tokens are process-global: keep every assertion in this one test.
        set_ui_overrides(UiOverrides::default());
        let base = tokens();
        assert_eq!(base, *Theme::current().preset_tokens());
        let accent = (0x7a, 0xa8, 0xe0);
        set_ui_overrides(UiOverrides {
            accent: Some(accent),
            ..UiOverrides::default()
        });
        assert_eq!(tokens().accent_bright, accent);
        // A rejected set falls back to the preset, not to the previous value.
        set_ui_overrides(UiOverrides {
            text: Some((0x20, 0x28, 0x2c)),
            ..UiOverrides::default()
        });
        assert_eq!(tokens(), *Theme::current().preset_tokens());
        set_ui_overrides(UiOverrides::default());
        assert_eq!(tokens(), base);
    }
}
