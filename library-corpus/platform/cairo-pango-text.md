# cairo-pango-text — platform

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). The text and 2D drawing stack of Cairo, Pango,
> HarfBuzz, FreeType and fontconfig has no single lockfile pin in a native
> toolkit build, so the page is pinned by **retrieval date**: confirmed on
> **2026-12-07** against the installed `cairo.h`, `pangocairo.h`,
> `pango-layout.h`, `pango-context.h`, FreeType's `freetype.h` and `ftlcdfil.h`,
> the packages' `.pc` dependency lists, and the Cairo manual page on font
> options. Orientation only. No timing figure is stated because none was
> measured.

## What it is
Cairo is a 2D vector graphics library; its image backend rasterizes into memory
with Pixman. Pango lays text out (itemization, shaping, line breaking, bidi) and
`pangocairo` draws a layout through Cairo. FreeType rasterizes glyph outlines,
HarfBuzz shapes, fontconfig picks fonts. Cairo's `.pc` requires `freetype2`,
`fontconfig` and `pixman-1`; Pango's requires `harfbuzz`, `cairo`, `freetype2`
and `fontconfig`.

## Install, setup and configuration
- Antialias (`cairo_antialias_t`): DEFAULT, NONE (bilevel mask), GRAY (single-color
  shades), SUBPIXEL (uses the LCD subpixel order), and since Cairo 1.12 the hints
  FAST, GOOD, BEST. For glyph rendering the header says FAST and GOOD are mapped
  to GRAY and BEST is equivalent to SUBPIXEL, and DEFAULT is left to the backend
  (typically similar to GOOD).
- Hint style: `NONE`, `SLIGHT`, `MEDIUM`, `FULL`; hinting fits outlines to the
  pixel grid and each step distorts shapes more for more contrast. Hint metrics
  `ON` quantizes metrics to integer device units for consistent spacing at the
  cost of different layout at different zoom; `OFF` leaves them fractional
  (Cairo manual, font options).
- `pango_cairo_context_set_font_options(context, options)` applies these to a
  Pango context; `pango_context_set_round_glyph_positions(context, bool)` (Pango
  1.44 and later) controls rounding of glyph positions to whole pixels. The Cairo
  manual does not state what the defaults are: they come from the backend and
  the platform's font configuration.
- FreeType LCD rendering is ClearType-style when built with
  `FT_CONFIG_OPTION_SUBPIXEL_RENDERING` (needs an equalizing 5-tap filter),
  otherwise "Harmony"; `FT_Library_SetLcdFilter` does nothing unless the first is
  built; since FreeType 2.10.3 LCD filtering is enabled with
  `FT_LCD_FILTER_DEFAULT` (`ftlcdfil.h`). `FT_LOAD_TARGET_LIGHT` snaps glyphs
  vertically only and rounds advance widths to integers (`freetype.h`).

## Core API / usage shape
- Cairo: `cairo_image_surface_create_for_data(data, format, w, h, stride)` wraps
  caller memory (stride from `cairo_format_stride_for_width`); 32-bit formats
  `CAIRO_FORMAT_ARGB32` and `RGB24`. After touching the memory by other means,
  `cairo_surface_flush` and `cairo_surface_mark_dirty`.
- Pango: a `PangoContext` from a font map (`pango_cairo_font_map_get_default()`),
  a `PangoLayout` from it, `pango_layout_set_text`, `pango_cairo_show_layout`.
  `pango_cairo_update_layout` re-syncs a layout created with
  `pango_cairo_create_layout` to a changed Cairo transform or target; the docs do
  not state a reuse recommendation. `pango_layout_get_serial` returns a counter
  of changes and `pango_layout_context_changed` signals a context change.

## Idioms & best practices
- Create contexts and layouts once and change their text, instead of creating
  them per draw. Whether a layout caches its shaped result for unchanged text was
  not verified here.
- Choose GRAY antialiasing and `SLIGHT` or no hinting where LCD rendering is not
  needed; it avoids the LCD filter and per-channel coverage (derived from the
  modes' definitions; not timed).
- Cache the rendering of a string that does not change (an image or a retained
  layout) instead of reshaping it every frame.

## General pitfalls
- Pango reads font options from its own `PangoContext`; setting them only on the
  Cairo context does not change Pango text.
- ClearType-style LCD output on a display of unknown subpixel layout gives colored
  fringes; GRAY is safe for any display.
- A toolkit that calls `pango_layout_set_text` and `pango_cairo_show_layout` for
  each string pays itemization, shaping and rasterization on every call
  (FLTK's Cairo driver does this, `platform/fltk-wayland-driver`).

## Testing
Render to an image surface and compare pixels with a tolerance. Font, hinting and
antialias settings change pixels between machines, so pin fonts and options in a
test.

## Security defaults
Fonts are parsed by FreeType and HarfBuzz from files on disk; load fonts from
trusted sources. Nothing else applies.

## Operational behaviour
First use of a font opens the face and consults fontconfig, a one-time startup
cost; Cairo and FreeType keep scaled fonts and glyph data internally for reuse
(general design; policy and sizes not verified here).

## Interop
Pixman does the compositing (`platform/pixman`); toolkits embed the stack
(`platform/fltk-wayland-driver`); output goes to Wayland or X11
(`platform/wayland-shm-client`, `platform/x11-shm-xrender`).

## Major lines
Cairo 1.12 added the FAST/GOOD/BEST antialias hints; Pango 1.44 added
`pango_context_set_round_glyph_positions` (`PANGO_AVAILABLE_IN_1_44` in the
header); FreeType 2.10.3 made LCD filtering default when enabled with
`FT_LCD_FILTER_DEFAULT`.

## For the Pi 4 performance task
- GRAY antialiasing with SLIGHT or no hinting is the least-work setting the API
  offers; set it with `pango_cairo_context_set_font_options` on the
  `PangoContext`. FLTK's Cairo driver sets no font options (a source search finds
  none), so platform defaults apply; measure on the device before and after.
- Rounded glyph positions give integer-aligned glyph origins; whether Cairo
  reuses cached glyph bitmaps for fractional positions was not established.
- Per-string cost is itemization plus shaping plus rasterization plus composite;
  cache labels and avoid redrawing widgets whose text is unchanged.
- The glyph composite is a mask composite in Pixman; whether the aarch64 NEON
  fast paths cover it was not established (`platform/pixman`).
- Not established: per-glyph and per-layout costs on the Cortex-A72 (no
  measurement was made), and the Cairo and Pango glyph-cache policies.

## Upstream docs
- Cairo: https://www.cairographics.org/manual/ (font options page read for this)
- Pango: https://docs.gtk.org/Pango/ and https://docs.gtk.org/PangoCairo/
- FreeType: https://freetype.org/freetype2/docs/
- HarfBuzz: https://harfbuzz.github.io/
