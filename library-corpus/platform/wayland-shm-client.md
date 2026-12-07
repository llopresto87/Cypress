# wayland-shm-client — platform

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). This is a **protocol surface**: the Wayland core
> protocol and its extension protocols have interface versions but no package in
> a project lockfile, so the page is pinned by **retrieval date**. The surface
> below was confirmed against the protocol XML shipped by the `wayland` and
> `wayland-protocols` packages on **2026-12-07** (read on a development host,
> not on a target device). Orientation only: re-confirm anything load-bearing
> against the compositor the target runs, since each extension is optional.

## What it is
Wayland is the protocol between a display client and a compositor; the
compositor owns the screen, and a client only supplies pixel buffers and
receives events. A client that renders on the CPU uses the `wl_shm` interface:
pixels live in a shared-memory file both processes map, and the client tells the
compositor which buffer is the surface's content. Home: wayland.freedesktop.org
(core protocol, `wayland.xml`) and gitlab.freedesktop.org/wayland/wayland-protocols
(stable, staging and unstable extensions, each with an `-v1` style XML).

The pieces a CPU-rendering client touches:
- `wl_shm` / `wl_shm_pool` / `wl_buffer`: shared memory and the buffers cut from it.
- `wl_surface`: attach, damage, frame, commit, buffer scale.
- `wl_callback`: the one-shot object a frame request returns.
- `xdg_wm_base` / `xdg_surface` / `xdg_toplevel` (stable `xdg-shell`): a window.
- `wl_seat` / `wl_pointer` / `wl_keyboard`: input.
- Optional extensions: `wp_fractional_scale_v1`, `wp_viewport` (viewporter),
  `wp_cursor_shape_v1`, `wp_tearing_control_v1`, `wp_presentation`.

## Install, setup and configuration
- Client library: `libwayland-client` (connection, proxies, event queues);
  `libwayland-cursor` loads cursor themes into shm. Headers and the protocol XML
  come from `wayland` and `wayland-protocols`; `wayland-scanner` turns an XML
  file into the C glue (`<name>-client-protocol.h` plus a code file).
- There is no configuration on the client side beyond `WAYLAND_DISPLAY`
  (the socket name) and `XDG_RUNTIME_DIR` (where the socket lives).
- Bind a global only up to the version the compositor advertises in
  `wl_registry.global`. Extension globals may be absent: a client must work
  without them.

## Core API / usage shape
**Shared memory.**
- `wl_shm.create_pool(fd, size)`: the server mmaps `size` bytes of the file
  descriptor. `wl_shm_pool.create_buffer(offset, width, height, stride, format)`
  cuts a `wl_buffer` from it; the format must be one advertised by
  `wl_shm.format`. A buffer keeps a reference to its pool, so the pool object may
  be destroyed right after buffers are created, and its memory is released when
  every buffer from it is gone. `wl_shm_pool.resize` can only grow a pool.
- Pixels are 32-bit little-endian values. The `wl_shm.format` enum text says "all
  renderers should support argb8888 and xrgb8888" and every other format is
  optional, and that all wl_shm formats use pre-multiplied alpha unless another
  protocol says otherwise. Using `xrgb8888` for an opaque window tells the
  compositor there is nothing to blend (an inference from the format's
  definition, not a stated guarantee). A mapping failure of the pool's file
  descriptor is the `invalid_fd` protocol error.

**Buffer lifetime and release.**
- `wl_surface.attach` sets the pending buffer; `commit` makes it the content
  and lets the compositor read the pixels "at any time after" the commit. The
  client may reuse the buffer only after `wl_buffer.release`. A buffer replaced
  by another attach before commit never gets a release.
- `wl_buffer.release` text: if release arrives before the frame callback that
  was requested in the same commit, the client may reuse the buffer at once and
  needs no second buffer. This "typically" holds when the compositor keeps its
  own copy of the contents, for example as a GL texture. A compositor that
  samples the shm memory directly (a software renderer) holds the buffer longer,
  so a client should keep two buffers and pick the one that has been released.
- Destroying a buffer before its release and then mutating the storage makes the
  surface contents undefined.

**Damage.**
- `wl_surface.damage` takes surface-local coordinates; `damage_buffer` (since
  `wl_surface` version 4) takes buffer coordinates. The protocol text says new
  clients should not use `damage`; `damage_buffer` is preferred especially with
  `wp_viewport` or a buffer scale. Damage accumulates as a union until commit,
  and an empty damage means no change. A common idiom for "everything" is a huge
  rectangle; the compositor ignores the part outside the surface.
- Damage is the region where the pending buffer differs from the current
  contents. A compositor with damage tracking repaints only that region (see
  `platform/wlroots-labwc`).

**Frame callbacks.**
- `wl_surface.frame` returns a `wl_callback` whose `done` fires once when "it is
  a good time to start drawing a new frame", carrying a millisecond timestamp
  with an undefined base. It takes effect at the next commit and is one-shot;
  request again at each commit. The text says committing earlier than that "is
  likely" to waste work because some updates "will not make it to the display".
- A server should avoid sending the callback when the surface is not visible
  (off-screen, fully obscured), so a client waiting only on the callback can
  stall by design while hidden.

**Buffer scale and fractional scale.**
- `wl_surface.set_buffer_scale(n)` (since version 3) declares an integer scale;
  the attached buffer must then be `n` times larger and its size an integer
  multiple of `n`, else an `invalid_size` error.
- `wp_fractional_scale_v1.preferred_scale` (staging, interface version 1) sends
  the numerator of a fraction with denominator 120 (so 180 means 1.5). The
  client renders at that scale and declares the surface size with
  `wp_viewport.set_destination`; without the viewport the scale cannot be
  expressed. A client that implements only `set_buffer_scale` gets the
  compositor's scaling for non-integer outputs, if any.

**xdg-shell windows.**
- `xdg_toplevel.configure(width, height, states)` is a hint; width or height 0
  means "decide yourself". Configure events accumulate and are applied at
  `xdg_surface.configure(serial)`; the client then calls `ack_configure(serial)`
  before the commit that shows the new size, and "may discard all but the last"
  if it receives several before it can respond. States include maximized,
  fullscreen, resizing, activated and tiled sides.
- `set_min_size` and `set_max_size` are double-buffered hints that the compositor
  may ignore. `xdg_wm_base.ping` must be answered with `pong`: a client that
  blocks in a long redraw can be flagged unresponsive.
- Resizing is therefore a loop: configure, redraw at the new size, ack, commit.
  Each interactive resize step costs one new buffer (or a reallocation) at the
  new size.

**Input.**
- `wl_pointer.motion` carries `wl_fixed_t` coordinates, a 24.8 signed fixed-point
  number (`wayland-util.h`), so the pointer position has 1/256 pixel resolution
  in surface-local coordinates. A client converts with `wl_fixed_to_double` for
  sub-pixel positions or `wl_fixed_to_int` (which drops the fraction).
- `wl_pointer.frame` (since seat version 5) ends a logical group: motion, button
  and axis events before a frame belong together and a client is expected to
  accumulate them before acting. Acting on each motion event individually is
  legal but redoes work when several arrive in one frame.
- `wl_keyboard.enter` carries focus and the keys currently down; the compositor
  must send `modifiers` after it. `wl_keyboard.repeat_info` (since version 4)
  gives the repeat rate and delay and may arrive again later; rate 0 disables
  repeat. From version 10 a compositor may itself send key events with the
  `repeated` state when it has announced rate 0.
- Cursor: either a client-drawn cursor surface via `wl_pointer.set_cursor` (a
  cursor theme loaded from `libwayland-cursor` in shm) or, with
  `wp_cursor_shape_v1`, `set_shape(serial, shape)` and the compositor draws it.
  The serial must match the latest `wl_pointer.enter`, else the request is
  ignored. Mixing the two is allowed.

**Presentation and tearing hints.** `wp_presentation` (stable) reports when a
frame reached the screen; `wp_tearing_control_v1.set_presentation_hint` asks for
async presentation and the compositor may ignore it. No client needs either to
work.

## Idioms & best practices
- Allocate the pool once, large enough for several buffers, with one anonymous
  file (`memfd_create` or an unlinked temporary file), `mmap` it `MAP_SHARED`
  once, and reuse buffers instead of creating and mapping per frame.
- Keep two buffers when the compositor may render from shm directly: draw into
  the released one, damage only the changed region, attach, request a frame
  callback, commit. Draw next frame only when the callback fires.
- Report accurate damage. Over-reporting makes the compositor repaint (and, for
  a software compositor, recomposite) pixels that did not change; under-reporting
  leaves stale pixels on screen.
- Coalesce input: handle everything up to `wl_pointer.frame` and redraw once.
- Redraw at most once per frame callback; schedule a redraw rather than drawing
  inside an input handler.
- Choose `xrgb8888` for opaque surfaces and declare an opaque region where an
  `argb8888` buffer is required.

## General pitfalls
- A client that reuses the buffer it just committed, without waiting for
  `wl_buffer.release`, can be read mid-write by a compositor that samples shm
  directly: tearing or torn text, intermittent and timing dependent. The
  protocol states the rule; whether a given compositor releases early is its
  own business.
- A frame callback is not delivered for a hidden surface; code that blocks the
  next commit on the callback must have another path to repaint when the surface
  is exposed again.
- `wl_surface.damage` in surface coordinates is wrong under a buffer scale or a
  viewport transform; use `damage_buffer`.
- Skipping `ack_configure` makes the compositor treat the window as not having
  followed the configure; `xdg_surface.ack_configure` of a serial never sent is
  a protocol error that kills the connection.
- Size the backing file before `create_pool` and never shrink it afterwards;
  `wl_shm_pool.resize` only grows the mapping and the client must first make
  the file at least that large.
- Wayland has no client-side way to read the screen or the global cursor
  position; a feature that depends on either needs a compositor extension.

## Testing
- Run a headless compositor to test a client without a display
  (`platform/wlroots-labwc` covers the wlroots headless backend), or a nested
  session. Check protocol errors at the connection (`wl_display_get_error` returns
  `EPROTO` with `wl_display_get_protocol_error`).
- Set `WAYLAND_DEBUG=1` in a client to trace every request and event with
  timestamps; this is the cheapest way to see whether commits outpace frame
  callbacks and whether releases arrive.

## Security defaults
- A Wayland client cannot read other windows' pixels, inject input into others,
  or place itself: the isolation is the design. Screen capture, global
  shortcuts and input synthesis exist only as compositor extensions that a
  compositor gates.
- The socket in `XDG_RUNTIME_DIR` is the access control (the file system
  permissions of that directory decide who may connect).

## Operational behaviour
- The connection is one socket; requests are buffered in the client and sent at
  `wl_display_flush`. A client that never flushes, or that dispatches events only
  after a long synchronous draw, appears hung and is pinged.
- When the compositor dies the connection errors out; a client has no recovery
  other than reconnecting and rebuilding every object.
- Memory: each live window holds its buffers in shared memory, counted in both
  processes' mappings but backed once. A full-HD 32-bit buffer is
  1920 x 1080 x 4 = 8,294,400 bytes (about 7.9 MiB); two of them is about 15.8 MiB
  (derived arithmetic).

## Interop
FLTK's Wayland driver (`platform/fltk-wayland-driver`), GTK and Qt all use
`wl_shm` for the CPU path. Cairo and Pixman produce the pixels
(`platform/cairo-pango-text`, `platform/pixman`). Under XWayland the same window
goes through X11 first (`platform/x11-shm-xrender`).

## Major lines
`wl_surface` interface versions add features (3: buffer scale, 4: `damage_buffer`,
5: `offset`, 6: `preferred_buffer_scale` and `preferred_buffer_transform`
events, 7: `get_release`);
the `wl_pointer` `frame` event arrives at seat version 5 and `repeat_info` at
keyboard version 4. Binding below a feature's `since` version simply disables it.
Extension protocols are separate globals with their own versions
(`wp_fractional_scale_manager_v1` version 1, staging).

## For the Pi 4 performance task
- A full-HD buffer is 8,294,400 bytes (derived). One whole-buffer `memcpy` at
  the 2.3-2.6 GB/s memcpy range that independent Pi 4 benchmarks report
  (platform/raspberry-pi-4) takes about 3.2-3.6 ms of a 16.7 ms frame; damage
  limited to a small rectangle copies only that rectangle. So damage and copy
  granularity, not buffer size, dominate the CPU cost of a commit.
- A software compositor reads shm buffers directly (`wlr_buffer` data pointer
  access in the wlroots pixman renderer, `platform/wlroots-labwc`), so a release
  can arrive late and a client that writes into the committed buffer may be seen
  mid-write. Draw into a private buffer or alternate two.
- Use `damage_buffer` with the smallest rectangle that changed, and request a
  frame callback for throttling. Redrawing at input rate (many pointer motions
  per frame) wastes the budget; coalesce at `wl_pointer.frame`.
- A client on a compositor without `wp_fractional_scale_v1` (the global is
  optional) only has integer buffer scale. At a 1920x1080 panel at scale 1 no
  scaling is needed; any non-integer UI scale must be done by the client or
  accepted as compositor scaling cost.
- Cursor shape through `wp_cursor_shape_v1` avoids loading and attaching a
  cursor-theme shm buffer at all; whether the Pi's compositor offers the global
  is unknown until its registry is listed (`wl_registry.global` events,
  `WAYLAND_DEBUG=1`).
- Not established here: how many buffers a given labwc/wlroots version needs
  released before reuse on this hardware; measure with `WAYLAND_DEBUG=1`
  timestamps on the device.

## Upstream docs
- Wayland protocol and book: https://wayland.freedesktop.org/docs/html/
- `wayland.xml` (installed as `/usr/share/wayland/wayland.xml`): the
  descriptions quoted above are in it.
- wayland-protocols repository: https://gitlab.freedesktop.org/wayland/wayland-protocols
  (`stable/xdg-shell`, `stable/viewporter`, `stable/presentation-time`,
  `staging/fractional-scale`, `staging/cursor-shape`, `staging/tearing-control`).
