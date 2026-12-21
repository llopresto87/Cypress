"""Synthetic fixtures for the Workspace black-box scenarios (SPEC-0002 §6.11).

Everything here writes under the driver's private scratch directory and uses
invented names only (the owner's working agreement: never a name from a real
project). Four kinds of fixture:

- `plant`: an orchard-demo style plant (`.cypress/seed.json`, the four
  `docs/graph` folders, one source file);
- `workspace_json`: a pre-seeded `workspace.json`, mode 0600, registering
  plants by the identity the app checks (device, inode, birth time), because
  the release build ignores `CYPRESS_WORKSPACE_TEST_PICK_FOLDER`;
- `fixture_shell` and `probe_command`: the consoles' `SHELL`, which is
  `bash --norc` (no network where `unshare -n` works), and the `probe`
  wrapper a console `exec`s to become a byte-logging pane;
- `opener_stub`: the `xdg-open` the app finds, which records what it was asked
  to open and starts nothing.

Python 3 stdlib only.
"""
from __future__ import annotations

import json
import os
import shlex
import subprocess
from collections.abc import Sequence
from pathlib import Path

# The shell modes of §6.11 `fixtures.shell_modes`. `bracketed` is bash as it
# is (bracketed paste on at every prompt); `ordinary` turns it off through an
# INPUTRC fixture file; `line_reader` runs bash without readline.
SHELL_MODES = ("bracketed", "ordinary", "line_reader")
PROMPT = "fixture$ "
PROMPT_MARK = ': > "$HOME/.prompt-$$"'


def plant(root: Path, name: str = "orchard-demo") -> Path:
    """A synthetic plant at root/name; returns its canonical path."""
    folder = root / name
    for sub in ("specs", "decisions", "runbooks", "plans"):
        (folder / "docs" / "graph" / sub).mkdir(parents=True, exist_ok=True)
    (folder / ".cypress").mkdir(exist_ok=True)
    (folder / ".cypress" / "seed.json").write_text('{"seed":"cypress"}\n')
    (folder / "docs" / "graph" / "specs" / "SPEC-0001-orchard-irrigation.md").write_text(
        "---\nstatus: draft\n---\n\n# SPEC-0001: orchard irrigation\n\n"
        "## 4. Contracts\n\n### Contract: VALVE_OPENS_AT_DAWN\n")
    (folder / "src").mkdir(exist_ok=True)
    (folder / "src" / "irrigation.py").write_text(
        'def valve_schedule(dawn):\n    return [dawn]\n')
    return folder.resolve()


def _identity(folder: Path) -> dict:
    """The saved identity the app compares on load (`registry::saved_identity`):
    device, inode and birth time. A record without a birth time is dropped as
    stale, so the fixture refuses rather than writing one."""
    info = os.stat(folder)
    out = subprocess.run(["stat", "-c", "%W %.9W", str(folder)], check=True,
                         capture_output=True, text=True, timeout=5).stdout.split()
    seconds = int(out[0])
    if seconds <= 0:
        raise RuntimeError(f"{folder}: the filesystem reports no birth time")
    fraction = out[1].replace(",", ".").partition(".")[2].ljust(9, "0")[:9]
    return {"device": info.st_dev, "inode": info.st_ino,
            "created_seconds": seconds, "created_nanos": int(fraction)}


def workspace_json(config_dir: Path, projects: Sequence[Path] = (), **extra) -> Path:
    """Write config_dir/workspace.json (mode 0600) registering `projects`.
    Version 2 carries no layout, so the app starts its default layout rather
    than a damaged one; `extra` adds top-level keys (appearance, shortcuts)."""
    document = {"version": 2,
                "projects": [{"path": str(p), **_identity(p)} for p in projects],
                **extra}
    path = config_dir / "workspace.json"
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    with os.fdopen(fd, "w") as handle:
        json.dump(document, handle)
    os.chmod(path, 0o600)
    return path


def _script(path: Path, body: str) -> Path:
    path.write_text("#!/bin/sh\n" + body)
    path.chmod(0o700)
    return path


def fixture_shell(bin_dir: Path, mode: str, isolate_network: bool) -> Path:
    """The consoles' SHELL for one shell mode: bash --norc with the fixed
    prompt, under `unshare -n` when available. `unshare` execs bash without
    forking, so the console's PID is bash's. Login-path adoption runs the same
    script with `-l -i -c`, which `--noprofile` keeps off the host's profile."""
    if mode not in SHELL_MODES:
        raise ValueError(f"unknown shell mode {mode!r}; expected one of {SHELL_MODES}")
    inputrc = bin_dir / f"inputrc-{mode}"
    inputrc.write_text("set enable-bracketed-paste off\n" if mode == "ordinary" else "")
    editing = " --noediting" if mode == "line_reader" else ""
    unshare = "unshare --map-current-user --net " if isolate_network else ""
    # Each prompt touches $HOME/.prompt-<shell pid>: the driver's sign that a
    # console is ready for typing, and which shell it is.
    return _script(bin_dir / "fixture-shell",
                   f"PS1={shlex.quote(PROMPT)} INPUTRC={shlex.quote(str(inputrc))}\n"
                   f"PROMPT_COMMAND={shlex.quote(PROMPT_MARK)}\n"
                   "export PS1 INPUTRC PROMPT_COMMAND\n"
                   f'exec {unshare}/bin/bash --norc --noprofile{editing} "$@"\n')


def probe_command(bin_dir: Path, python: str, probe: Path) -> Path:
    """A `probe` wrapper on the consoles' PATH, so a scenario types a short
    `exec probe <log>` instead of two absolute paths."""
    return _script(bin_dir / "probe",
                   f'exec {shlex.quote(python)} -I {shlex.quote(str(probe))} "$@"\n')


def opener_stub(bin_dir: Path, log: Path) -> Path:
    """The session's `xdg-open` (§6.11 `openers`): it appends its arguments,
    shell-quoted, to `log` as one line (bash's %q keeps a newline inside an
    argument on it) and starts nothing."""
    record = f'line=$(printf " %q" "$@"); printf "%s\\n" "${{line# }}" >> {shlex.quote(str(log))}'
    return _script(bin_dir / "xdg-open",
                   f'exec /bin/bash -c {shlex.quote(record)} xdg-open "$@"\n')
