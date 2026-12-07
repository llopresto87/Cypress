# x11-shm-xrender — platform

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). This is a **protocol surface**: the X11 core
> protocol and its extensions (MIT-SHM, RENDER, DAMAGE, XWAYLAND) are versioned
> by the extension, not by a project lockfile, so the page is pinned by
> **retrieval date**. It was confirmed on **2026-12-07** against the Xlib and
> libXext manual pages (`XPutImage(3)`, `XShm(3)`), the `xorgproto` text files
> `damageproto.txt`, `renderproto.txt` and `xwaylandproto.txt`, and the
> `Xwayland(1)` manual page. Orientation only; the MIT-SHM protocol text itself
> was not available locally and is marked where it matters.

## What it is
X11 is the older display protocol: the X server draws, and clients send drawing
requests or images over a socket. A client that renders on the CPU has to get
its pixels to the server; the options are `XPutImage` (pixels travel in the
request stream), `XShmPutImage` (pixels sit in a shared-memory segment the server
also maps), and server-side pixmaps updated with `XCopyArea`. XWayland is an X
server that runs as a Wayland client, which is how X11 applications run on a
Wayland desktop. Home: x.org (protocol specs), gitlab.freedesktop.org/xorg.

## Install, setup and configuration
- Libraries: `libX11` (Xlib), `libXext` (includes the MIT-SHM client calls
  `XShm*`), `libXrender`, `libXft`, `libXdamage`. Headers: `X11/extensions/XShm.h`,
  `Xrender.h`, `Xdamage.h`.
- Detect at run time: `XShmQueryExtension(display)` and `XShmQueryVersion(display,
  &major, &minor, &pixmaps)` (the last tells whether shared-memory pixmaps are
  supported); `XShmGetEventBase` gives the completion event number.
- `XShmAttach` returns a status ("if all goes well, you will get a non-zero
  status back", `XShm(3)`); a client falls back to `XPutImage` on failure or when
  the extension is absent (a shared segment cannot span hosts, a general property
  of SysV shared memory; no local X source states the failure mode).

## Core API / usage shape
- `XPutImage(display, drawable, gc, image, src_x, src_y, dest_x, dest_y, w, h)`:
  copies a subrectangle of an `XImage` to a drawable. The manual says that if the
  image's byte order or bitmap unit differs from what the server requires,
  "XPutImage automatically makes the appropriate conversions", and depth must
  match the drawable (`BadMatch` otherwise). Large images are split across several
  requests by Xlib (FLTK's own code shows a loop of `XPutImage` calls over bands).
- MIT-SHM: `XShmCreateImage` makes an `XImage` header without allocating pixels;
  the caller allocates a SysV shared-memory segment (`XShmSegmentInfo` holds
  `shmid`, `shmaddr`, `readOnly`, `shmseg`), points `image->data` at it, calls
  `XShmAttach`, then `XShmPutImage(display, d, gc, image, src_x, src_y, dest_x,
  dest_y, w, h, send_event)`. With `send_event` true the server sends an
  `XShmCompletionEvent` (type `ShmCompletion` from the event base) when it has
  finished reading, and the client must not touch the region until then.
  `XShmCreatePixmap` makes a pixmap whose contents the client edits directly
  through the segment. `XShmDetach` ends sharing.
- RENDER: `XRenderComposite(display, op, src, mask, dst, ...)` composites pictures
  with a Porter-Duff operator (`PictOpSrc`, `PictOpOver`); pictures wrap pixmaps
  or windows with a format (`XRenderFindStandardFormat`, `PictStandardARGB32`),
  can carry a transform and a filter (`XRenderSetPictureTransform`,
  `FilterBilinear`) and a clip (`XRenderSetPictureClipRegion`). RENDER also has
  `GLYPHSET` objects (renderproto.txt) so text can be drawn from glyph images
  uploaded to the server once, not resent each time; whether a given Xft build
  uses them was not verified here.
- DAMAGE: a `Damage` object on a drawable reports modified regions at one of four
  levels, `DamageReportRawRectangles`, `DamageReportDeltaRectangles`,
  `DamageReportBoundingBox`, `DamageReportNonEmpty` (`damageproto.txt`, protocol
  version 1.1). It exists for observers such as compositors, VNC servers and
  magnifiers, not for applications that draw.
- XWAYLAND extension: present only on Xwayland; lets a client detect that its X
  server is Xwayland (`xwaylandproto.txt`).

## Idioms & best practices
- Render into an off-screen buffer or pixmap and copy only the damaged rectangle
  to the window; do not call `XPutImage` or `XShmPutImage` with the whole window
  for a small change.
- Use MIT-SHM only after `XShmQueryExtension` succeeds, one segment per image,
  reused; wait for the completion event before overwriting a segment in flight
  (or double-buffer two segments).
- Prefer `XCopyArea` from a server-side pixmap for repeated copies of static
  content: no pixel data crosses the socket.
- Keep `XFlush`/`XSync` out of hot loops: `XSync` is a round trip.

## General pitfalls
- `XShmPutImage` is asynchronous: writing into the segment before the completion
  event shows torn frames. Without `send_event` the client has no signal.
- The segment is a SysV shm object: it leaks past a crash unless marked for
  removal after attach (`shmctl` with `IPC_RMID` once attached is the usual
  pattern; not covered by the Xlib page).
- A toolkit that never uses MIT-SHM (FLTK's X11 drivers contain no reference to
  it, `platform/fltk-wayland-driver`) sends pixels through the request stream
  with `XPutImage`, or avoids sending pixels by copying pixmaps.
- Under XWayland the cost of a request is paid twice: the X server renders into
  its own buffer and then hands buffers to the Wayland compositor (see below).

## Testing
- `xdpyinfo -ext all` lists extensions. `Xvfb` provides an in-memory X server for tests
  without a screen (whether it offers MIT-SHM was not checked here).
- `XSynchronize(display, True)` makes every request synchronous for debugging
  protocol errors.

## Security defaults
By X11's general design (no local protocol text was read for this) clients of
one server are not isolated from each other. Xwayland limits that to its own X
clients, since native Wayland clients are not X clients. MIT-SHM exposes
a SysV segment named by `shmid`, so it works only between processes on one host.

## Operational behaviour
- Requests are queued in Xlib and sent on `XFlush`, `XSync` or when the buffer
  fills; a client that draws and then sleeps can leave pixels unsent.
- `Xwayland(1)`: Xwayland uses Glamor (OpenGL acceleration) to pass buffers to the
  Wayland server and "tries the OpenGL rendering API first, and fallback to GL ES".
  `-shm` "force[s] the shared memory backend instead of glamor", `-glamor off` has
  the same effect, and the environment variable `XWAYLAND_NO_GLAMOR` disables
  Glamor and DRI3 "for testing purposes". On a device without a usable GL
  stack the shm path is the one in effect.

## Interop
Xlib, Xft and Cairo's xlib surface sit on these requests (`platform/cairo-pango-text`).
On a Wayland session the X11 fallback of a toolkit runs through XWayland and the
Wayland shm path described in `platform/wayland-shm-client`.

## Major lines
Not applicable (extension versions are negotiated per request; DAMAGE is 1.1,
and `XShmQueryVersion` reports MIT-SHM's).

## For the Pi 4 performance task
- XWayland adds a second pipeline: client request -> X server drawing -> a buffer
  handed to the compositor -> compositor repaint. On a device with no GPU path
  the Xwayland shm backend copies pixels at least once more than a native
  Wayland client does, plus the context switches of the socket (derived from the
  man page; not measured). Prefer a native Wayland client where the compositor
  supports it, and keep the X11 build as a fallback only.
- An X11 client that uses plain `XPutImage` for a full 1920x1080 image sends
  8,294,400 bytes through the socket per full update; MIT-SHM or pixmap copies
  avoid that. FLTK's X11 drivers use pixmap copies (`XCopyArea`) and `XPutImage`
  but no MIT-SHM, so repaint cost on X11 scales with the amount of pixel data
  sent.
- For the Xwayland path, check whether Glamor is active on the target
  (Xwayland log); a Pi without a working GL path falls back to the shm backend.
- Not established here: MIT-SHM protocol text (the extension's own spec was not
  available locally), Xwayland's per-frame cost on this hardware, and whether
  Xft uses RENDER glyph sets on the target's X server.

## Upstream docs
- X Window System protocol and extensions: https://www.x.org/releases/current/doc/
- `xorgproto` text files installed with the proto package (damageproto,
  renderproto, xwaylandproto).
- Xlib and libXext manual pages: `XPutImage(3)`, `XShm(3)`.
- Xwayland manual: https://man.archlinux.org/man/Xwayland.1.en
