# rust — language

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). Orientation for a library, not a record of one
> project's versions: for exact pins, CVEs, and per-release behavior, run
> `ingest-library` against the project's own lockfile.

## What it is
Rust is a compiled, statically typed systems language with ownership-based
memory management and no tracing garbage collector. The reference toolchain is
`rustc` driven by `cargo`; a program is built from crates resolved through a
`Cargo.lock`. This page is scoped to what matters when a native desktop
application written in Rust must be made fast on a small CPU-only aarch64
board: the release profile, link-time optimisation, target CPU selection,
SIMD through `std::arch`, threads versus a work-stealing pool, allocation, and
profiling. Crate pages live under `library-corpus/crates/`
(`fltk`, `alacritty_terminal`, `portable-pty`).

## Install, setup and configuration
- **Release profile defaults** (Cargo reference, "Profiles"): `opt-level = 3`,
  `debug = false`, `strip = "none"`, `debug-assertions = false`,
  `overflow-checks = false`, `lto = false`, `panic = 'unwind'`,
  `incremental = false`, `codegen-units = 16`. A `cargo build` without
  `--release` uses the `dev` profile, which has no optimisation
  (`opt-level = 0`) and full debug info; timing a dev build says nothing about
  the shipped program.
- **`lto`**: `true` or `"fat"` optimises across the whole dependency graph;
  `"thin"` is described as similar to fat with substantially less link time and
  similar gains; `false` (the default) performs "thin local LTO" only across the
  crate's own codegen units, and no LTO at all when codegen units is 1 or
  `opt-level` is 0; `"off"` disables it. `lto`, `panic` and `rpath` cannot be
  set in a profile override.
- **`codegen-units`**: more units compile in parallel and "may produce slower
  code"; `-C codegen-units=1` "may improve the performance of generated code,
  but may be slower to compile" (rustc codegen options). The default is 16 for
  non-incremental and 256 for incremental builds. On a 4 GB board, compile on a
  larger host (cross-compile) or expect `lto = "fat"` with `codegen-units = 1`
  to be the most memory- and time-hungry link; this page has no measured figure
  for it.
- **`panic = "abort"`** terminates on panic instead of unwinding. The profile
  reference notes that tests, benchmarks, build scripts and proc macros ignore
  the setting. A panic inside a callback that a C library invoked is a
  separate hazard (see Pitfalls).
- **`strip`**: `"none"` (default), `"debuginfo"`, `"symbols"`; `true` equals
  `"symbols"`. A stripped binary cannot be symbolised by a profiler, so keep an
  unstripped profiling build.
- **`-C target-cpu`**: `native` uses the host machine's processor, `generic`
  is "a minimal feature LLVM target with modern tuning"; `rustc --print
  target-cpus` lists the valid values and the default for the target. Because
  `native` means the build machine, it is wrong for a cross-build whose host
  CPU differs from the board; name the board's CPU, taking the exact
  spelling from `--print target-cpus` on the build toolchain rather than
  assuming it. `-C target-feature=+x,-y` toggles individual
  features and the rustc book calls the flag unsafe: code built for a feature
  the CPU lacks has undefined behaviour.
- A profile for profiling, as the `samply` README recommends: a custom profile
  that `inherits = "release"` and sets `debug = true`
  (<https://github.com/mstange/samply>).

## Core API / usage shape
- **SIMD**: `std::arch` exposes vendor intrinsics that "typically correspond to
  a single machine instruction"; availability is architecture dependent and
  intrinsics are `unsafe` unless the required target features are enabled. The
  `std::arch::aarch64` module lists `neon`-tagged intrinsics (for example
  `vaddq_s32`, `vandq_u8`, `vbslq_u8`) and features beyond it with their own
  tags (`crc`, `aes`, `sha3`, `fp16`). Runtime detection is
  `is_aarch64_feature_detected!`. The doc pages fetched for this note do not
  state whether `neon` is part of the aarch64 baseline for the Linux GNU
  target, and the platform-support page is silent on it; confirm with
  `rustc --print cfg --target aarch64-unknown-linux-gnu` (look for
  `target_feature="neon"`) before relying on it.
- **Auto-vectorisation first**: `opt-level = 3` enables loop vectorisation;
  `opt-level = "z"` turns it off. Write a pixel loop over `chunks_exact` of a
  fixed width so the compiler can vectorise it, check by measurement, and only
  then reach for explicit intrinsics (engineering guidance, not a quoted
  source).
- **Threads versus rayon**: rayon's global pool is created lazily; its size
  comes from `RAYON_NUM_THREADS` when set, otherwise the number of logical
  CPUs; `ThreadPoolBuilder::num_threads` fixes it, and `build_global` errors on
  a second call (rayon docs). A fork-join pool suits data-parallel work with
  clear batch boundaries (convert N rows, then join). It does not suit a
  long-lived I/O reader or a UI thread; those are dedicated `std::thread`s.
  On a four-core board a pool sized to all cores competes with the UI and the
  compositor; size it explicitly.

## Idioms & best practices
- **Measure the right binary**: release profile, debug info on, symbols not
  stripped, on the target hardware. A profile from a desktop x86_64 machine
  ranks hot spots differently from a Cortex-class core with a small cache and
  no GPU.
- **Profile with samply or perf**: `samply record ./binary args` records a
  sampling profile; on Linux it needs `kernel.perf_event_paranoid` lowered
  (`sudo sysctl kernel.perf_event_paranoid=1`) and, on an `mmap failed` error,
  `kernel.perf_event_mlock_kb=2048` (samply README). `samply` is installed with
  `cargo install --locked samply`. Whether `samply` builds and runs on the
  board's kernel was not established; `perf record -g` with `perf report` is the
  fallback, and `gdb` attached to a running process (`gdb -p`, `thread apply
  all bt`) shows where a stalled UI thread sits. These three are named as
  options; their Pi-specific behaviour is unverified here.
- **Allocation**: every `Vec::new()` or `Box::new` in a per-frame path is a
  malloc/free pair. Keep per-frame buffers in a struct and reuse them
  (`clear()` then refill), size them once, and keep per-line `String`
  construction out of the redraw loop. Libraries called from the loop may
  allocate for you: see `crates/fltk` for the allocations inside an image draw.
- **Move work off the UI thread, keep results small**: the thread that owns a
  toolkit's widgets is the frame budget. Parsing, decoding and file I/O go to a
  worker thread; the UI thread receives a version counter or a small message
  and redraws the damaged part only.
- **Rate-limit instead of drawing every event**: coalesce bursts of events into
  one redraw per tick (a timer at a fixed period, set by what the display can
  show) rather than one redraw per byte read.

## General pitfalls
- Timing a `dev` build; the optimisation gap in a pixel loop is large and the
  conclusion about what is slow is usually wrong.
- `target-cpu=native` in a cross-build bakes in the build host's CPU.
- `lto = "fat"` plus `codegen-units = 1` on the board itself can exhaust a 4 GB
  machine's memory while linking; build elsewhere.
- Unwinding out of an `extern "C"` callback is undefined behaviour in general;
  bindings that catch panics at the boundary (fltk-rs wraps callbacks in
  `catch_unwind`, see `crates/fltk`) hide the panic, so a failed callback looks
  like a silent no-op.
- A pool sized by default (all logical CPUs) running beside a render thread
  and a compositor slows the UI on a four-core board.

## Testing
- Benchmark with a fixed input and the release profile, several runs, on the
  target. Compare medians. Keep a micro-benchmark for each hot function so a
  regression is caught without the GUI.
- A parity test between the scalar and the SIMD implementation of a pixel loop
  on random buffers catches lane and stride mistakes.

## Security defaults
- `unsafe` blocks around intrinsics and FFI are where memory errors can enter;
  keep each small and documented. `target-feature` misuse is undefined
  behaviour, not a build error.

## Operational behaviour
- Rust binaries link the platform libc and any system libraries the crates
  bind; a build that bundles a C++ toolkit adds a long native compile step
  (see `crates/fltk`).
- `panic = "abort"` shortens a crash to process exit; with `unwind` a panic on
  a worker thread ends only that thread unless it is joined and propagated.

## Interop
- C and C++ libraries enter through `-sys` crates and safe wrappers; the
  wrapper's allocation behaviour is often invisible in Rust code, so read the
  C++ source for per-call costs (`crates/fltk`).
- `std::arch` and portable SIMD crates are alternatives for pixel loops;
  this page does not evaluate third-party SIMD crates.

## Major lines
Nothing here depends on a Rust edition or compiler minor beyond the facts
stated with their subject above.

## Upstream docs
- https://doc.rust-lang.org/cargo/reference/profiles.html: profiles, `lto`,
  `codegen-units`, `panic`, `strip`, `debug`
- https://doc.rust-lang.org/rustc/codegen-options/index.html: `target-cpu`,
  `target-feature`, `lto`, `codegen-units`, `opt-level`
- https://doc.rust-lang.org/std/arch/index.html and
  https://doc.rust-lang.org/core/arch/aarch64/index.html: intrinsics
- https://docs.rs/rayon/: `ThreadPoolBuilder`
- https://github.com/mstange/samply: the sampling profiler
- https://www.rust-lang.org/: home

## For performance on a small CPU-only aarch64 board
- Ship `lto = "thin"` or `"fat"`, `codegen-units = 1`, `opt-level = 3`; measure
  before keeping `fat` (the docs claim thin gets similar gains for far less
  link time).
- Name the board's CPU in `-C target-cpu` for a cross-build; confirm `neon` via
  `--print cfg` before writing intrinsics.
- Profile on the board with a `profiling` profile (release + `debug = true`).
- Size any rayon pool explicitly; keep the UI, the PTY reader and the render
  thread as dedicated threads.
- Reuse per-frame buffers; the heaviest hidden allocations are inside toolkit
  image draws (`crates/fltk`).
