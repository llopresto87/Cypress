//! Row-buffer terminal painter: the same pixels as the per-cell painter in
//! `render.rs`, produced without one Pango layout per glyph.
//!
//! The per-cell painter spends about 30 microseconds per visible glyph in
//! FLTK's Pango text path (layout, line breaking, shaping, a glyph run). Here
//! each glyph is rendered once, white on black, into a per-channel coverage
//! mask that is kept by (text, font style, size, cell box). A row is then
//! composed in one RGB buffer: cell backgrounds, then every glyph blended with
//! the same OVER rule pixman applies to a solid source and an A8 mask
//! (`dst = fg * m + dst * (255 - m)`, each product rounded with the 8-bit
//! `div255`), then the buffer is drawn once. Underlines, strikethrough and
//! light box lines are drawn afterwards with the same calls as before, in the
//! same per-cell order. `render::offscreen_fast_paint_fixture` paints a wide
//! variety of cells both ways and requires byte-identical results.

use fltk::{
    draw,
    enums::{Align, Color, ColorDepth, Font},
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

/// Distinct glyph masks kept before the cache is dropped and refilled. A mask
/// is `cell_width * cell_height * 3` bytes (459 at the default size).
const MAX_MASKS: usize = 6000;

#[derive(Clone, Hash, PartialEq, Eq)]
struct Key {
    first: char,
    /// Zero-width characters after the first; empty (no allocation) for nearly every cell.
    tail: String,
    bold: bool,
    italic: bool,
    points: i32,
    width: i32,
    height: i32,
}

/// A glyph's per-channel coverage over its cell box, with the box of rows and
/// columns that hold any ink (the rest is skipped when blending).
struct Mask {
    data: Vec<u8>,
    top: i32,
    bottom: i32,
    left: i32,
    right: i32,
}

impl Mask {
    fn new(data: Vec<u8>, width: i32, height: i32) -> Self {
        let (mut top, mut bottom, mut left, mut right) = (height, 0, width, 0);
        for y in 0..height {
            for x in 0..width {
                let at = ((y * width + x) * 3) as usize;
                if data[at] | data[at + 1] | data[at + 2] != 0 {
                    top = top.min(y);
                    bottom = bottom.max(y + 1);
                    left = left.min(x);
                    right = right.max(x + 1);
                }
            }
        }
        Self {
            data,
            top,
            bottom: bottom.max(top),
            left,
            right: right.max(left),
        }
    }
}

#[derive(Default)]
struct Cache {
    masks: HashMap<Key, Option<Rc<Mask>>>,
    surface: Option<draw::Offscreen>,
    surface_size: (i32, i32),
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
    static ROW: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Whether painting may use the row buffer at all. Scaled displays keep the
/// per-cell painter, whose glyph placement the masks were not captured for.
pub(crate) fn available() -> bool {
    use std::sync::OnceLock;
    static LEGACY: OnceLock<bool> = OnceLock::new();
    let legacy = *LEGACY.get_or_init(|| {
        std::env::var("CYPRESS_WORKSPACE_LEGACY_PAINT").as_deref() == Ok("1")
    });
    // Linux only: the identity with the per-cell painter was verified on the
    // Pango/Cairo text path (Wayland and X11); other platforms keep their own
    // glyph compositing (gamma, LCD filtering) and the per-cell painter.
    cfg!(target_os = "linux") && !legacy && (fltk::app::screen_scale(0) - 1.0).abs() < f32::EPSILON
}

fn mask(first: char, tail: &str, font: Font, bold: bool, italic: bool, points: i32, width: i32, height: i32) -> Option<Rc<Mask>> {
    let key = Key {
        first,
        tail: tail.to_owned(),
        bold,
        italic,
        points,
        width,
        height,
    };
    if let Some(found) = CACHE.with(|cache| cache.borrow().masks.get(&key).cloned()) {
        return found;
    }
    // Capture outside any borrow: it draws, and drawing must never run with
    // the cache locked.
    let taken = CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let size = cache.surface_size;
        let surface = cache.surface.take();
        (surface, size)
    });
    let (mut surface, size) = taken;
    if surface.is_none() || size.0 < width || size.1 < height {
        let (w, h) = (size.0.max(width).max(64), size.1.max(height).max(64));
        surface = draw::Offscreen::new(w, h);
        CACHE.with(|cache| cache.borrow_mut().surface_size = (w, h));
    }
    let captured = surface.as_mut().and_then(|surface| {
        let (sw, sh) = CACHE.with(|cache| cache.borrow().surface_size);
        let mut text = String::new();
        text.push(first);
        text.push_str(tail);
        // Render the glyph twice, white on black and black on white. A glyph
        // drawn from coverage satisfies `white_on_black + black_on_white = 255`
        // in every channel; one with its own colours (colour emoji, bitmap
        // fonts) does not, and is left to the per-cell painter.
        let mut capture = |foreground: Color, background: Color| -> Option<Vec<u8>> {
            surface.begin();
            draw::set_draw_color(background);
            draw::draw_rectf(0, 0, sw, sh);
            draw::set_draw_color(foreground);
            draw::set_font(font, points);
            draw::draw_text2(&text, 0, 0, width, height, Align::Left | Align::Inside | Align::Clip);
            surface.end();
            let image = draw::capture_offscreen(surface, sw, sh).ok()?;
            use fltk::prelude::ImageExt;
            let data = image.to_rgb_data();
            let mut out = Vec::with_capacity((width * height * 3) as usize);
            for row in 0..height as usize {
                let start = row * sw as usize * 3;
                out.extend_from_slice(data.get(start..start + width as usize * 3)?);
            }
            Some(out)
        };
        let light = capture(Color::White, Color::Black)?;
        let dark = capture(Color::Black, Color::White)?;
        if light.iter().zip(&dark).any(|(a, b)| u16::from(*a) + u16::from(*b) != 255) {
            return None;
        }
        Some(Rc::new(Mask::new(light, width, height)))
    });
    draw::set_font(font, points);
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.surface = surface;
        if cache.masks.len() >= MAX_MASKS {
            cache.masks.clear();
        }
        cache.masks.insert(key, captured.clone());
    });
    captured
}

#[inline]
fn mul(a: u32, b: u32) -> u32 {
    let t = a * b + 128;
    (t + (t >> 8)) >> 8
}

/// One composed row: `width` x `height` RGB bytes.
pub(crate) struct Row {
    buf: Vec<u8>,
    width: i32,
    height: i32,
    /// Columns of pixels that differ from the flat default fill; only
    /// `[touched_left, touched_right)` is handed to FLTK (its image path
    /// converts every pixel it is given), the rest is left as it was painted.
    touched_left: i32,
    touched_right: i32,
}

impl Row {
    pub(crate) fn take(width: i32, height: i32, fill: (u8, u8, u8)) -> Self {
        let mut buf = ROW.with(|row| std::mem::take(&mut *row.borrow_mut()));
        buf.clear();
        for _ in 0..width {
            buf.extend_from_slice(&[fill.0, fill.1, fill.2]);
        }
        let row_bytes = buf.len();
        for _ in 1..height {
            buf.extend_from_within(..row_bytes);
        }
        Self {
            buf,
            width,
            height,
            touched_left: width,
            touched_right: 0,
        }
    }

    /// Fill `[left, right)` of every pixel row with a flat colour.
    pub(crate) fn fill(&mut self, left: i32, right: i32, rgb: (u8, u8, u8)) {
        let (left, right) = (left.max(0), right.min(self.width));
        if left < right {
            self.touched_left = self.touched_left.min(left);
            self.touched_right = self.touched_right.max(right);
        }
        for y in 0..self.height {
            let base = (y * self.width) as usize * 3;
            for x in left..right {
                let at = base + x as usize * 3;
                self.buf[at] = rgb.0;
                self.buf[at + 1] = rgb.1;
                self.buf[at + 2] = rgb.2;
            }
        }
    }

    /// Blend the glyph for `text` in `fg` into the cell box at `left`.
    /// Returns false when no mask could be made (the caller then needs the
    /// per-cell painter).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn glyph(
        &mut self,
        left: i32,
        glyph_width: i32,
        first: char,
        tail: &str,
        font: Font,
        bold: bool,
        italic: bool,
        points: i32,
        fg: (u8, u8, u8),
    ) -> bool {
        let Some(mask) = mask(first, tail, font, bold, italic, points, glyph_width, self.height) else {
            return false;
        };
        let from = mask.left.max(-left);
        let to = mask.right.min(self.width - left);
        if from < to {
            self.touched_left = self.touched_left.min(left + from);
            self.touched_right = self.touched_right.max(left + to);
        }
        for y in mask.top..mask.bottom {
            for x in from..to {
                let m = ((y * glyph_width + x) * 3) as usize;
                let (mr, mg, mb) = (
                    u32::from(mask.data[m]),
                    u32::from(mask.data[m + 1]),
                    u32::from(mask.data[m + 2]),
                );
                if mr | mg | mb == 0 {
                    continue;
                }
                let at = ((y * self.width + left + x) * 3) as usize;
                let d = &mut self.buf[at..at + 3];
                d[0] = (mul(u32::from(fg.0), mr) + mul(u32::from(d[0]), 255 - mr)).min(255) as u8;
                d[1] = (mul(u32::from(fg.1), mg) + mul(u32::from(d[1]), 255 - mg)).min(255) as u8;
                d[2] = (mul(u32::from(fg.2), mb) + mul(u32::from(d[2]), 255 - mb)).min(255) as u8;
            }
        }
        true
    }

    pub(crate) fn draw(mut self, x: i32, y: i32) {
        let (left, right) = (self.touched_left, self.touched_right);
        if left < right {
            let span = (right - left) as usize;
            let mut packed = Vec::with_capacity(span * self.height as usize * 3);
            for row in 0..self.height as usize {
                let start = (row * self.width as usize + left as usize) * 3;
                packed.extend_from_slice(&self.buf[start..start + span * 3]);
            }
            let _ = draw::draw_image(
                &packed,
                x + left,
                y,
                right - left,
                self.height,
                ColorDepth::Rgb8,
            );
        }
        ROW.with(|row| *row.borrow_mut() = std::mem::take(&mut self.buf));
    }
}

#[cfg(test)]
pub(crate) fn blend_for_test(fg: u32, dst: u32, m: u32) -> u32 {
    (mul(fg, m) + mul(dst, 255 - m)).min(255)
}
