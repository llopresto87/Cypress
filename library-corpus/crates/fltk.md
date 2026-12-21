# fltk — crates

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). Orientation for a library, not a record of one
> project's versions: for exact pins, CVEs, and per-release behavior, run
> `ingest-library` against the project's own lockfile.

## What it is
`fltk` (fltk-rs) is the Rust binding for FLTK, a small C++ GUI toolkit that
draws its own widgets. The binding is layered: `fltk` (safe API) over
`fltk-sys` (FFI and the build script), over `cfltk` (a C shim), over a bundled
copy of FLTK. In the 1.5 line of the crate the bundled FLTK is the 1.4 branch
(the bundled tree's version file reads 1.4.x); the crate's README says
"Rust bindings for the FLTK 1.4 Graphical User Interface library". "FLTK 1.5"
as a library version does not exist in what was read; cite the crate line and
the FLTK 1.4 branch separately.

- `fltk`: the safe Rust API (widgets, `draw`, `app`, `image`, `surface`).
- `fltk-sys`: raw bindings plus the build that compiles the bundled FLTK with
  CMake; it carries the cargo features below.

The source facts below were read in the `fltk-sys` 1.5 source tree; line
numbers are those of that tree and drift between releases. Paths are relative
to `fltk-sys/cfltk/fltk/src/` unless they start with `fltk/src/` (the safe
crate) or `fltk-sys/`.

## Install, setup and configuration
- Cargo features of `fltk-sys` (re-exported by `fltk`) include `use-wayland`,
  `no-pango`, `single-threaded`, `no-images`, `system-fltk`, `fltk-bundled`,
  `fltk-shared`, `cairoext` (`fltk-sys/Cargo.toml`).
- **`use-wayland`** defines `FLTK_BACKEND_WAYLAND=ON` and turns the GTK libdecor
  plugin off (`fltk-sys/build/source.rs:114-117`); it links `wayland-client` and
  `wayland-cursor` (`build/link.rs:158-160`). The result builds both the
  Wayland and the X11 backends into one binary; setting the build-time
  environment variable `CFLTK_WAYLAND_ONLY=1` turns X11 off (`source.rs:118-122`).
  Without the feature the Wayland backend is off (`source.rs:124`).
- **Backend choice at run time** (`drivers/Wayland/fl_wayland_platform_init.cxx:38-86`):
  `FLTK_BACKEND=x11` forces X11; `FLTK_BACKEND=wayland` requires a Wayland
  connection and exits with an error if none; unset, FLTK uses Wayland when
  `XDG_RUNTIME_DIR` is set and `wl_display_connect` succeeds, otherwise it falls
  back to X11. `fltk::app::disable_wayland()` (`fltk/src/app/init.rs:77`) is the
  programmatic switch and must run before the toolkit initialises.
- **Graphics driver**: with Pango on (the default; `no-pango` turns the Cairo
  graphics off, `build/source.rs:108-113`), every Unix backend draws with the
  Cairo driver: Wayland uses `Fl_Wayland_Graphics_Driver`, and the X11 fallback
  uses `Fl_X11_Cairo_Graphics_Driver` (`fl_wayland_platform_init.cxx:96-98`).
  Text goes through Pango, images through Cairo patterns. Both backends
  therefore share the image and text costs below.
- `FLTK_SCALING_FACTOR` is read by the Wayland screen driver
  (`drivers/Wayland/Fl_Wayland_Screen_Driver.cxx:1965`); screen scale also has
  `fltk::app::set_screen_scale` / `screen_scale` (`fltk/src/app/screen.rs:334,342`).
  A scale other than 1 multiplies the buffer size and every pixel cost.
- Threads: `app::lock()` enables FLTK's thread lock; `app::awake()` wakes the
  main loop from another thread (`fltk/src/app/rt.rs:33,50`).

## Core API / usage shape
- **Widgets draw themselves.** A widget's `draw` runs inside the window's
  `flush`; in fltk-rs a closure set with `widget.draw(|w| ...)` replaces the
  drawing of a plain widget (`fltk/src/macros/widget.rs:923`). Drawing
  functions live in `fltk::draw` (`set_draw_color`, `draw_rect_fill`,
  `draw_text2`, `draw_image`, `push_clip`, `not_clipped`, `Offscreen`).
- **Redraw and damage** (`Fl.cxx:1668`, `Fl.cxx:1746-1785`): `Widget::redraw()`
  is `damage(FL_DAMAGE_ALL)` for the whole widget. `set_damage_area(mask, x, y,
  w, h)` in fltk-rs maps to `Fl_Widget::damage(mask, x, y, w, h)` (cfltk
  `cfl_macros.h:92`): it marks every parent up to the window with
  `FL_DAMAGE_CHILD`, clips the rectangle to the window, and either unions it
  into the window's damage region (`add_rectangle_to_region`, a
  `cairo_region_union_rectangle`, `drivers/Cairo/Fl_Cairo_Graphics_Driver.cxx:1445-1448`)
  or, if the rectangle covers the whole window, drops the region and damages
  everything. Rectangle coordinates are window-relative.
- **Redraw coalescing is automatic.** Damage only sets bits and grows a region;
  nothing paints until the event loop runs `Fl::flush()`
  (`Fl.cxx:812-835`), once per loop turn, which calls the window driver's
  `flush` for each damaged window. Calling `redraw()` a hundred times between
  two loop turns costs one paint of the union.
- **`Fl_Window::flush`** (`Fl_Window.cxx:484-491`) makes the window current,
  installs the damage region as the clip (`fl_clip_region(flx_->region)`), and
  calls `draw()`. `Fl_Group::draw_children` (`Fl_Group.cxx:920-941`) redraws only
  children with damage bits when the group itself was not fully damaged, and
  `update_child` skips children that `fl_not_clipped` rejects
  (`Fl_Group.cxx:959-965`). A child entirely outside the damage rectangle is
  therefore not drawn; a custom `draw` that does heavy work still runs whenever
  its rectangle touches the clip, so test the sub-rectangles you draw against
  `fltk::draw::not_clipped(x, y, w, h)`. The finer `Fl_clip_box` exists in
  `fltk-sys` (`fltk-sys/src/draw.rs:39`) but is not wrapped by the safe
  `fltk` crate in the version read; it is callable from `unsafe` code through a
  direct `fltk-sys` dependency pinned to the same version.
- **Event loop**: `Fl::wait` flushes pending drawing, runs expired timeouts, then
  polls with the shortest wait (`drivers/Unix/Fl_Unix_System_Driver.cxx:792-812`).
  `app::add_timeout3(seconds, cb)` / `repeat_timeout3(seconds, handle)`
  (`fltk/src/app/rt.rs:592,625`) schedule UI-thread callbacks; `repeat_timeout`
  measures from the previous expiry, so a fixed-rate tick does not drift.
  `awake()` is a cross-thread wake (a pipe write on Unix); it is cheap but not
  free, and each call forces a loop turn and a flush.
- **`Fl_Double_Window`** does nothing extra on Wayland: only the X11 and WinAPI
  window drivers override `flush_double` (`Fl_Window_Driver.cxx:96`, overrides in
  `drivers/X11/` and `drivers/WinAPI/`), so a Wayland `Double_Window` is the
  plain window flush. Wayland windows are always double buffered by the driver
  (next section). Use either class; do not add a second off-screen layer to
  "get double buffering".

## The Wayland and Cairo draw path (cost model)
Read from `drivers/Wayland/Fl_Wayland_Graphics_Driver.cxx` and
`Fl_Wayland_Window_Driver.cxx`:
- **Two buffers per window.** Drawing goes to a private heap ARGB32 image
  (`buffer->buffer = new uchar[...]`, `Fl_Wayland_Graphics_Driver.cxx:202`) wrapped
  by a Cairo image surface; only at commit are pixels copied into a
  shared-memory `wl_buffer`. The heap buffer persists between frames (created
  once in `make_current`, `Fl_Wayland_Window_Driver.cxx:366-370`), which is why
  partial redraw works: undamaged pixels are still in it.
- **Commit with damage** (`flush`, `Fl_Wayland_Window_Driver.cxx:396-422`):
  after `Fl_Window::flush`, if no frame callback is pending it calls
  `buffer_commit(window, region)`; `copy_region` (`Fl_Wayland_Graphics_Driver.cxx:142-170`)
  `memcpy`s each damaged rectangle row by row into the shm buffer and reports
  `wl_surface_damage_buffer` for exactly that rectangle. Cost scales with
  damaged area, and the compositor is told the same small area.
- **Frame-callback throttling and the full-copy fallback.** After a commit FLTK
  requests a `wl_surface_frame` callback (`Fl_Wayland_Graphics_Driver.cxx:187-190`).
  While it is pending, `flush` still draws into the heap buffer but does not
  commit (`Fl_Wayland_Window_Driver.cxx:421`); when the callback fires,
  `surface_frame_done` commits with no region (`Fl_Wayland_Graphics_Driver.cxx:122-128`),
  and `buffer_commit` with no region copies the whole buffer and damages
  `0,0,1000000,1000000` (`:178-182`). So a frame drawn while the previous one
  is still pending turns into a full-window copy and full-surface damage for
  the compositor, whatever the app's own damage was. (Derived from the source;
  not measured.) Keeping redraws below the display rate, so the callback has
  usually completed before the next draw, keeps the partial-damage path in
  use.
- **Scaling**: the buffer is `window size x screen scale x output scale`
  (`Fl_Wayland_Window_Driver.cxx:366-370`); stride is Cairo's for ARGB32, 4 bytes
  per pixel.
- **Shm pool**: pools are 10 000 000 bytes (`Fl_Wayland_Graphics_Driver.cxx:56`)
  or twice a larger buffer; a buffer is created through an anonymous file and
  `mmap`.
- **Scroll**: the Wayland window driver implements `scroll` as a `memcpy`
  inside the heap buffer (`Fl_Wayland_Window_Driver.cxx:603-640`), reached through
  `fl_scroll` (`fl_scroll_area.cxx:42-90`), which redraws only the exposed strip.
  `fl_scroll` is not wrapped by the safe `fltk` crate in the version read
  (no `Fl_scroll` binding in `fltk-sys/src`).
- **Offscreen copy** (`Fl_Wayland_Graphics_Driver::copy_offscreen`, `:263-283`) is
  a Cairo pattern paint of one ARGB32 surface onto another, with no pixel
  conversion and no allocation beyond the pattern object. `fltk::draw::Offscreen`
  (`begin`, `end`, `copy`, `fltk/src/draw/routines.rs:86-101`) is the safe
  handle. A cached offscreen of static content (a gutter, a status bar) is
  cheaper to blit than to redraw with text.

## Image costs (what allocates)
All in `drivers/Cairo/Fl_Cairo_Graphics_Driver.cxx`:
- **`fltk::draw::draw_image` / `Fl_draw_image` (and the callback form)** goes
  through `Fl_Cairo_Graphics_Driver::draw_image` (`:649-661`): it allocates a new
  `uchar[iw * D * ih]` array, fills it by calling the data callback per row,
  wraps it in a new `Fl_RGB_Image`, draws it with `draw_rgb`, and deletes it.
  `draw_rgb` finds no cached pattern on a fresh image, so it calls `cache`
  (`:818-833`), which allocates a second `uchar[stride * data_h]` BGRA buffer,
  zero-fills it, converts every pixel with a per-pixel loop (`:855-868`, 3 or 4
  channel; a `float` alpha factor multiplies each colour channel even when
  opaque), creates a Cairo surface and pattern around it, paints, then frees
  everything. Per call: two heap allocations of image size, a `memset`, a
  copy, a per-pixel convert, and a pattern create/destroy. Gray (`D` of 1 or 2)
  takes the mono route (`:665-679`) through the same function.
- **`Fl_RGB_Image::draw`** (`Fl_Image.cxx:728-750`): when the image is drawn at its
  own size from its origin it calls `draw_rgb` on itself, so the BGRA pattern is
  cached on the image (`*Fl_Graphics_Driver::id(rgb)`, `Fl_Cairo_Graphics_Driver.cxx:826-830`)
  and later draws only paint the pattern (`draw_cached_pattern_`, `:779-815`).
  When it is drawn clipped, offset (`cx`, `cy`) or at a different size and the
  image is not scaled (`w() == data_w()`), it takes the other branch: for an odd
  depth (3) `fl_graphics_driver->draw_image` on a sub-pointer, which is the
  allocate-and-convert path above on every call; for an even depth (2, 4) a
  temporary `Fl_RGB_Image` is created, drawn with `draw_rgb` (so converted and
  cached once), and deleted at once (`Fl_Image.cxx:741-747`). A repeated draw of
  a sub-rectangle is thus as costly as a fresh upload each time.
- **A cached pattern is invalidated by `uncache()`** (called by the destructor,
  `Fl_Image.cxx:458-465`). Changing the pixel array in place does not refresh
  the cached BGRA copy by itself; an app that mutates a framebuffer and
  redraws it must make a new image or call the image's uncache, and then pays
  the full convert again. Either way a per-frame whole-framebuffer upload costs
  one convert plus one paint per frame.
- **`RgbImage::new` copies** the input (`cfltk/src/cfl_image.cpp:143-160`: `new
  unsigned char[sz]`, `memcpy`); `RgbImage::from_data` borrows it
  (`cfl_image.cpp:162-169`, `alloc_array = 0`) and the data must outlive the
  image. `fltk::draw::draw_rgb` / `draw_rgba` copy the framebuffer once when the
  closure is installed (`fltk/src/draw/routines.rs:863-935`), and each draw of the
  closure calls `img.scale(...)` then `img.draw`; the `_nocopy` variants
  borrow, and build a new `RgbImage` inside the draw closure, so they convert on
  every draw.
- Fastest known shape for many small coloured rectangles (cell backgrounds):
  `draw_rect_fill` (`Fl_Cairo_Graphics_Driver::rectf`, `:145`) per run of equal
  colour, not an image. For a framebuffer that really is an image, build the
  `Fl_RGB_Image` once, draw it at its own size from `(0, 0)` so the cached
  pattern is reused, and replace the image only when its content changes. If the
  source pixels are already ARGB32 premultiplied native-endian, an
  `ImageSurface`/`Offscreen` that the app draws into with the toolkit's own
  primitives avoids the convert altogether (engineering inference from
  `copy_offscreen` above; not benchmarked here).

## Text costs
- `fl_draw` / `draw_text` is `Fl_Cairo_Graphics_Driver::draw(str, n, x, y)`
  (`:1339-1348`): `cairo_save`, translate, `clean_utf8` (a scan of the string,
  copying only when it is not valid UTF-8), `pango_layout_set_text`,
  `pango_cairo_show_layout`, `cairo_restore`. That is one Pango layout per call
  and not one per glyph; the cost per call is the layout plus the glyph
  rasterisation Pango and Cairo do. A terminal-style renderer that calls
  `draw_text` once per cell pays that fixed overhead per cell; batching a run of
  cells with the same colour and style into one string is the lever.
- **Width queries are cached for single characters** (`width(unsigned)`,
  `:1369-1396`, a per-font table of 64 pages of 1024 ints); a multi-character
  string measures with a layout every time (`do_width_unscaled_`, `:1409-1417`).
  Monospace layouts should measure one cell once and multiply.
- Font and size changes (`set_font`) switch the current Pango font description;
  keep it out of the inner loop by grouping draws by style.
- `text_extents` allocates nothing but builds a layout.

## Idioms & best practices
- Redraw the smallest rectangle that changed: `widget.set_damage_area(Damage::All, x, y, w, h)`
  with window-relative coordinates, or `redraw()` on the smallest widget that
  owns the changed pixels. A full-window `redraw()` is a full repaint.
- Do not call `redraw()` from every producer event. Mark state dirty, and
  request one redraw from a UI-thread timeout at the rate the display shows
  (or lower); call `app::awake()` only when the UI thread must run now.
- Never touch widgets from another thread without `app::lock()` and `awake`;
  send a message and let the UI thread do the drawing.
- Make the draw closure cheap: no allocation, no file or lock waits; read from
  a prepared snapshot.
- Use plain boxes for backgrounds; avoid per-frame gradients and images in the
  hot widget.
- Prefer one big custom widget for dense content (a terminal grid) over
  hundreds of child widgets: each child costs damage bookkeeping and a draw
  call even when clipped.

## General pitfalls
- A custom `draw` that ignores the clip redraws its full rectangle on every
  partial damage; `not_clipped` guards each sub-area.
- `set_damage_area` rectangles outside the window are silently clipped
  (`Fl.cxx:1759-1762`); wrong coordinate space (screen vs window vs widget) gives
  a repaint of nothing or of the wrong place.
- On Wayland, drawing outside a frame callback is not shown until the callback
  commits; a loop that redraws faster than the display does extra work that
  turns into one full-surface commit (see the cost model).
- `RgbImage::new` copies; calling it per frame is an allocation plus copy plus
  the convert on first draw.
- Panics inside widget callbacks are caught at the boundary
  (`fltk/src/macros/widget.rs:714,721,899`), so a failing callback can be
  swallowed without a crash; log inside callbacks.
- **A large X11 paste can end empty** (read from the `fltk-sys` 1.5.23 source).
  The INCR reader takes any `PropertyNotify` with `PropertyNewValue` as the
  next chunk, whatever its window or property, and FLTK also selects
  `PropertyChangeMask` on the root window; a paste also converts with the last
  event time FLTK saw. Where large pastes matter, read `CLIPBOARD` or `PRIMARY`
  on your own connection and window with a fresh server time (observed in
  practice). In the same tree, Wayland `paste` returns at once for any source
  but the clipboard (FLTK's master branch has primary-selection code that this
  tree lacks), and when nothing is offered.
- **A callback cannot cancel FLTK's own handling by default.** The C++ wrapper
  under the Rust crate has `super_handle_first = true`: the widget's `handle`
  runs first and the closure's result is only OR-ed in. Call
  `super_handle_first(false)` to let `true` consume the event (`fltk-sys`
  1.5.23 source).

## Testing
- Drawing can be tested headless only with a display server; run a Wayland
  compositor in headless mode or use an X server on a virtual display. Capture
  with `fltk::draw::capture_window` / `ImageSurface` and compare pixels
  (`fltk/src/draw/routines.rs:758-860`).
- Count the draw calls and allocations of a hot widget in a test harness by
  wrapping the drawing helpers; assert a no-change frame draws nothing.

## Security defaults
- The toolkit has no network surface. Clipboard and drag-and-drop on Wayland
  go through the compositor (`fl_wayland_clipboard_dnd.cxx`); treat pasted text
  as untrusted input to whatever consumes it.

## Operational behaviour
- Startup: the first `app` call initialises the toolkit and opens the display;
  `FLTK_BACKEND` and `XDG_RUNTIME_DIR` decide the backend before any window.
- Resize: a Wayland configure while the window is resizing and a frame callback
  is pending is skipped and the last request wins
  (`Fl_Wayland_Window_Driver.cxx:938-949`); resize storms collapse naturally.
- Memory: each window holds a heap buffer and a shm buffer of window size
  times the scale squared times 4 bytes, plus image caches per `RgbImage`.
- Build: the bundled FLTK is compiled by CMake from source; plan for a long
  native build and for the system packages the backends link (the build script
  links `wayland-client` and `wayland-cursor` under `use-wayland`, and Pango and
  Cairo unless `no-pango`).

## Interop
- Pango and Cairo are C libraries linked by the bundled FLTK; there is no Rust
  crate for them in this stack. Rust-side pixel buffers cross into FLTK only as
  byte slices (`RgbImage`, `draw_image`).
- Terminal and PTY crates feed text, not pixels: see `crates/alacritty_terminal`
  and `crates/portable-pty`.

## Major lines
- The crate line 1.x tracks the FLTK 1.4 branch (see What it is). Nothing in
  this page claims a difference between crate lines.

## Upstream docs
- https://docs.rs/fltk/: the safe crate
- https://github.com/fltk-rs/fltk-rs: source and issues
- https://www.fltk.org/doc-1.4/index.html: FLTK 1.4 reference
- http://seriss.com/people/erco/fltk/: a cheat sheet cited by the crate README

## For the Pi 4 performance task
Concrete findings (each from the source named; none measured on a board):
1. Wayland path = Cairo draw into a heap ARGB32 buffer, then `memcpy` of the
   damaged rectangles into shm (`Fl_Wayland_Graphics_Driver.cxx:142-170`); the
   cost of a frame is paint cost plus damaged-area copy, and the compositor is
   told only that area, so small damage is cheap end to end.
2. If a frame is drawn while the previous frame callback is pending, the later
   commit copies the whole buffer and damages the whole surface
   (`:122-128`, `:173-183`). Cap redraw rate (timer, not per event) so most
   commits take the region path.
3. `Fl_Double_Window` adds nothing on Wayland (`Fl_Window_Driver.cxx:96`); the
   driver already double buffers.
4. `draw_image` allocates two image-size buffers, converts per pixel and builds
   and frees a Cairo pattern on every call (`Fl_Cairo_Graphics_Driver.cxx:649-661`,
   `:844-895`). Do not call it per frame for a large area.
5. `Fl_RGB_Image` drawn whole and unchanged is cached as a pattern; a clipped
   or offset draw of a 3-channel image re-runs the conversion every time
   (`Fl_Image.cxx:728-750`).
6. `RgbImage::new` copies (`cfl_image.cpp:143-160`); `from_data` borrows.
7. `fl_draw` is one Pango layout per call (`:1339-1348`); batch same-style runs.
8. `redraw()` calls coalesce until the loop turn (`Fl.cxx:812-835`); damage
   rectangles union (`:1745-1785`); a custom draw must test `not_clipped` to
   benefit from partial damage.
9. Vertical scroll can be a heap-buffer `memcpy` (`fl_scroll`,
   `Fl_Wayland_Window_Driver.cxx:603-640`) but the safe crate does not expose
   it; the X11 fallback shares the Cairo image/text costs
   (`fl_wayland_platform_init.cxx:96-98`).
10. `app::awake` from the PTY reader forces a loop turn per call; throttle it.
Unknown: the real per-frame time of these paths on a Pi 4 CPU-only compositor
was not measured; the Pi's memcpy bandwidth and Pango glyph cache behaviour
were not established.
