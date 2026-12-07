use fltk::{
    app,
    button::Button,
    enums::{Color, Font, FrameType},
    frame::Frame,
    input::Input,
    prelude::*,
    window::Window,
};

mod fonts;
mod tokens;

// Consumed by the chrome phases that follow (top bar, headers, navigation,
// launcher, settings); nothing reads them yet.
#[allow(unused_imports)]
pub(crate) use fonts::{chrome_bold_font, chrome_font, SANS_FAMILIES};
#[allow(unused_imports)]
pub(crate) use tokens::{
    check_overrides, contrast_ratio, effective_overrides, format_hex, parse_hex, set_ui_overrides,
    tokens, ui_overrides, OverrideReport, Rejection, Tokens, UiOverrides, Warning, DARK_TOKENS,
    LIGHT_TOKENS,
};

pub(crate) type Rgb = (u8, u8, u8);

pub(crate) fn color((red, green, blue): Rgb) -> Color {
    Color::from_rgb(red, green, blue)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Theme {
    Dark,
    Light,
}

static ACTIVE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

impl Theme {
    pub(crate) fn current() -> Self {
        match ACTIVE.load(std::sync::atomic::Ordering::Relaxed) {
            1 => Self::Dark,
            2 => Self::Light,
            _ => *INITIAL.get_or_init(|| {
                std::env::var("CYPRESS_WORKSPACE_THEME")
                    .ok()
                    .and_then(|value| Self::parse(&value.to_ascii_lowercase()))
                    .unwrap_or(Self::Dark)
            }),
        }
    }

    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            _ => None,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }

    pub(crate) fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    fn palette(self) -> &'static Palette {
        match self {
            Self::Dark => &DARK,
            Self::Light => &LIGHT,
        }
    }

    /// The FLTK palette is process-local; only call this from the UI thread.
    pub(crate) fn apply(self) {
        ACTIVE.store(
            match self {
                Self::Dark => 1,
                Self::Light => 2,
            },
            std::sync::atomic::Ordering::Relaxed,
        );
        self.palette().apply_defaults();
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
                    Self::Dark => NSAppearanceNameDarkAqua,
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
                let dark: i32 = i32::from(matches!(self, Self::Dark));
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
    pub(crate) terminal_background: Rgb,
    pub(crate) terminal_text: Rgb,
    pub(crate) selection_background: Rgb,
    pub(crate) selection_text: Rgb,
    pub(crate) terminal_ansi: [Rgb; 16],
    button: Rgb,
    button_pressed: Rgb,
    accent: Rgb,
    accent_pressed: Rgb,
}

pub(crate) const DARK: Palette = Palette {
    window: (22, 27, 30),
    header: (29, 37, 42),
    sidebar: (27, 34, 38),
    reader: (32, 40, 44),
    text: (231, 237, 236),
    muted: (163, 180, 180),
    link: (151, 211, 172),
    border: (82, 98, 104),
    focus: (134, 189, 155),
    terminal_background: (24, 28, 27),
    terminal_text: (225, 231, 227),
    selection_background: (154, 195, 166),
    selection_text: (22, 30, 24),
    terminal_ansi: [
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
    button: (44, 55, 61),
    button_pressed: (60, 74, 79),
    accent: (43, 73, 58),
    accent_pressed: (58, 92, 72),
};

pub(crate) const LIGHT: Palette = Palette {
    window: (241, 245, 245),
    header: (225, 232, 234),
    sidebar: (235, 240, 241),
    reader: (250, 252, 252),
    text: (29, 39, 42),
    muted: (72, 90, 94),
    link: (41, 96, 62),
    border: (123, 143, 147),
    focus: (56, 106, 74),
    terminal_background: (247, 249, 247),
    terminal_text: (32, 42, 37),
    selection_background: (44, 94, 64),
    selection_text: (255, 255, 255),
    terminal_ansi: [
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
    button: (223, 232, 234),
    button_pressed: (207, 220, 223),
    accent: (200, 226, 209),
    accent_pressed: (182, 215, 193),
};

impl Palette {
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
            (Role::TerminalBackground, self.terminal_background),
            (Role::TerminalText, self.terminal_text),
            (Role::SelectionBackground, self.selection_background),
            (Role::Button, self.button),
            (Role::ButtonPressed, self.button_pressed),
            (Role::Accent, self.accent),
            (Role::AccentPressed, self.accent_pressed),
        ] {
            app::set_color(role.color(), r, g, b);
        }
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
            assert_contrast(palette.terminal_text, palette.terminal_background, 4.5);
            assert_contrast(palette.selection_text, palette.selection_background, 4.5);
            assert_contrast(palette.focus, palette.terminal_background, 3.0);
            assert_contrast(palette.focus, palette.header, 3.0);
            assert_contrast(palette.focus, palette.accent, 3.0);
        }
        assert_contrast(LIGHT.terminal_ansi[7], LIGHT.terminal_background, 4.5);
        assert_contrast(LIGHT.terminal_ansi[15], LIGHT.terminal_background, 4.5);
        assert_ne!(DARK.border, DARK.focus);
        assert_ne!(LIGHT.border, LIGHT.focus);
        assert_ne!(DARK.terminal_ansi, LIGHT.terminal_ansi);
    }
}
