//! One popup-menu helper for the pane menus, the top bar's More menu, the harness
//! and scrollback menus.
//!
//! FLTK's popup menu has no padding, no right-aligned hint column and no minimum
//! width. The helper adds what the API allows: about 10 px of space on each side
//! of every label (leading and trailing spaces, measured against the menu font),
//! a shortcut hint pushed to the right edge of the same measured column, a width
//! of at least the trigger's, a separator under an entry, an icon on the left,
//! and a left edge pulled in so the menu stays inside the window.
use fltk::{
    app, draw,
    enums::FrameType,
    menu::{MenuButton, MenuFlag, MenuItem},
    prelude::*,
};

use crate::{icons::Icon, theme};

/// The menu text: the chrome sans at 13 px, named on every item so the popup
/// does not depend on FLTK's global menu slots, and measured with the same face.
const MENU_SIZE: i32 = 13;

/// Space kept on each side of a label.
const PAD: i32 = 10;
/// The icon's size and the gap after it.
const ICON: i32 = 16;
const ICON_GAP: i32 = 6;
/// The gap kept between a label and its hint.
const HINT_GAP: i32 = 24;
/// The border and rounding FLTK adds around the entries.
const FRAME: i32 = 8;

pub(super) struct Entry {
    pub(super) label: std::borrow::Cow<'static, str>,
    /// A shortcut hint, spelled as everywhere else ("Ctrl+Shift+N").
    pub(super) hint: Option<&'static str>,
    pub(super) enabled: bool,
    /// A separator is drawn under this entry.
    pub(super) divider_after: bool,
    pub(super) icon: Option<Icon>,
}

impl Entry {
    pub(super) fn new(label: &'static str, enabled: bool) -> Self {
        Self::owned(std::borrow::Cow::Borrowed(label), enabled)
    }

    /// An entry whose text is built at run time (a terminal's title).
    pub(super) fn owned(label: impl Into<std::borrow::Cow<'static, str>>, enabled: bool) -> Self {
        Self {
            label: label.into(),
            hint: None,
            enabled,
            divider_after: false,
            icon: None,
        }
    }
}

fn text_width(text: &str) -> i32 {
    draw::set_font(theme::UI_FONT, MENU_SIZE);
    draw::width(text).ceil() as i32
}

/// Spaces that come closest to `pixels` of width (never fewer than `min`).
fn spaces_for(pixels: i32, min: usize) -> String {
    let space = text_width(" ").max(1);
    " ".repeat(((pixels + space / 2) / space).max(min as i32) as usize)
}

/// The displayed text of each entry and the menu's width.
fn display_labels(entries: &[Entry], min_width: i32) -> (Vec<String>, i32) {
    let icon_room = if entries.iter().any(|entry| entry.icon.is_some()) {
        ICON + ICON_GAP
    } else {
        0
    };
    let own_width = |entry: &Entry| {
        text_width(&entry.label) + if entry.icon.is_some() { icon_room } else { 0 }
    };
    let widest = entries
        .iter()
        .map(|entry| own_width(entry) + entry.hint.map_or(0, |hint| HINT_GAP + text_width(hint)))
        .max()
        .unwrap_or(0);
    let content = widest.max(min_width - 2 * PAD - FRAME).max(0);
    let lead = spaces_for(PAD, 1);
    let labels = entries
        .iter()
        .map(|entry| {
            let tail = match entry.hint {
                Some(hint) => {
                    let gap = content - own_width(entry) - text_width(hint);
                    format!("{}{hint}", spaces_for(gap, 1))
                }
                None => spaces_for(content - own_width(entry), 0),
            };
            format!("{lead}{}{tail}{lead}", entry.label)
        })
        .collect();
    (labels, content + 2 * PAD + FRAME)
}

/// The menu's left edge: where the trigger puts it, pulled in so a menu `width`
/// wide ends inside `limit` (the window's right edge) with a small margin.
pub(super) fn clamp_left(x: i32, width: i32, limit: Option<i32>) -> i32 {
    match limit {
        Some(limit) => x.min(limit - width - 4).max(0),
        None => x,
    }
}

/// Shows the menu at `(x, y)` and returns the index of the chosen entry. Blocks
/// in FLTK's popup loop; call it from the main loop, never from a handler.
pub(super) fn popup(
    entries: &[Entry],
    x: i32,
    y: i32,
    min_width: i32,
    window_right: Option<i32>,
) -> Option<usize> {
    popup_shifted(entries, x, y, min_width, window_right, (0, 0))
}

/// `popup` for a menu a key opened: the first entry that can be chosen is
/// highlighted, so Enter chooses it. The menu opens at `(x, y)` as `popup`'s
/// does, moved up where it would pass the bottom of `window`, because FLTK
/// places a menu with a highlighted entry without keeping it on the screen.
pub(super) fn popup_by_key(
    entries: &[Entry],
    x: i32,
    y: i32,
    min_width: i32,
    window: Option<(i32, i32)>,
) -> Option<usize> {
    let Some(first) = entries.iter().position(|entry| entry.enabled) else {
        return popup(entries, x, y, min_width, window.map(|(w, _)| w));
    };
    let (menu, width) = cached_menu(entries, min_width);
    let x = clamp_left(x, width, window.map(|(w, _)| w));
    // FLTK's own row height and border (`menuwindow`), which it places the
    // highlighted entry by: centred on the rectangle given to `pulldown`.
    let row = (0..entries.len() as i32)
        .filter_map(|index| menu.at(index))
        .map(|item| item.measure().1)
        .max()
        .unwrap_or(0)
        + app::menu_linespacing();
    let border = FrameType::UpBox.dx();
    let height = row * entries.len() as i32 + 2 * border;
    let y = window.map_or(y, |(_, h)| y.min(h - height).max(0));
    let anchor = row * (2 * first as i32 + 1) + 2 * border;
    let picked = menu.pulldown(x, y, 1, anchor, menu.at(first as i32), None::<&MenuButton>)?;
    index_of(&menu, &picked, entries.len())
}

/// `popup` for a menu opened right after another one closed. FLTK reads a
/// popup's position relative to the window of the last event, which is then the
/// first menu's window, so the position is moved back by that window's origin
/// and forward by the application window's.
pub(super) fn popup_again(
    entries: &[Entry],
    x: i32,
    y: i32,
    min_width: i32,
    window_right: Option<i32>,
) -> Option<usize> {
    let shift = app::first_window().map_or((0, 0), |window| {
        (
            window.x_root() - (app::event_x_root() - app::event_x()),
            window.y_root() - (app::event_y_root() - app::event_y()),
        )
    });
    popup_shifted(entries, x, y, min_width, window_right, shift)
}

/// How many distinct menus are kept built (see `cached_menu`).
const MENU_CACHE_CAP: usize = 128;

thread_local! {
    static MENUS: std::cell::RefCell<std::collections::HashMap<String, (MenuItem, i32)>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// The built FLTK menu for these entries and its width. FLTK never frees what
/// a menu item's strings and icons allocate (`MenuItem::new` keeps its strings
/// for the program's life, and `add_image` leaves an image copy and a label
/// object behind), so building a menu on every popup grew the process by tens
/// of kilobytes per menu opened. A menu is built once per distinct content and
/// kept; `MENU_CACHE_CAP` bounds the set (past it a menu is built for one use).
fn cached_menu(entries: &[Entry], min_width: i32) -> (MenuItem, i32) {
    let mut key = format!("{min_width}|{}", theme::Theme::current() == theme::Theme::Dark);
    for entry in entries {
        key.push_str(&format!(
            "\u{1}{}\u{2}{:?}\u{2}{}{}{:?}",
            entry.label,
            entry.hint,
            u8::from(entry.enabled),
            u8::from(entry.divider_after),
            entry.icon
        ));
    }
    if let Some(found) = MENUS.with(|menus| menus.borrow().get(&key).cloned()) {
        return found;
    }
    let built = build_menu(entries, min_width);
    MENUS.with(|menus| {
        let mut menus = menus.borrow_mut();
        if menus.len() < MENU_CACHE_CAP {
            menus.insert(key, built.clone());
        }
    });
    built
}

fn build_menu(entries: &[Entry], min_width: i32) -> (MenuItem, i32) {
    let (labels, width) = display_labels(entries, min_width);
    // `MenuItem::new` keeps its strings for the program's life either way.
    let leaked: Vec<&'static str> = labels
        .into_iter()
        .map(|label| &*Box::leak(label.into_boxed_str()))
        .collect();
    let menu = MenuItem::new(&leaked);
    let tokens = theme::tokens::tokens();
    for (index, entry) in entries.iter().enumerate() {
        let Some(mut item) = menu.at(index as i32) else {
            continue;
        };
        item.set_label_font(theme::UI_FONT);
        item.set_label_size(MENU_SIZE);
        if !entry.enabled {
            item.deactivate();
        }
        if entry.divider_after {
            item.set_flag(MenuFlag::MenuDivider);
        }
        if let Some(icon) = entry.icon {
            let colour = if entry.enabled { tokens.text } else { tokens.faint };
            if let Some(image) = crate::icons::image(icon, ICON, colour) {
                item.add_image(Some(image), true);
            }
        }
    }
    (menu, width)
}

fn popup_shifted(
    entries: &[Entry],
    x: i32,
    y: i32,
    min_width: i32,
    window_right: Option<i32>,
    (shift_x, shift_y): (i32, i32),
) -> Option<usize> {
    if entries.is_empty() {
        return None;
    }
    let (menu, width) = cached_menu(entries, min_width);
    let x = clamp_left(x, width, window_right);
    let picked = menu.popup(x + shift_x, y + shift_y)?;
    index_of(&menu, &picked, entries.len())
}

/// The index of the entry FLTK picked.
fn index_of(menu: &MenuItem, picked: &MenuItem, count: usize) -> Option<usize> {
    // SAFETY: both pointers come from the live item array just built.
    let picked = unsafe { picked.as_ptr() };
    (0..count).find(|index| {
        menu.at(*index as i32)
            .is_some_and(|item| unsafe { item.as_ptr() } == picked)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_is_pulled_inside_the_window_edge() {
        assert_eq!(clamp_left(900, 200, Some(1000)), 796);
        assert_eq!(clamp_left(100, 200, Some(1000)), 100);
        assert_eq!(clamp_left(10, 2000, Some(1000)), 0);
        assert_eq!(clamp_left(900, 200, None), 900);
    }
}
