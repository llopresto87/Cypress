#!/usr/bin/env python3
"""cycle-export.py — the git-free part of the cycle's state, as one bounded JSON
document, for a reader that must not run a plant's code (SPEC-0027).

The CYPRESS Workspace shows a plant's plan and batch record. `cycle.py` is the
one decision code for what they hold; it also loads the plant's own engine,
runs git and follows paths a record supplies, so the workspace cannot call it
against a plant it does not trust. This tool runs the same `Cycle` decisions
(`ruling_hold`, `question_state`, `review_holds`, `_parse_plan`, `_parse_record`,
`_parse_questions`) over text it reads itself, and says "unavailable" for every
status that needs more, instead of approximating it.

Usage (run it from the seed, never from a copy inside the plant it reads):
  python3 -I tools/cycle-export.py --plant ROOT --unit UNIT [--plan docs/graph/plans/NAME.md]

What it does, and does not:
  - reads under ROOT only, each file through descriptors opened without
    following a symlink (a component that is one is refused), regular files
    only, each read capped, the whole read budgeted; a path a record supplies
    must be a clean relative path or it is reported `refused` and never opened;
  - reads the plan, `<plan dir>/<unit>/batch-record.txt`, the unit's
    `questions/batch-*.md`, the ledger-form increment files the plan's §9 index
    names, and the files the batch record hashes (to compare the hash only);
  - reads the plan's engine from the seed beside this tool, never the plant's;
  - writes nothing, spawns nothing (every subprocess entry point is replaced by
    one that raises), uses no network, imports no plant code;
  - prints one JSON object on stdout, at most MAX_JSON bytes; a document that
    does not fit is cut and says so in `truncated`.
Exit 0 with the document; 2 with one stderr line `cycle-export: <reason>` and
nothing on stdout (an unreadable, oversized, malformed or escaping input).

Statuses it reports come from cycle.py's own methods, so they cannot differ
from the report's. Statuses that need git, the plant's specs and build sheets, or
brief.py are listed under `unavailable` with the reason, and no field stands in
for them.
"""

import argparse
import importlib.util
import json
import os
import posixpath
import re
import stat
import subprocess
import sys
from pathlib import Path, PurePosixPath

HERE = Path(__file__).resolve().parent
SCHEMA = "cypress.cycle-export/1"
MAX_JSON = 256 * 1024
MAX_PLAN = 4 * 1024 * 1024
MAX_FILE = 1024 * 1024
MAX_RED_FILE = 8 * 1024 * 1024
MAX_BUDGET = 24 * 1024 * 1024
MAX_QUESTION_FILES = 64
MAX_INCREMENTS = 512
MAX_TEXT = 400
ENGINE = next((p for p in (HERE / "templates" / "knowledge-graph" / "grill-lint.py",
                           HERE.parent / "templates" / "knowledge-graph" / "grill-lint.py") if p.is_file()), None)

UNAVAILABLE = {
    "landed": "needs git: whether an increment's contracts appear in a green commit subject",
    "ready": "needs git: a batch is ready only when what it depends on has landed",
    "in_flight": "needs git and the spawn log: a spawn is in flight until its increment lands",
    "waits": "needs git: a wait is a file shared with a live lane, and a lane ends when its GREEN lands",
    "expected_red": "needs git: a RED's tests stay expected only until its GREEN lands; `red.tests` lists what the record names",
    "red_hash_watch": "needs git: cycle.py compares a RED file's hash only while its lane is live; `red.files[].state` is the plain comparison",
    "design_readiness": "needs the plant's specs, build sheets and brief.py, which this export does not read or run",
    "acceptance": "needs git: an accepted revision is compared with the files' history",
    "usage": "not read: token usage is session-metrics.py's, which is not bounded",
}


class Refusal(Exception):
    pass


def _forbidden(*_a, **_k):
    raise Refusal("a subprocess was requested; this tool spawns nothing")


def _load(name: str, path: Path):
    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class Reader:
    """Reads under one root, never through a symlink, within a byte budget."""

    def __init__(self, root: Path):
        self.root = root
        self.spent = 0
        self.nofollow = hasattr(os, "O_NOFOLLOW") and os.open in os.supports_dir_fd

    @staticmethod
    def clean(rel: str) -> list[str]:
        if not isinstance(rel, str) or not rel or len(rel) > 1024 or "\0" in rel or "\\" in rel \
                or rel.startswith("/") or re.match(r"^[A-Za-z]:", rel):
            raise Refusal(f"{rel[:80]!r}: not a clean relative path")
        parts = rel.split("/")
        if any(p in ("", ".", "..") or len(p) > 255 for p in parts):
            raise Refusal(f"{rel[:80]!r}: not a clean relative path")
        return parts

    def _open(self, parts: list[str], directory: bool) -> int:
        """A descriptor on root/parts, every component opened without following a symlink."""
        if self.nofollow:
            fd = os.open(self.root, os.O_RDONLY | os.O_DIRECTORY)
            try:
                for i, part in enumerate(parts):
                    last = i == len(parts) - 1
                    flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC | (
                        os.O_DIRECTORY if (directory or not last) else os.O_NONBLOCK)
                    inner = os.open(part, flags, dir_fd=fd)
                    os.close(fd)
                    fd = inner
            except BaseException:
                os.close(fd)
                raise
            return fd
        # No descriptor-relative calls (Windows): refuse a link or reparse point at each step.
        path = self.root
        for part in parts:
            path = path / part
            st = os.lstat(path)
            if stat.S_ISLNK(st.st_mode) or getattr(st, "st_file_attributes", 0) & 0x400:
                raise OSError(0, "a link is not read")
        return os.open(path, os.O_RDONLY | (os.O_DIRECTORY if directory else 0) | getattr(os, "O_BINARY", 0))

    def _take(self, n: int):
        self.spent += n
        if self.spent > MAX_BUDGET:
            raise Refusal(f"the plant's files read exceed the {MAX_BUDGET} byte budget")

    def read(self, parts: list[str], cap: int, shown: str) -> bytes | None:
        """The file's bytes, None when it is absent; a refusal for a link, a non-regular
        file, or more than `cap` bytes."""
        try:
            fd = self._open(parts, False)
        except FileNotFoundError:
            return None
        except OSError as e:
            raise Refusal(f"{shown}: not read ({e.strerror or e})")
        try:
            st = os.fstat(fd)
            if not stat.S_ISREG(st.st_mode):
                raise Refusal(f"{shown}: not a regular file")
            if st.st_size > cap:
                raise Refusal(f"{shown}: {st.st_size} bytes, more than the {cap} byte limit")
            self._take(st.st_size)
            chunks, left = [], cap + 1
            while left > 0:
                chunk = os.read(fd, min(65536, left))
                if not chunk:
                    break
                chunks.append(chunk)
                left -= len(chunk)
            data = b"".join(chunks)
            if len(data) > cap:
                raise Refusal(f"{shown}: grew past the {cap} byte limit while read")
            return data
        finally:
            os.close(fd)

    def file_hash(self, rel: str) -> str:
        """`<64 hex>`, or `missing`, `refused` (not a clean path, a link, not regular) or
        `unreadable`/`too-large`: the state of a file the record hashed, never its content."""
        import hashlib
        try:
            parts = self.clean(rel)
        except Refusal:
            return "refused"
        try:
            fd = self._open(parts, False)
        except FileNotFoundError:
            return "missing"
        except NotADirectoryError:
            return "refused"
        except OSError:
            return "refused"
        try:
            st = os.fstat(fd)
            if not stat.S_ISREG(st.st_mode):
                return "refused"
            if st.st_size > MAX_RED_FILE:
                return "too-large"
            self._take(st.st_size)
            h, left = hashlib.sha256(), st.st_size
            while left > 0:
                chunk = os.read(fd, min(65536, left))
                if not chunk:
                    break
                h.update(chunk)
                left -= len(chunk)
            return h.hexdigest()
        except OSError:
            return "unreadable"
        finally:
            os.close(fd)

    def names(self, parts: list[str]) -> list[str]:
        try:
            fd = self._open(parts, True)
        except FileNotFoundError:
            return []
        except OSError as e:
            raise Refusal(f"{'/'.join(parts)}: not listed ({e.strerror or e})")
        try:
            return sorted(os.listdir(fd))
        finally:
            os.close(fd)


def confined_path(reader: Reader):
    """A path class for the plan engine: lexical (the plant is only ever opened by `reader`,
    never through a link), reading only through it. Relative to the plant root."""

    class P(PurePosixPath):
        def resolve(self, strict=False):
            out: list[str] = []
            for part in self.parts:
                if part == "..":
                    out.append("..") if (not out or out[-1] == "..") else out.pop()
                elif part not in (".", ""):
                    out.append(part)
            return type(self)(*out)

        def is_dir(self):
            # The engine lists the ledger directory only to report unindexed files as lint
            # errors, which cycle.py's decisions never read; this export lists nothing it
            # was not asked to.
            return False

        def is_file(self):
            try:
                return reader.read(Reader.clean(str(self)), MAX_FILE, str(self)) is not None
            except Refusal:
                return False

        def read_text(self, encoding="utf-8", errors="strict"):
            data = reader.read(Reader.clean(str(self)), MAX_FILE, str(self))
            if data is None:
                raise FileNotFoundError(str(self))
            return data.decode(encoding, errors)

    return P


def clip(text, limit=MAX_TEXT):
    text = "" if text is None else str(text)
    return text if len(text) <= limit else text[:limit - 1] + "…"


def build(root: Path, plan_rel: str, unit: str) -> dict:
    cyc_mod = _load("cypress_cycle", HERE / "cycle.py")
    if ENGINE is None:
        raise Refusal("the seed's grill-lint engine was not found beside this tool")
    # Anything that could run a program is replaced before a byte of the plant is read.
    for mod in (subprocess, cyc_mod.subprocess):
        for name in ("run", "Popen", "call", "check_call", "check_output"):
            setattr(mod, name, _forbidden)
    reader = Reader(root)
    plan_parts = Reader.clean(plan_rel)
    if len(plan_parts) != 4 or plan_parts[:3] != ["docs", "graph", "plans"] or not plan_parts[3].endswith(".md"):
        raise Refusal(f"--plan {plan_rel!r}: docs/graph/plans/<name>.md")
    if "/" in unit or unit in ("", ".", "..") or "\0" in unit or "\\" in unit or len(unit) > 255:
        raise Refusal(f"--unit {unit!r}: one directory name under the plan's directory")

    P = confined_path(reader)
    plan = P(*plan_parts)
    plan_bytes = reader.read(plan_parts, MAX_PLAN, plan_rel)
    if plan_bytes is None:
        raise Refusal(f"{plan_rel}: no plan")

    cyc = cyc_mod.Cycle.__new__(cyc_mod.Cycle)
    cyc.plan = plan
    cyc.top = root
    cyc.unit_dir = plan.parent / unit
    cyc.record_path = cyc.unit_dir / "batch-record.txt"
    cyc.rel = lambda p: str(p)
    try:
        cyc.gl, cyc.older_engine = cyc_mod.grill_lint(cyc.rel, engines=[ENGINE])
        cyc._parse_plan(plan_bytes.decode("utf-8", "replace"))
        cyc._blank_record()
        record_parts = [*plan_parts[:3], unit, "batch-record.txt"]
        record = reader.read(record_parts, MAX_FILE, "/".join(record_parts))
        if record is not None:
            try:
                text = record.decode("utf-8")
            except UnicodeDecodeError as e:
                raise cyc_mod.Refusal(f"{'/'.join(record_parts)}: not valid UTF-8 (byte {e.start})")
            cyc._parse_record(text, "/".join(record_parts))
        files = []
        qparts = [*plan_parts[:3], unit, "questions"]
        names = [n for n in reader.names(qparts) if re.fullmatch(r"batch-.*\.md", n)]
        if len(names) > MAX_QUESTION_FILES:
            raise cyc_mod.Refusal(f"{'/'.join(qparts)}: {len(names)} question files, more than {MAX_QUESTION_FILES}")
        names.sort(key=lambda n: (int(m.group(1)) if (m := re.search(r"(\d+)", Path(n).stem)) else 0, n))
        for n in names:
            data = reader.read([*qparts, n], MAX_FILE, "/".join([*qparts, n]))
            if data is not None:
                files.append((n, data.decode("utf-8", "replace")))
        cyc._parse_questions(files)
    except cyc_mod.Refusal as e:
        raise Refusal(str(e))
    cyc.committed, cyc.unknown = set(), list(cyc.order)     # git is not read; nothing below uses either

    unruled, holding, unattributed = cyc.question_state()

    def public_id(value):
        return int(value) if isinstance(value, str) and value.isdecimal() else value

    incs = []
    for n in sorted(cyc.order, key=cyc.order.get):
        reds = []
        for path, want in sorted(cyc.red.get(n, {}).items()):
            now = reader.file_hash(path)
            state = "match" if now == want else (
                now if now in ("missing", "refused", "too-large", "unreadable") else "mismatch")
            reds.append({"path": clip(path, 300), "recorded": want[:12], "now": now[:12], "state": state})
        design = cyc.design.get(n)
        incs.append({
            "number": public_id(n), "title": clip(cyc.inc_blocks[n][0]), "phase": cyc.phase[n],
            "depends_on": [public_id(dep) for dep in cyc.deps[n]], "contracts": sorted(cyc.contracts[n]),
            "red": {"recorded": n in cyc.recorded(), "wrong_reason": clip(cyc.wrong.get(n)) or None,
                    "tests": sorted(clip(t) for t in cyc.tests.get(n, ())), "files": reds},
            "ruling_hold": clip(cyc.ruling_hold(n, holding)) or None,
            "tip_failures": sorted(clip(t) for fn, t in cyc.fails if fn == n),
            "design_line": None if design is None else {
                "recorded": True, "challenge_recorded": bool(design["challenge"]),
                "resolution_recorded": bool(design["resolution"])},
            "reviews": [{"spawn": clip(r["spawn"]), "role": r["role"], "verdict": r["verdict"],
                         "causes": r["causes"]} for r in cyc.reviews if r["increment"] == n],
            "review_holds": [clip(h) for h in cyc.review_holds(n)],
        })
    doc = {
        "schema": SCHEMA, "plan": plan_rel, "unit": unit,
        "engine": str(ENGINE.relative_to(HERE.parent)) if HERE.parent in ENGINE.parents else ENGINE.name,
        "design_floor": public_id(cyc.design_floor), "increment_count": len(incs),
        "increments": incs,
        "questions": {
            "unruled": [{"id": e["id"], "file": e["file"], "provisional": e["provisional"]} for e in unruled],
            "unattributed": [e["id"] for e in unattributed],
        },
        "not_run": sorted(clip(t) for t in cyc.not_run),
        "unavailable": UNAVAILABLE,
        "truncated": None,
        "limits": {"max_json_bytes": MAX_JSON, "max_plan_bytes": MAX_PLAN, "max_file_bytes": MAX_FILE,
                   "max_read_budget_bytes": MAX_BUDGET, "max_increments": MAX_INCREMENTS},
    }
    return fit(doc)


def fit(doc: dict) -> dict:
    """Cut the document to MAX_JSON, saying what was cut. The cut is a defined sequence:
    per-increment lists become counts, then increments beyond MAX_INCREMENTS, then (last
    resort) every increment but its number, phase and ruling hold."""
    def size(d):
        return len(json.dumps(d, ensure_ascii=False, separators=(",", ":")).encode("utf-8"))

    if len(doc["increments"]) > MAX_INCREMENTS:
        doc["truncated"] = {"reason": "increment-count", "kept": MAX_INCREMENTS,
                            "omitted": len(doc["increments"]) - MAX_INCREMENTS}
        doc["increments"] = doc["increments"][:MAX_INCREMENTS]
    if size(doc) > MAX_JSON:
        for inc in doc["increments"]:
            inc["red"] = {"recorded": inc["red"]["recorded"], "files": len(inc["red"]["files"]),
                          "tests": len(inc["red"]["tests"]),
                          "mismatched": sum(f["state"] != "match" for f in inc["red"]["files"])}
            inc["reviews"] = len(inc["reviews"])
        doc["truncated"] = {**(doc["truncated"] or {}), "reason": "size", "detail": "per-increment lists are counts"}
    if size(doc) > MAX_JSON:
        doc["increments"] = [{"number": i["number"], "phase": i["phase"], "ruling_hold": i["ruling_hold"]}
                             for i in doc["increments"]]
        doc["questions"]["unruled"] = doc["questions"]["unruled"][:64]
        doc["not_run"] = doc["not_run"][:64]
        doc["truncated"]["detail"] = "increments reduced to number, phase and ruling hold"
    if size(doc) > MAX_JSON:
        raise Refusal("the export does not fit its size limit even when reduced")
    return doc


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(prog="cycle-export.py", description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--plant", required=True, help="the plant's root directory (read, never written)")
    ap.add_argument("--unit", required=True)
    ap.add_argument("--plan", default="docs/graph/plans/grill.md")
    args = ap.parse_args(argv)
    try:
        root = Path(args.plant)
        if not root.is_dir():
            raise Refusal(f"--plant {args.plant}: not a directory")
        doc = build(root, args.plan, args.unit)
    except Refusal as e:
        print(f"cycle-export: {e}", file=sys.stderr)
        return 2
    out = json.dumps(doc, ensure_ascii=False, indent=1, sort_keys=False)
    if len(out.encode("utf-8")) > MAX_JSON:
        out = json.dumps(doc, ensure_ascii=False, separators=(",", ":"))
    sys.stdout.write(out + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
