"""The byte-logging PTY probe of SPEC-0002 §6.11.

Run inside a Workspace console (`exec probe <log> [options]` at the fixture
shell's prompt, `probe` being the wrapper the driver puts on the consoles'
PATH). It reads its terminal raw, with ICANON and ECHO off, and appends every
input byte to <log> as it arrives, so a scenario can assert the exact bytes
the console received. Optional terminal modes and output:

  --modes 1000,1006,1004,2004   turn these DEC private modes on (CSI ? N h)
  --tick SECONDS                print a numbered line every SECONDS
  --osc52 TEXT                  emit one OSC 52 clipboard write of TEXT
  --emit FILE                   write what a scenario arms in FILE (below)

The emitter (SPEC-0002 §10, the OSC 52 rows): a scenario arms it by
creating FILE (atomically, by rename) holding JSON `{"on": "now" | "input",
"steps": [[seconds, base64 of bytes], ...]}`. On "now" at once, on "input"
when the next input arrives (after logging it), the probe deletes FILE and
writes each step's bytes, in one write each, `seconds` after the trigger,
appending "<time.monotonic()> <step index>" to FILE.times after each write.
FILE is polled every 5 ms.

The log exists, empty, once the modes are set: a scenario waits for it before
typing. Python 3 stdlib only.
"""
from __future__ import annotations

import argparse
import base64
import json
import os
import select
import sys
import termios
import time
import tty


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="probe")
    parser.add_argument("log")
    parser.add_argument("--modes", default="")
    parser.add_argument("--tick", type=float, default=0.0)
    parser.add_argument("--osc52", default=None)
    parser.add_argument("--emit", default=None)
    args = parser.parse_args(argv)
    modes = [int(mode) for mode in args.modes.split(",") if mode]

    stdin, stdout = sys.stdin.fileno(), sys.stdout.fileno()
    saved = termios.tcgetattr(stdin)
    tty.setraw(stdin)
    try:
        for mode in modes:
            os.write(stdout, f"\x1b[?{mode}h".encode())
        if args.osc52 is not None:
            payload = base64.b64encode(args.osc52.encode()).decode()
            os.write(stdout, f"\x1b]52;c;{payload}\x07".encode())
        # Created only now, so its existence says the modes are on.
        log = os.open(args.log, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o600)
        ticks, next_tick = 0, time.monotonic() + args.tick
        on_input = None
        while True:
            timeout = max(0.0, next_tick - time.monotonic()) if args.tick else None
            if args.emit:
                timeout = 0.005 if timeout is None else min(timeout, 0.005)
            ready, _, _ = select.select([stdin], [], [], timeout)
            if ready:
                data = os.read(stdin, 4096)
                if not data:        # the console closed its end
                    return 0
                os.write(log, data)
                if on_input is not None:
                    emit(stdout, args.emit, on_input)
                    on_input = None
            if args.emit and os.path.exists(args.emit):
                with open(args.emit) as armed:
                    plan = json.load(armed)
                os.unlink(args.emit)
                if plan["on"] == "input":
                    on_input = plan["steps"]
                else:
                    emit(stdout, args.emit, plan["steps"])
            if args.tick and time.monotonic() >= next_tick:
                ticks += 1
                os.write(stdout, f"tick {ticks}\r\n".encode())
                next_tick += args.tick
    finally:
        for mode in reversed(modes):
            os.write(stdout, f"\x1b[?{mode}l".encode())
        termios.tcsetattr(stdin, termios.TCSAFLUSH, saved)


def emit(stdout: int, armed: str, steps: list) -> None:
    """Write each step's bytes at its offset from now, logging each write."""
    start = time.monotonic()
    for index, (seconds, data) in enumerate(steps):
        time.sleep(max(0.0, start + seconds - time.monotonic()))
        os.write(stdout, base64.b64decode(data))
        with open(armed + ".times", "a") as times:
            times.write(f"{time.monotonic():.6f} {index}\n")


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
