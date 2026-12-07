# pixman — platform

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). Pixman is a C library that arrives as a
> dependency of Cairo, wlroots, X servers and Xwayland rather than as something
> a plant locks directly, so the page is pinned by **retrieval date**: it was
> confirmed on **2026-12-07** against `pixman.h` and `pixman-version.h` of the
> library installed on a development host, a string scan of that library, the
> Cairo `.pc` dependency list, and web search results about the aarch64
> assembly (cited below). Orientation only; check the version the target links.

## What it is
Pixman is the low-level pixel-manipulation library under Cairo's image backend,
X servers and the wlroots software renderer: image compositing with Porter-Duff
operators, transforms, filters, clipping regions, gradients and fills, with
hand-optimized implementations per CPU (SSE2/SSSE3 strings appear in an x86
build; ARM NEON on arm). Home: pixman.org and
gitlab.freedesktop.org/pixman/pixman. Cairo's own `.pc` requires
`pixman-1 >= 0.40.0`.

## Install, setup and configuration
- Package `libpixman-1`; header `pixman-1/pixman.h`. A consumer configures nothing
  at build time.
- The library selects an implementation at first use from the CPU's features.
  The string `PIXMAN_DISABLE` is present in the shared library; its meaning as an
  environment variable that disables named implementations (so the generic C path
  can be compared with the SIMD path) was **not verified here**, and the accepted
  names are unknown: read upstream documentation or source before relying on it.

## Core API / usage shape
- Images: `pixman_image_create_bits(format, width, height, bits, rowstride_bytes)`
  wraps caller memory; formats are codes such as `PIXMAN_a8r8g8b8`,
  `PIXMAN_x8r8g8b8`, `PIXMAN_r5g6b5`, `PIXMAN_a8`. Solid and gradient sources
  have their own constructors.
- `pixman_image_composite32(op, src, mask, dest, src_x, src_y, mask_x, mask_y,
  dest_x, dest_y, width, height)`; `PIXMAN_OP_SRC` (0x01) and `PIXMAN_OP_OVER`
  (0x03) are the two a UI needs most.
- Clip with `pixman_image_set_clip_region` and `pixman_image_set_clip_region32`;
  transform and filter with `pixman_image_set_transform` and
  `pixman_image_set_filter` (`PIXMAN_FILTER_NEAREST`, `_BILINEAR`, `_FAST`,
  `_GOOD`, `_BEST`, `_CONVOLUTION`).
- `pixman_blt` (rectangle copy between bit images) and `pixman_fill` (solid
  rectangle) are direct routines; `pixman_region32_*` is the region algebra that
  damage tracking uses.

## Idioms & best practices
- Choose image formats equal to the destination's so no per-pixel conversion is
  needed (general compositing practice; not a stated guarantee in the header).
- Use `OP_SRC` for opaque copies and `OP_OVER` only where blending is needed.
- Keep transforms to the identity for UI surfaces; scaled paths use filters and
  are costlier than copies (inference from the API; not measured here).
- Clip to the damage region so a composite touches only dirty pixels.

## General pitfalls
- Fast paths exist for specific combinations of operator, source, mask and
  destination formats; others take a general path. Which combinations have NEON
  fast paths on aarch64 was **not established** from a source listing here.
- Wrapped memory is not owned: it must outlive the image.

## Testing
Compare implementations by running one representative composite (for example OVER
of an `a8r8g8b8` source onto an `x8r8g8b8` destination at the real window size)
with the default path and once with SIMD disabled, if `PIXMAN_DISABLE` proves to
work (see above); or profile and look for `pixman_composite_*` symbols.

## Security defaults
Not applicable: a pixel library with no I/O; it trusts the caller's bounds.

## Operational behaviour
No daemon and no worker threads of its own as far as the public header shows;
callers parallelize by splitting regions.

## Interop
Used by Cairo's image surfaces (`platform/cairo-pango-text`), by the wlroots pixman
renderer (`platform/wlroots-labwc`), and by X servers.

## Major lines
Not applicable. The aarch64 NEON assembly (`pixman-arma64-neon-asm.S`) came from
a 2016 patch on the pixman mailing list that duplicated the aarch32 NEON sources
and adapted them to aarch64 syntax; the motivation stated was that there was no
SIMD acceleration for pixman on aarch64 before. A TeX Live commit message for
pixman 0.42.0 lists the file among added paths (web search results, not a
primary read of the sources).

## For the Pi 4 performance task
- The Pi 4's Cortex-A72 implements Armv8-A (Raspberry Pi processor
  documentation), so it can run the aarch64 NEON path in a pixman version that has
  it (0.42.0 or newer per the item above); the target's version is reported by
  `pixman_version_string()` or its package manager.
- Routines named in the aarch64 file's header comments:
  `pixman_composite_over_8888_0565_asm_neon` and
  `pixman_composite_over_n_8_0565_asm_neon`. Whether the common
  `a8r8g8b8 OVER x8r8g8b8` pair has a NEON fast path in aarch64 was **not
  established**. To settle it: profile a run on the device and look for
  `pixman_composite_*_asm_neon` in the profile, or benchmark that pair at window
  size.
- Bandwidth bounds large composites: a full-HD OVER reads source and destination and
  writes the destination, about 3 x 8.3 MB (derived: 1920 x 1080 x 4 = 8,294,400
  bytes per image), against the 2.3-2.6 GB/s memcpy rate cited in
  `platform/raspberry-pi-4`; NEON arithmetic does not remove the bus limit.
- For opaque rectangles prefer `pixman_blt` or a plain copy over OVER, and clip to
  damage.

## Upstream docs
- https://www.pixman.org/ and https://gitlab.freedesktop.org/pixman/pixman
- Mailing-list thread "Add support for aarch64 neon optimization" (April 2016):
  https://lists.freedesktop.org/archives/pixman/2016-April/004519.html
