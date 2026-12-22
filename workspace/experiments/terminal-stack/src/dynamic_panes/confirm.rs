//! The themed confirmation card that replaces FLTK's stock choice dialog. Every
//! question put here is about discarding something, so the card is made hard to
//! miss: the main window behind it is dimmed by a scrim, and the card carries a
//! danger-coloured strip and outline, a warning icon and a bold title derived
//! from the confirming label ("Close workspace?"), then the question in body
//! text and two large buttons, "keep" (focused by default) and the confirming
//! one, danger-styled. It is modal and runs its own short event loop, like the
//! dialog it replaces, so a caller that asked a blocking question keeps asking it
//! the same way.
//!
//! The scrim is a child window of the main window covering its whole client
//! area, showing a dimmed snapshot of it. A child window is its own surface on
//! every backend (Cocoa, X11, Wayland), so panes repainting behind it cannot
//! show through, and it sits exactly over the parent where a separate top-level
//! could not be placed (Wayland has no global positions). FLTK draws no
//! translucent windows, which is why the dimming is done on a snapshot.
use crate::{
    icons::{self, Icon},
    theme::{self, tokens::tokens, Rgb},
};
use fltk::{
    app,
    button::Button,
    draw,
    enums::{Align, Event, FrameType, Key},
    frame::Frame,
    group::Group,
    image::RgbImage,
    prelude::*,
    window::Window,
};
use std::{cell::Cell, rc::Rc};

const CARD_WIDTH: i32 = 520;
/// The room around the card the shadow fades through.
const SHADOW: i32 = 0;
const RADIUS: i32 = 4;
const PAD: i32 = 24;
/// The danger strip along the card's top edge.
const STRIP: i32 = 5;
const ICON_SIZE: i32 = 24;
/// From the icon to the title, and the indent of the body under the title.
const ICON_GAP: i32 = 12;
const TITLE_SIZE: i32 = 19;
const TITLE_H: i32 = 28;
/// Between the title and the question.
const TITLE_GAP: i32 = 8;
const FONT_SIZE: i32 = 15;
const BUTTON_MIN_W: i32 = 160;
const BUTTON_H: i32 = 40;
const BUTTON_FONT_SIZE: i32 = 15;
const BUTTON_SPACING: i32 = 12;
/// The gap between the question and the buttons.
const GAP: i32 = 24;

/// How opaque the shadow is right next to the card.
const SHADOW_STRENGTH: f32 = 0.55;
/// How far the main window is pulled toward the scrim tone.
const SCRIM_STRENGTH: f32 = 0.55;

/// How many lines `text` takes in `width` pixels (words are not broken).
fn wrapped_lines(text: &str, width: i32, measure: &dyn Fn(&str) -> i32) -> i32 {
    let mut lines = 0;
    for paragraph in text.split('\n') {
        let mut current = String::new();
        let mut count = 1;
        for word in paragraph.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_owned()
            } else {
                format!("{current} {word}")
            };
            if !current.is_empty() && measure(&candidate) > width {
                count += 1;
                current = word.to_owned();
            } else {
                current = candidate;
            }
        }
        lines += count;
    }
    lines.max(1)
}

/// The card's title: the confirming action as a question ("Close workspace"
/// becomes "Close workspace?").
fn title_for(confirm: &str) -> String {
    let action = confirm.trim().trim_end_matches(['.', '?', '!', '\u{2026}']).trim_end();
    if action.is_empty() {
        "Are you sure?".to_owned()
    } else {
        format!("{action}?")
    }
}

/// `amount` of the way from `from` to `to`, per channel.
fn mix(from: Rgb, to: Rgb, amount: f32) -> Rgb {
    let channel = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * amount).round() as u8;
    (channel(from.0, to.0), channel(from.1, to.1), channel(from.2, to.2))
}

fn luminance((r, g, b): Rgb) -> u32 {
    299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b)
}

/// The tone the scrim pulls the window toward: the darkest of the shadow, the
/// strongest text and the window colour, so it dims in a light interface (whose
/// shadow is a light grey) as well as in a dark one.
fn scrim_tone(shadow: Rgb, text_strong: Rgb, window: Rgb) -> Rgb {
    [shadow, text_strong, window]
        .into_iter()
        .min_by_key(|rgb| luminance(*rgb))
        .unwrap_or(shadow)
}

/// Pulls every pixel of `pixels` (`channels` bytes each, colour first) toward
/// `tone`; an alpha byte is left alone.
fn dim(pixels: &mut [u8], channels: usize, tone: Rgb, amount: f32) {
    if channels < 3 {
        // Grey: one luminance byte (and maybe alpha).
        let grey = (luminance(tone) / 1000) as u8;
        for pixel in pixels.chunks_exact_mut(channels.max(1)) {
            pixel[0] = mix((pixel[0], 0, 0), (grey, 0, 0), amount).0;
        }
        return;
    }
    for pixel in pixels.chunks_exact_mut(channels) {
        let (r, g, b) = mix((pixel[0], pixel[1], pixel[2]), tone, amount);
        pixel[0] = r;
        pixel[1] = g;
        pixel[2] = b;
    }
}

/// A child window over the whole of `parent` showing it dimmed. Its snapshot is
/// taken before it shows; where the snapshot fails it is a flat dimmed fill.
fn open_scrim(parent: &mut impl WindowExt, tone: Rgb) -> Window {
    let t = tokens();
    let (w, h) = (parent.w(), parent.h());
    parent.make_current();
    let snapshot = draw::capture_window(parent).ok().and_then(|image| {
        let channels = image.depth() as usize;
        let (data_w, data_h) = (image.data_w(), image.data_h());
        let mut pixels = image.to_rgb_data();
        dim(&mut pixels, channels, tone, SCRIM_STRENGTH);
        let depth = image.depth();
        RgbImage::new(&pixels, data_w, data_h, depth).ok()
    });
    let flat = mix(t.window, tone, SCRIM_STRENGTH);
    let current = Group::try_current();
    Group::set_current(None::<&Group>);
    let mut scrim = Window::new(0, 0, w, h, None);
    scrim.end();
    if let Some(current) = current {
        Group::set_current(Some(&current));
    }
    scrim.set_frame(FrameType::FlatBox);
    scrim.set_color(theme::color(flat));
    let snapshot = std::cell::RefCell::new(snapshot);
    scrim.draw(move |scrim| {
        if let Some(image) = snapshot.borrow_mut().as_mut() {
            if image.w() != scrim.w() || image.h() != scrim.h() {
                image.scale(scrim.w(), scrim.h(), false, true);
            }
            image.draw(0, 0, scrim.w(), scrim.h());
        }
    });
    parent.add(&scrim);
    scrim.show();
    scrim.redraw();
    scrim
}

/// Ask `question`; true only when the confirming button was pressed. Escape, the
/// keep button and closing the card all answer no; Enter presses the focused
/// button.
pub(super) fn ask(question: &str, keep: &str, confirm: &str) -> bool {
    let t = tokens();
    let title = title_for(confirm);
    let body_x = PAD + ICON_SIZE + ICON_GAP;
    let text_w = CARD_WIDTH - body_x - PAD;
    draw::set_font(theme::UI_FONT, FONT_SIZE);
    let lines = wrapped_lines(question, text_w, &|text| draw::measure(text, false).0);
    let text_h = lines * (draw::height() + 3);
    draw::set_font(theme::UI_FONT, BUTTON_FONT_SIZE);
    let button_w = [keep, confirm]
        .iter()
        .map(|label| draw::measure(label, false).0 + 40)
        .max()
        .unwrap_or(0)
        .clamp(BUTTON_MIN_W, (CARD_WIDTH - 2 * PAD - BUTTON_SPACING) / 2);
    let card_h = STRIP + PAD + TITLE_H + TITLE_GAP + text_h + GAP + BUTTON_H + PAD;
    let (width, height) = (CARD_WIDTH + 2 * SHADOW, card_h + 2 * SHADOW);
    let mut parent = app::first_window();
    let tone = scrim_tone(t.popover_shadow, t.text_strong, t.window);
    // What the card's corners and shadow fade from: the dimmed window.
    let behind = if parent.is_some() { mix(t.window, tone, SCRIM_STRENGTH) } else { t.window };
    let scrim = parent.as_mut().map(|parent| open_scrim(parent, tone));
    let (x, y) = parent
        .as_ref()
        .map(|parent| {
            (
                parent.x() + (parent.w() - width) / 2,
                parent.y() + (parent.h() - height) / 2,
            )
        })
        .unwrap_or((120, 120));
    let current = Group::try_current();
    Group::set_current(None::<&Group>);
    let mut window = Window::new(x, y, width, height, "");
    window.set_border(false);
    window.set_frame(FrameType::FlatBox);
    window.set_color(theme::color(behind));
    // The card: its soft shadow (rings from the dimmed window colour), then the
    // rounded surface, the danger strip along its top and its danger outline.
    let mut surface = Frame::new(0, 0, width, height, None);
    surface.set_frame(FrameType::NoBox);
    surface.super_draw(false);
    surface.draw(move |frame| {
        let t = tokens();
        for ring in 0..SHADOW {
            // Faint at the outside, strongest next to the card.
            let amount = SHADOW_STRENGTH * ((ring + 1) as f32 / SHADOW as f32).powi(2);
            draw::set_draw_color(theme::color(mix(behind, t.popover_shadow, amount)));
            draw::draw_rounded_rect(
                frame.x() + ring,
                frame.y() + ring,
                frame.w() - 2 * ring,
                frame.h() - 2 * ring,
                RADIUS + SHADOW - ring,
            );
        }
        let (cx, cy, cw, ch) = (
            frame.x() + SHADOW,
            frame.y() + SHADOW,
            frame.w() - 2 * SHADOW,
            frame.h() - 2 * SHADOW,
        );
        draw::set_draw_color(theme::color(t.popover));
        draw::draw_rounded_rectf(cx, cy, cw, ch, RADIUS);
        draw::push_clip(cx, cy, cw, STRIP);
        draw::set_draw_color(theme::color(t.danger));
        draw::draw_rounded_rectf(cx, cy, cw, ch, RADIUS);
        draw::pop_clip();
        draw::set_draw_color(theme::color(t.danger));
        draw::draw_rounded_rect(cx, cy, cw, ch, RADIUS);
        draw::draw_rounded_rect(cx + 1, cy + 1, cw - 2, ch - 2, RADIUS - 1);
    });
    let title_y = SHADOW + STRIP + PAD;
    let mut icon = Frame::new(SHADOW + PAD, title_y, ICON_SIZE, TITLE_H, None);
    icon.set_frame(FrameType::NoBox);
    icon.super_draw(false);
    icon.draw(|frame| {
        icons::draw_in(Icon::Warning, frame.x(), frame.y(), frame.w(), frame.h(), ICON_SIZE, tokens().danger);
    });
    let mut heading = Frame::new(SHADOW + body_x, title_y, text_w, TITLE_H, None);
    heading.set_label(&title);
    heading.set_frame(FrameType::NoBox);
    heading.set_label_color(theme::color(t.text_strong));
    heading.set_label_font(theme::UI_BOLD_FONT);
    heading.set_label_size(TITLE_SIZE);
    heading.set_align(Align::Left | Align::Inside | Align::Clip);
    let mut text = Frame::new(SHADOW + body_x, title_y + TITLE_H + TITLE_GAP, text_w, text_h, None);
    text.set_label(question);
    text.set_frame(FrameType::NoBox);
    text.set_label_color(theme::Role::Text.color());
    text.set_label_font(theme::UI_FONT);
    text.set_label_size(FONT_SIZE);
    text.set_align(Align::Left | Align::Top | Align::Inside | Align::Wrap);
    let buttons_y = SHADOW + card_h - PAD - BUTTON_H;
    let right = SHADOW + CARD_WIDTH - PAD;
    let mut keep_button = Button::new(
        right - button_w * 2 - BUTTON_SPACING,
        buttons_y,
        button_w,
        BUTTON_H,
        None,
    );
    keep_button.set_label(keep);
    let mut confirm_button = Button::new(right - button_w, buttons_y, button_w, BUTTON_H, None);
    confirm_button.set_label(confirm);
    window.end();
    if let Some(current) = current {
        Group::set_current(Some(&current));
    }
    theme::outlined::style_default(&mut keep_button, theme::outlined::Face::Label, theme::outlined::Backdrop::Popover);
    theme::outlined::style_default(
        &mut confirm_button,
        theme::outlined::Face::Danger,
        theme::outlined::Backdrop::Popover,
    );
    for button in [&mut keep_button, &mut confirm_button] {
        button.set_label_size(BUTTON_FONT_SIZE);
    }
    let answer = Rc::new(Cell::new(false));
    {
        let mut window = window.clone();
        keep_button.set_callback(move |_| window.hide());
    }
    {
        let answer = answer.clone();
        let mut window = window.clone();
        confirm_button.set_callback(move |_| {
            answer.set(true);
            window.hide();
        });
    }
    for button in [&mut keep_button, &mut confirm_button] {
        button.handle(|button, event| {
            theme::outlined::hover(button, event);
            false
        });
    }
    {
        let mut keep_button = keep_button.clone();
        let mut confirm_button = confirm_button.clone();
        window.handle(move |window, event| {
            if event != Event::KeyDown {
                return false;
            }
            match app::event_key() {
                Key::Escape => {
                    window.hide();
                    true
                }
                Key::Enter | Key::KPEnter => {
                    // The focused button answers; with neither focused, keep.
                    if confirm_button.has_focus() {
                        confirm_button.do_callback();
                    } else {
                        keep_button.do_callback();
                    }
                    true
                }
                _ => false,
            }
        });
    }
    window.make_modal(true);
    window.show();
    let _ = keep_button.take_focus();
    while window.shown() {
        app::wait();
    }
    // The card and its children are not reachable once it is hidden.
    Window::delete(window);
    if let Some(scrim) = scrim {
        // Deleting a child window takes it out of its parent.
        Window::delete(scrim);
    }
    if let Some(mut parent) = parent {
        parent.redraw();
    }
    answer.get()
}

#[cfg(test)]
mod tests {
    use super::{dim, mix, scrim_tone, title_for, wrapped_lines};
    use crate::theme::tokens::{DARK_TOKENS, LIGHT_TOKENS};

    #[test]
    fn a_question_wraps_by_words_and_keeps_paragraphs() {
        let one_per_char = |text: &str| text.chars().count() as i32 * 10;
        assert_eq!(wrapped_lines("", 100, &one_per_char), 1);
        assert_eq!(wrapped_lines("ab cd", 100, &one_per_char), 1);
        assert_eq!(wrapped_lines("abc def ghi", 100, &one_per_char), 2);
        assert_eq!(wrapped_lines("ab\ncd", 100, &one_per_char), 2);
        assert_eq!(wrapped_lines("overlongword", 50, &one_per_char), 1);
    }

    #[test]
    fn the_title_is_the_confirming_action_as_a_question() {
        assert_eq!(title_for("Close workspace"), "Close workspace?");
        assert_eq!(title_for("Discard draft\u{2026}"), "Discard draft?");
        assert_eq!(title_for("Erase pebble? "), "Erase pebble?");
        assert_eq!(title_for("  "), "Are you sure?");
    }

    #[test]
    fn the_scrim_darkens_in_every_interface() {
        for t in [DARK_TOKENS, LIGHT_TOKENS] {
            let tone = scrim_tone(t.popover_shadow, t.text_strong, t.window);
            let dimmed = mix(t.window, tone, super::SCRIM_STRENGTH);
            assert!(
                super::luminance(dimmed) < super::luminance(t.window),
                "the window behind the card gets darker"
            );
        }
    }

    #[test]
    fn dimming_moves_colour_and_keeps_alpha() {
        let mut rgba = [200, 100, 0, 77, 0, 0, 0, 255];
        dim(&mut rgba, 4, (0, 0, 0), 0.5);
        assert_eq!(rgba, [100, 50, 0, 77, 0, 0, 0, 255]);
        let mut rgb = [10, 20, 30];
        dim(&mut rgb, 3, (10, 20, 30), 0.9);
        assert_eq!(rgb, [10, 20, 30]);
    }
}
