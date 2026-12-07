# wlroots-labwc — platform

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). wlroots is a compositor library and labwc is a
> stacking compositor built on it; a plant meets them as the display server a
> client runs under, not as a lockfile dependency, so the page is pinned by
> **retrieval date**: confirmed on **2026-12-07** from the labwc manual page and
> sample `environment` file, wlroots' `docs/env_vars.md`, a read of the wlroots
> pixman renderer and scene source from a **GitHub mirror that is an old
> revision** (it still has `wlr_output_damage`, which later releases replaced),
> and web search snippets about the 0.18 line. Anything marked "old revision" below
> describes that source only; re-read the renderer of the release the target
> actually ships before relying on it. The wlroots gitlab host refused automated
> fetches (an access-denied page), so current-release sources were not read.

## What it is
wlroots provides the building blocks of a Wayland compositor: backends (DRM/KMS
for real outputs, plus headless, Wayland and X11 nested ones), renderers, an
input stack, and a scene graph. labwc is a stacking compositor built on wlroots. Home:
gitlab.freedesktop.org/wlroots/wlroots and github.com/labwc/labwc.

## Install, setup and configuration
- Renderer selection: `WLR_RENDERER` "forces the creation of a specified renderer
  (available renderers: gles2, pixman)" (`docs/env_vars.md`). The Arch wiki says
  OpenGL is the default and that renderer overrides for labwc go in
  `~/.config/labwc/environment` (a search snippet, not read in full).
- Other documented variables: `WLR_NO_HARDWARE_CURSORS=1` (software cursors
  instead of hardware cursor planes), `WLR_DRM_NO_ATOMIC=1` (legacy DRM
  interface), `WLR_DRM_DEVICES` (colon-separated list; "the first existing device
  in this list is considered the primary DRM device"). labwc's sample
  `environment` file carries `WLR_NO_HARDWARE_CURSORS=1` commented out as a
  workaround for disappearing cursors and states most users should not need it.
- labwc's manual page lists debug aids: `-d/--debug`, `-V/--verbose`, and
  `LABWC_*` variables for config-path and key-state logging. `WLR_WL_OUTPUTS=2`
  appears in it as the way to run labwc nested inside another Wayland session with
  two output windows. The wlroots headless backend and its selecting variable
  were not read here: confirm the name in wlroots' own docs before scripting it.
- labwc 0.8.0 was mainly the port to wlroots 0.18 (release notes snippet), which
  fixed some pixman renderer bugs and, per the tag notes, improved transform
  performance in the pixman renderer.

## Core API / usage shape (renderer and damage, old revision)
- **Pixman renderer** (`render/pixman/renderer.c`, old revision): client
  `wl_shm` buffers are wrapped as pixman images without a copy
  (`pixman_texture_from_buffer` takes read access to the buffer's data pointer and
  `pixman_image_create_bits_no_clear`, holding a lock on the buffer). The render
  target is wrapped the same way. A texture is drawn with
  `pixman_image_composite32(PIXMAN_OP_OVER, ...)` over the full target size with
  a clip region set by `pixman_scissor`; a solid quad is filled into a temporary
  `a8r8g8b8` image with `PIXMAN_OP_SRC` and then composited with OVER. Copies
  occur only in `pixman_read_pixels`. The renderer takes no damage itself; damage
  clipping is done by its caller through the scissor.
- **Damage tracking** (scene graph, old revision): each output has a damage
  object; node changes add the node's box, and a client commit translates the
  surface's damage by the node position and output scale, then adds it
  (`scene_surface_handle_surface_commit`). Rendering asks the damage object which
  region to repaint, intersects each node with it, scissors per rectangle, and
  reports the damage to the output commit. Direct scanout is tried first and
  succeeds only when exactly one node covers the whole output with a matching
  transform and no crop. No per-node opaque-region optimization was present in
  that revision.
- That renderer reports only the `WLR_BUFFER_CAP_DATA_PTR` buffer capability in
  that revision: buffers are accessed as plain memory, which is what `wl_shm`
  provides.

## Idioms & best practices
- For a CPU-only device, select the pixman renderer explicitly instead of
  relying on a GL fallback, and keep hardware cursors on unless the cursor
  disappears.
- Test clients against a nested labwc rather than the real session.
- Read the compositor's log (`-d`) when diagnosing frame pacing: it reports the
  renderer and backend it chose.

## General pitfalls
- A software renderer repaints every damaged rectangle of every overlapping window
  with OVER; opaque windows that cover others still pay if the compositor has no
  opaque-region culling (true of the old revision read; unverified for current
  releases).
- Commit failures on some drivers are worked around with `WLR_DRM_NO_ATOMIC=1`
  (labwc 0.8.0 notes snippet mentions this for Intel); do not enable it without a
  reason: it selects the legacy path.
- When a client grows its pool, the renderer re-creates its image because the data
  pointer changes (a comment in the old revision cites `wl_shm_pool` resize).

## Testing
Run labwc nested with `WLR_WL_OUTPUTS`, or on a real output, and drive the client
with `WAYLAND_DEBUG=1`. A compositor-side frame rate is observable from the
client as the interval of `wl_callback.done` events (`platform/wayland-shm-client`).

## Security defaults
labwc is a normal Wayland compositor: clients are isolated from each other, and
extensions for screen capture and input synthesis are compositor-gated.

## Operational behaviour
The compositor owns the display; if it exits all clients lose their connection.
On the DRM backend it needs the GPU/KMS device nodes (`WLR_DRM_DEVICES`); how it
selects the Pi's `vc4` display device and whether it needs any render node for the
pixman renderer were not established here.

## Interop
Clients: `platform/wayland-shm-client`, `platform/fltk-wayland-driver`. XWayland
rides on top of the compositor for X11 clients (`platform/x11-shm-xrender`).
Compositing uses `platform/pixman`.

## Major lines
wlroots 0.18 changed the pixman renderer (flipped transforms, source crop,
transform performance, per tag notes) and the scene API replaced
`wlr_output_damage`; labwc 0.8 is the first labwc built for 0.18.

## For the Pi 4 performance task
- Selecting `WLR_RENDERER=pixman` makes every composited pixel a CPU operation on
  the Cortex-A72; at 1920x1080 the whole output is 8,294,400 bytes, so a full
  repaint of one opaque layer is one full-frame read plus write, roughly
  3 x 8.3 MB of traffic against a 2.3-2.6 GB/s memcpy rate
  (`platform/raspberry-pi-4`). Accurate, small client damage is what keeps a
  software compositor affordable.
- Client buffer upload costs nothing in the pixman renderer (the shm memory is
  read in place), but a client that is mid-write while the compositor samples
  yields torn frames (`platform/wayland-shm-client`).
- The whole-surface damage that FLTK's throttled path emits
  (`platform/fltk-wayland-driver`) makes the compositor repaint the full window
  every such commit.
- Software cursors (`WLR_NO_HARDWARE_CURSORS=1`) force a repaint of the cursor
  region on every pointer move; leave hardware cursors on if the Pi's display
  driver provides a cursor plane (not verified here).
- Not established here: the damage-ring history length and buffer-age handling of
  current wlroots, whether labwc applies opaque-region culling, the per-frame time
  of the pixman renderer on this hardware, and the headless-backend variable.

## Upstream docs
- wlroots: https://gitlab.freedesktop.org/wlroots/wlroots (`docs/env_vars.md`)
- labwc: https://github.com/labwc/labwc and its manual page
  (https://man.archlinux.org/man/labwc.1.txt)
- Arch wiki page "Labwc": https://wiki.archlinux.org/title/Labwc
