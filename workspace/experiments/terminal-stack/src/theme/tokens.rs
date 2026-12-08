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
    /// Fill of a hovered control or row (the existing hover mechanism).
    pub(crate) hover_fill: Rgb,
    /// Fill of a pressed control (the existing pressed mechanism).
    pub(crate) pressed_fill: Rgb,
    /// A quiet highlight: where a control or row is hovered or marked without
    /// being the selection (the tinted row fill in Dark and Light).
    pub(crate) highlight_fill: Rgb,
    /// Hover fill of an outlined button.
    pub(crate) button_hover: Rgb,
    /// Hover over a control that already sits on the accent fill.
    pub(crate) accent_hover: Rgb,
    /// Pressed state of an accent control.
    pub(crate) accent_press: Rgb,
    /// The ink for text and icons on `row_selected` when the preset's usual ink
    /// would not read on it (High contrast: a solid cyan fill takes black).
    /// `None` keeps whatever ink the surface normally uses.
    pub(crate) selected_ink: Option<Rgb>,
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
    hover_fill: (0x20, 0x2d, 0x32),
    pressed_fill: (0x2d, 0x3b, 0x40),
    highlight_fill: (0x26, 0x38, 0x31),
    button_hover: (0x2a, 0x42, 0x37),
    accent_hover: (0x2a, 0x40, 0x36),
    accent_press: (0x42, 0x60, 0x4f),
    selected_ink: None,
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
    hover_fill: (0xdd, 0xe6, 0xe5),
    pressed_fill: (0xb7, 0xc7, 0xc4),
    highlight_fill: (0xd9, 0xea, 0xdf),
    button_hover: (0xcf, 0xe4, 0xd8),
    accent_hover: (0xcd, 0xe5, 0xd6),
    accent_press: (0x8d, 0xba, 0x9f),
    selected_ink: None,
    warning: (0x7a, 0x4f, 0x0e),
    info: (0x1f, 0x5a, 0x78),
    danger: (0x95, 0x28, 0x2f),
};


/// High contrast: absolute black surfaces, white text and lines at full
/// strength, a bright cyan accent (the selected row's fill, which takes black
/// ink) and bright green for links. Every colour that carries text reaches
/// WCAG AAA (7:1) on black. Hover and pressed keep the existing fills, as dark
/// greys that stay clear of the surfaces.
pub(crate) const HIGH_CONTRAST_TOKENS: Tokens = Tokens {
    window: (0, 0, 0),
    header: (0, 0, 0),
    sidebar: (0, 0, 0),
    pane_header: (0, 0, 0),
    status_bar: (0, 0, 0),
    input: (0, 0, 0),
    popover: (0, 0, 0),
    popover_shadow: (0, 0, 0),
    terminal_surface: (0, 0, 0),
    icon_tile: (0, 0, 0),
    border: (0xff, 0xff, 0xff),
    border_input: (0xff, 0xff, 0xff),
    popover_border: (0xff, 0xff, 0xff),
    scrollbar: (0xff, 0xff, 0xff),
    text_strong: (0xff, 0xff, 0xff),
    text: (0xff, 0xff, 0xff),
    muted: (0xc8, 0xc8, 0xc8),
    faint: (0x9a, 0x9a, 0x9a),
    accent_bright: (0x1a, 0xeb, 0xff),
    link: (0x3f, 0xf2, 0x3f),
    accent_fill: (0, 0, 0),
    accent_border: (0x1a, 0xeb, 0xff),
    pane_header_active: (0, 0, 0),
    row_selected: (0x1a, 0xeb, 0xff),
    hover_fill: (0x1a, 0x1a, 0x1a),
    pressed_fill: (0x2e, 0x2e, 0x2e),
    highlight_fill: (0x1a, 0x1a, 0x1a),
    button_hover: (0x1a, 0x1a, 0x1a),
    accent_hover: (0x1a, 0x1a, 0x1a),
    accent_press: (0x2e, 0x2e, 0x2e),
    selected_ink: Some((0, 0, 0)),
    warning: (0xff, 0xff, 0x00),
    info: (0x7f, 0xd4, 0xff),
    danger: (0xff, 0x80, 0x80),
};

impl Theme {
    /// The unmodified preset tokens for this theme.
    pub(crate) fn preset_tokens(self) -> &'static Tokens {
        match self {
            Self::Dark => &DARK_TOKENS,
            Self::Light => &LIGHT_TOKENS,
            Self::HighContrast => &HIGH_CONTRAST_TOKENS,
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

/// The four user-editable colours. `None` keeps the preset's value. Any colour
/// is accepted for any role; contrast is advisory only (`check_overrides`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct UiOverrides {
    pub(crate) surface: Option<Rgb>,
    pub(crate) text: Option<Rgb>,
    pub(crate) accent: Option<Rgb>,
    /// The link and identifier colour.
    pub(crate) link: Option<Rgb>,
    /// The pane title bars (the selected pane's bar still leans toward the accent).
    pub(crate) title: Option<Rgb>,
    /// The outlines: the contour of panes that are not selected, the lines between
    /// bars and panels, input borders.
    pub(crate) outline: Option<Rgb>,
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
        if theme == Theme::HighContrast {
            return Self::resolve_high_contrast(overrides);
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
        out.hover_fill = step(preset.hover_fill);
        out.pressed_fill = step(preset.pressed_fill);
        // Title bars and outlines are their own roles: a chosen colour replaces the
        // one derived from the surface.
        if let Some(title) = overrides.title {
            out.pane_header = title;
        }
        if let Some(outline) = overrides.outline {
            out.border = outline;
            out.border_input = outline;
            out.popover_border = outline;
        }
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
        // The link colour is its own role: a chosen one replaces the derived one.
        if let Some(link) = overrides.link {
            out.link = link;
        }
        // These three are the tinted fills under other names, so they follow them.
        out.highlight_fill = out.row_selected;
        out.button_hover = out.pane_header_active;
        out.accent_hover = out.accent_fill;
        out.accent_press = out.accent_border;
        out
    }

    /// High contrast with colour edits. The surfaces stay one flat colour (the
    /// chosen one, black by default), the lines follow the text colour, and the
    /// accent is the selected row's solid fill with whichever of black and white
    /// reads on it. Any colour is accepted; `check_overrides` only advises.
    fn resolve_high_contrast(overrides: UiOverrides) -> Tokens {
        let mut out = HIGH_CONTRAST_TOKENS;
        if let Some(surface) = overrides.surface {
            for slot in [
                &mut out.window,
                &mut out.header,
                &mut out.sidebar,
                &mut out.pane_header,
                &mut out.status_bar,
                &mut out.input,
                &mut out.popover,
                &mut out.popover_shadow,
                &mut out.terminal_surface,
                &mut out.icon_tile,
                &mut out.accent_fill,
                &mut out.pane_header_active,
            ] {
                *slot = surface;
            }
        }
        if let Some(text) = overrides.text {
            for slot in [
                &mut out.text,
                &mut out.text_strong,
                &mut out.muted,
                &mut out.border,
                &mut out.border_input,
                &mut out.popover_border,
                &mut out.scrollbar,
            ] {
                *slot = text;
            }
        }
        if let Some(title) = overrides.title {
            out.pane_header = title;
            out.pane_header_active = title;
        }
        if let Some(outline) = overrides.outline {
            out.border = outline;
            out.border_input = outline;
            out.popover_border = outline;
        }
        if let Some(accent) = overrides.accent {
            out.accent_bright = accent;
            out.accent_border = accent;
            out.row_selected = accent;
            out.selected_ink = Some(
                if contrast_ratio((0, 0, 0), accent) >= contrast_ratio((255, 255, 255), accent) {
                    (0, 0, 0)
                } else {
                    (255, 255, 255)
                },
            );
        }
        if let Some(link) = overrides.link {
            out.link = link;
        }
        out
    }

    /// The ink for text drawn on `row_selected`: the preset's own ink where it
    /// reads there (`normal`), the theme's chosen ink otherwise.
    pub(crate) fn on_selected(&self, normal: Rgb) -> Rgb {
        self.selected_ink.unwrap_or(normal)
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

/// Text below this against its worst surface is flagged (never refused).
pub(crate) const WARN_BELOW: f64 = 4.5;
/// Non-text accent marks (focus ring, active bar) below this are flagged.
pub(crate) const ACCENT_WARN_BELOW: f64 = 3.0;

/// An advisory about a chosen colour. Every colour is applied; these only say
/// how it reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Warning {
    /// Text against its worst surface is below 4.5:1.
    TextBelowRecommended(f64),
    /// The accent is below 3:1 against the window, so marks drawn in it fade.
    AccentOnWindow(f64),
    /// Links are below 4.5:1 against the sidebar.
    LinkOnSidebar(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OverrideReport {
    pub(crate) warnings: Vec<Warning>,
}

/// Judges overrides against the contrast rules without applying or refusing them.
pub(crate) fn check_overrides(theme: Theme, overrides: UiOverrides) -> OverrideReport {
    let tokens = Tokens::resolve(theme, overrides);
    let worst = |text: Rgb| {
        tokens
            .surfaces()
            .into_iter()
            // The selected fill carries its own ink, judged separately below.
            .filter(|surface| *surface != tokens.row_selected || tokens.selected_ink.is_none())
            .map(|surface| contrast_ratio(text, surface))
            .fold(f64::INFINITY, f64::min)
    };
    let mut warnings = Vec::new();
    let text_worst = worst(tokens.text);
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
    OverrideReport { warnings }
}

/// The overrides that may be applied: all of them. Nothing is refused (the owner
/// chose to leave colours unlimited); the environment switch
/// `CYPRESS_WORKSPACE_RESET_COLORS=1` is the way back from an unreadable choice.
pub(crate) fn effective_overrides(_theme: Theme, overrides: UiOverrides) -> UiOverrides {
    overrides
}

/// Whether the environment asks the app to ignore and clear saved colours.
pub(crate) fn reset_colours_requested() -> bool {
    reset_requested(std::env::var_os("CYPRESS_WORKSPACE_RESET_COLORS").as_deref())
}

/// The switch is exactly `1`: anything else (unset, empty, `0`, `true`) is off.
pub(crate) fn reset_requested(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|value| value == "1")
}

// ---------------------------------------------------------------- live tokens

static OVERRIDES: Mutex<UiOverrides> = Mutex::new(UiOverrides {
    surface: None,
    text: None,
    accent: None,
    link: None,
    title: None,
    outline: None,
});
static CACHE: Mutex<Option<(Theme, UiOverrides, Tokens)>> = Mutex::new(None);

/// Replaces the active overrides (the caller persists them). Takes effect for
/// the next [`tokens`] call; callers redraw.
pub(crate) fn set_ui_overrides(overrides: UiOverrides) {
    *OVERRIDES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = overrides;
}

/// Clears the active overrides (the caller persists that). True when there was
/// anything to clear.
pub(crate) fn clear_ui_overrides() -> bool {
    let had = !ui_overrides().is_default();
    set_ui_overrides(UiOverrides::default());
    had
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
                    link: Some(preset.link),
                    title: Some(preset.pane_header),
                    outline: None,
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
    fn unreadable_colours_are_applied_and_only_advised() {
        // Near-surface text, a surface that swallows the preset text, a dim accent:
        // every one resolves as chosen; the report carries advisories.
        for theme in Theme::ALL {
            let window = theme.preset_tokens().window;
            let cases = [
                // Text the colour of the surface.
                UiOverrides {
                    text: Some(window),
                    ..UiOverrides::default()
                },
                // A dim accent and a link the colour of the sidebar.
                UiOverrides {
                    accent: Some(window),
                    ..UiOverrides::default()
                },
                UiOverrides {
                    link: Some(window),
                    ..UiOverrides::default()
                },
            ];
            for overrides in cases {
                let report = check_overrides(theme, overrides);
                assert!(!report.warnings.is_empty(), "{theme:?} {overrides:?}");
                assert_eq!(effective_overrides(theme, overrides), overrides);
            }
        }
        let report = check_overrides(
            Theme::Dark,
            UiOverrides {
                text: Some((0x20, 0x28, 0x2c)),
                ..UiOverrides::default()
            },
        );
        assert!(matches!(report.warnings[0], Warning::TextBelowRecommended(r) if r < 3.0));
        // Black text on black is accepted in every theme.
        for theme in Theme::ALL {
            let resolved = Tokens::resolve(
                theme,
                UiOverrides {
                    surface: Some((0, 0, 0)),
                    text: Some((0, 0, 0)),
                    ..UiOverrides::default()
                },
            );
            assert_eq!(resolved.text, (0, 0, 0), "{theme:?}");
            assert_eq!(resolved.window, (0, 0, 0), "{theme:?}");
        }
    }

    #[test]
    fn middling_contrast_is_advised_and_good_overrides_and_presets_are_quiet() {
        let overrides = UiOverrides {
            text: Some((0x7c, 0x8a, 0x8e)),
            ..UiOverrides::default()
        };
        let report = check_overrides(Theme::Dark, overrides);
        assert!(report
            .warnings
            .iter()
            .any(|warning| matches!(warning, Warning::TextBelowRecommended(_))));
        assert_eq!(effective_overrides(Theme::Dark, overrides), overrides);
        for theme in Theme::ALL {
            let report = check_overrides(theme, UiOverrides::default());
            assert!(report.warnings.is_empty(), "{theme:?}: {:?}", report.warnings);
        }
    }

    #[test]
    fn a_link_override_sets_the_link_colour_alone() {
        let green = (0x3f, 0xf2, 0x3f);
        for theme in Theme::ALL {
            let preset = *theme.preset_tokens();
            let tokens = Tokens::resolve(
                theme,
                UiOverrides {
                    link: Some(green),
                    ..UiOverrides::default()
                },
            );
            assert_eq!(tokens.link, green, "{theme:?}");
            assert_eq!(tokens.accent_bright, preset.accent_bright, "{theme:?}");
            assert_eq!(tokens.window, preset.window, "{theme:?}");
            assert_eq!(tokens.text, preset.text, "{theme:?}");
        }
    }

    /// Every token pair the app draws, as (name, ink, surface).
    fn pairs(tokens: &Tokens) -> Vec<(&'static str, Rgb, Rgb)> {
        let mut out = Vec::new();
        for surface in [
            tokens.window,
            tokens.header,
            tokens.sidebar,
            tokens.pane_header,
            tokens.pane_header_active,
            tokens.status_bar,
            tokens.input,
            tokens.popover,
            tokens.accent_fill,
            tokens.terminal_surface,
            tokens.icon_tile,
            tokens.hover_fill,
            tokens.button_hover,
            tokens.accent_hover,
            tokens.highlight_fill,
        ] {
            for (name, ink) in [
                ("text_strong", tokens.text_strong),
                ("text", tokens.text),
                ("muted", tokens.muted),
                ("link", tokens.link),
                ("accent_bright", tokens.accent_bright),
                ("warning", tokens.warning),
                ("info", tokens.info),
                ("danger", tokens.danger),
            ] {
                out.push((name, ink, surface));
            }
        }
        // The pressed fills carry body text and links (a danger glyph is never
        // drawn pressed).
        for surface in [tokens.pressed_fill, tokens.accent_press] {
            for (name, ink) in [
                ("text_strong", tokens.text_strong),
                ("text", tokens.text),
                ("muted", tokens.muted),
                ("link", tokens.link),
            ] {
                out.push((name, ink, surface));
            }
        }
        // The selected row carries its own ink.
        let selected_ink = tokens.selected_ink.expect("a solid selected fill has an ink");
        out.push(("selected ink", selected_ink, tokens.row_selected));
        out
    }

    #[test]
    fn high_contrast_surfaces_are_exactly_black_and_lines_exactly_white() {
        let t = HIGH_CONTRAST_TOKENS;
        for (name, surface) in [
            ("window", t.window),
            ("header", t.header),
            ("sidebar", t.sidebar),
            ("pane_header", t.pane_header),
            ("pane_header_active", t.pane_header_active),
            ("accent_fill", t.accent_fill),
            ("status_bar", t.status_bar),
            ("input", t.input),
            ("popover", t.popover),
            ("popover_shadow", t.popover_shadow),
            ("terminal_surface", t.terminal_surface),
            ("icon_tile", t.icon_tile),
        ] {
            assert_eq!(format_hex(surface), "#000000", "{name}");
        }
        for (name, line) in [
            ("border", t.border),
            ("border_input", t.border_input),
            ("popover_border", t.popover_border),
            ("scrollbar", t.scrollbar),
            ("text", t.text),
            ("text_strong", t.text_strong),
        ] {
            assert_eq!(format_hex(line), "#ffffff", "{name}");
        }
        assert_eq!(format_hex(t.accent_bright), "#1aebff");
        assert_eq!(format_hex(t.row_selected), "#1aebff");
        assert_eq!(format_hex(t.link), "#3ff23f");
        assert_eq!(t.selected_ink, Some((0, 0, 0)));
    }

    #[test]
    fn every_high_contrast_pair_reaches_seven_to_one() {
        let t = HIGH_CONTRAST_TOKENS;
        for (name, ink, surface) in pairs(&t) {
            // Muted text is held to 7:1 as well; only the decorative faint hint is
            // exempt (and still measured below).
            let ratio = contrast_ratio(ink, surface);
            assert!(ratio >= 7.0, "{name} {ink:?} on {surface:?}: {ratio:.2}");
        }
        assert!(contrast_ratio(t.text, t.window) >= 21.0 - 0.01);
        assert!(contrast_ratio(t.border, t.window) >= 21.0 - 0.01);
        assert!(contrast_ratio(t.faint, t.window) >= 7.0);
        // The focus ring, the pane frame and the scrollbar thumb stand out.
        assert!(contrast_ratio(t.accent_bright, t.window) >= 7.0);
        assert!(contrast_ratio(t.scrollbar, t.window) >= 7.0);
    }

    #[test]
    fn the_dark_and_light_pairs_still_hold_their_own_floor() {
        for (name, tokens) in [("dark", DARK_TOKENS), ("light", LIGHT_TOKENS)] {
            for surface in [tokens.hover_fill, tokens.pressed_fill, tokens.highlight_fill] {
                for ink in [tokens.text, tokens.text_strong] {
                    let ratio = contrast_ratio(ink, surface);
                    assert!(ratio >= 4.5, "{name} {ink:?} on {surface:?}: {ratio:.2}");
                }
            }
        }
    }

    #[test]
    fn high_contrast_overrides_keep_the_surfaces_flat_and_the_ink_readable_on_the_accent() {
        let accent = (0xff, 0xc8, 0x00);
        let tokens = Tokens::resolve(
            Theme::HighContrast,
            UiOverrides {
                accent: Some(accent),
                ..UiOverrides::default()
            },
        );
        assert_eq!(tokens.row_selected, accent);
        assert_eq!(tokens.window, (0, 0, 0));
        // Black reads on a bright accent, white on a dark one.
        assert_eq!(tokens.selected_ink, Some((0, 0, 0)));
        let dark_accent = Tokens::resolve(
            Theme::HighContrast,
            UiOverrides {
                accent: Some((0x10, 0x20, 0x90)),
                ..UiOverrides::default()
            },
        );
        assert_eq!(dark_accent.selected_ink, Some((255, 255, 255)));
        // A text override moves the lines with it.
        let text = (0xee, 0xee, 0xcc);
        let tokens = Tokens::resolve(
            Theme::HighContrast,
            UiOverrides {
                text: Some(text),
                ..UiOverrides::default()
            },
        );
        assert_eq!((tokens.text, tokens.border, tokens.scrollbar), (text, text, text));
    }

    #[test]
    fn the_environment_names_a_theme_in_any_case_and_the_reset_switch_is_exactly_one() {
        assert_eq!(Theme::from_env_value("high-contrast"), Some(Theme::HighContrast));
        assert_eq!(Theme::from_env_value("HIGH-CONTRAST"), Some(Theme::HighContrast));
        assert_eq!(Theme::from_env_value("Light"), Some(Theme::Light));
        assert_eq!(Theme::from_env_value("nonsense"), None);
        use std::ffi::OsStr;
        assert!(reset_requested(Some(OsStr::new("1"))));
        for off in ["", "0", "true", "yes", "11", " 1"] {
            assert!(!reset_requested(Some(OsStr::new(off))), "{off:?}");
        }
        assert!(!reset_requested(None));
    }

    #[test]
    fn the_theme_cycle_is_dark_light_high_contrast_and_back() {
        assert_eq!(Theme::Dark.next(), Theme::Light);
        assert_eq!(Theme::Light.next(), Theme::HighContrast);
        assert_eq!(Theme::HighContrast.next(), Theme::Dark);
        let mut theme = Theme::Dark;
        for _ in 0..Theme::ALL.len() {
            theme = theme.next();
        }
        assert_eq!(theme, Theme::Dark);
    }

    #[test]
    fn theme_names_round_trip_and_unknown_names_are_not_themes() {
        for theme in Theme::ALL {
            assert_eq!(Theme::parse(theme.name()), Some(theme));
        }
        assert_eq!(Theme::HighContrast.name(), "high-contrast");
        assert_eq!(Theme::HighContrast.title(), "High contrast");
        for unknown in ["", "High Contrast", "high_contrast", "hc", "contrast", "sepia"] {
            assert_eq!(Theme::parse(unknown), None, "{unknown:?}");
        }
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
        // An unreadable choice is still applied, as chosen.
        set_ui_overrides(UiOverrides {
            text: Some((0x20, 0x28, 0x2c)),
            ..UiOverrides::default()
        });
        assert_eq!(tokens().text, (0x20, 0x28, 0x2c));
        set_ui_overrides(UiOverrides::default());
        assert_eq!(tokens(), base);
    }

    #[test]
    fn title_bars_and_outlines_are_their_own_roles() {
        for theme in [Theme::Dark, Theme::Light, Theme::HighContrast] {
            let base = Tokens::resolve(theme, UiOverrides::default());
            let title = (0x40, 0x20, 0x60);
            let outline = (0xaa, 0x55, 0x00);
            let only_title =
                Tokens::resolve(theme, UiOverrides { title: Some(title), ..UiOverrides::default() });
            assert_eq!(only_title.pane_header, title, "{theme:?}");
            assert_eq!(only_title.border, base.border, "{theme:?}: outlines unchanged");
            assert_eq!(only_title.window, base.window, "{theme:?}: background unchanged");
            let only_outline = Tokens::resolve(
                theme,
                UiOverrides { outline: Some(outline), ..UiOverrides::default() },
            );
            assert_eq!(only_outline.border, outline, "{theme:?}");
            assert_eq!(only_outline.pane_header, base.pane_header, "{theme:?}: title unchanged");
        }
    }
}
