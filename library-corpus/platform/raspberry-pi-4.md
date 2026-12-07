# raspberry-pi-4 — platform

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). This is a **hardware platform surface**: the
> Raspberry Pi 4 (BCM2711) has hardware revisions but no package version, so the
> page is pinned by **retrieval date**: confirmed on **2026-12-07** against the
> Raspberry Pi documentation (processors, `config.txt`, and the general
> hardware page), the Linux kernel's cpufreq administration guide, the GNU C
> Library manual's tunables page, and third-party benchmark listings found by web
> search. Figures from benchmarks are labelled as such and vary with firmware,
> clock and tool. Orientation only: confirm on the actual device
> (`lscpu`, `getconf PAGESIZE`, `vcgencmd`).

## What it is
The Raspberry Pi 4 Model B is a single-board computer on the Broadcom BCM2711
SoC: four Cortex-A72 cores (Armv8-A, 64-bit) and a VideoCore VI GPU, with
LPDDR4 memory. Home: raspberrypi.com/documentation.

Facts stated by the Raspberry Pi processors page:
- "Quad-core Cortex-A72 (Armv8-A) 64-bit SoC @ 1.5 GHz".
- "32 kB data + 48 kB instruction L1 cache per core. 1 MB L2 cache."
- RAM: "up to 8 GB LPDDR4-2400 SDRAM (depending on model)".
- "The new VideoCore VI 3D unit now runs at up to 500 MHz", OpenGL ES 3.0.
- No memory or I/O bandwidth figure is given there.

From the `config.txt` documentation: `arm_boost` raises the turbo clock from
1.5 GHz to 1.8 GHz on later Pi 4B revisions with two-phase power delivery (and all
Pi 400); Raspberry Pi OS enables it where supported and `arm_boost=0` disables it.

## Install, setup and configuration
- Display driver: `dtoverlay=vc4-kms-v3d` in `config.txt` loads the kernel
  graphics (DRM/KMS) driver; `,noaudio` can be appended to turn off HDMI audio
  (`config.txt` page). `hdmi_enable_4kp60` allows 60 Hz at 4K on a Pi 4B and
  "increases power consumption and temperature"; irrelevant at 1920x1080.
- `core_freq` sets the GPU core clock and "affects CPU performance because it
  drives the L2 cache and memory bus" (`config.txt` page): lowering it to save
  power can slow CPU work.
- `over_voltage`, `arm_freq`, `force_turbo`: overclocking controls. `force_turbo=1`
  with a nonzero `over_voltage_*` sets a permanent warranty bit.
- Governor: the `config.txt` page says the kernel uses the CPUFreq driver, defaults
  to the `powersave` governor and switches to `ondemand` during boot when
  `raspi-config` is installed; the hardware page states that the default governor is
  `ondemand`. The two statements disagree on the default, so read
  `/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor` on the device. A static
  governor (`powersave` or `performance`) or `force_turbo=1` disables dynamic
  clocking. The hardware page lists the stepped Arm frequencies 1500, 1000, 750 and
  600 MHz.

## Core API / usage shape
**Thermal.** "Between 80 C and 85 C the Arm cores will be progressively throttled
back"; at 85 C both Arm and GPU are throttled (hardware page); the default
`temp_limit` is 85 C, at which overclocking and overvoltage are disabled at
runtime (`config.txt` page). "There is currently no soft limit defined" for the
Pi 4 Model B. Undervoltage also disables overclocking. Observe with
`vcgencmd measure_temp` and `vcgencmd get_throttled` (command names from the
Raspberry Pi tooling; their output bits were not read here).

**cpufreq governors** (kernel documentation):
- `performance`: requests the highest frequency within `scaling_max_freq`.
- `powersave`: the lowest within `scaling_min_freq`.
- `ondemand`: load based; above `up_threshold` percent it sets the maximum
  frequency, below it scales roughly with load; `sampling_rate` is how often it
  runs, in microseconds, typical around 2000, with a default derived from
  `cpuinfo_transition_latency`.
- `conservative`: moves in small steps (`freq_step` default 5% of maximum).
- `schedutil`: scheduler-driven, `rate_limit_us` default 1.5 times the driver's
  transition latency.
- `userspace`: set by writing `scaling_setspeed`.

**glibc malloc** (manual, tunables): `glibc.malloc.trim_threshold` and
`glibc.malloc.mmap_threshold` default to 128 KB (131072 bytes) and are, when
unset, "adjusted dynamically to suit the allocation patterns of the program";
`glibc.malloc.top_pad` defaults to 131072; `glibc.malloc.arena_max` defaults to 0,
which means the limit comes from the number of online cores. Set with
`GLIBC_TUNABLES=glibc.malloc.trim_threshold=N:glibc.malloc.mmap_threshold=M`
(syntax from the glibc manual; the page that lists the names was read, the syntax
line was not separately quoted). The upper bound of the dynamic adjustment was not
on the page read.

## Idioms & best practices
- For benchmarks: pin the governor to `performance` (or `force_turbo`) so the
  clock does not ramp, and report the governor, the clock (`scaling_cur_freq`) and
  the temperature with every result. A run that starts cold and ends at 80 C is
  two different machines.
- Warm up before measuring, and run long enough to see throttling.
- Reuse large buffers: a buffer above the mmap threshold is a fresh mapping each
  time it is allocated and freed, with page faults on first touch.
- Cap `arena_max` for a many-threaded process whose threads allocate little, to
  avoid memory growth (general allocator practice; the tunable is in the manual).

## General pitfalls
- Under the default dynamic governor a bursty UI workload may be sampled at a low
  clock: a frame-sized burst can finish before `ondemand` raises the frequency
  (inference from the `sampling_rate` and `up_threshold` definitions; not measured).
- Benchmarks taken on a cool board with a heatsink overstate sustained results.
- Lowering `core_freq` also lowers L2 and memory-bus speed, so CPU-bound drawing
  can slow with it.
- Memory figures from tools differ by test: independent runs report memcpy of
  about 2.3-2.6 GB/s (sbc-bench memcpy 2606.8 MB/s in a 2019 review with a
  heatsink; tinymembench standard memcpy 2571.8 MB/s at 1.5 GHz on Ubuntu 21.04;
  an MBW run 2337 MiB/s at 1 GiB, another run 5586 MiB/s at 128 MiB, which mostly
  tests cache and a smaller working set). They came from third-party listings found
  by search, not from Raspberry Pi, and used old firmware in at least one case.
  Measure on the actual device.

## Testing
- Record `scaling_governor`, `scaling_cur_freq`, `vcgencmd measure_temp` and
  `get_throttled` before and after each run.
- Use `perf stat` for page faults and cache misses where `perf` is installed (not
  verified for the target OS).

## Security defaults
Not applicable to this page.

## Operational behaviour
- Virtual memory: the architecture's base page is 4 KB; the page size on the
  Raspberry Pi OS kernel for the Pi 4 was **not verified** here (read
  `getconf PAGESIZE`). A full-HD 32-bit buffer is 8,294,400 bytes, which is 2025
  pages of 4096 bytes (derived), each faulted on first touch of a fresh
  anonymous or shared mapping; the per-fault cost on this SoC was not measured.
- A freed top-of-heap region above `trim_threshold` is returned to the kernel and
  has to be faulted in again when reused, so a large buffer allocated and freed
  every frame pays the faults every frame.
- Display: `vc4-kms-v3d` is the KMS driver the documentation configures. What the
  legacy framebuffer (fbdev) offers on the Pi 4 today, and the exact differences
  from KMS for a software-rendering client, were **not established** here.

## Interop
Display server and client behavior: `platform/wlroots-labwc`,
`platform/wayland-shm-client`. Compositing: `platform/pixman`. Text:
`platform/cairo-pango-text`.

## Major lines
Board revisions differ: later Pi 4B revisions can run at 1.8 GHz with
`arm_boost`; earlier ones are 1.5 GHz. Detect on the device.

## For the Pi 4 performance task
- A full 1920x1080 ARGB frame is 8,294,400 bytes; at the benchmark range of
  2.3-2.6 GB/s one whole-frame copy is about 3.2-3.6 ms (derived), about a fifth
  of a 16.7 ms frame. Two buffers plus a compositor read multiplies that, so the
  design target is to copy and repaint only the damaged rectangles.
- The L1 data cache is 32 kB per core and the L2 is 1 MB (processors page; whether
  the L2 is shared by all four cores is not stated there). An 8.3 MB frame buffer
  exceeds both by a wide margin, so full-surface operations stream from RAM and
  are bandwidth-bound rather than compute-bound (derived).
- Pin the governor and report the temperature; throttling begins between 80 and
  85 C and there is no earlier soft limit on this model, so long benchmarks heat
  into it.
- Avoid per-frame allocation of frame-sized buffers (page faults and trim);
  allocate once and reuse.
- Not established here: cache-line size (read it from `lscpu` or sysfs), the
  kernel page size, per-fault and per-`mmap` cost, measured memory bandwidth on
  the device in use, and fbdev-versus-KMS differences.

## Upstream docs
- https://www.raspberrypi.com/documentation/computers/processors.html
- https://www.raspberrypi.com/documentation/computers/config_txt.html
- https://www.raspberrypi.com/documentation/computers/raspberry-pi.html
- Linux cpufreq guide: https://www.kernel.org/doc/html/latest/admin-guide/pm/cpufreq.html
- glibc manual, malloc tunables:
  https://sourceware.org/glibc/manual/latest/html_node/Memory-Allocation-Tunables.html
- Benchmarks cited: https://www.cnx-software.com/2019/06/27/raspberry-pi-4-benchmarks-heatsink-edition/
  and openbenchmarking.org Pi 4 result files.
