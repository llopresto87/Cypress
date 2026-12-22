use fltk::{
    app,
    button::Button,
    draw,
    enums::{Color, Font, FrameType},
    frame::Frame,
    input::Input,
    prelude::*,
    window::Window,
};

pub(crate) mod fonts;
pub(crate) mod outlined;
pub(crate) mod tokens;

// Consumed by the chrome phases that follow (top bar, headers, navigation,
// launcher, settings); nothing reads them yet.
#[allow(unused_imports)]
pub(crate) use fonts::{chrome_bold_font, chrome_font, SANS_FAMILIES};
#[allow(unused_imports)]
pub(crate) use tokens::{
    check_overrides, clear_ui_overrides, contrast_ratio, effective_overrides, format_hex, parse_hex,
    reset_colours_requested, set_ui_overrides, tokens, ui_overrides, OverrideReport, Tokens,
    UiOverrides, Warning, DARK_TOKENS, HIGH_CONTRAST_TOKENS, LIGHT_TOKENS,
};

pub(crate) type Rgb = (u8, u8, u8);

/// An RGB value as an FLTK colour. Pure black needs care: `Color::from_rgb(0, 0, 0)`
/// is FLTK colour 0, the application's foreground (white under High contrast),
/// so black is FLTK's own `Color::Black` instead.
pub(crate) fn color((red, green, blue): Rgb) -> Color {
    if (red, green, blue) == (0, 0, 0) {
        Color::Black
    } else {
        Color::from_rgb(red, green, blue)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Theme {
    Dark,
    Light,
    HighContrast,
}

static ACTIVE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

impl Theme {
    pub(crate) fn current() -> Self {
        match ACTIVE.load(std::sync::atomic::Ordering::Relaxed) {
            1 => Self::Dark,
            2 => Self::Light,
            3 => Self::HighContrast,
            _ => *INITIAL.get_or_init(|| {
                std::env::var("CYPRESS_WORKSPACE_THEME")
                    .ok()
                    .and_then(|value| Self::from_env_value(&value))
                    .unwrap_or(Self::Dark)
            }),
        }
    }

    /// The theme `CYPRESS_WORKSPACE_THEME` names (any case); none for an unknown name.
    pub(crate) fn from_env_value(value: &str) -> Option<Self> {
        Self::parse(&value.to_ascii_lowercase())
    }

    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            "high-contrast" => Some(Self::HighContrast),
            _ => None,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::HighContrast => "high-contrast",
        }
    }

    pub(crate) const ALL: [Theme; 3] = [Theme::Dark, Theme::Light, Theme::HighContrast];

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::HighContrast => "High contrast",
        }
    }

    /// The next theme in the top bar's cycle: Dark, Light, High contrast, Dark.
    pub(crate) fn next(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::HighContrast,
            Self::HighContrast => Self::Dark,
        }
    }

    fn palette(self) -> &'static Palette {
        match self {
            Self::Dark => &DARK,
            Self::Light => &LIGHT,
            Self::HighContrast => &HIGH_CONTRAST,
        }
    }

    /// The FLTK palette is process-local; only call this from the UI thread.
    pub(crate) fn apply(self) {
        ACTIVE.store(
            match self {
                Self::Dark => 1,
                Self::Light => 2,
                Self::HighContrast => 3,
            },
            std::sync::atomic::Ordering::Relaxed,
        );
        // FLTK-bound widgets follow the live tokens, so the interface colour
        // overrides reach them as well as the custom-drawn surfaces.
        Palette::from_tokens(self, &tokens::tokens()).apply_defaults();
        app::redraw();
    }

    pub(crate) fn style_native_chrome(self, window: &Window) {
        #[cfg(target_os = "macos")]
        {
            use objc2_app_kit::{
                NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua,
                NSAppearanceNameDarkAqua, NSWindow,
            };
            // A shown FLTK macOS window owns an NSWindow. The GUI thread owns
            // this handle and the change applies only to this window.
            unsafe {
                let Some(native) = window.raw_handle().cast::<NSWindow>().as_ref() else {
                    return;
                };
                let name = match self {
                    Self::Dark | Self::HighContrast => NSAppearanceNameDarkAqua,
                    Self::Light => NSAppearanceNameAqua,
                };
                if let Some(appearance) = NSAppearance::appearanceNamed(name) {
                    native.setAppearance(Some(&appearance));
                }
            }
        }
        // Windows: ask DWM for a dark or light title bar. Linux leaves window
        // decorations to the window manager, which FLTK cannot recolour.
        #[cfg(windows)]
        {
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::Graphics::Dwm::{
                DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE,
            };
            let handle = window.raw_handle() as HWND;
            if !handle.is_null() {
                let dark: i32 = i32::from(matches!(self, Self::Dark | Self::HighContrast));
                // The GUI thread owns this handle. A failure (an older Windows
                // build without the attribute) leaves the title bar unchanged.
                unsafe {
                    DwmSetWindowAttribute(
                        handle,
                        DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                        std::ptr::from_ref(&dark).cast(),
                        std::mem::size_of::<i32>() as u32,
                    );
                }
            }
        }
        #[cfg(not(any(target_os = "macos", windows)))]
        let _ = window;
    }
}

static INITIAL: std::sync::OnceLock<Theme> = std::sync::OnceLock::new();

pub(crate) fn selected() -> &'static Palette {
    Theme::current().palette()
}

/// The inner line of the two-tone focus ring around the pane that has keyboard
/// input. The outer line is the interface focus colour; this one is whichever of
/// a light or a dark tone contrasts more with the terminal background, so the
/// ring reads on a dark or a light terminal whatever the interface theme is.
pub(crate) fn focus_ring_inner(terminal_background: Rgb) -> Rgb {
    const LIGHT_TONE: Rgb = (0xf2, 0xf6, 0xf4);
    const DARK_TONE: Rgb = (0x0e, 0x15, 0x19);
    let against = |tone| tokens::contrast_ratio(tone, terminal_background);
    if against(LIGHT_TONE) >= against(DARK_TONE) {
        LIGHT_TONE
    } else {
        DARK_TONE
    }
}

pub(crate) const UI_FONT: Font = Font::Helvetica;
pub(crate) const UI_BOLD_FONT: Font = Font::HelveticaBold;

/// FLTK reserves indexed colors 16–31 for application use. Bind built widgets
/// and reader styles to these slots so switching themes does not recreate them.
#[derive(Clone, Copy)]
#[repr(u8)]
pub(crate) enum Role {
    Window = 16,
    Header,
    Sidebar,
    Reader,
    Text,
    Muted,
    Link,
    Border,
    Focus,
    TerminalBackground,
    TerminalText,
    SelectionBackground,
    Button,
    ButtonPressed,
    Accent,
    AccentPressed,
    /// The popover surface of the overlay cards (the launch form's labels sit on it).
    Popover,
}

impl Role {
    pub(crate) fn color(self) -> Color {
        Color::by_index(self as u8)
    }
}

pub(crate) struct Palette {
    pub(crate) window: Rgb,
    pub(crate) header: Rgb,
    pub(crate) sidebar: Rgb,
    pub(crate) reader: Rgb,
    pub(crate) text: Rgb,
    pub(crate) muted: Rgb,
    pub(crate) link: Rgb,
    pub(crate) border: Rgb,
    pub(crate) focus: Rgb,
    button: Rgb,
    button_pressed: Rgb,
    accent: Rgb,
    accent_pressed: Rgb,
    popover: Rgb,
}

// The chrome colours below are the reference tokens (`tokens.rs`), so widgets
// still bound to FLTK colour slots 16-31 match the custom-drawn top and status
// bars. `muted` is the token blend brightened to keep 4.5:1 on the header.
pub(crate) const DARK: Palette = Palette {
    window: DARK_TOKENS.window,
    header: DARK_TOKENS.header,
    sidebar: DARK_TOKENS.sidebar,
    reader: DARK_TOKENS.sidebar,
    text: DARK_TOKENS.text,
    muted: DARK_TOKENS.muted,
    link: DARK_TOKENS.link,
    border: DARK_TOKENS.border,
    focus: DARK_TOKENS.accent_bright,
    button: DARK_TOKENS.pane_header,
    button_pressed: DARK_TOKENS.border,
    accent: DARK_TOKENS.accent_fill,
    accent_pressed: DARK_TOKENS.accent_border,
    popover: DARK_TOKENS.popover,
};

pub(crate) const LIGHT: Palette = Palette {
    window: LIGHT_TOKENS.window,
    header: LIGHT_TOKENS.header,
    sidebar: LIGHT_TOKENS.sidebar,
    reader: LIGHT_TOKENS.input,
    text: LIGHT_TOKENS.text,
    muted: LIGHT_TOKENS.muted,
    link: LIGHT_TOKENS.link,
    border: LIGHT_TOKENS.border,
    focus: LIGHT_TOKENS.accent_bright,
    button: LIGHT_TOKENS.pane_header,
    button_pressed: LIGHT_TOKENS.border,
    accent: LIGHT_TOKENS.accent_fill,
    accent_pressed: LIGHT_TOKENS.accent_border,
    popover: LIGHT_TOKENS.popover,
};

pub(crate) const HIGH_CONTRAST: Palette = Palette {
    window: HIGH_CONTRAST_TOKENS.window,
    header: HIGH_CONTRAST_TOKENS.header,
    sidebar: HIGH_CONTRAST_TOKENS.sidebar,
    reader: HIGH_CONTRAST_TOKENS.sidebar,
    text: HIGH_CONTRAST_TOKENS.text,
    muted: HIGH_CONTRAST_TOKENS.muted,
    link: HIGH_CONTRAST_TOKENS.link,
    border: HIGH_CONTRAST_TOKENS.border,
    focus: HIGH_CONTRAST_TOKENS.accent_bright,
    button: HIGH_CONTRAST_TOKENS.pane_header,
    button_pressed: HIGH_CONTRAST_TOKENS.pressed_fill,
    accent: HIGH_CONTRAST_TOKENS.accent_fill,
    accent_pressed: HIGH_CONTRAST_TOKENS.accent_border,
    popover: HIGH_CONTRAST_TOKENS.popover,
};

impl Palette {
    /// The palette for `theme` built from `tokens` (the preset's tokens with any
    /// colour overrides applied). With no overrides this equals the static
    /// `DARK` or `LIGHT` palette.
    pub(crate) fn from_tokens(theme: Theme, tokens: &Tokens) -> Palette {
        Palette {
            window: tokens.window,
            header: tokens.header,
            sidebar: tokens.sidebar,
            reader: match theme {
                Theme::Dark | Theme::HighContrast => tokens.sidebar,
                Theme::Light => tokens.input,
            },
            text: tokens.text,
            muted: tokens.muted,
            link: tokens.link,
            border: tokens.border,
            focus: tokens.accent_bright,
            button: tokens.pane_header,
            button_pressed: tokens.pressed_fill,
            accent: tokens.accent_fill,
            accent_pressed: tokens.accent_border,
            popover: tokens.popover,
        }
    }

    pub(crate) fn apply_defaults(&self) {
        let (red, green, blue) = self.window;
        app::background(red, green, blue);
        let (red, green, blue) = self.reader;
        app::background2(red, green, blue);
        let (red, green, blue) = self.text;
        app::foreground(red, green, blue);
        for (role, (r, g, b)) in [
            (Role::Window, self.window),
            (Role::Header, self.header),
            (Role::Sidebar, self.sidebar),
            (Role::Reader, self.reader),
            (Role::Text, self.text),
            (Role::Muted, self.muted),
            (Role::Link, self.link),
            (Role::Border, self.border),
            (Role::Focus, self.focus),
            (Role::Button, self.button),
            (Role::ButtonPressed, self.button_pressed),
            (Role::Accent, self.accent),
            (Role::AccentPressed, self.accent_pressed),
            (Role::Popover, self.popover),
        ] {
            app::set_color(role.color(), r, g, b);
        }
        // One sans family everywhere: FLTK's Helvetica slots become the chrome
        // family, so stock widgets, menus and every `UI_FONT` user agree.
        route_stock_fonts();
        // Menus and lists highlight with the accent fill, not FLTK's navy.
        let (red, green, blue) = self.accent;
        app::set_selection_color(red, green, blue);
        app::set_font_size(13);
        app::set_menu_linespacing(8);
        install_frames();
        // Tooltips follow the chrome instead of FLTK's stock yellow.
        fltk::misc::Tooltip::set_color(color(self.header));
        fltk::misc::Tooltip::set_text_color(color(self.text));
        fltk::misc::Tooltip::set_font(chrome_font());
        fltk::misc::Tooltip::set_font_size(12);
        // The three terminal slots come from the terminal palette, which is its own
        // setting and not part of the interface palette.
        crate::terminal_palette::apply_slots();
    }

    pub(crate) fn style_window(&self, window: &mut Window) {
        window.set_color(Role::Window.color());
    }

    pub(crate) fn style_frame(&self, frame: &mut Frame, surface: Role, size: i32) {
        frame.set_frame(FrameType::FlatBox);
        frame.set_color(surface.color());
        frame.set_label_color(Role::Text.color());
        frame.set_label_font(UI_FONT);
        frame.set_label_size(size);
    }

    pub(crate) fn style_input(&self, input: &mut Input) {
        input.set_frame(FrameType::DownBox);
        input.set_color(Role::Reader.color());
        input.set_text_color(Role::Text.color());
        input.set_text_font(UI_FONT);
        input.set_cursor_color(Role::Focus.color());
        input.set_selection_color(Role::SelectionBackground.color());
    }

    pub(crate) fn style_button(&self, button: &mut Button) {
        button.set_frame(FrameType::FlatBox);
        button.set_down_frame(FrameType::FlatBox);
        button.set_color(Role::Button.color());
        button.set_selection_color(Role::ButtonPressed.color());
        button.set_label_color(Role::Text.color());
        button.set_label_font(UI_FONT);
        button.set_label_size(12);
        // FLTK draws a dotted focus box after the label; the 2 px accent ring is
        // painted over it once the stock drawing is done.
        button.super_draw_first(true);
        button.draw(|button| {
            if button.has_focus() && button.active() && focus_ring_visible() {
                draw::set_draw_color(Role::Focus.color());
                for inset in 0..2 {
                    draw::draw_rect(
                        button.x() + inset,
                        button.y() + inset,
                        button.w() - 2 * inset,
                        button.h() - 2 * inset,
                    );
                }
            }
        });
    }

    /// A list (a browser) in the sidebar: flat, on the sidebar surface, with the
    /// accent fill for its selection, no horizontal scroll bar and a quiet
    /// vertical one.
    pub(crate) fn style_list(&self, list: &mut fltk::browser::HoldBrowser) {
        list.set_frame(FrameType::FlatBox);
        list.set_color(Role::Sidebar.color());
        list.set_selection_color(Role::Accent.color());
        list.set_has_scrollbar(fltk::browser::BrowserScrollbar::Vertical);
        style_scrollbar(&mut list.scrollbar(), Role::Sidebar);
    }

    pub(crate) fn style_primary_button(&self, button: &mut Button) {
        self.style_button(button);
        button.set_color(Role::Accent.color());
        button.set_selection_color(Role::AccentPressed.color());
        button.set_label_font(UI_BOLD_FONT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pure_black_is_fltks_black_not_its_foreground_colour_zero() {
        // `Color::from_rgb(0, 0, 0)` is colour index 0, the foreground (white
        // under High contrast); every black the theme draws must avoid it.
        assert_eq!(color((0, 0, 0)), Color::Black);
        assert_ne!(color((0, 0, 0)), Color::from_rgb(0, 0, 0));
        assert_eq!(color((1, 0, 0)), Color::from_rgb(1, 0, 0));
        assert_eq!(color((255, 255, 255)), Color::from_rgb(255, 255, 255));
    }

    #[test]
    fn the_focus_ring_inner_tone_reads_on_every_terminal_background() {
        // Black, white, mid grays and the preset terminal backgrounds.
        for level in (0..=255u8).step_by(5) {
            let background = (level, level, level);
            let inner = focus_ring_inner(background);
            // 3:1 is the bar for a UI indicator; even the worst case (a mid gray)
            // clears it with a light or a dark tone.
            assert!(
                tokens::contrast_ratio(inner, background) >= 3.0,
                "ring tone {inner:?} on {background:?}"
            );
        }
        for background in [
            (14, 21, 25),
            (24, 28, 27),
            (247, 249, 247),
            (0x10, 0x17, 0x1b),
        ] {
            assert!(tokens::contrast_ratio(focus_ring_inner(background), background) >= 3.0);
        }
    }

    fn luminance((red, green, blue): Rgb) -> f64 {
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

    fn assert_contrast(foreground: Rgb, background: Rgb, minimum: f64) {
        let foreground = luminance(foreground);
        let background = luminance(background);
        let ratio = (foreground.max(background) + 0.05) / (foreground.min(background) + 0.05);
        assert!(
            ratio >= minimum,
            "contrast {ratio:.2}:1 is below {minimum}:1"
        );
    }

    #[test]
    fn both_palettes_keep_default_content_and_focus_readable() {
        for palette in [&DARK, &LIGHT] {
            for surface in [
                palette.window,
                palette.header,
                palette.sidebar,
                palette.reader,
                palette.button,
                palette.button_pressed,
                palette.accent,
                palette.accent_pressed,
            ] {
                assert_contrast(palette.text, surface, 4.5);
            }
            assert_contrast(palette.muted, palette.reader, 4.5);
            assert_contrast(palette.link, palette.reader, 4.5);
            assert_contrast(palette.focus, palette.header, 3.0);
            assert_contrast(palette.focus, palette.accent, 3.0);
        }
        assert_ne!(DARK.border, DARK.focus);
        assert_ne!(LIGHT.border, LIGHT.focus);
    }

    #[test]
    fn the_live_palette_equals_the_static_one_when_nothing_is_overridden() {
        for (theme, preset) in [(Theme::Dark, &DARK), (Theme::Light, &LIGHT)] {
            let live = Palette::from_tokens(theme, theme.preset_tokens());
            assert_eq!(live.window, preset.window, "{theme:?}");
            assert_eq!(live.header, preset.header, "{theme:?}");
            assert_eq!(live.sidebar, preset.sidebar, "{theme:?}");
            assert_eq!(live.reader, preset.reader, "{theme:?}");
            assert_eq!(live.text, preset.text, "{theme:?}");
            assert_eq!(live.muted, preset.muted, "{theme:?}");
            assert_eq!(live.link, preset.link, "{theme:?}");
            assert_eq!(live.border, preset.border, "{theme:?}");
            assert_eq!(live.focus, preset.focus, "{theme:?}");
            assert_eq!(live.button, preset.button, "{theme:?}");
            assert_eq!(live.button_pressed, preset.button_pressed, "{theme:?}");
            assert_eq!(live.accent, preset.accent, "{theme:?}");
            assert_eq!(live.accent_pressed, preset.accent_pressed, "{theme:?}");
        }
    }

    #[test]
    fn a_colour_override_reaches_the_fltk_bound_palette() {
        let accent = (0x7a, 0xa7, 0xe6);
        let overrides = UiOverrides {
            accent: Some(accent),
            ..UiOverrides::default()
        };
        let tokens = Tokens::resolve(Theme::Dark, overrides);
        let live = Palette::from_tokens(Theme::Dark, &tokens);
        assert_eq!(live.focus, tokens.accent_bright);
        assert_ne!(live.focus, DARK.focus, "the override moved the focus colour");
        assert_ne!(live.accent, DARK.accent, "and the accent fill");
        // Surfaces and text were not touched by an accent edit.
        assert_eq!(live.window, DARK.window);
        assert_eq!(live.text, DARK.text);
    }

}

/// Points FLTK's Helvetica slots at the chrome family, so every widget that
/// still names `UI_FONT` or relies on FLTK's default face uses the one sans.
fn route_stock_fonts() {
    let names = app::get_font_names();
    let plain = chrome_font();
    if plain == Font::Helvetica {
        return;
    }
    let name_of = |font: Font| names.get(font.bits() as usize).cloned();
    if let Some(name) = name_of(plain) {
        Font::set_font(Font::Helvetica, &name);
    }
    let bold = chrome_bold_font();
    if let Some(name) = name_of(plain) {
        let italic = format!("{name} Italic");
        if names.contains(&italic) {
            Font::set_font(Font::HelveticaItalic, &italic);
        }
    }
    if bold != plain {
        if let Some(name) = name_of(bold) {
            Font::set_font(Font::HelveticaBold, &name);
        }
    }
}

fn draw_flat_frame(x: i32, y: i32, w: i32, h: i32, fill: Color, border: Rgb, radius: i32) {
    draw::set_draw_color(fill);
    if radius > 0 {
        draw::draw_rounded_rectf(x, y, w, h, radius);
        draw::set_draw_color(color(border));
        draw::draw_rounded_rect(x, y, w, h, radius);
    } else {
        draw::draw_rectf(x, y, w, h);
        draw::set_draw_color(color(border));
        draw::draw_rect(x, y, w, h);
    }
}

/// FLTK's bevelled boxes become the flat tokens: the raised box (menu windows,
/// stock buttons) is the popover surface with its border, and the sunken and
/// bordered boxes (inputs, choices, tooltips) a flat field with the input border.
fn install_frames() {
    fn popover(x: i32, y: i32, w: i32, h: i32, fill: Color) {
        let t = tokens::tokens();
        let fill = if fill == Color::Background { color(t.popover) } else { fill };
        draw_flat_frame(x, y, w, h, fill, t.popover_border, 0);
    }
    fn field(x: i32, y: i32, w: i32, h: i32, fill: Color) {
        draw_flat_frame(x, y, w, h, fill, tokens::tokens().border_input, 5);
    }
    fn tip(x: i32, y: i32, w: i32, h: i32, fill: Color) {
        draw_flat_frame(x, y, w, h, fill, tokens::tokens().popover_border, 0);
    }
    app::set_frame_type_cb(FrameType::UpBox, popover, 0, 0, 0, 0);
    app::set_frame_type_cb(FrameType::ThinUpBox, popover, 0, 0, 0, 0);
    app::set_frame_type_cb(FrameType::DownBox, field, 2, 2, 4, 4);
    app::set_frame_type_cb(FrameType::ThinDownBox, field, 1, 1, 2, 2);
    app::set_frame_type_cb(FrameType::BorderBox, tip, 1, 1, 2, 2);
    app::set_frame_type_cb(THUMB_FRAME, draw_thumb, 0, 0, 0, 0);
    app::set_frame_type_cb(HTHUMB_FRAME, draw_hthumb, 0, 0, 0, 0);
    // The record list: the 3 px left strip is the selection bar's, the rows start
    // after it, the hovered and the selected row are painted by the box.
    app::set_frame_type_cb(LIST_FRAME, draw_list_box, LIST_BAR, 0, LIST_BAR, 0);
}

/// The frame type of a record list (see `draw_list_box`). FLTK's browser draws
/// its box before its rows, so the hover fill goes under the text and the bar sits
/// in the strip the frame's inset keeps free.
pub(crate) const LIST_FRAME: FrameType = FrameType::EngravedBox;
/// The width of the selection bar, and of the strip the list's rows keep clear.
pub(crate) const LIST_BAR: i32 = 3;

/// Where the hovered and the selected rows are, as (top, height) from the top of
/// the list, set by the list just before it draws.
#[derive(Clone, Copy, Default)]
pub(crate) struct ListMarks {
    pub(crate) hover: Option<(i32, i32)>,
    pub(crate) selected: Option<(i32, i32)>,
}

thread_local! {
    static LIST_MARKS: std::cell::Cell<ListMarks> = const { std::cell::Cell::new(ListMarks { hover: None, selected: None }) };
}

pub(crate) fn set_list_marks(marks: ListMarks) {
    LIST_MARKS.with(|cell| cell.set(marks));
}

fn draw_list_box(x: i32, y: i32, w: i32, h: i32, _fill: Color) {
    let t = tokens::tokens();
    draw::set_draw_color(color(t.sidebar));
    draw::draw_rectf(x, y, w, h);
    let marks = LIST_MARKS.with(|cell| cell.get());
    draw::push_clip(x, y, w, h);
    if let Some((top, height)) = marks.hover {
        draw::set_draw_color(color(t.pane_header));
        draw::draw_rectf(x + LIST_BAR, y + top, w - LIST_BAR, height);
    }
    if let Some((top, height)) = marks.selected {
        draw::set_draw_color(color(t.row_selected));
        draw::draw_rectf(x, y + top, w, height);
        draw::set_draw_color(color(t.accent_bright));
        draw::draw_rectf(x, y + top, LIST_BAR, height);
    }
    draw::pop_clip();
}

/// A scroll bar that follows the interface: a thin rounded thumb in the scrollbar
/// token and no visible arrows or track, instead of FLTK's raised stock look.
/// The thumb is drawn by a frame type (`install_frames`), the arrow cells take
/// the surface colour, and FLTK's hit-testing stays, so dragging, the wheel and
/// paging work unchanged.
pub(crate) fn style_scrollbar(bar: &mut fltk::valuator::Scrollbar, surface: Role) {
    style_bar(bar, surface, false);
}

/// The text display's horizontal scroll bar: the same look turned on its side.
fn style_hscrollbar(bar: &mut fltk::valuator::Scrollbar, surface: Role) {
    style_bar(bar, surface, true);
}

fn style_bar(bar: &mut fltk::valuator::Scrollbar, surface: Role, horizontal: bool) {
    // Plain, not the "nice" type: that one adds a bordered track and a grip.
    bar.set_type(if horizontal {
        fltk::valuator::ScrollbarType::Horizontal
    } else {
        fltk::valuator::ScrollbarType::Vertical
    });
    bar.set_frame(FrameType::FlatBox);
    bar.set_slider_frame(if horizontal { HTHUMB_FRAME } else { THUMB_FRAME });
    bar.set_color(surface.color());
    bar.set_selection_color(surface.color());
    bar.set_label_color(surface.color());
}

/// The frame type that paints a scroll bar thumb: a 3 px rounded bar centred in
/// the thumb's cell. FLTK's own users of this type (none in this app) would get
/// the same look.
const THUMB_FRAME: FrameType = FrameType::RFlatBox;
/// The same for a horizontal bar's thumb (a short bar is wide, so the frame
/// cannot tell the orientation by itself: each orientation has its own type).
const HTHUMB_FRAME: FrameType = FrameType::RShadowBox;

fn draw_hthumb(x: i32, y: i32, w: i32, h: i32, _fill: Color) {
    if w == h {
        return;
    }
    draw::set_draw_color(color(tokens::tokens().scrollbar));
    draw::draw_rounded_rectf(x, y + (h - 3) / 2, w, 3, 1);
}

fn draw_thumb(x: i32, y: i32, w: i32, h: i32, _fill: Color) {
    // The arrow cells at both ends are square and use the same frame; they stay
    // blank, the bar's own flat surface shows.
    if w == h {
        return;
    }
    draw::set_draw_color(color(tokens::tokens().scrollbar));
    // Every scroll bar here is vertical (`style_scrollbar` sets the type), so the
    // orientation is not read from the cell's aspect ratio: a short thumb is wider
    // than it is tall and would otherwise draw as a horizontal dash.
    draw::draw_rounded_rectf(x + (w - 3) / 2, y, 3, h, 1);
}

thread_local! {
    /// Whether the last input that mattered was the keyboard (or no pointer press
    /// has happened yet), so a focused button shows its ring.
    static KEYBOARD_FOCUS: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Records which kind of input is in use: a key press brings the focus ring
/// back, a pointer press clears it. Called from the application's event dispatch.
pub(crate) fn note_input(event: fltk::enums::Event) {
    use fltk::enums::Event;
    match event {
        Event::KeyDown | Event::Shortcut => KEYBOARD_FOCUS.with(|cell| cell.set(true)),
        Event::Push => KEYBOARD_FOCUS.with(|cell| cell.set(false)),
        _ => {}
    }
}

/// Whether a focused button draws its focus ring: after a pointer action the ring
/// stays hidden, and the keyboard brings it back. A button the app itself moves
/// the keyboard onto draws its ring either way (`outlined::style_default`).
pub(crate) fn focus_ring_visible() -> bool {
    KEYBOARD_FOCUS.with(std::cell::Cell::get)
}

/// Styles the two scroll bars of a text display. fltk-rs offers no accessor, but
/// `Fl_Text_Display` is a group whose only children are those bars.
pub(crate) fn style_display_scrollbars<D: fltk::prelude::DisplayExt>(display: &D, surface: Role) {
    use fltk::prelude::GroupExt;
    // SAFETY: the pointer is the live display's own widget pointer, and
    // `Fl_Text_Display` derives from `Fl_Group`.
    let group = unsafe { fltk::group::Group::from_widget_ptr(display.as_widget_ptr()) };
    for index in 0..group.children() {
        if let Some(child) = group.child(index) {
            // SAFETY: both children are `Fl_Scrollbar`s (checked by the size of
            // the group: the display adds nothing else).
            let mut bar = unsafe { fltk::valuator::Scrollbar::from_widget_ptr(child.as_widget_ptr()) };
            // FLTK's group holds the horizontal bar first, then the vertical one.
            if index != 0 {
                style_scrollbar(&mut bar, surface);
            } else {
                style_hscrollbar(&mut bar, surface);
            }
        }
    }
}
