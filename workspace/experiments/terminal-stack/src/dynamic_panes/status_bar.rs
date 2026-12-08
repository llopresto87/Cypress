//! The reference's status bar: branch, product name, a centre note, and the
//! selected console's plant, number and state.
//!
//! It shows only what the workspace already knows: the recorded HEAD branch the
//! inspector read (never a Git run), and the selected console's status. Notices
//! and wrapped status text keep their existing homes in the toolbar and footer
//! rows; nothing is shown here that could hide one.
use super::*;
use crate::icons::{self, Icon};
use crate::theme::tokens::tokens;
use fltk::widget::Widget;

/// Height of the bar at 1x logical pixels (34 in the 1920 mockups).
pub(super) const STATUS_BAR_HEIGHT: i32 = 34;

const CENTRE_NOTE: &str = "Local workspace · Read-only inspection";
const CHOOSE_NOTE: &str = "Open a project from Projects or start a New terminal";
const PRODUCT: &str = "CYPRESS Workspace";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct State {
    /// The recorded HEAD branch of the selected plant, if the inspector has read it.
    pub(super) branch: Option<String>,
    /// `<plant> / <NN> · <state>` for the selected console, if one is selected.
    pub(super) console: Option<String>,
    /// No console is open: the centre note asks for one (the retired toolbar's
    /// hint to open a project or start a terminal).
    pub(super) choose_console: bool,
    /// The pointer is on a reference in a program that owns the mouse: the
    /// centre says how to open it.
    pub(super) shift_click_hint: bool,
}

/// `Application / 01 · Connected`, or `Application / 01 fix login · Connected`
/// with the user's own title text.
pub(super) fn console_text(plant: &str, number: Option<u32>, custom: &str, state: &str) -> String {
    let custom = if custom.is_empty() { String::new() } else { format!(" {custom}") };
    match number {
        Some(number) => format!("{plant} / {number:02}{custom} · {state}"),
        None if custom.is_empty() => format!("{plant} · {state}"),
        None => format!("{plant} /{custom} · {state}"),
    }
}

/// A plain terminal has no number and no plant: `Terminal · Connected`, or its
/// own title text in place of the word.
pub(super) fn terminal_text(custom: &str, state: &str) -> String {
    format!("{} · {state}", if custom.is_empty() { "Terminal" } else { custom })
}

/// The console number out of a pane title such as `Console 3` or
/// `... · Console 3`.
pub(super) fn console_number(title: &str) -> Option<u32> {
    let tail = title
        .rsplit("Console ")
        .next()
        .filter(|_| title.contains("Console "))?;
    let digits: String = tail.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

pub(super) struct StatusBar {
    pub(super) widget: Widget,
    state: Rc<RefCell<State>>,
}

fn measure(text: &str, size: i32) -> i32 {
    draw::set_font(theme::fonts::chrome_font(), size);
    draw::measure(text, false).0
}

impl StatusBar {
    pub(super) fn new() -> Self {
        let state = Rc::new(RefCell::new(State::default()));
        let mut widget = Widget::default();
        let draw_state = state.clone();
        widget.draw(move |widget| paint(widget, &draw_state.borrow()));
        Self { widget, state }
    }

    pub(super) fn set(&mut self, next: State) {
        if *self.state.borrow() != next {
            *self.state.borrow_mut() = next;
            self.widget.redraw();
        }
    }
}

/// The colour of the console's state word (after the last ` · `): the link
/// green while connected, the warning tone while it is starting or waiting and
/// the danger tone once it stopped, exited or failed.
fn state_ink(text: &str, t: &crate::theme::Tokens) -> theme::Rgb {
    match text.rsplit(" · ").next().map(str::to_ascii_lowercase).as_deref() {
        Some("connected") => t.link,
        Some(state)
            if state.starts_with("exited")
                || state.starts_with("stopped")
                || state.starts_with("failed")
                || state.contains("unavailable") =>
        {
            t.danger
        }
        Some(_) => t.warning,
        None => t.link,
    }
}

fn paint(widget: &Widget, state: &State) {
    let t = tokens();
    let (x0, y0, w, h) = (widget.x(), widget.y(), widget.w(), widget.h());
    draw::push_clip(x0, y0, w, h);
    draw::set_draw_color(theme::color(t.status_bar));
    draw::draw_rectf(x0, y0, w, h);
    draw::set_draw_color(theme::color(t.accent_border));
    draw::draw_line(x0, y0, x0 + w, y0);
    let size = 13;
    let mut x = x0 + 12;
    let branch = state.branch.as_deref().unwrap_or_default();
    if !branch.is_empty() {
        icons::draw_in(Icon::Branch, x - 4, y0, 22, h, 15, t.link);
        x += 20;
        draw::set_draw_color(theme::color(t.link));
        draw::set_font(theme::fonts::chrome_font(), size);
        draw::draw_text2(branch, x, y0, measure(branch, size) + 2, h, Align::Left);
        x += measure(branch, size) + 18;
    }
    let right_w = state
        .console
        .as_deref()
        .map_or(0, |text| measure(text, size) + 12);
    let note = if state.shift_click_hint {
        crate::terminal_links::SHIFT_CLICK_HINT
    } else if state.choose_console {
        CHOOSE_NOTE
    } else {
        CENTRE_NOTE
    };
    let centre_w = measure(note, size);
    let product_w = measure(PRODUCT, size);
    draw::set_draw_color(theme::color(t.muted));
    draw::set_font(theme::fonts::chrome_font(), size);
    // Drop pieces from the least to the most important as width runs out:
    // the product name first, then the centre note, then clip the branch.
    let room = w - (x - x0) - right_w - 24;
    let show_product = room >= product_w;
    if show_product {
        draw::draw_text2(PRODUCT, x, y0, product_w + 2, h, Align::Left);
    }
    let centre_x = x0 + (w - centre_w) / 2;
    let product_end = if show_product { x + product_w + 16 } else { x };
    if centre_x >= product_end && centre_x + centre_w + 16 <= x0 + w - right_w {
        draw::draw_text2(note, centre_x, y0, centre_w + 2, h, Align::Left);
    }
    if let Some(text) = state.console.as_deref() {
        draw::set_draw_color(theme::color(state_ink(text, &t)));
        draw::draw_text2(
            text,
            x0 + w - right_w - 6,
            y0,
            right_w,
            h,
            Align::Right | Align::Inside,
        );
    }
    draw::pop_clip();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn console_text_matches_the_reference_form() {
        assert_eq!(
            console_text("Application", Some(1), "", "Connected"),
            "Application / 01 · Connected"
        );
        assert_eq!(
            console_text("API service", Some(12), "", "Exited"),
            "API service / 12 · Exited"
        );
        assert_eq!(console_text("Plant", None, "", "Stopped"), "Plant · Stopped");
        assert_eq!(
            console_text("Application", Some(1), "fix login", "Connected"),
            "Application / 01 fix login · Connected"
        );
        assert_eq!(terminal_text("", "Connected"), "Terminal · Connected");
        assert_eq!(terminal_text("build box", "Stopped"), "build box · Stopped");
    }

    #[test]
    fn console_numbers_come_from_the_pane_title() {
        assert_eq!(console_number("Console 3"), Some(3));
        assert_eq!(console_number("alpha · Console 12"), Some(12));
        assert_eq!(console_number("no number here"), None);
        assert_eq!(console_number("Console x"), None);
    }
}
