//! Outlined buttons for the sidebar panel: a 1 px border, a 6 px radius, a
//! surface fill, hover and pressed fills, a focus ring and a dim disabled state,
//! the vocabulary the launcher uses. A stock FLTK `Button` keeps its behaviour
//! (callback, keyboard activation, focus); only its drawing is replaced, and the
//! colours are read from the tokens at every paint so a theme change applies.
use super::tokens::{tokens, Tokens};
use super::{color, Rgb};
use crate::icons::{self, Icon};
use fltk::{
    app,
    button::Button,
    draw,
    enums::{Align, Event, FrameType},
    prelude::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Look {
    Normal,
    Hover,
    Pressed,
    Disabled,
}

/// What a button is drawn with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Face {
    /// The widget's label, centred.
    Label,
    /// One icon, centred (the button carries a tooltip).
    Icon(Icon),
    /// The widget's label, centred, in the danger colour: the confirming button
    /// of an action that discards something.
    Danger,
    /// The widget's label, centred and bold, on the accent fill: the one
    /// primary action of a form.
    Primary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Colours {
    pub(crate) fill: Rgb,
    pub(crate) line: Rgb,
    pub(crate) ink: Rgb,
}

pub(crate) fn colours(t: &Tokens, look: Look) -> Colours {
    match look {
        Look::Normal => Colours {
            fill: t.pane_header,
            line: t.border_input,
            ink: t.text,
        },
        Look::Hover => Colours {
            fill: t.button_hover,
            line: t.border_input,
            ink: t.text_strong,
        },
        Look::Pressed => Colours {
            fill: t.pressed_fill,
            line: t.border_input,
            ink: t.text_strong,
        },
        Look::Disabled => Colours {
            fill: t.sidebar,
            line: t.border,
            ink: t.faint,
        },
    }
}

/// The primary button: the accent fill and border, lifting to the accent on
/// hover and filling with the border tone while pressed.
pub(crate) fn primary_colours(t: &Tokens, look: Look) -> Colours {
    match look {
        Look::Normal => Colours {
            fill: t.accent_fill,
            line: t.accent_border,
            ink: t.text_strong,
        },
        Look::Hover => Colours {
            fill: t.accent_fill,
            line: t.accent_bright,
            ink: t.text_strong,
        },
        Look::Pressed => Colours {
            fill: t.accent_press,
            line: t.accent_bright,
            ink: t.text_strong,
        },
        Look::Disabled => colours(t, Look::Disabled),
    }
}

pub(crate) const RADIUS: i32 = 6;
pub(crate) const ICON_SIZE: i32 = 16;

/// The surface a control sits on: its rounded corners are filled with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Backdrop {
    Sidebar,
    /// An overlay card (the launch form).
    Popover,
}

impl Backdrop {
    fn rgb(self, t: &Tokens) -> Rgb {
        match self {
            Self::Sidebar => t.sidebar,
            Self::Popover => t.popover,
        }
    }
}

/// Gives `button` the outlined look. Call `hover` from the button's event handler
/// so entering and leaving repaint it.
pub(crate) fn style(button: &mut Button, face: Face) {
    style_on(button, face, Backdrop::Sidebar);
}

/// `style` for a control on another surface.
pub(crate) fn style_on(button: &mut Button, face: Face, backdrop: Backdrop) {
    button.set_frame(FrameType::NoBox);
    button.set_down_frame(FrameType::NoBox);
    button.set_label_font(super::UI_FONT);
    button.set_label_size(12);
    // The stock drawing (box, label, focus box) is replaced, not added to.
    button.super_draw(false);
    button.draw(move |button| paint(button, face, backdrop, Ring::AfterKeyboard));
}

/// `style_on` for a button the app moves the keyboard onto by itself: the empty
/// workspace's card and the confirmations (design leaf
/// workspace-paste-and-empty-states, "Focus ring, always"). The focused button
/// always draws its ring, so the user sees what Enter presses however the
/// button was reached.
pub(crate) fn style_default(button: &mut Button, face: Face, backdrop: Backdrop) {
    style_on(button, face, backdrop);
    button.draw(move |button| paint(button, face, backdrop, Ring::Always));
}

/// `style_default` for a button of a caution strip (the same leaf, Part 2):
/// the label is 13 px, the face is the widget inset 3 px, and the
/// focused button always draws its ring outside the face, whatever the pointer
/// did last, so a danger outline never hides it.
pub(crate) fn style_strip(button: &mut Button, face: Face, backdrop: Backdrop) {
    style_on(button, face, backdrop);
    button.set_label_size(13);
    button.draw(move |button| paint(button, face, backdrop, Ring::Outside));
}

/// Where and when a focused button draws its ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ring {
    /// Over the outline, only while `focus_ring_visible`.
    AfterKeyboard,
    /// Over the outline, always while focused.
    Always,
    /// Outside a face inset 3 px, always while focused.
    Outside,
}

/// Repaints a button when the pointer enters or leaves it.
pub(crate) fn hover(widget: &mut impl WidgetExt, event: Event) {
    if matches!(event, Event::Enter | Event::Leave) {
        widget.redraw();
    }
}

/// Gives a stock `Choice` the outlined dropdown look: its current value in a
/// rounded outline and a chevron. Call `hover` from its event handler.
pub(crate) fn style_choice(choice: &mut fltk::menu::Choice) {
    style_choice_on(choice, Backdrop::Sidebar);
}

/// `style_choice` for a control on another surface.
pub(crate) fn style_choice_on(choice: &mut fltk::menu::Choice, backdrop: Backdrop) {
    choice.set_frame(FrameType::NoBox);
    choice.set_down_frame(FrameType::NoBox);
    // The popup list is a flat popover surface with the border token (the stock
    // menu draws the choice's own, empty, frame otherwise).
    choice.set_menu_frame(FrameType::UpBox);
    choice.set_text_font(super::UI_FONT);
    choice.set_text_size(13);
    choice.super_draw(false);
    choice.draw(move |choice| {
        let t = tokens();
        let (x, y, w, h) = (choice.x(), choice.y(), choice.w(), choice.h());
        let hovered = app::belowmouse::<fltk::widget::Widget>()
            .is_some_and(|below| below.as_widget_ptr() == choice.as_widget_ptr());
        let look = if !choice.active_r() {
            Look::Disabled
        } else if hovered {
            Look::Hover
        } else {
            Look::Normal
        };
        let paint = colours(&t, look);
        draw::push_clip(x, y, w, h);
        draw::set_draw_color(color(backdrop.rgb(&t)));
        draw::draw_rectf(x, y, w, h);
        draw::set_draw_color(color(paint.fill));
        draw::draw_rounded_rectf(x, y, w, h, RADIUS);
        draw::set_draw_color(color(paint.line));
        draw::draw_rounded_rect(x, y, w, h, RADIUS);
        if look != Look::Disabled && choice.has_focus() && super::focus_ring_visible() {
            draw::set_draw_color(color(t.accent_bright));
            draw::draw_rounded_rect(x, y, w, h, RADIUS);
            draw::draw_rounded_rect(x + 1, y + 1, w - 2, h - 2, RADIUS - 1);
        }
        draw::set_font(choice.text_font(), choice.text_size());
        draw::set_draw_color(color(paint.ink));
        draw::draw_text2(
            &choice.choice().unwrap_or_default(),
            x + 10,
            y,
            w - 34,
            h,
            Align::Left | Align::Clip,
        );
        icons::draw_in(Icon::ChevronDown, x + w - 26, y, 22, h, 14, t.muted);
        draw::pop_clip();
    });
}

fn paint(button: &Button, face: Face, backdrop: Backdrop, ring: Ring) {
    let t = tokens();
    let (bx, by, bw, bh) = (button.x(), button.y(), button.w(), button.h());
    let inset = if ring == Ring::Outside { 3 } else { 0 };
    let (x, y, w, h) = (bx + inset, by + inset, bw - 2 * inset, bh - 2 * inset);
    let hovered = app::belowmouse::<fltk::widget::Widget>()
        .is_some_and(|below| below.as_widget_ptr() == button.as_widget_ptr());
    let look = if !button.active_r() {
        Look::Disabled
    } else if button.value() {
        Look::Pressed
    } else if hovered {
        Look::Hover
    } else {
        Look::Normal
    };
    let mut paint = colours(&t, look);
    if face == Face::Danger && look != Look::Disabled {
        paint.line = t.danger;
        paint.ink = t.danger;
    }
    if face == Face::Primary && look != Look::Disabled {
        paint = primary_colours(&t, look);
    }
    draw::push_clip(bx, by, bw, bh);
    draw::set_draw_color(color(backdrop.rgb(&t)));
    draw::draw_rectf(bx, by, bw, bh);
    draw::set_draw_color(color(paint.fill));
    draw::draw_rounded_rectf(x, y, w, h, RADIUS);
    draw::set_draw_color(color(paint.line));
    draw::draw_rounded_rect(x, y, w, h, RADIUS);
    let ringed = look != Look::Disabled
        && button.has_focus()
        && (ring != Ring::AfterKeyboard || super::focus_ring_visible());
    if ringed {
        let radius = RADIUS + inset.min(2);
        draw::set_draw_color(color(t.accent_bright));
        draw::draw_rounded_rect(bx, by, bw, bh, radius);
        draw::draw_rounded_rect(bx + 1, by + 1, bw - 2, bh - 2, radius - 1);
    }
    match face {
        Face::Icon(icon) => icons::draw_in(icon, x, y, w, h, ICON_SIZE, paint.ink),
        Face::Label | Face::Danger | Face::Primary => {
            draw::set_font(button.label_font(), button.label_size());
            draw::set_draw_color(color(paint.ink));
            draw::draw_text2(
                &button.label(),
                x + 4,
                y,
                w - 8,
                h,
                Align::Center | Align::Clip,
            );
        }
    }
    draw::pop_clip();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::tokens::{DARK_TOKENS, LIGHT_TOKENS};

    #[test]
    fn the_primary_button_is_accent_filled_in_both_themes() {
        for t in [&DARK_TOKENS, &LIGHT_TOKENS] {
            let normal = primary_colours(t, Look::Normal);
            assert_eq!(normal.fill, t.accent_fill);
            assert_ne!(normal.fill, colours(t, Look::Normal).fill);
            assert_ne!(normal.line, normal.fill);
            assert_ne!(primary_colours(t, Look::Pressed).fill, normal.fill);
        }
    }

    #[test]
    fn each_look_is_distinguishable_and_disabled_is_dim() {
        for t in [&DARK_TOKENS, &LIGHT_TOKENS] {
            let all = [Look::Normal, Look::Hover, Look::Pressed, Look::Disabled]
                .map(|look| colours(t, look));
            for i in 0..4 {
                for j in i + 1..4 {
                    assert_ne!(all[i].fill, all[j].fill);
                }
            }
            assert_eq!(all[3].ink, t.faint);
            assert_ne!(all[0].fill, t.sidebar);
            assert_ne!(all[0].line, all[0].fill);
        }
    }
}
