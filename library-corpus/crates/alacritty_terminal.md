# alacritty_terminal — crates

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). Orientation for a library, not a record of one
> project's versions: for exact pins, CVEs, and per-release behavior, run
> `ingest-library` against the project's own lockfile.

## What it is
`alacritty_terminal` is the terminal-emulation core extracted from the
Alacritty terminal: a screen `Term` holding a `Grid` of `Cell`s with scrollback,
selection, vi mode, terminal modes and per-line damage tracking, fed by an ANSI
parser. It has no renderer and no window. The crate also ships a PTY layer and
an event loop (`tty`, `event_loop`); an application may use them or drive its
own PTY and call the parser itself.

- `alacritty_terminal`: the `Term`, `Grid`, `Cell`, selection, damage API,
  the `tty` and `event_loop` modules.
- `vte`: the escape-sequence parser it depends on and re-exports as
  `alacritty_terminal::vte`; `vte::ansi::Processor` turns bytes into calls on
  the `Handler` that `Term` implements. Parser facts are in the vte section
  below.

Source facts here were read in the 0.25 line of the crate (source files
`src/term/mod.rs`, `src/grid/*.rs`, `src/event_loop.rs`) and in a vte 0.15
`src/ansi.rs`. Line numbers are those trees and drift between releases. The
crate requires a recent Rust compiler (its manifest declares a
`rust-version`).

## Install, setup and configuration
- `alacritty_terminal = { version = "...", default-features = false }` drops
  optional features (the manifest lists a `serde` feature forwarded to `vte`).
- **`Config`** (`term/mod.rs:330-360`): `scrolling_history` (default 10 000
  lines), `default_cursor_style`, `vi_mode_cursor_style`, semantic escape
  characters, and more. `Term::set_options` applies a new `Config` and marks the
  terminal fully damaged (`:524-525`); a smaller `scrolling_history` shrinks the
  history (`grid/mod.rs:154-161`).
- **Size**: `Term::new(config, &dims, event_proxy)` takes anything implementing
  `grid::Dimensions` (`total_lines`, `screen_lines`, `columns`), and
  `Term::resize(dims)` resizes it, resetting the damage state to full
  (`term/mod.rs:703-704`, `TermDamageState::resize` sets `full = true`).
- **Events**: the `EventListener` passed to `Term::new` receives `Event`s
  (`event.rs`): `Wakeup` (new content), `Title`, `Bell`, `ClipboardStore/Load`,
  `ColorRequest`, `PtyWrite(String)` (bytes the terminal wants written back to
  the child, such as query replies), `CursorBlinkingChange`, `Exit`. An
  application that does not use the crate's event loop must forward
  `PtyWrite` to the PTY itself or programs that query the terminal hang.

## Core API / usage shape
- **Feeding bytes**: create a `vte::ansi::Processor` and call
  `processor.advance(&mut term, bytes)`; `Term` implements the handler trait.
  Keep one `Processor` for the life of the terminal; it holds partial-sequence
  state across calls. Lock the `Term` around the call (the event loop uses a
  `FairMutex<Term>`, `sync.rs`).
- **Reading cells**: `term.grid()[Line(n)][Column(c)]` gives a `Cell`
  (`c: char`, `fg`, `bg`, `flags`, `extra: Option<Arc<CellExtra>>`; zero-width
  characters, underline colour and hyperlinks live in `extra`,
  `term/cell.rs:125-140`). `term.renderable_content()` returns
  `RenderableContent` (`display_iter` over the visible cells accounting for
  `display_offset`, `selection`, `cursor`, `colors`, `mode`;
  `term/mod.rs:2393-2412`). The grid iterator visits every visible cell, so using
  it for a redraw costs `rows x cols` regardless of damage; to redraw only
  damaged rows index the grid directly.
- **Size of a cell**: `size_of::<Cell>()` is 24 bytes (measured with a test
  program on x86_64; an aarch64 build was not measured).
- **Scrollback**: rows are allocated lazily as history grows
  (`grid/storage.rs:67-76`, "the scrollback buffer is initialized dynamically"),
  in a ring buffer rotated by index arithmetic (`rotate`, `:180-185`), so a
  full-screen scroll is O(1) in cells moved. Resident size is about
  `history lines x columns x 24` bytes: 10 000 lines at 80 columns is about
  19 MB, at 200 columns about 48 MB (arithmetic from the measured cell size;
  per-row `Vec` overhead excluded). `Storage::shrink_lines` releases memory only
  when the raw buffer exceeds the live length by more than `MAX_CACHE_SIZE`
  (1000 lines, `grid/storage.rs:11`, `:107-114`).
- **Scrolling the viewport**: `term.scroll_display(Scroll::Delta(n) | PageUp |
  PageDown | Top | Bottom)`; a changed `display_offset` marks the terminal fully
  damaged (`term/mod.rs:404-407`).

## Damage tracking (the partial-redraw API)
- `Term::damage(&mut self) -> TermDamage<'_>` (`term/mod.rs:458-486`) returns
  `TermDamage::Full` or `TermDamage::Partial(iter)`. The iterator yields
  `LineDamageBounds { line, left, right }` for each damaged viewport line:
  `line` is a viewport row (0 at the top of what is displayed), `left` and
  `right` are inclusive column bounds (`:137-174`, `is_damaged` is
  `left <= right`).
- **After reading, call `Term::reset_damage()`** (`:489-491`); damage
  accumulates until then. `damage()` itself adds the previous and the current
  cursor cells (`:465-480`), and everything between two points on one line
  becomes one span because a line keeps a single min/max bound.
- **What is `Full`**: initial state and `resize`; `scroll_display` that changes
  the offset; any scroll of the screen or of a scroll region
  (`scroll_up_relative` / `scroll_down_relative` end with `mark_fully_damaged`,
  `:762`, `:789`); `swap_alt` (alternate screen, `:734`); every `clear_screen` mode
  (`:1817`) and `reset_state` (`:1857`); `decaln`; `deccolm`; insert mode being on
  (`:459-462`); a palette colour set or reset that changes a colour (`:1667`,
  `:1697`); `set_options`. The tests in `term/mod.rs:3160-3245` list these.
- **What is partial** (verified by a test program on a 24x80 terminal, output
  shown as `(line, left, right)`): printing `hello world` on the first row gave
  `(0, 0, 11)` (the span includes the cursor cell after the text); `\r\nabc`
  gave rows 0 and 1; moving to row 5 and printing `xyz` gave the old cursor
  cell on row 1 and `(4, 0, 3)`; an idle terminal after a reset reports only
  the cursor cell; thirty line feeds at the bottom gave `Full`; a coloured word
  at the bottom row gave `(23, 0, 3)`.
- **Not tracked**: the doc comment says the vi-mode cursor and the selection are
  "not part of the collected damage state" and "could easily be tracked by
  comparing their old and new value between adjacent frames"
  (`:451-452`). A renderer must damage the old and new selection range and the
  old and new cursor shape itself. Cursor blink toggles are the app's job too.
- **Wide characters**: a wide glyph occupies two cells (`WIDE_CHAR` then
  `WIDE_CHAR_SPACER` flags). Damage columns are cell columns; a renderer that
  paints a wide glyph into two cells should widen the damaged span by one
  column when the span edge lands on either half (derived from the flags, not
  from a documented rule).
- **Scrolled-back view**: damage is filtered to the viewport
  (`TermDamageIterator::new`, `:194-199`) but the comment at `:482-483` states
  that damage that changes all content while `display_offset != 0` is handled by
  full damage.

### Feeding damage into a toolkit's partial redraw
A recipe that follows from the API (engineering guidance; not a documented
alacritty procedure):
1. Under the terminal lock, call `damage()`; copy the result into a small
   `Vec<(line, left, right)>` or note `Full`; call `reset_damage()`; release
   the lock before drawing.
2. Convert each span to a pixel rectangle: `x = left * cell_w`,
   `y = line * cell_h`, `w = (right - left + 1) * cell_w`, `h = cell_h`,
   plus the widget's origin. Hand it to the toolkit's partial damage call
   (`crates/fltk`: `set_damage_area(Damage::All, x, y, w, h)`); the toolkit
   unions rectangles and paints once per loop turn.
3. In the widget's draw, loop over the rows and columns that intersect the
   toolkit's clip (`not_clipped` per row) instead of over the whole grid.
4. When the result is `Full` (every scroll), a full-widget redraw is
   unavoidable unless the renderer implements a pixel scroll itself: alacritty
   does not report how many lines moved, so to blit-scroll an application must
   track the scrolled line count itself (for example from `history_size()`
   growth while it is below the limit) and still redraw the exposed strip.
   That route was not worked out or measured here.
5. Redraw on a timer, not per read: PTY output arrives in bursts; mark the
   widget dirty on `Wakeup` and let one timer tick pull the damage once.

## The PTY reader and parser loop
- The crate's own loop (`event_loop.rs:20-30`, `:120-180`): a thread named "PTY
  reader" polls the PTY, reads into a 1 MiB buffer (`READ_BUFFER_SIZE = 0x10_0000`),
  tries `try_lock_unfair` on the terminal (forced `lock_unfair` only when the
  buffer is full), parses with `parser.advance`, and stops after
  `MAX_LOCKED_READ = 65 535` bytes so the UI can take the lock; it sends
  `Event::Wakeup` unless every processed byte was inside a synchronized
  update (`:172-177`). The lesson for a custom loop: do not hold the terminal
  lock for long, parse in chunks, and signal the UI once per chunk.
- **Synchronized updates** (DEC private mode 2026): vte buffers input between
  `ESC[?2026h` (BSU) and `ESC[?2026l` (ESU), up to 2 MiB, and gives up after
  150 ms (`vte` `ansi.rs:38-50`). A custom loop must wake on the processor's
  `sync_timeout()` deadline and call `Processor::stop_sync(&mut term)` when it
  passes, then wake the UI (the crate's loop does exactly this, `event_loop.rs:229-249`);
  otherwise a program that sets the mode and dies leaves the screen frozen.
  `sync_bytes_count()` reports buffered bytes.

## vte (the parser)
- `vte` is a table-driven state machine in the Paul Williams ANSI model: bytes
  go into a `Parser` that calls a `Perform` implementation (`print`,
  `execute`, `csi_dispatch`, `osc_dispatch`, ...); the `ansi` module's
  `Processor` adds the typed handler interface and the synchronized-update
  buffering above. Its parameters are bounded arrays (`params.rs`).
- Cost: parsing is linear in bytes with a call per printable character into
  `Term::input`; for plain output the grid write is cheap, and the larger costs
  are scrolls (Full damage per scroll) and whatever the renderer does per
  damaged cell.
- Parser limits for OSC and CSI parameters exist upstream; this page does not
  list them. For hostile-input hardening (payload size caps, output-query
  replies) read vte's `lib.rs` and the `Handler` color/clipboard requests;
  `Event::ColorRequest`, `ClipboardLoad` and `PtyWrite` write back to the
  child.

## Idioms & best practices
- One `Term` and one `Processor` per pane; a mutex around `Term`; the parser
  thread locks briefly per chunk; the UI thread locks to read damage and cells.
- Snapshot what you draw (row text and attributes for damaged rows) under the
  lock and render outside it.
- Keep `scrolling_history` proportional to the memory budget: the cost is
  linear in columns.
- Reset damage exactly once per presented frame, never twice per frame, or
  damage is lost.

## General pitfalls
- Forgetting `reset_damage()` makes every frame redraw everything accumulated.
- Calling `damage()` and then drawing while holding the lock blocks the parser.
- Expecting partial damage during scrolling output: every scroll is `Full`.
- Ignoring selection and cursor-style changes in partial redraw leaves stale
  highlights.
- Dropping `PtyWrite` events: terminal queries (device attributes, colour and
  size requests) go unanswered.
- Not handling the synchronized-update timeout.
- Resizing the `Term` without resizing the PTY (or vice versa) mis-wraps output.

## Testing
- The crate tests damage by reading the internal line state after calls
  (`term/mod.rs:3063-3245`); a consumer can do the same through the public
  `damage()` and `reset_damage()`: feed a byte string, read damage, assert the
  spans. A `VoidListener` (`event::VoidListener`) is the no-op listener for
  tests.
- Feed recorded output and compare grids to catch regressions.

## Security defaults
- The terminal answers queries by writing to the child; a program printing
  untrusted text can trigger replies, clipboard requests and title changes.
  Gate `ClipboardStore`/`ClipboardLoad` events; this page makes no further
  claim.

## Operational behaviour
- Memory is dominated by scrollback (see above) and is released lazily.
- Resize reflows content (`grid/resize.rs`) and marks everything damaged.
- Threads: one parser thread per terminal plus the UI thread; the lock is the
  contention point.

## Interop
- PTY: `crates/portable-pty` supplies a cross-platform PTY and a blocking
  reader; `alacritty_terminal::tty` is the alternative bundled with this crate.
- Rendering: any toolkit (`crates/fltk`); this crate hands out cells, colours
  and damage, not pixels.

## Major lines
- The damage API (`Term::damage`, `reset_damage`, `TermDamage`,
  `LineDamageBounds`) is present in the 0.25 line; this page did not trace its
  earlier history.

## Upstream docs
- https://docs.rs/alacritty_terminal/
- https://github.com/alacritty/alacritty (the `alacritty_terminal` directory)
- https://docs.rs/vte/ and https://github.com/alacritty/vte
- https://vt100.net/emu/dec_ansi_parser: the state machine vte follows

## For the Pi 4 performance task
1. Use `Term::damage()` per frame: it yields `(line, left, right)` per damaged
   row (`term/mod.rs:458-486`); convert to pixel rectangles and pass them to the
   toolkit's partial damage; call `reset_damage()` once per frame (`:489`).
2. Scrolling output is always `Full` (`:762`, `:789`), so a scrolling flood
   defeats row damage; rate-limit presentation (one frame per timer tick, lower
   than the display rate) so many scrolls collapse into one repaint.
3. Selection and cursor shape are outside the damage state (`:451-452`); damage
   them manually.
4. `display_iter` walks every visible cell; for partial redraw index damaged
   rows directly.
5. Cell is 24 bytes; scrollback of 10 000 lines at 200 columns is about 48 MB:
   lower `scrolling_history` on a 4 GB board shared with a compositor.
6. The crate's own loop shows the pattern: 1 MiB read buffer, `try_lock`, parse
   at most 65 535 bytes per lock, one `Wakeup` per chunk
   (`event_loop.rs:24-27`, `:142-177`).
7. Handle the synchronized-update timeout or full-screen programs that use
   mode 2026 can freeze (`ansi.rs:38-50`; `event_loop.rs:229-249`).
Unknown: how much of a frame's time on a Pi 4 is spent in cell iteration versus
drawing was not measured; the scroll-blit tracking idea is untested.
