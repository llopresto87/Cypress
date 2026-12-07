# fltk-wayland-driver — platform

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). This is a **toolkit-backend surface**: how
> FLTK's native Wayland and X11 drivers move pixels and events, read from the
> driver sources that the `fltk-sys` crate bundles. It has no lockfile pin of
> its own, so the page is pinned by **retrieval date**: the sources were read
> on **2026-12-07**. The bundled sources report themselves as FLTK 1.4.5
> (`FL/Enumerations.H`), although the crate that carries them is versioned 1.5.x;
> the bundled tree is what a Rust build compiles. File and function names below
> are the durable anchors; line numbers are not stated because they move.
> Re-confirm against the tree actually being built. Rust bindings, widgets and
> the build features belong to the toolkit's own pages, not here.

## What it is
FLTK ships a Wayland backend (`src/drivers/Wayland/`) that draws with Cairo on
the CPU and, for window decorations, bundles a copy of `libdecor`. The same tree
holds an X11 backend (`src/drivers/X11/`, `src/drivers/Xlib/`,
`src/drivers/Cairo/Fl_X11_Cairo_Graphics_Driver.cxx`). Text on both uses
Pango and Cairo when FLTK is built with Pango (the default in the `fltk-sys`
build script, switched off by its `no-pango` feature; its `use-wayland` feature
turns the Wayland backend on and links `wayland-client` and `wayland-cursor`).

## Install, setup and configuration
- Build switches seen in the `fltk-sys` build scripts: `FLTK_BACKEND_WAYLAND`,
  `FLTK_USE_PANGO`, `FLTK_GRAPHICS_CAIRO`, and an environment variable
  `CFLTK_WAYLAND_ONLY` read at build time. At run time (`attempt_wayland` in
  `fl_wayland_platform_init.cxx`, and `README.Wayland.txt`): with `FLTK_BACKEND`
  unset, Wayland is used when `XDG_RUNTIME_DIR` is set and `wl_display_connect`
  succeeds, else X11; `FLTK_BACKEND=wayland` exits with an error if there is no
  connection; `FLTK_BACKEND=x11` forces X11 (so XWayland) even under Wayland;
  any other value exits with an error.
- `LIBDECOR_FORCE_CSD=1` makes FLTK use client-side decorations;
  `README.Wayland.txt` says FLTK supports both client-side and server-side
  decoration, as the compositor decides. The bundled libdecor copy is used when
  the system one is missing or too old.
- Scale: `Fl::screen_scale(screen)` is FLTK's own user scale factor (a float),
  and the Wayland driver multiplies it by an integer output scale `wld_scale`
  taken from `wl_output.scale`.

## Core API / usage shape
**Wayland pixel path (file `Fl_Wayland_Graphics_Driver.cxx`).**
- FLTK draws into a Cairo image surface (`cairo_image_surface_create_for_data`,
  a `draw_buffer` with `cairo_format_stride_for_width`) held in ordinary memory,
  and then copies it into a separate `wl_shm` buffer. Two buffers of the window
  size therefore exist per top-level window. The wl_shm format is
  `WL_SHM_FORMAT_ARGB8888` (`wld_format`).
- Pools: `create_shm_buffer` makes a pool of a default 10,000,000 bytes (larger,
  at twice the buffer size, if one buffer is bigger) from an anonymous file
  (`libdecor_os_create_anonymous_file`) mapped `MAP_SHARED`, and cuts buffers from
  it at increasing offsets. A new pool is created when the next buffer does not
  fit, and a pool is destroyed only when it holds no buffers.
- Commit (`buffer_commit`): `cairo_surface_flush`, then either `copy_region` for
  a damage region (a `memcpy` per row per rectangle, followed by
  `wl_surface_damage_buffer` for that rectangle) or, when no region is given, a
  `memcpy` of the whole buffer plus `wl_surface_damage_buffer(0, 0, 1000000,
  1000000)`. Then `wl_surface_attach`, `wl_surface_set_buffer_scale`,
  `wl_surface_frame` (unless the window is flagged `covered`) and
  `wl_surface_commit`.
- Throttling: `Fl_Wayland_Window_Driver::flush` commits only `if (!window->frame_cb)`.
  If a frame callback is outstanding the draw happens into the Cairo surface but
  nothing is committed; `surface_frame_done` runs later and calls
  `buffer_commit(window)` with no region when `draw_buffer_needs_commit` is set.
  So a redraw that was skipped for throttling is flushed as a **whole-buffer
  copy and whole-buffer damage**, not as the sum of the skipped rectangles.
- Release: `buffer_release_listener` only clears `in_use`. As read, the commit
  path copies into the shm buffer without waiting for it to be released, so the
  compositor may be reading a buffer while FLTK writes it; whether that is
  visible depends on the compositor (inference from the code, not a measured
  effect). Resizing while the window is being interactively resized is skipped
  when a frame callback is pending (`Fl_Wayland_Window_Driver` resize path, "issue
  #878" comment).

**Wayland window path (`Fl_Wayland_Window_Driver.cxx`).**
- Top-level windows are decorated through `libdecor`:
  `libdecor_decorate`, `handle_configure` (`libdecor_frame_interface`),
  `libdecor_state_new` and `libdecor_frame_commit`, with min/max content size
  and capabilities set from the widget's size range. FLTK replaces libdecor's
  `xdg_toplevel` configure callback with its own (`fltk_xdg_toplevel_configure`)
  to catch the size before libdecor commits. A fallback path using bare
  `xdg_surface` and `xdg_toplevel` exists for undecorated windows.
- The libdecor plugin directory in the bundled tree has `cairo`, `gtk`,
  `dummy` and `common` plugins. With a compositor that offers server-side
  decorations, which plugin gets used is decided by libdecor at run time (not
  established here for a given compositor).
- The display file descriptor and libdecor's are registered with FLTK's poll
  loop (`Fl::add_fd(libdecor_get_fd(...))`); `Fl_Wayland_Screen_Driver::poll_or_select_with_delay`
  calls `wl_display_dispatch_pending` first and then polls.

**Wayland input (`Fl_Wayland_Screen_Driver.cxx`).**
- The pointer listener has `enter`, `leave`, `motion`, `button`, `axis` only; no
  `frame` handler. `pointer_motion` converts with `wl_fixed_to_int`, so the
  sub-pixel part of the 24.8 position is dropped, divides by the user scale, and
  calls `Fl::handle(FL_MOVE, win)` for every motion event: no per-frame
  coalescing at the driver.
- Key repeat is a client-side timer (`key_repeat_timer_cb`, `KEY_REPEAT_DELAY`
  0.5 s, `KEY_REPEAT_INTERVAL` 0.05 s) and does not read `wl_keyboard.repeat_info`.
- Cursor: a `wl_cursor_theme` is loaded (`wl_cursor_theme_load`, "left_ptr" etc.)
  and cursor images are attached from shm. There is no use of
  `wp_cursor_shape_v1`, `wp_fractional_scale_v1`, `wp_viewporter` or
  `wp_presentation` in `src/drivers/Wayland/`; scaling is integer
  `wl_surface.set_buffer_scale` only (a search for those names in the directory
  finds nothing). `wl_compositor` is bound at version 4, which is what
  `damage_buffer` needs.

**Text (`src/drivers/Cairo/Fl_Cairo_Graphics_Driver.cxx`).**
- One `PangoContext` and one `PangoLayout` per driver, created on the first
  `font()` call from `pango_cairo_font_map_get_default()`. Each
  `draw(const char*, n, x, y)` does `cairo_save`, `cairo_translate`,
  `pango_layout_set_text` and `pango_cairo_show_layout`: the whole string is
  re-itemized, shaped and rasterized on every call; FLTK keeps no layout or glyph
  cache of its own. `width()` of a single character is cached per code point
  (`desc->width[r][...]`), but `width` of a string runs `pango_layout_set_text`
  plus `pango_layout_get_extents`. Cairo font options are not set by the driver
  (a search for `font_options` finds none), so antialiasing, hinting and subpixel
  order come from the Pango/fontconfig defaults.

**X11 path.** The Cairo-on-X11 driver copies a pixmap into the window with
`XCopyArea` (`Fl_X11_Cairo_Graphics_Driver.cxx`), and the window driver creates a
`cairo_xlib_surface`. The Xlib driver's image drawing uses `XPutImage`, `XCopyArea`
from pixmaps and, for scaled or alpha images, `XRenderComposite`. No file in
`src/drivers` references `XShm` or MIT-SHM.

## Idioms & best practices
- Keep damage small: FLTK's partial commit copies and reports only the damaged
  rectangles, but only when not throttled by an outstanding frame callback.
- Avoid forcing full-window redraws (`redraw()` on the window rather than a
  widget) at input rate; each one is a full-window Cairo repaint.
- Reuse `Fl_Offscreen` or cached images for static content, since each draw
  call of text re-shapes the string.

## General pitfalls
- A full-window commit after throttling (see above) can turn a small repaint
  workload into full-buffer copies at the compositor's frame rate.
- Two full-size buffers per window (Cairo surface plus shm buffer) double the
  memory traffic for a full-screen window.
- Per-event handling of pointer motion with no coalescing multiplies redraw
  requests on a fast pointer.
- Text-heavy UIs repeat the shaping cost for identical strings every frame.

## Testing
- Run the app under a headless compositor and use `WAYLAND_DEBUG=1` to count
  `wl_surface.commit`, `damage_buffer` rectangles and `frame` callbacks per
  second (`platform/wayland-shm-client`, `platform/wlroots-labwc`).

## Security defaults
Nothing specific beyond the Wayland model; the clipboard and drag-and-drop code
(`fl_wayland_clipboard_dnd.cxx`) uses `wl_data_device` pipes.

## Operational behaviour
Startup binds the registry globals (`wl_compositor`, `wl_subcompositor`,
`wl_shm`, `wl_seat`, `wl_output`, `xdg_wm_base`, `zwp_text_input_manager_v3` and
others), waits for every output's `done`, and loads the cursor theme.
`xdg_wm_base_ping` is answered with a pong in the event loop, so a long draw
delays the pong.

## Interop
See `platform/cairo-pango-text`, `platform/pixman`,
`platform/wayland-shm-client`, `platform/x11-shm-xrender`.

## Major lines
Not applicable to this page (it describes one driver family). The bundled
sources report 1.4.5 even in a crate numbered 1.5.x, so a plant checks which
FLTK its build actually compiled.

## For the Pi 4 performance task
- Per-commit cost model on 1920x1080 ARGB: whole-buffer copy of 8,294,400 bytes
  is about 3.2-3.6 ms at the memcpy rates cited in `platform/raspberry-pi-4`,
  paid in the throttled path every time, plus the compositor's repaint of the
  full-surface damage. A dirty-region commit copies only its rectangles. To
  test: log `buffer_commit` calls with and without a region.
- The Cairo surface plus shm buffer arrangement means CPU rendering and the
  compositor never touch the same memory except at the commit memcpy.
- Pointer motion is delivered to widgets uncoalesced, as integer coordinates;
  a hover-driven widget can redraw many times per frame.
- Text draws are not cached at the FLTK layer; the Pango layout cost is paid
  per draw call (see `platform/cairo-pango-text` for the cost model).
- X11 (XWayland) fallback uses no MIT-SHM at all in FLTK's own drivers: pixmap
  copies and `XPutImage` go through the X protocol socket (see
  `platform/x11-shm-xrender`).
- Not established here: which libdecor plugin runs under labwc and whether
  labwc offers server-side decorations to it; whether FLTK
  applies the user scale as Cairo transform only (it does call `set_cairo` with
  `f * wld_s`), and the cost of that at 1.0.

## Upstream docs
- FLTK: https://www.fltk.org/ ; the Wayland notes are `README.Wayland.txt` in the
  bundled FLTK tree (read for this page).
- libdecor: https://gitlab.freedesktop.org/libdecor/libdecor
- The source files named above under the `fltk-sys` crate's bundled `cfltk/fltk/src/drivers/`.
