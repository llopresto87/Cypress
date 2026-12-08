#!/usr/bin/env python3
"""Derive budgets.json rows from measured medians (python3 standard library only).

  make_budgets.py --target pi4-1080p --results run1.json [run2.json ...] \
      [--merge budgets.json] > budgets.json

Each results file is the `--save-baseline` output of run.py ("scenario@panes"
-> medians). A budget is the measurement plus a margin, so it fails on a real
regression and not on noise:

  draw_p95_ms_max     measured * 1.5 + 1 ms
  rss_peak_mb_max     measured * 1.35 + 4 MB
  latency_p95_ms_max  measured * 1.6 + 10 ms          (only when probed)
  bytes_per_s_min     measured * 0.6                    (flood throughput)
  app_cpu_pct_max     measured * 1.3 + 3                (only below saturation:
                      a flood always saturates a core, so CPU is not a budget
                      there, throughput and draw time are)
  repaint_mismatch_px_max 0                           (when measured: a row
                      repaint left a pixel unlike a full repaint)
  idle: app_cpu_pct_max 1, ctx_switches_per_s_max 2     (event-driven at rest)

Wake-ups (context switches of every thread, see DEVELOPMENT.md) are goals at
rest and a regression bound elsewhere:

  idle, minimized, inspector  wakeups_per_s_max 1       (nothing runs)
  blink, unfocused   wakeups_per_s_max 6                 (two blink phases a
                      second, a timer pass and a frame callback each)
  minimized-stream   main_thread_wakeups_per_s_max 5 per pane (a hidden pane
                      wakes the UI at most four times a second)
  others below saturation  wakeups_per_s_max and
                      main_thread_wakeups_per_s_max measured * 1.3 + 2

Fluidity (what the user sees must not get slower):

  typing             latency_p95_ms_max measured * 1.25 + 1 ms (echo)
  paints_per_s_min   measured * 0.9 for typing, stream, mixed, scroll,
                      resize and alt-redraw (frame pacing)
"""
import argparse, json, sys


def row(r):
    out = {}
    if r["scenario"] == "idle":
        return {"app_cpu_pct_max": 1.0, "ctx_switches_per_s_max": 2.0, "wakeups_per_s_max": 1.0,
                "rss_peak_mb_max": round(r["rss_peak_mb"] * 1.35 + 4, 1)}
    if r.get("draw_p95_ms"):
        out["draw_p95_ms_max"] = round(r["draw_p95_ms"] * 1.5 + 1, 1)
    out["rss_peak_mb_max"] = round(r["rss_peak_mb"] * 1.35 + 4, 1)
    if r.get("repaint_mismatch_px") is not None:
        out["repaint_mismatch_px_max"] = 0
    if r.get("latency_p95_ms"):
        out["latency_p95_ms_max"] = round(r["latency_p95_ms"] * 1.6 + 10, 1)
    if r.get("app_cpu_pct", 0) < 90:
        out["app_cpu_pct_max"] = round(r["app_cpu_pct"] * 1.3 + 3, 1)
    elif r.get("bytes_per_s"):
        out["bytes_per_s_min"] = round(r["bytes_per_s"] * 0.6)
    scenario = r["scenario"]
    if scenario in ("minimized", "inspector"):
        out["wakeups_per_s_max"] = 1.0
    elif scenario in ("blink", "unfocused"):
        out["wakeups_per_s_max"] = 6.0
    elif scenario == "minimized-stream":
        out["main_thread_wakeups_per_s_max"] = 5.0 * r["panes"]
    elif r.get("app_cpu_pct", 0) < 90 and r.get("wakeups_per_s") is not None:
        out["wakeups_per_s_max"] = round(r["wakeups_per_s"] * 1.3 + 2, 1)
        out["main_thread_wakeups_per_s_max"] = round(r["main_thread_wakeups_per_s"] * 1.3 + 2, 1)
    if scenario == "typing" and r.get("latency_p95_ms"):
        out["latency_p95_ms_max"] = round(r["latency_p95_ms"] * 1.25 + 1, 1)
    if scenario in ("typing", "stream", "mixed", "scroll", "resize", "alt-redraw") and r.get("paints_per_s"):
        out["paints_per_s_min"] = round(r["paints_per_s"] * 0.9, 1)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--target", required=True)
    ap.add_argument("--results", nargs="+", required=True)
    ap.add_argument("--merge")
    args = ap.parse_args()
    budgets = json.load(open(args.merge)) if args.merge else {}
    rows = budgets.setdefault(args.target, {})
    for path in args.results:
        for key, r in json.load(open(path)).items():
            rows[key] = row(r)
    json.dump(budgets, sys.stdout, indent=1, sort_keys=True)
    print()


if __name__ == "__main__":
    main()
