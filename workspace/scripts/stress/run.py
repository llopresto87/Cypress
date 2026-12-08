#!/usr/bin/env python3
"""Stress-test runner for CYPRESS Workspace (python3 standard library only).

Runs `cypress-workspace --bench ...` scenarios, samples the process and the
board once a second into a CSV, takes the in-app JSON summary, and prints a
table (medians over --runs) with a comparison to a saved baseline.

  run.py --bin PATH --target pi4-1080p --scenarios flood-ascii,alt-redraw \
         --panes 1,4 --seconds 20 --runs 3 --out /tmp/stress \
         [--baseline base.json] [--save-baseline base.json] \
         [--budget budgets.json] [--display auto|wayland|x11|none]

Exit code: 1 when any run exceeds a budget (budgets.json, same file the app
reads), 2 when a run fails to start.
"""
import argparse, json, os, shutil, statistics, subprocess, sys, tempfile, time

HZ = os.sysconf("SC_CLK_TCK") if hasattr(os, "sysconf") else 100
ALL = ["flood-ascii", "flood-sgr", "wide-text", "scroll", "alt-redraw", "links",
       "resize", "many-panes", "idle", "mixed", "stream", "typing", "trickle", "blink",
       "unfocused", "minimized", "minimized-stream", "inspector"]
TABLE = [("app_cpu_pct", "cpu%"), ("main_thread_cpu_pct", "ui%"), ("paints_per_s", "paint/s"),
         ("draw_p50_ms", "draw p50"), ("draw_p95_ms", "draw p95"), ("pane_paint_p95_ms", "pane p95"),
         ("chunks_per_paint", "chunk/paint"),
         ("bytes_per_s", "B/s"), ("latency_p50_ms", "lat p50"), ("latency_p95_ms", "lat p95"), ("rss_peak_mb", "rss pk MB"),
         ("rss_per_pane_mb", "MB/pane"), ("wakeups_per_s", "wake/s"),
         ("main_thread_wakeups_per_s", "ui wake/s"),
         ("minflt_per_s", "flt/s")]
COMPARE = ["app_cpu_pct", "draw_p95_ms", "latency_p95_ms", "rss_peak_mb", "chunks_per_paint",
           "wakeups_per_s"]


def read(path):
    try:
        with open(path) as f:
            return f.read()
    except OSError:
        return ""


class Sampler:
    """Per-second CSV: app CPU per thread, RSS/HWM/PSS, system CPU, MemAvailable, swap, ctx, temp, clock, minor page faults."""

    def __init__(self, pid, path):
        self.pid, self.path, self.rows = pid, path, []
        self.prev = self.threads()
        self.sys_prev = self.sysstat()
        self.t_prev = time.time()
        self.ctx_prev = self.ctx()
        self.flt_prev = self.minflt()

    def minflt(self):
        s = read(f"/proc/{self.pid}/stat")
        return int(s.rsplit(")", 1)[1].split()[7]) if ")" in s else 0

    def threads(self):
        out = {}
        try:
            for tid in os.listdir(f"/proc/{self.pid}/task"):
                s = read(f"/proc/{self.pid}/task/{tid}/stat")
                if ")" not in s:
                    continue
                f = s.rsplit(")", 1)[1].split()
                out[int(tid)] = (s[s.index("(") + 1:s.rindex(")")], int(f[11]) + int(f[12]))
        except OSError:
            pass
        return out

    def ctx(self):
        total = 0
        for line in read(f"/proc/{self.pid}/status").splitlines():
            if "ctxt_switches" in line:
                total += int(line.split()[1])
        return total

    @staticmethod
    def sysstat():
        v = list(map(int, read("/proc/stat").split("\n")[0].split()[1:]))
        return sum(v), v[3] + v[4]

    def mem(self):
        d = {}
        for line in read(f"/proc/{self.pid}/status").splitlines():
            k, _, x = line.partition(":")
            d[k] = x.split()[0] if x.split() else "0"
        pss = 0
        for line in read(f"/proc/{self.pid}/smaps_rollup").splitlines():
            if line.startswith("Pss:"):
                pss = int(line.split()[1])
        mi = {}
        for line in read("/proc/meminfo").splitlines():
            k, _, x = line.partition(":")
            mi[k] = int(x.split()[0])
        return (int(d.get("VmRSS", 0)), int(d.get("VmHWM", 0)), pss,
                mi.get("MemAvailable", 0), mi.get("SwapTotal", 0) - mi.get("SwapFree", 0))

    def sample(self):
        now = time.time()
        dt = max(now - self.t_prev, 1e-3)
        cur = self.threads()
        per = {}
        for tid, (name, ticks) in cur.items():
            per[f"{name}/{tid}"] = (ticks - self.prev.get(tid, (name, 0))[1]) / HZ / dt * 100
        total = sum(per.values())
        main = per.get(f"{next((n for t, (n, _) in cur.items() if t == self.pid), '')}/{self.pid}", 0)
        sy = self.sysstat()
        busy = 100 * (1 - (sy[1] - self.sys_prev[1]) / max(1, sy[0] - self.sys_prev[0]))
        ctx = self.ctx()
        flt = self.minflt()
        rss, hwm, pss, avail, swap = self.mem()
        temp = read("/sys/class/thermal/thermal_zone0/temp").strip()
        mhz = read("/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq").strip()
        self.rows.append([round(now, 2), round(total, 1), round(main, 1), round(busy, 1), rss, hwm, pss,
                          avail, swap, round((ctx - self.ctx_prev) / dt, 1),
                          int(temp) / 1000 if temp else "", int(mhz) // 1000 if mhz else "",
                          round((flt - self.flt_prev) / dt, 1),
                          " ".join(f"{k}:{v:.0f}" for k, v in sorted(per.items()) if v >= 1)])
        self.prev, self.sys_prev, self.t_prev, self.ctx_prev, self.flt_prev = cur, sy, now, ctx, flt

    def write(self):
        with open(self.path, "w") as f:
            f.write("time,app_cpu,main_cpu,sys_cpu,rss_kb,hwm_kb,pss_kb,memavail_kb,swap_kb,ctx_per_s,temp_c,mhz,minflt_per_s,threads\n")
            for r in self.rows:
                f.write(",".join(map(str, r)) + "\n")

    def summary(self):
        if not self.rows:
            return {}
        pct = lambda xs, p: sorted(xs)[min(len(xs) - 1, int(len(xs) * p))]
        cpu = [r[1] for r in self.rows]
        sysc = [r[3] for r in self.rows]
        return {"sampler_cpu_median": statistics.median(cpu), "sampler_cpu_p95": pct(cpu, .95),
                "sampler_cpu_max": max(cpu), "sampler_sys_cpu_median": statistics.median(sysc),
                "sampler_memavail_min_mb": min(r[7] for r in self.rows) // 1024,
                "sampler_swap_max_mb": max(r[8] for r in self.rows) // 1024,
                "sampler_temp_max_c": max([r[10] for r in self.rows if r[10] != ""] or [0]),
                "sampler_mhz_min": min([r[11] for r in self.rows if r[11] != ""] or [0]),
                "minflt_per_s": statistics.median(r[12] for r in self.rows)}


class Display:
    def __init__(self, mode):
        self.procs, self.env = [], dict(os.environ)
        if mode == "none" or (mode == "auto" and (os.environ.get("WAYLAND_DISPLAY") or os.environ.get("DISPLAY"))):
            return
        if mode in ("auto", "wayland") and shutil.which("labwc"):
            rt = tempfile.mkdtemp(prefix="stress-rt-")
            os.chmod(rt, 0o700)
            cfg = tempfile.mkdtemp(prefix="stress-lw-")
            self.env.update(XDG_RUNTIME_DIR=rt, WLR_BACKENDS="headless", WLR_RENDERER="pixman",
                            WLR_HEADLESS_OUTPUTS="1", WLR_LIBINPUT_NO_DEVICES="1", WAYLAND_DISPLAY="wayland-stress")
            self.procs.append(subprocess.Popen(["labwc", "-C", cfg], env=self.env,
                                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
            for _ in range(50):
                if os.path.exists(os.path.join(rt, "wayland-stress")):
                    break
                time.sleep(0.1)
            return
        if shutil.which("Xvfb"):
            self.env["DISPLAY"] = ":97"
            self.procs.append(subprocess.Popen(["Xvfb", ":97", "-screen", "0", "1920x1080x24"],
                                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
            time.sleep(1.0)
            return
        sys.exit("no display: set WAYLAND_DISPLAY/DISPLAY or install labwc or Xvfb")

    def close(self):
        for p in self.procs:
            p.terminate()


def run_one(args, env, scenario, panes, index):
    seconds = args.seconds
    tag = f"{scenario}-p{panes}-r{index}"
    json_path = os.path.join(args.out, tag + ".json")
    cmd = [args.bin, "--bench", scenario, "--panes", str(panes), "--seconds", str(seconds),
           "--json", json_path, "--target", args.target]
    if args.budget:
        cmd += ["--budget", args.budget]
    if args.scrollback:
        cmd += ["--scrollback", str(args.scrollback)]
    cfg = tempfile.mkdtemp(prefix="stress-cfg-")
    os.chmod(cfg, 0o700)
    e = dict(env, CYPRESS_WORKSPACE_CONFIG_DIR=cfg)
    proc = subprocess.Popen(cmd, env=e, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    sampler = Sampler(proc.pid, os.path.join(args.out, tag + ".csv"))
    started = time.time()
    shot = False
    while proc.poll() is None and time.time() - started < seconds + 90:
        time.sleep(1.0)
        sampler.sample()
        if args.screenshot and not shot and time.time() - started > seconds / 2 + 3 and shutil.which("grim"):
            subprocess.run(["grim", os.path.join(args.out, tag + ".png")], env=e, capture_output=True)
            shot = True
    if proc.poll() is None:
        proc.kill()
    err = proc.stderr.read()
    sampler.write()
    shutil.rmtree(cfg, ignore_errors=True)
    if proc.returncode not in (0, 1) or not os.path.exists(json_path):
        print(f"FAILED {tag}: exit {proc.returncode}\n{err}", file=sys.stderr)
        return None
    result = json.load(open(json_path))
    result.update(sampler.summary())
    result["exit_code"] = proc.returncode
    return result


def median_of(runs):
    out = dict(runs[0])
    for k in runs[0]:
        vals = [r[k] for r in runs if isinstance(r.get(k), (int, float)) and not isinstance(r.get(k), bool)]
        if len(vals) == len(runs):
            out[k] = round(statistics.median(vals), 2)
    out["runs"] = len(runs)
    out["budget_violations"] = sorted({v for r in runs for v in r.get("budget_violations", [])})
    return out


def table(rows, baseline):
    head = ["scenario", "panes"] + [h for _, h in TABLE]
    lines = [head]
    for r in rows:
        lines.append([r["scenario"], str(r["panes"])] + [f"{r.get(k, 0):g}" for k, _ in TABLE])
        b = baseline.get(f'{r["scenario"]}@{r["panes"]}')
        if b:
            delta = []
            for k, _ in TABLE:
                if k in COMPARE and b.get(k):
                    delta.append(f"{(r[k] - b[k]) / b[k] * 100:+.0f}%")
                else:
                    delta.append("")
            lines.append(["  vs baseline", ""] + delta)
    widths = [max(len(l[i]) for l in lines) for i in range(len(head))]
    return "\n".join("  ".join(c.ljust(w) for c, w in zip(l, widths)) for l in lines)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--bin", required=True)
    ap.add_argument("--target", default="default", help="budget/baseline row set, e.g. pi4-1080p or desktop")
    ap.add_argument("--scenarios", default=",".join(s for s in ALL))
    ap.add_argument("--panes", default="1")
    ap.add_argument("--seconds", type=float, default=15)
    ap.add_argument("--runs", type=int, default=1)
    ap.add_argument("--out", default=os.path.join(tempfile.gettempdir(), "cypress-stress"))
    ap.add_argument("--baseline")
    ap.add_argument("--save-baseline")
    ap.add_argument("--budget")
    ap.add_argument("--scrollback", type=int)
    ap.add_argument("--screenshot", action="store_true", help="grim screenshot mid-run (Wayland)")
    ap.add_argument("--display", default="auto", choices=["auto", "wayland", "x11", "none"])
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    baseline = json.load(open(args.baseline)) if args.baseline and os.path.exists(args.baseline) else {}
    display = Display(args.display)
    results, failed, violated = [], False, False
    try:
        for scenario in args.scenarios.split(","):
            for panes in map(int, args.panes.split(",")):
                runs = []
                for i in range(args.runs):
                    r = run_one(args, display.env, scenario, panes, i + 1)
                    if r is None:
                        failed = True
                        continue
                    runs.append(r)
                if runs:
                    m = median_of(runs)
                    violated |= bool(m["budget_violations"])
                    results.append(m)
                    print(f"done {scenario} x{panes}: cpu {m['app_cpu_pct']}% draw p95 {m['draw_p95_ms']} ms rss pk {m['rss_peak_mb']} MB",
                          file=sys.stderr)
    finally:
        display.close()
    print(f"\ntarget={args.target} screen={results[0]['screen'] if results else '?'} "
          f"seconds={args.seconds} runs={args.runs} (medians)\n")
    print(table(results, baseline))
    for r in results:
        for v in r["budget_violations"]:
            print(f"BUDGET {r['scenario']}@{r['panes']}: {v}")
    summary = {f'{r["scenario"]}@{r["panes"]}': r for r in results}
    json.dump(summary, open(os.path.join(args.out, "results.json"), "w"), indent=1)
    if args.save_baseline:
        json.dump(summary, open(args.save_baseline, "w"), indent=1)
    sys.exit(2 if failed and not results else 1 if violated else 0)


if __name__ == "__main__":
    main()
