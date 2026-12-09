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
//! `div255`), then the buffer is painted once, straight from its memory as a
//! Cairo `RGB24` image (`blit`). Underlines, strikethrough and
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

/// Pixels a batch of rows holds before it is painted (1 MiB): a few Cairo
/// calls per screen instead of one per row, without keeping a whole-screen
/// buffer alive.
const BATCH_PIXELS: usize = 1 << 18;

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
    /// One coverage byte per pixel when every pixel covers its three
    /// channels alike (greyscale antialiasing, the usual case): the blend
    /// then reads one byte and does the three channels in one word.
    gray: Option<Vec<u8>>,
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
        let gray = data
            .chunks_exact(3)
            .all(|pixel| pixel[0] == pixel[1] && pixel[1] == pixel[2])
            .then(|| data.chunks_exact(3).map(|pixel| pixel[0]).collect());
        Self {
            data,
            gray,
            top,
            bottom: bottom.max(top),
            left,
            right: right.max(left),
        }
    }
}

/// A glyph without combining marks, packed into one word: the key of nearly
/// every lookup, hashed with one multiply instead of SipHash over a `Key`.
fn plain_key(first: char, bold: bool, italic: bool, points: i32, width: i32, height: i32) -> u64 {
    u64::from(first)
        | u64::from(bold) << 21
        | u64::from(italic) << 22
        | (points as u64 & 0xFF) << 23
        | (width as u64 & 0xFFF) << 31
        | (height as u64 & 0xFFF) << 43
}

#[derive(Default)]
struct WordHasher(u64);

impl std::hash::Hasher for WordHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.write_u64(u64::from(*byte));
        }
    }

    fn write_u64(&mut self, word: u64) {
        self.0 = (self.0 ^ word).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(26);
    }
}

#[derive(Default)]
struct Cache {
    masks: HashMap<Key, Option<Rc<Mask>>>,
    plain: HashMap<u64, Option<Rc<Mask>>, std::hash::BuildHasherDefault<WordHasher>>,
    surface: Option<draw::Offscreen>,
    surface_size: (i32, i32),
}

/// Composed rows not yet painted: consecutive rows of one grid, stacked, so a
/// paint hands Cairo one image per run of rows instead of one per row.
#[derive(Default)]
struct Batch {
    buf: Vec<u32>,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    /// Each composed row: its pixel height and the columns it touched.
    rows: Vec<(i32, i32, i32)>,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
    static BATCH: RefCell<Batch> = RefCell::new(Batch::default());
}

/// Whether painting may use the row buffer at all. Scaled displays keep the
/// per-cell painter, whose glyph placement the masks were not captured for.
pub(crate) fn available() -> bool {
    // Linux only: the identity with the per-cell painter was verified on the
    // Pango/Cairo text path (Wayland and X11); other platforms keep their own
    // glyph compositing (gamma, LCD filtering) and the per-cell painter.
    cfg!(target_os = "linux") && rows_available()
}

/// Whether a pane may repaint only the rows that changed (`grid_damage`), on
/// any platform: with the row buffer on Linux, with the per-cell painter
/// elsewhere, under the toolkit's own region damage and clip. The legacy
/// painter and a scaled toolkit (whose row edges need not fall on whole
/// pixels) repaint the whole pane.
pub(crate) fn rows_available() -> bool {
    use std::sync::OnceLock;
    static LEGACY: OnceLock<bool> = OnceLock::new();
    let legacy = *LEGACY.get_or_init(|| {
        std::env::var("CYPRESS_WORKSPACE_LEGACY_PAINT").as_deref() == Ok("1")
    });
    !legacy && (fltk::app::screen_scale(0) - 1.0).abs() < f32::EPSILON
}

/// Whether painted rows can be moved on the surface (`copy_band`): on Linux
/// through Cairo, on macOS in the Quartz bitmap FLTK draws a window into.
/// Elsewhere output that scrolls repaints the rows that differ.
pub(crate) const MOVES_ROWS: bool = cfg!(any(target_os = "linux", target_os = "macos"));

fn mask(first: char, tail: &str, font: Font, bold: bool, italic: bool, points: i32, width: i32, height: i32) -> Option<Rc<Mask>> {
    let plain = tail
        .is_empty()
        .then(|| plain_key(first, bold, italic, points, width, height));
    if let Some(plain) = plain {
        if let Some(found) = CACHE.with(|cache| cache.borrow().plain.get(&plain).cloned()) {
            return found;
        }
    }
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
        if cache.masks.len() + cache.plain.len() >= MAX_MASKS {
            cache.masks.clear();
            cache.plain.clear();
        }
        match plain {
            Some(plain) => cache.plain.insert(plain, captured.clone()),
            None => cache.masks.insert(key, captured.clone()),
        };
    });
    captured
}

#[inline]
fn mul(a: u32, b: u32) -> u32 {
    let t = a * b + 128;
    (t + (t >> 8)) >> 8
}

/// `0x00RRGGBB` spread to three 16-bit lanes, `0x00RR_00GG_00BB`.
#[inline]
fn spread(pixel: u32) -> u64 {
    let pixel = u64::from(pixel);
    (pixel & 0xFF) | (pixel & 0xFF00) << 8 | (pixel & 0xFF_0000) << 16
}

const LANES: u64 = 0x00FF_00FF_00FF;

/// `mul` of each lane of `spread` pixels by `m`, the very same rounding:
/// a lane's product and its carry stay inside its 16 bits.
#[inline]
fn mul_lanes(lanes: u64, m: u64) -> u64 {
    let t = lanes * m + 0x0080_0080_0080;
    ((t + ((t >> 8) & LANES)) >> 8) & LANES
}

/// The blend of `fg` (spread) over `dst` with coverage `m` in every channel:
/// the per-channel blend of `Row::glyph`, three channels at a time.
#[inline]
fn blend_gray(fg: u64, dst: u32, m: u32) -> u32 {
    let sum = mul_lanes(fg, u64::from(m)) + mul_lanes(spread(dst), u64::from(255 - m));
    let sum = if sum & 0x0100_0100_0100 == 0 {
        sum
    } else {
        // A lane over 255 is held at 255, as `.min(255)` does.
        let clamp = |lane: u64| lane.min(255);
        clamp(sum & 0xFFFF) | clamp(sum >> 16 & 0xFFFF) << 16 | clamp(sum >> 32 & 0xFFFF) << 32
    };
    (sum & 0xFF | sum >> 8 & 0xFF00 | sum >> 16 & 0xFF_0000) as u32
}

#[inline]
fn pack(rgb: (u8, u8, u8)) -> u32 {
    u32::from(rgb.0) << 16 | u32::from(rgb.1) << 8 | u32::from(rgb.2)
}

/// One composed row: `width` x `height` pixels, each `0x00RRGGBB` in native
/// byte order, which is Cairo's `RGB24` layout, so rows reach the toolkit's
/// Cairo context without conversion (see `blit`). A row is composed in place
/// at the end of the pending batch of rows; `finish` leaves it there, and
/// `flush` paints the whole run of rows at once.
pub(crate) struct Row {
    batch: Batch,
    base: usize,
    width: i32,
    height: i32,
    /// Columns of pixels that differ from the flat default fill; only the
    /// span every row of a batch touched is drawn, the rest is left as the
    /// background under the grid already shows it.
    touched_left: i32,
    touched_right: i32,
}

impl Row {
    /// A row at (`x`, `y`), filled with `fill`. A pending batch that this row
    /// does not continue (another grid, or a gap) is painted first.
    pub(crate) fn take(x: i32, y: i32, width: i32, height: i32, fill: (u8, u8, u8)) -> Self {
        let mut batch = BATCH.with(|batch| std::mem::take(&mut *batch.borrow_mut()));
        let full = batch.buf.len() + (width.max(0) * height.max(0)) as usize > BATCH_PIXELS;
        if batch.height > 0 && (full || batch.x != x || batch.width != width || batch.y + batch.height != y) {
            paint_batch(&mut batch);
        }
        if batch.height == 0 {
            batch.buf.clear();
            batch.x = x;
            batch.y = y;
            batch.width = width;
            batch.rows.clear();
        }
        let base = batch.buf.len();
        batch.buf.resize(base + (width.max(0) * height.max(0)) as usize, pack(fill));
        batch.height += height.max(0);
        Self {
            batch,
            base,
            width,
            height,
            touched_left: width,
            touched_right: 0,
        }
    }

    /// Fill `[left, right)` of every pixel row with a flat colour.
    pub(crate) fn fill(&mut self, left: i32, right: i32, rgb: (u8, u8, u8)) {
        let (left, right) = (left.max(0), right.min(self.width));
        if left >= right {
            return;
        }
        self.touched_left = self.touched_left.min(left);
        self.touched_right = self.touched_right.max(right);
        let pixel = pack(rgb);
        for y in 0..self.height {
            let start = self.base + (y * self.width) as usize;
            self.batch.buf[start + left as usize..start + right as usize].fill(pixel);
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
        let solid = pack(fg);
        if let Some(gray) = &mask.gray {
            if from < to {
                let lanes = spread(solid);
                let span = (to - from) as usize;
                for y in mask.top..mask.bottom {
                    let coverage = &gray[(y * glyph_width + from) as usize..][..span];
                    let start = self.base + (y * self.width + left + from) as usize;
                    for (d, &m) in self.batch.buf[start..start + span].iter_mut().zip(coverage) {
                        match m {
                            0 => {}
                            255 => *d = solid,
                            m => *d = blend_gray(lanes, *d, u32::from(m)),
                        }
                    }
                }
            }
            return true;
        }
        let (fr, fgreen, fb) = (u32::from(fg.0), u32::from(fg.1), u32::from(fg.2));
        for y in mask.top..mask.bottom {
            let mask_row = (y * glyph_width) as usize * 3;
            let row = self.base + (y * self.width + left) as usize;
            for x in from..to {
                let m = mask_row + x as usize * 3;
                let (mr, mg, mb) = (
                    u32::from(mask.data[m]),
                    u32::from(mask.data[m + 1]),
                    u32::from(mask.data[m + 2]),
                );
                if mr | mg | mb == 0 {
                    continue;
                }
                let d = &mut self.batch.buf[row + x as usize];
                if mr & mg & mb == 255 {
                    *d = solid;
                    continue;
                }
                let (dr, dg, db) = ((*d >> 16) & 255, (*d >> 8) & 255, *d & 255);
                let r = (mul(fr, mr) + mul(dr, 255 - mr)).min(255);
                let g = (mul(fgreen, mg) + mul(dg, 255 - mg)).min(255);
                let b = (mul(fb, mb) + mul(db, 255 - mb)).min(255);
                *d = r << 16 | g << 8 | b;
            }
        }
        true
    }

    /// The row is composed: it waits in the batch for `flush`.
    pub(crate) fn finish(mut self) {
        self.batch
            .rows
            .push((self.height.max(0), self.touched_left, self.touched_right));
        BATCH.with(|batch| *batch.borrow_mut() = std::mem::take(&mut self.batch));
    }
}

/// Paint the pending batch of rows. Callers drawing over composed rows
/// (underlines, box lines, text the masks could not take) do it after this.
pub(crate) fn flush() {
    BATCH.with(|batch| paint_batch(&mut batch.borrow_mut()));
}

/// One image for the run when the rows touch about the same columns (a
/// full-screen program), one per row otherwise (shell output, where most rows
/// are short and the rest of the row is already background): the copy then
/// stays close to the pixels that changed.
fn paint_batch(batch: &mut Batch) {
    let (x, y, width) = (batch.x, batch.y, batch.width);
    batch.height = 0;
    let rows = std::mem::take(&mut batch.rows);
    let left = rows.iter().map(|row| row.1).min().unwrap_or(0);
    let right = rows.iter().map(|row| row.2).max().unwrap_or(0);
    let height: i32 = rows.iter().map(|row| row.0).sum();
    let own: i64 = rows
        .iter()
        .map(|&(h, l, r)| i64::from(h) * i64::from((r - l).max(0)))
        .sum();
    if own * 5 >= i64::from(height) * i64::from((right - left).max(0)) * 4 {
        paint_span(&mut batch.buf, width, left, right, height, x, y);
    } else {
        let mut top = 0;
        for (h, l, r) in rows.iter().copied() {
            let start = (top * width) as usize;
            paint_span(&mut batch.buf[start..], width, l, r, h, x, y + top);
            top += h;
        }
    }
    // Keep the allocation, not the rows: a later flush with nothing composed
    // must paint nothing.
    batch.rows = rows;
    batch.rows.clear();
}

fn paint_span(buf: &mut [u32], width: i32, left: i32, right: i32, height: i32, x: i32, y: i32) {
    if left >= right || height <= 0 || blit(buf, width, left, right, height, x, y) {
        return;
    }
    let span = (right - left) as usize;
    let mut packed = Vec::with_capacity(span * height as usize * 3);
    for row in 0..height as usize {
        let start = row * width as usize + left as usize;
        for pixel in &buf[start..start + span] {
            packed.extend_from_slice(&[(pixel >> 16) as u8, (pixel >> 8) as u8, *pixel as u8]);
        }
    }
    let _ = draw::draw_image(&packed, x + left, y, right - left, height, ColorDepth::Rgb8);
}

/// Direct access to the toolkit's Cairo context, on Linux only (the Cairo
/// graphics driver of both the Wayland and the X11 backend). Cairo is already
/// linked by FLTK's Pango build.
#[cfg(target_os = "linux")]
mod cairo {
    use std::os::raw::{c_int, c_void};

    #[repr(C)]
    pub(super) struct Matrix {
        pub xx: f64,
        pub yx: f64,
        pub xy: f64,
        pub yy: f64,
        pub x0: f64,
        pub y0: f64,
    }

    #[repr(C)]
    pub(super) struct Rectangle {
        pub x: f64,
        pub y: f64,
        pub width: f64,
        pub height: f64,
    }

    #[repr(C)]
    pub(super) struct RectangleList {
        pub status: c_int,
        pub rectangles: *mut Rectangle,
        pub num_rectangles: c_int,
    }

    pub(super) const FORMAT_RGB24: c_int = 1;
    pub(super) const ANTIALIAS_NONE: c_int = 1;
    pub(super) const STATUS_SUCCESS: c_int = 0;

    extern "C" {
        /// cfltk: the Cairo context of the current FLTK drawing surface (a
        /// window, or an offscreen while it is current), or null.
        pub(super) fn Fl_cairo_gc() -> *mut c_void;
    }

    #[link(name = "cairo")]
    extern "C" {
        pub(super) fn cairo_image_surface_create_for_data(
            data: *mut u8,
            format: c_int,
            width: c_int,
            height: c_int,
            stride: c_int,
        ) -> *mut c_void;
        pub(super) fn cairo_surface_status(surface: *mut c_void) -> c_int;
        pub(super) fn cairo_surface_finish(surface: *mut c_void);
        pub(super) fn cairo_surface_destroy(surface: *mut c_void);
        pub(super) fn cairo_save(cr: *mut c_void);
        pub(super) fn cairo_restore(cr: *mut c_void);
        pub(super) fn cairo_get_matrix(cr: *mut c_void, matrix: *mut Matrix);
        pub(super) fn cairo_set_matrix(cr: *mut c_void, matrix: *const Matrix);
        pub(super) fn cairo_set_source_surface(cr: *mut c_void, surface: *mut c_void, x: f64, y: f64);
        pub(super) fn cairo_set_antialias(cr: *mut c_void, antialias: c_int);
        pub(super) fn cairo_rectangle(cr: *mut c_void, x: f64, y: f64, width: f64, height: f64);
        pub(super) fn cairo_fill(cr: *mut c_void);
        pub(super) fn cairo_clip(cr: *mut c_void);
        pub(super) fn cairo_get_target(cr: *mut c_void) -> *mut c_void;
        pub(super) fn cairo_identity_matrix(cr: *mut c_void);
        pub(super) fn cairo_image_surface_get_data(surface: *mut c_void) -> *mut u8;
        pub(super) fn cairo_image_surface_get_stride(surface: *mut c_void) -> c_int;
        pub(super) fn cairo_image_surface_get_format(surface: *mut c_void) -> c_int;
        pub(super) fn cairo_image_surface_get_width(surface: *mut c_void) -> c_int;
        pub(super) fn cairo_image_surface_get_height(surface: *mut c_void) -> c_int;
        pub(super) fn cairo_surface_get_device_offset(surface: *mut c_void, x: *mut f64, y: *mut f64);
        pub(super) fn cairo_surface_mark_dirty(surface: *mut c_void);
        pub(super) fn cairo_surface_flush(surface: *mut c_void);
        pub(super) fn cairo_copy_clip_rectangle_list(cr: *mut c_void) -> *mut RectangleList;
        pub(super) fn cairo_rectangle_list_destroy(list: *mut RectangleList);
    }

    /// The current context, inside `cairo_save`, with its transform reduced
    /// to whole-pixel toolkit coordinates: FLTK adds half a pixel for lines,
    /// and its own image path takes it off the same way. None when there is
    /// no context or the transform scales (the caller falls back).
    pub(super) unsafe fn begin() -> Option<*mut c_void> {
        let cr = Fl_cairo_gc();
        if cr.is_null() {
            return None;
        }
        let mut matrix = Matrix { xx: 0.0, yx: 0.0, xy: 0.0, yy: 0.0, x0: 0.0, y0: 0.0 };
        cairo_get_matrix(cr, &mut matrix);
        if matrix.xx != 1.0 || matrix.yy != 1.0 || matrix.xy != 0.0 || matrix.yx != 0.0 {
            return None;
        }
        cairo_save(cr);
        matrix.x0 -= 0.5;
        matrix.y0 -= 0.5;
        cairo_set_matrix(cr, &matrix);
        Some(cr)
    }
}

/// macOS: FLTK draws a window into a bitmap context of its own (`aux_bitmap`,
/// kept from one flush to the next and copied to the window's layer at its
/// end) and an offscreen into another, so rows already painted can be moved
/// with `memmove` in its memory, as on Wayland. The toolkit rectangle is
/// mapped to device pixels with the context's own transform (a Retina
/// window's backing scale included); a rectangle that does not land on whole
/// pixels, or a context that is not a 32-bit bitmap, is left to the caller.
#[cfg(target_os = "macos")]
mod quartz {
    use std::os::raw::c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGPoint {
        x: f64,
        y: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGSize {
        width: f64,
        height: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGRect {
        origin: CGPoint,
        size: CGSize,
    }

    extern "C" {
        /// cfltk: FLTK's current Quartz context (`fl_gc`), or null.
        fn Fl_gc() -> *mut c_void;
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGBitmapContextGetData(context: *mut c_void) -> *mut u8;
        fn CGBitmapContextGetBytesPerRow(context: *mut c_void) -> usize;
        fn CGBitmapContextGetWidth(context: *mut c_void) -> usize;
        fn CGBitmapContextGetHeight(context: *mut c_void) -> usize;
        fn CGBitmapContextGetBitsPerPixel(context: *mut c_void) -> usize;
        fn CGContextConvertRectToDeviceSpace(context: *mut c_void, rect: CGRect) -> CGRect;
        fn CGContextFlush(context: *mut c_void);
    }

    /// The device pixels (left, top row in memory, width, height) of the
    /// toolkit rectangle, None unless they are whole. FLTK fills the
    /// rectangle (x, y, w, h) as the path from (x - 0.5, y - 0.5), its
    /// transform carrying the half pixel back.
    unsafe fn device(context: *mut c_void, x: i32, y: i32, w: i32, h: i32, rows: usize) -> Option<(usize, usize, usize, usize)> {
        let rect = CGRect {
            origin: CGPoint { x: f64::from(x) - 0.5, y: f64::from(y) - 0.5 },
            size: CGSize { width: f64::from(w), height: f64::from(h) },
        };
        let d = CGContextConvertRectToDeviceSpace(context, rect);
        let whole = |v: f64| (v - v.round()).abs() < 1e-6 && v.round() >= 0.0;
        if ![d.origin.x, d.origin.y, d.size.width, d.size.height].into_iter().all(whole) {
            return None;
        }
        let (left, top, width, height) = (
            d.origin.x.round() as usize,
            d.origin.y.round() as usize,
            d.size.width.round() as usize,
            d.size.height.round() as usize,
        );
        // A bitmap context's device rows are its rows in memory, the first
        // at the start of its data (measured: the partial-repaint fixture
        // fails with the rows counted from the other end).
        (top + height <= rows).then_some((left, top, width, height))
    }

    pub(super) unsafe fn copy_band(x: i32, from: i32, to: i32, width: i32, height: i32) -> bool {
        let context = Fl_gc();
        if context.is_null() {
            return false;
        }
        CGContextFlush(context);
        let data = CGBitmapContextGetData(context);
        if data.is_null() || CGBitmapContextGetBitsPerPixel(context) != 32 {
            return false;
        }
        let (columns, rows) = (CGBitmapContextGetWidth(context), CGBitmapContextGetHeight(context));
        let stride = CGBitmapContextGetBytesPerRow(context);
        let (Some(source), Some(target)) = (
            device(context, x, from, width, height, rows),
            device(context, x, to, width, height, rows),
        ) else {
            return false;
        };
        if source.0 != target.0 || source.2 != target.2 || source.3 != target.3 || source.0 + source.2 > columns {
            return false;
        }
        let (left, bytes, count) = (source.0 * 4, source.2 * 4, source.3);
        let rows_in_order: Box<dyn Iterator<Item = usize>> = if target.1 < source.1 {
            Box::new(0..count)
        } else {
            Box::new((0..count).rev())
        };
        for row in rows_in_order {
            let from_row = data.add((source.1 + row) * stride + left);
            let to_row = data.add((target.1 + row) * stride + left);
            std::ptr::copy(from_row, to_row, bytes);
        }
        super::MOVED_IN_MEMORY.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        true
    }
}

/// Paint `[left, right)` of the row buffer at (`x + left`, `y`) straight from
/// its memory: no copy, no per-pixel conversion and no image-sized
/// allocation, where `draw_image` builds two image-sized buffers and converts
/// every pixel on each call. The pixels are opaque and land on whole pixels
/// with antialiasing off, so the result is the very bytes `draw_image` gives.
/// False when the context cannot take it (the caller uses `draw_image`).
fn blit(buf: &mut [u32], width: i32, left: i32, right: i32, height: i32, x: i32, y: i32) -> bool {
    #[cfg(target_os = "linux")]
    unsafe {
        let Some(cr) = cairo::begin() else {
            return false;
        };
        let surface = cairo::cairo_image_surface_create_for_data(
            buf.as_mut_ptr().add(left as usize).cast(),
            cairo::FORMAT_RGB24,
            right - left,
            height,
            width * 4,
        );
        let ok = cairo::cairo_surface_status(surface) == cairo::STATUS_SUCCESS;
        if ok {
            cairo::cairo_set_source_surface(cr, surface, f64::from(x + left), f64::from(y));
            cairo::cairo_set_antialias(cr, cairo::ANTIALIAS_NONE);
            cairo::cairo_rectangle(
                cr,
                f64::from(x + left),
                f64::from(y),
                f64::from(right - left),
                f64::from(height),
            );
            cairo::cairo_fill(cr);
            // Cairo on X11 may hold a whole-surface paint back as a pending
            // upload; FLTK copies and reads its pixmaps without Cairo, so the
            // paint is pushed out now. On an image surface this is free.
            cairo::cairo_surface_flush(cairo::cairo_get_target(cr));
            BLITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        // Restoring drops the source pattern; finishing then detaches the
        // surface from the buffer before the buffer is reused.
        cairo::cairo_restore(cr);
        cairo::cairo_surface_finish(surface);
        cairo::cairo_surface_destroy(surface);
        ok
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (buf, width, left, right, height, x, y);
        false
    }
}

/// Copy the band of `width` x `height` pixels at (`x`, `from`) onto the one at
/// (`x`, `to`) of the current surface, the bands overlapping or not: rows that
/// are already painted move instead of being painted again. A surface in
/// memory (the Wayland window's buffer, an offscreen) is moved with `memmove`
/// row by row; any other (X11) by a Cairo copy of the surface onto itself. The
/// pixels are not touched, so the result is the very bytes that were there.
/// False when it cannot be done (the caller paints the rows).
pub(crate) fn copy_band(x: i32, from: i32, to: i32, width: i32, height: i32) -> bool {
    if width <= 0 || height <= 0 || from == to {
        return width > 0 && height > 0;
    }
    #[cfg(target_os = "linux")]
    unsafe {
        let Some(cr) = cairo::begin() else {
            return false;
        };
        let mut matrix = cairo::Matrix { xx: 0.0, yx: 0.0, xy: 0.0, yy: 0.0, x0: 0.0, y0: 0.0 };
        cairo::cairo_get_matrix(cr, &mut matrix);
        let target = cairo::cairo_get_target(cr);
        cairo::cairo_surface_flush(target);
        let data = cairo::cairo_image_surface_get_data(target);
        let (mut offset_x, mut offset_y) = (0.0, 0.0);
        cairo::cairo_surface_get_device_offset(target, &mut offset_x, &mut offset_y);
        let format = cairo::cairo_image_surface_get_format(target);
        let done = if !data.is_null() && (format == 0 || format == cairo::FORMAT_RGB24) {
            let stride = cairo::cairo_image_surface_get_stride(target) as isize;
            let left = x + (matrix.x0 + offset_x).round() as i32;
            let top = |y: i32| y + (matrix.y0 + offset_y).round() as i32;
            let (surface_w, surface_h) = (
                cairo::cairo_image_surface_get_width(target),
                cairo::cairo_image_surface_get_height(target),
            );
            let inside = left >= 0
                && left + width <= surface_w
                && top(from.min(to)) >= 0
                && top(from.max(to)) + height <= surface_h;
            if inside {
                let bytes = width as usize * 4;
                let rows: Box<dyn Iterator<Item = i32>> = if to < from {
                    Box::new(0..height)
                } else {
                    Box::new((0..height).rev())
                };
                for row in rows {
                    let source = data.offset((top(from) + row) as isize * stride + left as isize * 4);
                    let target_row = data.offset((top(to) + row) as isize * stride + left as isize * 4);
                    std::ptr::copy(source, target_row, bytes);
                }
                cairo::cairo_surface_mark_dirty(target);
                MOVED_IN_MEMORY.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            inside
        } else {
            // Device coordinates, whole pixels, the surface as its own source.
            cairo::cairo_identity_matrix(cr);
            cairo::cairo_set_source_surface(cr, target, 0.0, f64::from(to - from));
            cairo::cairo_set_antialias(cr, cairo::ANTIALIAS_NONE);
            cairo::cairo_rectangle(
                cr,
                f64::from(x) + matrix.x0,
                f64::from(to) + matrix.y0,
                f64::from(width),
                f64::from(height),
            );
            cairo::cairo_fill(cr);
            cairo::cairo_surface_flush(target);
            MOVED_BY_CAIRO.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            true
        };
        cairo::cairo_restore(cr);
        done
    }
    #[cfg(target_os = "macos")]
    unsafe {
        quartz::copy_band(x, from, to, width, height)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (x, from, to, width, height);
        false
    }
}

/// The current clip inside `bound`, as whole-pixel rectangles (x, y, w, h) in
/// toolkit coordinates, exactly as Cairo holds it; None when it cannot say (no
/// Cairo context, a scaled transform, or a clip that is not whole rectangles).
/// A repaint uses it to know which rows really reached the surface.
pub(crate) fn clip_rectangles(bound: (i32, i32, i32, i32)) -> Option<Vec<(i32, i32, i32, i32)>> {
    #[cfg(target_os = "linux")]
    unsafe {
        let cr = cairo::begin()?;
        // Intersecting with the bound first also turns "no clip at all" (a
        // whole-window paint, which Cairo cannot list) into that rectangle.
        let (x, y, w, h) = bound;
        cairo::cairo_set_antialias(cr, cairo::ANTIALIAS_NONE);
        cairo::cairo_rectangle(cr, f64::from(x), f64::from(y), f64::from(w), f64::from(h));
        cairo::cairo_clip(cr);
        let list = cairo::cairo_copy_clip_rectangle_list(cr);
        let mut out = None;
        if !list.is_null() && (*list).status == cairo::STATUS_SUCCESS {
            let count = (*list).num_rectangles.max(0) as usize;
            let rects = if count == 0 {
                &[][..]
            } else {
                std::slice::from_raw_parts((*list).rectangles, count)
            };
            let whole = |v: f64| (v.round() - v).abs() < 1e-6;
            if rects
                .iter()
                .all(|r| whole(r.x) && whole(r.y) && whole(r.width) && whole(r.height))
            {
                out = Some(
                    rects
                        .iter()
                        .map(|r| (r.x.round() as i32, r.y.round() as i32, r.width.round() as i32, r.height.round() as i32))
                        .collect(),
                );
            }
        }
        if !list.is_null() {
            cairo::cairo_rectangle_list_destroy(list);
        }
        cairo::cairo_restore(cr);
        out
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = bound;
        None
    }
}

/// Whether the current clip lets all of the rectangle (x, y, w, h) through,
/// asked of the toolkit: `fl_clip_box` answers 0 when it does (no clip at
/// all, or a clip that holds it). On Windows (GDI) that is exact for any
/// region. The Quartz driver compares the rectangle with the bounding box of
/// its intersections with the region's rectangles, so a region of several
/// rectangles with a gap inside the rectangle would count as covering it; a
/// window flush on macOS is clipped to the union of the widgets redrawn whole
/// and the row bands the panes asked for, and `--bench`'s closing repaint
/// check (`repaint_mismatch_px`) holds the result to a full repaint.
#[cfg(not(target_os = "linux"))]
pub(crate) fn clip_covers((x, y, w, h): (i32, i32, i32, i32)) -> bool {
    use std::os::raw::c_int;
    extern "C" {
        /// cfltk: `fl_clip_box`.
        fn Fl_clip_box(x: c_int, y: c_int, w: c_int, h: c_int, X: *mut c_int, Y: *mut c_int, W: *mut c_int, H: *mut c_int) -> c_int;
    }
    if w <= 0 || h <= 0 {
        return true;
    }
    let (mut cx, mut cy, mut cw, mut ch) = (0, 0, 0, 0);
    unsafe { Fl_clip_box(x, y, w, h, &mut cx, &mut cy, &mut cw, &mut ch) == 0 }
}

/// Bands `copy_band` moved with `memmove` and with a Cairo copy, for the fixtures' report.
pub(crate) static MOVED_IN_MEMORY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub(crate) static MOVED_BY_CAIRO: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Rows painted through `blit` so far, for the fixtures' report.
pub(crate) static BLITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Run `paint` with the clip narrowed to the union of `rects`, as FLTK's
/// region clip narrows a window flush; for the partial-repaint fixture.
pub(crate) fn with_clip(rects: &[(i32, i32, i32, i32)], paint: impl FnOnce()) -> bool {
    #[cfg(target_os = "linux")]
    unsafe {
        let Some(cr) = cairo::begin() else {
            return false;
        };
        for &(x, y, w, h) in rects {
            cairo::cairo_rectangle(cr, f64::from(x), f64::from(y), f64::from(w), f64::from(h));
        }
        cairo::cairo_set_antialias(cr, cairo::ANTIALIAS_NONE);
        cairo::cairo_clip(cr);
        // Back to FLTK's own half-pixel transform for the paint itself.
        let mut matrix = cairo::Matrix { xx: 0.0, yx: 0.0, xy: 0.0, yy: 0.0, x0: 0.0, y0: 0.0 };
        cairo::cairo_get_matrix(cr, &mut matrix);
        matrix.x0 += 0.5;
        matrix.y0 += 0.5;
        cairo::cairo_set_matrix(cr, &matrix);
        cairo::cairo_set_antialias(cr, 0);
        paint();
        cairo::cairo_restore(cr);
        true
    }
    // The toolkit clips to one rectangle at a time: their bounding box. The
    // partial-repaint fixture also checks that nothing outside the rectangles
    // changed, which is what a union clip would have enforced.
    #[cfg(not(target_os = "linux"))]
    {
        let Some(&first) = rects.first() else {
            return false;
        };
        let (mut left, mut top, mut right, mut bottom) = (first.0, first.1, first.0 + first.2, first.1 + first.3);
        for &(x, y, w, h) in rects {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + w);
            bottom = bottom.max(y + h);
        }
        draw::push_clip(left, top, right - left, bottom - top);
        paint();
        draw::pop_clip();
        true
    }
}

#[cfg(test)]
pub(crate) fn blend_for_test(fg: u32, dst: u32, m: u32) -> u32 {
    (mul(fg, m) + mul(dst, 255 - m)).min(255)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_channel_blend_is_the_per_channel_blend() {
        // Every foreground, destination and coverage value, each lane with
        // its own pair so a carry between lanes would show.
        for m in 0..=255u32 {
            for f in 0..=255u32 {
                for d in 0..=255u32 {
                    let fg = f << 16 | (255 - f) << 8 | (f ^ 0x5A);
                    let dst = d << 16 | (d ^ 0xA5) << 8 | (255 - d);
                    let want = blend_for_test(f, d, m) << 16
                        | blend_for_test(255 - f, d ^ 0xA5, m) << 8
                        | blend_for_test(f ^ 0x5A, 255 - d, m);
                    assert_eq!(blend_gray(spread(fg), dst, m), want, "f {f} d {d} m {m}");
                }
            }
        }
    }
}
