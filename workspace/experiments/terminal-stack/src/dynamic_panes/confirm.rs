//! The themed confirmation card that replaces FLTK's stock choice dialog: a
//! rounded popover-coloured card with a soft shadow, centred over the main
//! window, with the question, a "keep" button (focused by default) and the
//! confirming button, which is danger-styled because every question put here is
//! about discarding something. It is modal and runs its own short event loop,
//! like the dialog it replaces, so a caller that asked a blocking question keeps
//! asking it the same way.
use crate::theme::{self, tokens::tokens};
use fltk::{
    app,
    button::Button,
    draw,
    enums::{Align, ColorDepth, Event, FrameType, Key},
    frame::Frame,
    image::RgbImage,
    prelude::*,
    window::Window,
};
use std::{cell::Cell, rc::Rc};

const CARD_WIDTH: i32 = 440;
/// The room around the card the shadow fades through.
const SHADOW: i32 = 12;
const RADIUS: i32 = 10;
const PAD: i32 = 20;
const BUTTON_W: i32 = 140;
const BUTTON_H: i32 = 32;
/// The gap between the question and the buttons.
const GAP: i32 = 14;
const FONT_SIZE: i32 = 14;

/// How opaque the shadow is right next to the card.
const SHADOW_STRENGTH: f32 = 0.45;

/// Distance from the point (`px`, `py`) to the outside of a rounded rectangle
/// (negative inside it).
fn rounded_distance(px: f32, py: f32, (x, y, w, h): (f32, f32, f32, f32), radius: f32) -> f32 {
    let (half_w, half_h) = (w / 2.0, h / 2.0);
    let qx = (px - (x + half_w)).abs() - (half_w - radius);
    let qy = (py - (y + half_h)).abs() - (half_h - radius);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - radius
}

/// Blends a soft shadow of colour `shadow` into `pixels` (RGB, `width` x `height`)
/// around the card at `card`: strongest at the card's edge and fading to nothing
/// `SHADOW` pixels out, the shape of the card's own rounded corners. The pixels
/// are the window as it is behind the card, so the shadow darkens (or tints) the
/// real backdrop and no rectangle of its own shows in any theme. The shadow is
/// black: a shadow darkens whatever is under it, which the light theme's pale
/// shadow token would not.
fn blend_shadow(
    pixels: &mut [u8],
    width: i32,
    height: i32,
    card: (i32, i32, i32, i32),
    shadow: (u8, u8, u8),
) {
    let card = (card.0 as f32, card.1 as f32, card.2 as f32, card.3 as f32);
    let shadow = [shadow.0, shadow.1, shadow.2];
    for row in 0..height {
        for column in 0..width {
            let distance =
                rounded_distance(column as f32 + 0.5, row as f32 + 0.5, card, RADIUS as f32);
            if distance <= 0.0 || distance >= SHADOW as f32 {
                continue;
            }
            let amount = SHADOW_STRENGTH * (1.0 - distance / SHADOW as f32).powi(2);
            let at = ((row * width + column) * 3) as usize;
            for (channel, target) in pixels[at..at + 3].iter_mut().zip(shadow) {
                let from = f32::from(*channel);
                *channel = (from + (f32::from(target) - from) * amount).round() as u8;
            }
        }
    }
}

/// The parent window's pixels under the card's area with the shadow blended in,
/// or None when they cannot be read (the card then falls back to rings in the
/// window colour).
fn shadowed_backdrop(
    parent: &mut impl WindowExt,
    (x, y): (i32, i32),
    (width, height): (i32, i32),
) -> Option<RgbImage> {
    let (left, top) = (x - parent.x(), y - parent.y());
    if left < 0 || top < 1 || left + width > parent.w() || top + height > parent.h() {
        return None;
    }
    // FLTK's partial capture leaves the first row of its result unset, so one
    // row more than needed is read and that first row dropped.
    let backdrop = draw::capture_window_part(parent, left, top - 1, width, height + 1).ok()?;
    let row = (width * 3) as usize;
    let mut pixels = backdrop.to_rgb_data().split_off(row);
    if pixels.len() != row * height as usize {
        return None;
    }
    blend_shadow(
        &mut pixels,
        width,
        height,
        (SHADOW, SHADOW, width - 2 * SHADOW, height - 2 * SHADOW),
        (0, 0, 0),
    );
    RgbImage::new(&pixels, width, height, ColorDepth::Rgb8).ok()
}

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

/// Ask `question`; true only when the confirming button was pressed. Escape, the
/// keep button and closing the card all answer no.
pub(super) fn ask(question: &str, keep: &str, confirm: &str) -> bool {
    let t = tokens();
    draw::set_font(theme::UI_FONT, FONT_SIZE);
    let text_w = CARD_WIDTH - 2 * PAD;
    let lines = wrapped_lines(question, text_w, &|text| draw::measure(text, false).0);
    let text_h = lines * (draw::height() + 2);
    let card_h = PAD - 4 + text_h + GAP + BUTTON_H + PAD - 4;
    let (width, height) = (CARD_WIDTH + 2 * SHADOW, card_h + 2 * SHADOW);
    let mut parent = app::first_window();
    let (x, y) = parent
        .as_ref()
        .map(|parent| {
            (
                parent.x() + (parent.w() - width) / 2,
                parent.y() + (parent.h() - height) / 2,
            )
        })
        .unwrap_or((120, 120));
    let mut backdrop = parent.as_mut().and_then(|parent| {
        shadowed_backdrop(parent, (x, y), (width, height))
    });
    let mut window = Window::new(x, y, width, height, "");
    window.set_border(false);
    window.set_frame(FrameType::FlatBox);
    window.set_color(theme::color(t.window));
    // The card: its soft shadow (the backdrop with the shadow blended in), then
    // the rounded surface and its border.
    let mut surface = Frame::new(0, 0, width, height, None);
    surface.set_frame(FrameType::NoBox);
    surface.super_draw(false);
    surface.draw(move |frame| {
        let t = tokens();
        let mix = |from: u8, to: u8, amount: f32| {
            (f32::from(from) + (f32::from(to) - f32::from(from)) * amount).round() as u8
        };
        if let Some(backdrop) = backdrop.as_mut() {
            backdrop.draw(frame.x(), frame.y(), frame.w(), frame.h());
        }
        for ring in 0..SHADOW {
            if backdrop.is_some() {
                break;
            }
            // Faint at the outside, strongest next to the card.
            let amount = 0.45 * ((ring + 1) as f32 / SHADOW as f32).powi(2);
            draw::set_draw_color(theme::color((
                mix(t.window.0, t.popover_shadow.0, amount),
                mix(t.window.1, t.popover_shadow.1, amount),
                mix(t.window.2, t.popover_shadow.2, amount),
            )));
            draw::draw_rounded_rect(
                frame.x() + ring,
                frame.y() + ring,
                frame.w() - 2 * ring,
                frame.h() - 2 * ring,
                RADIUS + SHADOW - ring,
            );
        }
        draw::set_draw_color(theme::color(t.popover));
        draw::draw_rounded_rectf(
            frame.x() + SHADOW,
            frame.y() + SHADOW,
            frame.w() - 2 * SHADOW,
            frame.h() - 2 * SHADOW,
            RADIUS,
        );
        draw::set_draw_color(theme::color(t.popover_border));
        draw::draw_rounded_rect(
            frame.x() + SHADOW,
            frame.y() + SHADOW,
            frame.w() - 2 * SHADOW,
            frame.h() - 2 * SHADOW,
            RADIUS,
        );
    });
    let mut text = Frame::new(SHADOW + PAD, SHADOW + PAD - 4, text_w, text_h, None);
    text.set_label(question);
    text.set_frame(FrameType::NoBox);
    text.set_label_color(theme::Role::Text.color());
    text.set_label_font(theme::UI_FONT);
    text.set_label_size(FONT_SIZE);
    text.set_align(Align::Left | Align::Top | Align::Inside | Align::Wrap);
    let buttons_y = SHADOW + card_h - (PAD - 4) - BUTTON_H;
    let right = SHADOW + CARD_WIDTH - PAD;
    let mut keep_button = Button::new(right - BUTTON_W * 2 - 8, buttons_y, BUTTON_W, BUTTON_H, None);
    keep_button.set_label(keep);
    let mut confirm_button = Button::new(right - BUTTON_W, buttons_y, BUTTON_W, BUTTON_H, None);
    confirm_button.set_label(confirm);
    window.end();
    theme::outlined::style(&mut keep_button, theme::outlined::Face::Label);
    theme::outlined::style(&mut confirm_button, theme::outlined::Face::Danger);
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
    window.handle(|window, event| {
        if event == Event::KeyDown && app::event_key() == Key::Escape {
            window.hide();
            return true;
        }
        false
    });
    window.make_modal(true);
    window.show();
    let _ = keep_button.take_focus();
    while window.shown() {
        app::wait();
    }
    answer.get()
}

#[cfg(test)]
mod tests {
    use super::{blend_shadow, wrapped_lines, RADIUS, SHADOW};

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
    fn the_shadow_fades_outward_from_the_card_and_keeps_the_card_and_far_pixels() {
        let (width, height) = (120, 90);
        let card = (SHADOW, SHADOW, width - 2 * SHADOW, height - 2 * SHADOW);
        let mut pixels = vec![200u8; (width * height * 3) as usize];
        blend_shadow(&mut pixels, width, height, card, (0, 0, 0));
        let at = |x: i32, y: i32| pixels[((y * width + x) * 3) as usize];
        // The middle of the card and the far corner of the window are untouched.
        assert_eq!(at(width / 2, height / 2), 200);
        assert_eq!(at(0, 0), 200);
        // Along the top edge it darkens toward the card.
        let outer = at(width / 2, 1);
        let inner = at(width / 2, SHADOW - 1);
        assert!(inner < outer && outer < 200, "{inner} {outer}");
        // The rounded corner leaves the square corner of the card lighter than
        // the edge beside it.
        assert!(at(SHADOW - 1, SHADOW - 1) > at(width / 2, SHADOW - 1));
        assert!(RADIUS > 0);
    }
}
