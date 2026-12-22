"""The shared Xvfb UI driver of SPEC-0002 §6.11, and its keyboard oracle.

Every black-box scenario and the crawl run through this module, under
`workspace/scripts/test-ui-linux.sh <absolute binary> [scenario ...]`, which
refuses a desktop variable, makes the 0700 scratch directory, clears the
environment and removes the scratch on every exit path. Here:

- `Processes` starts every child in its own session and records its PID and
  start time; teardown signals exactly those PIDs and their process groups,
  SIGTERM then SIGKILL, and never matches a name.
- `Session` is one scenario: its own Xvfb (1440x900x24, `-nolisten tcp`, its
  own xauth cookie), Openbox, and the app, all on that display, with HOME,
  XDG_* and CYPRESS_WORKSPACE_CONFIG_DIR under the scratch directory. Its
  oracles, in the register's order: marker files, probe byte logs, `xsel`,
  `workspace.json`, `xwininfo`, pixels at points derived from the window
  origin read at run time. The app's two openers (the reader's
  open-externally control and the About page's link) start no host program:
  the session's `bin`, first on the app's PATH, holds an `xdg-open` that
  records the request in `logs/opened.log` and starts nothing, and the app is
  not started when its PATH resolves another one. The GTK file chooser's own
  context menu ("Open With File Manager", "Visit File") does not go through
  it: a scenario must not click there.
- `KeyboardOracle` decides "the keyboard reached console C": the typed command
  writes a per-scenario nonce to a marker named by the writing shell's PID
  (`~/<marker>.$$`, every console sharing one HOME) and that marker must hold
  exactly it; no other shell wrote the marker, every other observed console
  gained no byte, and every watched field's region is unchanged by a
  differential frame (KEYBOARD_ORACLE_FAILS_ON_A_LOST_OR_STRAY_KEY).

Consoles: a plain terminal (`open_console`) runs the fixture shell, `bash
--norc` with a fixed prompt and, where `unshare -n` works, no network. The
project console `open_project_console` opens runs the host's login shell
instead: it ignores the fixture shell, reads the host profile, keeps network
access and shows no fixture prompt, so its PID is not known to the driver. A
scenario that needs a controlled shell types into plain terminals.

`python3 driver.py run <scenario ...>` is the runner the script calls;
`python3 driver.py reap <pid file>` is the script's fallback when this
process itself was killed. Python 3 stdlib only.
"""
from __future__ import annotations

import os
import secrets
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import unittest
import select
from contextlib import contextmanager
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fixtures  # noqa: E402  (beside this file; the runner's path is its own)

GEOMETRY = (1440, 900, 24)
DESKTOP_VARIABLES = ("WAYLAND_DISPLAY", "DISPLAY")
# Window-relative points of the release layout on this display (Openbox
# frame, 1438x873 client), read from a screenshot of the running app. A
# scenario adds its own; a layout change moves them here, in one place.
POINTS = {
    "projects": (350, 29),          # top bar: Projects
    "project_open": (837, 304),     # Projects card: Open on the first row
    "search": (820, 29),            # top bar: Search in active plant
}
REGIONS = {
    "sidebar query": (13, 328, 174, 28),   # Search project page: the query field
}
TERM_GRACE = 3.0
DISPLAY_READY = 10.0    # seconds Xvfb has to report its display on -displayfd
OPENBOX_READY = 20.0    # seconds for each of Openbox's two readiness signals: a setup bound,
                        # not a scenario's timing guard (SPEC-0002 §5 Reliability, R76.9)


class RefusedEnvironment(SystemExit):
    """A desktop variable reached the driver: it starts nothing."""


def refuse_desktop(env: dict[str, str] | os._Environ) -> None:
    """UI_DRIVER_REFUSES_A_DESKTOP_VARIABLE, the driver's own copy of the
    script's check: any display it did not start is the owner's."""
    found = [name for name in DESKTOP_VARIABLES if name in env]
    if found:
        raise RefusedEnvironment(
            f"test-ui-linux: refusing to run with {', '.join(found)} set; the "
            "driver uses only the display it starts")


# ---------------------------------------------------------------- processes

def _stat(pid: int) -> list[str] | None:
    """The fields of /proc/<pid>/stat after the command name; None once gone."""
    try:
        return Path(f"/proc/{pid}/stat").read_text().rpartition(")")[2].split()
    except OSError:
        return None


def start_time(pid: int) -> str | None:
    """Field 22 of /proc/<pid>/stat, which tells a recorded process from a
    later one that reused its PID; None once the PID is gone."""
    fields = _stat(pid)
    return fields[19] if fields else None


def _signal_owned(pid: int, started: str, signum: int) -> None:
    """Signal a recorded process and, where it leads one, its process group,
    only while the PID still names the process recorded."""
    if start_time(pid) != started:
        return
    try:
        if os.getpgid(pid) == pid:
            os.killpg(pid, signum)
        else:
            os.kill(pid, signum)
    except ProcessLookupError:
        pass


def _alive(pid: int, started: str) -> bool:
    """The recorded process still runs (a zombie has already ended)."""
    fields = _stat(pid)
    return bool(fields) and fields[19] == started and fields[0] != "Z"


def _terminate(records: list[tuple[int, str]], wait) -> list[int]:
    """SIGTERM, a grace period, then SIGKILL, newest first; returns the PIDs
    that outlived both."""
    for pid, started in reversed(records):
        _signal_owned(pid, started, signal.SIGTERM)
    deadline = time.monotonic() + TERM_GRACE
    while time.monotonic() < deadline and any(_alive(*r) for r in records):
        wait()
        time.sleep(0.05)
    for pid, started in reversed(records):
        if _alive(pid, started):
            _signal_owned(pid, started, signal.SIGKILL)
    time.sleep(0.1)
    wait()
    return [pid for pid, started in records if _alive(pid, started)]


class Processes:
    """The ledger of every child the driver starts. The PID file lets the
    script stop them if this interpreter is killed before its teardown."""

    def __init__(self, ledger: Path):
        self.ledger = ledger
        self.children: list[tuple[subprocess.Popen, str]] = []

    def start(self, argv: list[str], env: dict[str, str], log: Path, **popen) -> subprocess.Popen:
        # An interrupt between the fork and the ledger line would leave a child
        # nobody records; it is held until the child is on the ledger.
        with _signals_held(), open(log, "ab") as out:
            child = subprocess.Popen(argv, env=env, stdin=subprocess.DEVNULL,
                                     stdout=out, stderr=subprocess.STDOUT,
                                     start_new_session=True, **popen)
            started = start_time(child.pid)
            if started is None:     # exited at once: nothing left to record
                child.wait()
                return child
            self.children.append((child, started))
            with open(self.ledger, "a") as ledger:
                ledger.write(f"{child.pid} {started} {Path(argv[0]).name}\n")
                ledger.flush()
                os.fsync(ledger.fileno())
        return child

    def stop_all(self) -> list[int]:
        records = [(child.pid, started) for child, started in self.children]
        if records:     # the audit line a run's evidence checks against
            print("test-ui-linux: stopping recorded PIDs "
                  + " ".join(f"{child.pid}:{Path(str(child.args[0])).name}"
                             for child, _ in self.children), file=sys.stderr)

        def wait():
            for child, _ in self.children:
                child.poll()
        survivors = _terminate(records, wait)
        self.children.clear()
        return survivors


def reap(ledger: Path) -> int:
    """The script's fallback: stop whatever the ledger records and still runs."""
    if not ledger.exists():
        return 0
    records = []
    for line in ledger.read_text().splitlines():
        pid, started, _name = line.split(" ", 2)
        records.append((int(pid), started))
    survivors = _terminate(records, lambda: None)
    if survivors:
        print(f"test-ui-linux: recorded PIDs survived SIGKILL: {survivors}", file=sys.stderr)
        return 1
    return 0


# ------------------------------------------------------------------ session

class Timeout(AssertionError):
    pass


def wait_for(predicate, timeout: float = 5.0, interval: float = 0.05, what: str = "condition"):
    deadline = time.monotonic() + timeout
    while True:
        value = predicate()
        if value:
            return value
        if time.monotonic() >= deadline:
            raise Timeout(f"timed out after {timeout}s waiting for {what}")
        time.sleep(interval)


class Session:
    """One scenario's private display, fixtures and app. Use as a context
    manager: leaving it, by any path, stops every process it started."""

    def __init__(self, *, shell_mode: str = "bracketed", projects: tuple[str, ...] = (),
                 workspace: dict | None = None):
        refuse_desktop(os.environ)
        self.root = Path(tempfile.mkdtemp(prefix="session-", dir=scratch()))
        self.dirs = {}
        for name in ("home", "config", "runtime", "xdg-config", "xdg-data",
                     "xdg-cache", "xdg-state", "bin", "plants", "logs"):
            path = self.root / name
            path.mkdir(mode=0o700, parents=True)
            self.dirs[name] = path
        self.home = self.dirs["home"]
        self.processes = Processes(scratch() / "pids")
        self.shell_mode = shell_mode
        self.plants = [fixtures.plant(self.dirs["plants"], name) for name in projects]
        fixtures.workspace_json(self.dirs["config"], self.plants, **(workspace or {}))
        self.display = None
        self.app = None
        self.env: dict[str, str] = {}

    # -- lifecycle

    def __enter__(self) -> "Session":
        try:
            self._start_display()
            self._start_app()
        except BaseException:
            self.close()
            raise
        return self

    def __exit__(self, *exc) -> None:
        self.close()

    def relaunch(self) -> None:
        """Close the app by the window manager (Alt+F4, which saves its layout),
        wait for its recorded PID to exit, and start it again on the same
        display, HOME, configuration and fixtures. Every process stays on the
        ledger, so teardown still stops exactly what was started."""
        if self.app.poll() is None:
            self.key("alt+F4")
            wait_for(lambda: self.app.poll() is not None, timeout=10, what="the app to exit")
        self._start_app()

    def close(self) -> None:
        survivors = self.processes.stop_all()
        if survivors:
            raise AssertionError(f"recorded PIDs survived teardown: {survivors}")

    def _base_env(self) -> dict[str, str]:
        d = self.dirs
        env = {
            "HOME": str(self.home), "LANG": "C.UTF-8", "TERM": "xterm-256color",
            "PATH": f"{d['bin']}:{os.environ['PATH']}",
            "XDG_RUNTIME_DIR": str(d["runtime"]), "XDG_CONFIG_HOME": str(d["xdg-config"]),
            "XDG_DATA_HOME": str(d["xdg-data"]), "XDG_CACHE_HOME": str(d["xdg-cache"]),
            "XDG_STATE_HOME": str(d["xdg-state"]),
            "XDG_DATA_DIRS": os.environ.get("XDG_DATA_DIRS", "/usr/share"),
            "CYPRESS_WORKSPACE_CONFIG_DIR": str(d["config"]),
        }
        if os.environ.get("LD_LIBRARY_PATH"):   # the binary's bundled X libraries
            env["LD_LIBRARY_PATH"] = os.environ["LD_LIBRARY_PATH"]
        return env

    def _start_display(self) -> None:
        """Xvfb on a display number nobody holds, with a cookie only this
        session's clients get; then Openbox on it, whose work area must be
        the whole GEOMETRY: every point in POINTS assumes the window FLTK
        fits to it, so a smaller one stops the run here, named, instead of
        failing every scenario somewhere else."""
        auth = self.root / "xauthority"
        cookie = secrets.token_hex(16)
        last = None
        for number in range(91, 191):
            if Path(f"/tmp/.X11-unix/X{number}").exists() or Path(f"/tmp/.X{number}-lock").exists():
                continue
            display = f":{number}"
            auth.write_bytes(b"")
            subprocess.run(["xauth", "-q", "-f", str(auth), "add", display, ".", cookie],
                           env={"PATH": os.environ["PATH"], "HOME": str(self.home)},
                           check=True, timeout=5)
            read, write = os.pipe()
            argv = ["Xvfb", display, *screen_args(),
                    "-nolisten", "tcp", "-auth", str(auth), "-displayfd", str(write)]
            self.processes.start(argv, {"PATH": os.environ["PATH"]},
                                 self.dirs["logs"] / "xvfb.log", pass_fds=(write,))
            os.close(write)
            # Written once the server accepts clients; nothing, or EOF, by the
            # deadline means this display number failed.
            ready = (os.read(read, 64) if select.select([read], [], [], DISPLAY_READY)[0]
                     else b"")
            os.close(read)
            if ready.strip() == display[1:].encode():
                self.display = display
                break
            last = (self.dirs["logs"] / "xvfb.log").read_text(errors="replace")[-400:]
            self.processes.stop_all()
        else:
            raise RuntimeError(f"no private display could be started: {last}")
        self.env = {**self._base_env(), "DISPLAY": self.display, "XAUTHORITY": str(auth)}
        refuse_wayland(self.env)
        self.processes.start(["openbox", "--sm-disable"], self.env, self.dirs["logs"] / "openbox.log")
        # Openbox publishes the EWMH desktop count once it manages the screen.
        wait_for(lambda: self._x(["xdotool", "get_num_desktops"], check=False)
                 .returncode == 0, timeout=OPENBOX_READY, what="openbox")
        area = wait_for(lambda: self._x(["xprop", "-root", "-notype", "_NET_WORKAREA"],
                                        check=False).stdout.decode().partition("=")[2],
                        timeout=OPENBOX_READY, what="openbox's work area").split(",")[:4]
        if [int(n) for n in area] != [0, 0, *GEOMETRY[:2]]:
            raise RuntimeError(
                f"the private display's work area is {','.join(n.strip() for n in area)}, "
                f"not 0,0,{GEOMETRY[0]},{GEOMETRY[1]}: Xvfb ({' '.join(screen_args())}) did "
                "not size its RandR output to the screen")

    def _start_app(self) -> None:
        network = unshare_works()
        shell = fixtures.fixture_shell(self.dirs["bin"], self.shell_mode, network)
        fixtures.probe_command(self.dirs["bin"], sys.executable, HERE / "probe.py")
        opener = fixtures.opener_stub(self.dirs["bin"], self.dirs["logs"] / "opened.log")
        env = {**self.env, "SHELL": str(shell), "FLTK_BACKEND": "x11"}
        found = shutil.which("xdg-open", path=env["PATH"])
        if found != str(opener):
            raise RuntimeError(
                f"refusing to start the app: its PATH resolves xdg-open to "
                f"{found}, not the driver's stub {opener}; a click could start a host "
                "program (APP_STARTS_A_PROGRAM_OUTSIDE_THE_LEDGER)")
        self.app = self.processes.start([binary()], env, self.dirs["logs"] / "app.log")
        try:
            self.window = wait_for(self._find_window, timeout=15, what="the app window")
        except Timeout as missing:
            raise Timeout(f"{missing}; windows on the display:\n{self.windows()}") from None
        time.sleep(0.5)

    # -- X helpers: every call carries this session's DISPLAY and cookie

    def _x(self, argv: list[str], check: bool = True, **kw) -> subprocess.CompletedProcess:
        refuse_wayland(self.env)
        return subprocess.run(argv, env=self.env, check=check, timeout=10,
                              capture_output=True, **kw)

    def _find_window(self) -> str | None:
        if self.app.poll() is not None:
            raise AssertionError(f"the app exited with {self.app.returncode}: "
                                 f"{(self.dirs['logs'] / 'app.log').read_text(errors='replace')[-800:]}")
        found = self._x(["xdotool", "search", "--onlyvisible", "--pid", str(self.app.pid)], check=False)
        ids = found.stdout.split()
        return ids[-1].decode() if ids else None

    def xdotool(self, *args, settle: float = 0.15) -> str:
        out = self._x(["xdotool", *map(str, args)]).stdout.decode()
        time.sleep(settle)
        return out

    def key(self, chord: str) -> None:
        self.xdotool("key", "--clearmodifiers", chord)

    def type(self, text: str) -> None:
        self.xdotool("type", "--delay", "15", text)

    def type_line(self, text: str) -> None:
        self.type(text)
        self.key("Return")

    def origin(self) -> tuple[int, int, int, int]:
        """The window's (x, y, width, height) on the root, read now."""
        values = dict(line.split("=", 1) for line in
                      self.xdotool("getwindowgeometry", "--shell", self.window, settle=0).split())
        return int(values["X"]), int(values["Y"]), int(values["WIDTH"]), int(values["HEIGHT"])

    def at(self, dx: int, dy: int) -> tuple[int, int]:
        """A root point from window-relative coordinates (negative from the far edge)."""
        x, y, width, height = self.origin()
        return x + (dx if dx >= 0 else width + dx), y + (dy if dy >= 0 else height + dy)

    def click(self, dx: int, dy: int, button: int = 1) -> None:
        x, y = self.at(dx, dy)
        self.xdotool("mousemove", x, y, "click", button, settle=0.25)

    def frame(self, region: tuple[int, int, int, int]) -> bytes:
        """Raw RGB of a window-relative (dx, dy, width, height) region."""
        x, y = self.at(region[0], region[1])
        return self._x(["import", "-silent", "-window", "root", "-crop",
                        f"{region[2]}x{region[3]}+{x}+{y}", "rgb:-"]).stdout

    def screenshot(self, path: Path) -> Path:
        self._x(["import", "-silent", "-window", "root", str(path)])
        return path

    def selection(self, which: str = "clipboard") -> str:
        flag = {"clipboard": "-b", "primary": "-p"}[which]
        return self._x(["xsel", flag, "-o"], check=False).stdout.decode(errors="replace")

    def windows(self) -> str:
        return self._x(["xwininfo", "-root", "-tree"]).stdout.decode(errors="replace")

    def workspace_json(self) -> str:
        return (self.dirs["config"] / "workspace.json").read_text()

    # -- consoles

    def prompts(self) -> set[int]:
        """PIDs of the fixture shells that have shown a prompt."""
        return {int(p.name.split("-", 1)[1]) for p in self.home.glob(".prompt-*")}

    def open_console(self, chord: str = "ctrl+shift+t") -> int:
        """Open a plain terminal with the chord and wait for its first prompt;
        returns its shell's PID, the `console` a keyboard oracle binds to."""
        before = self.prompts()
        self.key(chord)
        new = wait_for(lambda: self.prompts() - before, timeout=10, what="a new console prompt")
        return new.pop()

    def open_project_console(self) -> None:
        """Open the first registered project of the Projects card with its
        default Shell harness and wait for its window to settle. That harness
        runs the host's shell as a login shell, not SHELL: it is not the
        fixture shell, keeps network access and shows no fixture prompt (see
        the module docstring)."""
        self.click(*POINTS["projects"])
        self.click(*POINTS["project_open"])
        time.sleep(2)

    def start_probe(self, name: str, *options: str) -> Path:
        """Turn the console holding the keyboard into a byte-logging probe."""
        log = self.home / f"{name}.log"
        # The wrapper's absolute path: a project console's login shell may
        # rebuild PATH from the host profile.
        self.type_line(f"exec {self.dirs['bin'] / 'probe'} {log} {' '.join(options)}".rstrip())
        wait_for(log.exists, what=f"probe {name}")
        return log

    def marker(self, name: str) -> str | None:
        path = self.home / name
        return path.read_text() if path.exists() else None

    def keyboard_oracle(self, marker: str, *, console: int | None = None,
                        others: tuple[Path, ...] = (),
                        fields: dict[str, tuple[int, int, int, int]] | None = None) -> "KeyboardOracle":
        return KeyboardOracle(self, marker, console, others, fields or {})


class KeyboardOracle:
    """SPEC-0002 §6.11 `keyboard_oracle`. Created before the typing, it
    records every other console's probe log and every watched field's frame;
    `command` is what the scenario types into the console it means. The
    command writes the nonce to `~/<marker>.$$`, so each shell that runs it
    leaves its own file in the HOME all consoles share. `verify` fails unless
    the marker of `console` (the PID `open_console` returned) holds exactly the
    nonce, no other shell wrote one, and nothing else moved. Without `console`
    (a project console, whose shell the driver does not know) the one shell
    that wrote the nonce stands in for it."""

    def __init__(self, session: Session, marker: str, console: int | None,
                 others: tuple[Path, ...], fields: dict[str, tuple[int, int, int, int]]):
        self.session, self.marker, self.console = session, marker, console
        if self.written():
            raise ValueError(f"marker ~/{marker}.* exists before its command was typed")
        self.nonce = "N" + secrets.token_hex(3).upper()
        self.command = f"printf %s {self.nonce} > ~/{marker}.$$"
        self.others = {log: log.read_bytes() for log in others}
        self.fields = {name: (region, session.frame(region)) for name, region in fields.items()}

    def written(self) -> dict[int, str]:
        """{shell PID: content} of every `~/<marker>.<pid>` now present."""
        return {int(path.suffix[1:]): path.read_text(errors="replace")
                for path in self.session.home.glob(f"{self.marker}.*")
                if path.suffix[1:].isdigit()}

    def _target(self, written: dict[int, str]) -> int | None:
        if self.console is not None:
            return self.console
        return next((pid for pid, content in written.items() if content == self.nonce), None)

    def findings(self, timeout: float = 5.0) -> list[str]:
        found = []
        try:
            wait_for(lambda: self.written().get(self._target(self.written())) == self.nonce,
                     timeout=timeout, what="the nonce")
        except Timeout:
            target = self._target(self.written())
            found.append(f"marker ~/{self.marker}.{target if target is not None else '$$'} holds "
                         f"{self.written().get(target)!r}, not exactly {self.nonce!r}")
        time.sleep(0.3)     # a stray key's echo or redraw lands before the reads
        written = self.written()
        target = self._target(written)
        if target is not None or self.console is not None:
            strays = {pid: content for pid, content in written.items() if pid != target}
            if strays:
                found.append(f"marker ~/{self.marker} also written by shell(s) {strays!r}")
        for log, before in self.others.items():
            after = log.read_bytes()
            if after != before:
                found.append(f"console {log.stem} also received {after[len(before):]!r}")
        for name, (region, before) in self.fields.items():
            if self.session.frame(region) != before:
                found.append(f"the {name} region changed")
        return found

    def verify(self) -> None:
        found = self.findings()
        if found:
            raise AssertionError("keyboard oracle: " + "; ".join(found))


# ------------------------------------------------------------- environment

def refuse_wayland(env: dict[str, str]) -> None:
    """WAYLAND_DISPLAY unset and verified empty before every display run."""
    if env.get("WAYLAND_DISPLAY") is not None or "WAYLAND_DISPLAY" in os.environ:
        raise RefusedEnvironment("test-ui-linux: WAYLAND_DISPLAY appeared in a display run")


def scratch() -> Path:
    return Path(os.environ["CYPRESS_UI_SCRATCH"])


def binary() -> str:
    return os.environ["CYPRESS_UI_BINARY"]


_SCREEN: list[list[str]] = []


def screen_args() -> list[str]:
    """Xvfb's screen options, probed once. Xvfb 26 sizes its RandR output
    1280x1024 whatever `-screen` says unless `-crtcs` sizes the CRTC, and
    Openbox publishes that output as the work area FLTK fits a window to;
    an Xvfb without the option has one output the size of the screen."""
    if not _SCREEN:
        size = "x".join(map(str, GEOMETRY[:2]))
        usage = subprocess.run(["Xvfb", "-help"], env={"PATH": os.environ["PATH"]},
                               capture_output=True, text=True, timeout=5)
        crtcs = ["-crtcs", f"1@{size}"] if "-crtcs" in usage.stdout + usage.stderr else []
        _SCREEN.append(["-screen", "0", "x".join(map(str, GEOMETRY)), *crtcs])
    return _SCREEN[0]


_UNSHARE: list[bool] = []


def unshare_works() -> bool:
    """Whether consoles can run without network (`unshare -n`), probed once."""
    if not _UNSHARE:
        ok = shutil.which("unshare") is not None and subprocess.run(
            ["unshare", "--map-current-user", "--net", "true"], env={"PATH": os.environ["PATH"]},
            capture_output=True, timeout=5).returncode == 0
        if not ok:
            print("test-ui-linux: unshare -n unavailable; consoles keep the network",
                  file=sys.stderr)
        _UNSHARE.append(ok)
    return _UNSHARE[0]


# ----------------------------------------------------------------- scenarios

class Smoke(unittest.TestCase):
    """The driver's own gate: the built release starts on the private display
    and a command typed into its first console writes its marker."""

    def test_smoke(self):
        with Session() as session:
            console = session.open_console()
            oracle = session.keyboard_oracle("SMOKE1", console=console)
            session.type_line(oracle.command)
            oracle.verify()


_HELD = {"depth": 0, "signal": None}


def _interrupt(signum, frame):
    # Teardown must not be cut short by a second signal; it has its own timeouts.
    for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(sig, signal.SIG_IGN)
    if _HELD["depth"]:
        _HELD["signal"] = signum
        return
    raise KeyboardInterrupt(f"signal {signum}")


@contextmanager
def _signals_held():
    """Hold the interrupt over a section that must finish (a child started and
    recorded), then raise it. Python-level, not `pthread_sigmask`: a blocked
    mask is inherited across exec, and Xvfb, Openbox and the app would start
    deaf to the SIGTERM of their own teardown."""
    _HELD["depth"] += 1
    try:
        yield
    finally:
        _HELD["depth"] -= 1
        if not _HELD["depth"] and _HELD["signal"] is not None:
            raise KeyboardInterrupt(f"signal {_HELD['signal']}")


def run(names: list[str]) -> int:
    refuse_desktop(os.environ)
    # Installed explicitly: a driver started in the background inherits an
    # ignored SIGINT and would otherwise never tear down on it.
    for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(sig, _interrupt)
    loader = unittest.TestLoader()
    if not names:
        suite = loader.discover(str(HERE), pattern="test*.py", top_level_dir=str(HERE))
    else:
        suite = unittest.TestSuite(
            loader.loadTestsFromTestCase(Smoke) if name == "smoke"
            else loader.loadTestsFromName(name) for name in names)
    try:
        result = unittest.TextTestRunner(verbosity=2, stream=sys.stdout).run(suite)
    except KeyboardInterrupt:
        print("test-ui-linux: interrupted; the session's processes were stopped",
              file=sys.stderr)
        return 130
    if result.testsRun == 0:
        print("test-ui-linux: no scenario ran", file=sys.stderr)
        return 1
    return 0 if result.wasSuccessful() else 1


def main(argv: list[str]) -> int:
    # Scenario modules `import driver`: make that this module, not a second
    # copy with its own state.
    sys.modules.setdefault("driver", sys.modules[__name__])
    if argv[:1] == ["reap"] and len(argv) == 2:
        return reap(Path(argv[1]))
    if argv[:1] == ["run"]:
        return run(argv[1:])
    print("usage: driver.py run [scenario ...] | driver.py reap <pid file>", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
