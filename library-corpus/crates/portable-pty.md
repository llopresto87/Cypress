# portable-pty — crates

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). Orientation for a library, not a record of one
> project's versions: for exact pins, CVEs, and per-release behavior, run
> `ingest-library` against the project's own lockfile.

## What it is
`portable-pty` is a cross-platform pseudo-terminal library: it opens a PTY pair
(Unix `openpty`, Windows ConPTY), spawns a child process attached to the slave
side, and hands the program a master handle with a blocking reader, a writer,
and a resize call. It does no terminal emulation; it moves bytes and window
size. Source facts were read in its 0.9 line (`src/lib.rs`, `src/unix.rs`); line
numbers drift between releases.

## Install, setup and configuration
- `portable-pty = "..."` in `Cargo.toml`. A Unix build links libc and uses
  `nix` for termios queries (`unix.rs:381`).
- Entry point: `native_pty_system()` gives the platform `PtySystem`;
  `openpty(PtySize { rows, cols, pixel_width, pixel_height })` returns a
  `PtyPair { master, slave }` (`lib.rs:263-267`). The size goes to the kernel
  as a `winsize` (`unix.rs:23-29`).
- `CommandBuilder` describes the program, arguments, environment and working
  directory; `slave.spawn_command(cmd)` returns a `Child` (`lib.rs:163-165`).

## Core API / usage shape
- `MasterPty` (`lib.rs:88-102`): `resize(PtySize)`, `get_size()`,
  `try_clone_reader() -> Box<dyn Read + Send>`, `take_writer() -> Box<dyn
  Write + Send>`. `take_writer` succeeds once; a second call errors
  ("cannot take writer more than once", `unix.rs:357-364`).
- **The reader is a blocking `read` on a duplicate of the master descriptor**
  (`unix.rs:352-355`, `PtyFd::read`, `:94-106`); nothing sets the descriptor
  non-blocking. A program therefore needs a dedicated reader thread that loops
  `read(&mut buf)` and forwards bytes. `EIO` from the read is turned into
  `Ok(0)`, meaning the slave side closed (`:96-103`), so `Ok(0)` is the end of
  the stream and the cue to reap the child.
- **There is no buffering inside the library**: the reader returns what the
  kernel gives per call, and the writer writes straight to the descriptor
  (`UnixMasterWriter::write`, `:407-413`). Buffer size is the caller's: a
  reader buffer of tens of kilobytes (the bundled terminal engine's own loop
  uses 1 MiB, `crates/alacritty_terminal`) cuts system calls on bulk output.
- `Child` (`lib.rs:130-157`): `try_wait`, `wait`, `process_id`, `kill`,
  `clone_killer` (a killer usable from another thread).
- `resize` is an `ioctl(TIOCSWINSZ)` on the master (`unix.rs:180-200`); the
  child learns of the new size from the terminal driver (kernel
  behaviour, not in this crate's source). Resize the PTY whenever the emulator's grid size changes.

## Idioms & best practices
- One thread per PTY reader: read into a reusable buffer, push `(Vec<u8>)` or
  parse in place, then notify the UI thread once per chunk (for FLTK
  `app::awake()`, `crates/fltk`) rather than once per `read`.
- Coalesce notifications: use an atomic flag or counter so a burst of reads
  produces one wake-up; the UI timer drains whatever is ready.
- Write from the UI thread with a small write per key press; for pasted text
  chunk the writes, because a write to a full PTY blocks.
- Reap the child: after the reader sees `Ok(0)`, call `wait`. Keep a
  `clone_killer` to terminate it from elsewhere.
- Treat the writer's drop as an action: dropping `UnixMasterWriter` writes a
  newline and the terminal's EOF character when the termios has one
  (`unix.rs:395-405`), which ends a shell reading stdin. Hold the writer for as
  long as the session lives.

## General pitfalls
- The blocking reader cannot be interrupted by closing the writer; shut down by
  killing the child and letting the read return `Ok(0)`, or by dropping the
  master.
- A reader thread that forwards every `read` result as its own UI message makes
  the UI redraw per kernel chunk; coalesce.
- Spawning from a multithreaded program runs a `pre_exec` closure in the child
  that resets signal handlers, calls `setsid`, sets the controlling terminal
  with `TIOCSCTTY`, and closes inherited descriptors (`unix.rs:238-276`); do
  not rely on descriptors leaking into the child.
- The pixel size fields of `PtySize` are passed to the kernel but are only
  informational; programs that query pixel size get what you set.
- A size of zero rows or columns is passed through unchecked here; validate
  before calling.

## Testing
- Spawn `sh -c 'printf ...'` or `cat` through a PTY, read until `Ok(0)`, and
  assert the bytes, remembering that the line discipline echoes input and
  translates `\n` to `\r\n` on output.
- Test resize by calling `resize` and having the child print `stty size`.

## Security defaults
- The child inherits the environment you give `CommandBuilder` (plus the
  defaults it starts from); scrub secrets you do not want a shell to see.
- Bytes read from the master are untrusted terminal output; the emulator, not
  this crate, decides what escape sequences do.

## Operational behaviour
- Start-up cost is a fork/exec of the child and one `openpty`.
- Output throughput is bounded by the reader thread's loop and the consumer.
  Back-pressure from a slow reader onto the child is ordinary PTY behaviour
  and is not in this crate's source (not verified here).
- Child exit shows as `Ok(0)` on read; the exit status comes from `wait`.

## Interop
- Pair with `crates/alacritty_terminal`: the reader thread feeds bytes into
  `Processor::advance` under the terminal lock; forward `Event::PtyWrite` to the
  writer; call `resize` on both together.
- A toolkit event loop wakes through its cross-thread wake call
  (`crates/fltk`).

## Major lines
- The 0.x line has `take_writer` and `try_clone_reader` as shown; this page did
  not trace the earlier API.

## Upstream docs
- https://docs.rs/portable-pty/
- https://github.com/wezterm/wezterm (the `pty` directory)

## For the Pi 4 performance task
1. The reader is blocking and unbuffered (`unix.rs:94-106`, `:352-355`); give it a
   large reusable buffer and its own thread.
2. Wake the UI once per chunk, not once per `read`; coalesce with an atomic
   dirty flag and let a UI timer pull the damage (`crates/alacritty_terminal`).
3. Do not add an unbounded queue between reader and UI; keep a bounded or
   coalescing hand-off so a slow UI cannot grow memory.
4. `resize` is a cheap ioctl (`unix.rs:180-200`); the cost of a resize is the
   emulator reflow and full redraw, not the PTY.
Unknown: read sizes the kernel returns on the Pi 4's PTY line discipline were
not measured.
