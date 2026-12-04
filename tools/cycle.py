#!/usr/bin/env python3
"""cycle.py — the state of a build cycle in one read (SPEC-0005 "Cycle driver").

The lead used to work out by hand which increments are ready, which are held
and why, what the tip may see red, and whether the RED hashes still hold
(`delegation.waves`, `delegation.green-self-test`). This prints it from:

  - the plan's §9, through grill-lint.py's own `plan_graph` and `pack` (the
    reading of §9 and the batch table have one home, and it is there);
  - the spawn log, `spawns.jsonl` beside the plan (`brief.py` writes it);
  - the batch record, `docs/graph/plans/<unit>/batch-record.txt`;
  - the question files, `docs/graph/plans/<unit>/questions/batch-<N>.md`;
  - git: an increment has landed when every contract slug its §9 row names
    appears in the slug of a GREEN commit subject on the current branch, in
    the format `test-first.cycle` defines (`feat(<scope>): <slug> — implements
    SPEC-NNNN`, `fix(<scope>): <slug> — fixes SPEC-NNNN`, or the earlier
    `fix(<scope>): <slug> — adds regression for SPEC-NNNN`); a
    RED, spec or plan commit naming the slug lands nothing. The result is an
    inference and is printed as one; with no history or no contract it is
    `landed: unknown`.

It never spawns and decides no tier, ruling or acceptance: a hold condition,
a failure's attribution and a ruling are the lead's and the architect's, and
the record only carries what they decided.

Usage:
  python3 docs/graph/cycle.py --unit UNIT [--plan P] [--next]
  python3 docs/graph/cycle.py evidence record|check --unit UNIT --command CMD --input PATH... [--env E]
      [--result pass|fail] [--by ROLE] [--fresh-for SECONDS | --external] [--not-by ROLE]...
  python3 docs/graph/cycle.py record-red N --unit UNIT --file PATH... --test ID... [--ruling RID]
  python3 docs/graph/cycle.py record-red N --unit UNIT --wrong "REASON"
  python3 docs/graph/cycle.py record-tip --unit UNIT [--not-run ID]... [--fail N ID]...

`--next` adds, per ready batch, the spawn it authorizes with every parameter the
tools decide filled in (role, kind, label, effort, model class, evidence owed, the
record command after the handback) and names what stays the lead's judgment.
`evidence record|check` keeps the results of checks in `plans/<unit>/evidence.jsonl`:
a result is reused only when the command, the stated environment and the bytes of
every named input are the same, it is within its freshness, it did not depend on
external state, and it was not made by a role the check excludes (`verify.reuse`).

The plan is read by the nearest grill-lint.py that carries `plan_graph` and
`pack`: the plant's own, else the seed template placed beside it under
docs/graph/templates/; a report read through the template names it on an
`engine:` line after the header. A plan whose §9 holds no increments is
refused with one line that says so, never reported as an empty cycle.

The report (stdout), in this order: the `cycle:` header; `ready RED tester:`,
`ready prose writer:`, `ready GREEN implementer:` per batch, or `ready: nothing
is ready to spawn`; `in flight:`; `waits:`; `held:` with the one condition of
`delegation.waves` that holds it; `expected-red:`; `not run:`; `mismatch:`;
`question:` for an unruled entry it cannot attribute; `ruling pass:`.
The report writes nothing. Exit 0; 1 when a recorded RED file no longer
matches its hash (the GREEN is re-briefed from the recorded RED); 2 with one
stderr line `cycle: <file>[:<line>]: <reason>` on malformed input or a
refused write, and no report.

`record-red`, `record-tip`, `record-design` and `record-review` are the only
writes, each atomic (a temporary file and a rename). The record's line format
has one home, `delegation.green-self-test` in method/delegation-cycle-economy.md.
A plan whose §0 carries `Design readiness: from N` governs its RED and GREEN
increments from N (`specify.implementation-readiness`): each needs a recorded,
current design before it is ready. A row's optional `Visual design:` line
names docs/graph/design/ leaves whose bytes join that design, so a changed leaf
holds the increment; a path outside that directory is refused. The record says
the design was reconciled; the tool does not judge whether it is right.
  cycle.py record-design N [N ...] --unit U --evidence REF [--challenge REF] [--resolution REF]
  cycle.py record-review N --unit U --spawn ID --revision HASH --verdict accepted|blocked [--cause ORIGIN:KEY]...
"""

import argparse
import hashlib
import importlib.util
import json
import os
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
KINDS = ("red", "test", "wrong", "ruled", "expected-red", "not-run", "fail",
         "design", "challenge", "resolution", "resolved", "review")
HEADER = "# batch record (delegation.green-self-test): written by cycle.py record-red and record-tip"
DESIGN_RE = re.compile(r"^\s*-\s*Design readiness:\s*(.*?)\s*$", re.M)
SHEET_RE = re.compile(r"^\s*-\s*Build sheets:\s*(.*?)\s*$", re.M)
RISK_RE = re.compile(r"^(routine|consequential)\s+[—–-]\s+(.+)$")
CAUSE_RE = re.compile(r"^(requirement|design|specialist|context|plan|implementation|integration|verification|capability|emergent):[a-z0-9][a-z0-9-]*$")
REVISION_RE = re.compile(r"^(?:[0-9a-f]{40}|[0-9a-f]{64})$")
UPSTREAM = {"requirement", "design", "specialist", "context", "plan", "capability"}
NAMED_RE = re.compile(r"\bincrements?\s+(\d+(?:\s*(?:,|and|to|-|–)\s*\d+)*)", re.I)
SHA_RE = re.compile(r"^[0-9a-f]{64}$")
SLUG_RE = re.compile(r"\b[A-Z][A-Z0-9_]{2,}\b")
GREEN_SUBJECT = re.compile(r"^(?:feat|fix)\([^)]*\): (.+?) — (?:implements|fixes|adds regression for) SPEC-\d+\s*$")
NOT_PROSE_WORKERS = ("reviewer", "architect", "security", "devils-advocate")


class Refusal(Exception):
    """One stderr line, exit 2."""


# The engines that can read §9, nearest first: the plant's own copy (kept
# add-only by every install, so it can predate this tool), the seed template
# placed beside it under docs/graph/templates/ (fast-forwarded by every
# install), and the seed's own template when this file runs from tools/.
ENGINES = (HERE / "grill-lint.py",
           HERE / "templates" / "knowledge-graph" / "grill-lint.py",
           HERE.parent / "templates" / "knowledge-graph" / "grill-lint.py")


def grill_lint(rel=str):
    """(the first engine that carries plan_graph and pack, the older engine it
    passed over or None). SPEC-0011 CYCLE_DRIVER_FALLS_BACK_TO_THE_TEMPLATE_ENGINE."""
    sys.dont_write_bytecode = True      # the report writes nothing, not even a bytecode cache
    older = None
    for path in ENGINES:
        if path.is_file():
            spec = importlib.util.spec_from_file_location("cypress_grill_lint", path)
            mod = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(mod)
            if hasattr(mod, "plan_graph") and hasattr(mod, "pack"):
                mod.ENGINE_PATH = path
                return mod, older
            older = older or path
    if older is not None:
        raise Refusal(f"{rel(older)}: predates cycle.py (no plan_graph or pack), and so does every "
                      f"engine beside it; graft the plant")
    raise Refusal(f"{HERE / 'grill-lint.py'}: not found beside cycle.py")


def named(text: str) -> set[int]:
    """Increment numbers a text names: `increment 7`, `increments 3, 4`, `1-8`."""
    out: set[int] = set()
    for m in NAMED_RE.finditer(text or ""):
        parts = re.split(r"\s*(?:,|and)\s*", m.group(1))
        for p in parts:
            r = re.split(r"\s*(?:to|-|–)\s*", p)
            if len(r) == 2 and r[0].isdigit() and r[1].isdigit() and 0 <= int(r[1]) - int(r[0]) <= 1000:
                out.update(range(int(r[0]), int(r[1]) + 1))
            else:
                out.update(int(x) for x in r if x.isdigit())
    return out


def git(top: Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(["git", "-C", str(top), *args], capture_output=True, text=True, errors="replace")


def read_utf8(path: Path, shown: str) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except UnicodeDecodeError as e:
        raise Refusal(f"{shown}: not valid UTF-8 (byte {e.start})")
    except OSError as e:
        raise Refusal(f"{shown}: {e.strerror or e}")


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


# Cells of a shared plan table that record progress, not design: a Refutation
# verdict that leaves the decision standing, and a Date. Dropped from the
# readiness digest (design-v2) only when the cell's text is one of these exact
# forms; any other verdict (a refutation however worded, a partial one) and any
# row the reader cannot split safely (an escaped pipe, a cell count that differs
# from the header) is hashed whole, so a doubt holds the increment.
PROGRESS_CELLS = {
    "refutation": re.compile(r"^(?:|—|-|n/a|not pressed|could-not-refute(?:\s+\S+)?|waived by owner \d{4}-\d{2}-\d{2})$",
                             re.I),
    "date": re.compile(r"^\d{4}-\d{2}-\d{2}$"),
}


def design_section(text: str) -> str:
    """A shared plan section as the readiness digest reads it: a progress cell
    in one of its exact forms is left out, every other line and cell is kept."""
    out, header = [], None
    for line in text.strip().splitlines():
        s = line.strip()
        if not (s.startswith("|") and s.endswith("|")):
            header = None
            out.append(line)
            continue
        cells = [c.strip() for c in s.strip("|").split("|")]
        names = [c.lower() for c in cells]
        if any(n in PROGRESS_CELLS for n in names):
            header = names
            out.append(line)
            continue
        if header is None or "\\|" in s or len(cells) != len(header):
            out.append(line)
            continue
        kept = [c for c, h in zip(cells, header)
                if not (h in PROGRESS_CELLS and PROGRESS_CELLS[h].match(c))]
        out.append("|" + "|".join(kept) + "|")
    return "\n".join(out)


def design_floor(gl, sections: dict) -> int | None:
    """Absent is a legacy plan; malformed is not a waiver."""
    values = DESIGN_RE.findall(gl.mask_fences(sections.get(0, "")))
    if not values:
        return None
    if len(values) != 1 or not re.fullmatch(r"from [1-9][0-9]*", values[0]):
        raise Refusal("§0 Design readiness must occur once as `from N` (positive increment number)")
    return int(values[0].split()[1])


def meaningful(value: str) -> bool:
    return bool(value.strip()) and not value.strip().startswith("<") and value.strip().lower() not in {"none", "n/a", "pending", "tbd", "—"}


def spec_design(gl, path: Path, slugs: set[str]) -> tuple[list[str], bool]:
    """Design input, not status/evidence progress. Use the plan engine's own
    section and contract readers; capture common design sections conservatively."""
    text = gl.strip_comments(read_utf8(path, str(path)))
    status = gl.spec_status(text)
    if status not in {"draft", "active", "implemented"}:
        raise Refusal(f"{path.name}: design spec status {status!r} cannot authorize work")
    secs = gl.sections(text)
    meta = gl.mask_fences(secs.get(0, ""))
    trust = bool(re.search(r"^\s*-\s*\*\*Trust path:\*\*\s*yes\b", meta, re.M | re.I))
    common = [line.strip() for line in meta.splitlines()
              if re.match(r"^\s*-\s*\*\*(Trust path|Contract form|Sign-offs):\*\*", line, re.I)]
    body = secs.get(4, "")
    matches = list(gl.CONTRACT_DECL_RE.finditer(gl.mask_fences(body)))
    selected = {}
    for i, m in enumerate(matches):
        slug = m.group(1)
        if slug not in slugs:
            continue
        end = matches[i + 1].start() if i + 1 < len(matches) else len(body)
        # Stop at the next non-contract subsection, e.g. declared values.
        heading = re.search(r"^###\s", gl.mask_fences(body[m.end():end]), re.M)
        if heading:
            end = m.end() + heading.start()
        block = body[m.start():end].strip()
        # Only the result on a Check line changes during ordinary execution.
        block = re.sub(r"(^\s*-\s*\*\*Check:\*\*\s*run[^\n]*?)\s*→[^\n]*$", r"\1", block, flags=re.M)
        block = re.sub(r"(^\s*-\s*\*\*Check:\*\*\s*review)\s*[—–-][^\n]*$", r"\1", block, flags=re.M)
        if slug in selected:
            raise Refusal(f"{path.name}: duplicate contract {slug}")
        selected[slug] = block
    if set(selected) != slugs:
        raise Refusal(f"{path.name}: missing design contracts {', '.join(sorted(slugs - set(selected)))}")
    # Ticking an acceptance criterion records progress, not a design change.
    secs[9] = re.sub(r"^(\s*-\s*)\[[xX]\]", r"\1[ ]", secs.get(9, ""), flags=re.M)
    common += [f"§{n}: {secs.get(n, '').strip()}" for n in (1, 2, 3, 5, 6, 7, 8, 9)]
    return common + [selected[s] for s in sorted(selected)], trust


class Cycle:
    def __init__(self, plan: Path, unit: str):
        self.plan = plan.resolve()
        if not self.plan.is_file():
            raise Refusal(f"{plan}: no plan")
        r = git(self.plan.parent, "rev-parse", "--show-toplevel")
        if r.returncode == 0:
            self.top = Path(r.stdout.strip()).resolve()
        else:
            self.top = next((d for d in self.plan.parents if (d / "docs" / "graph").is_dir()), self.plan.parent)
        self.unit_dir = self.plan.parent / unit
        self.record_path = self.unit_dir / "batch-record.txt"
        self.gl, self.older_engine = grill_lint(self.rel)
        self._read_plan()
        self._read_record()
        self._read_spawns()
        self._read_questions()
        self._read_commits()

    def rel(self, p: Path) -> str:
        try:
            return str(p.resolve().relative_to(self.top))
        except ValueError:
            return str(p)

    # ---- inputs --------------------------------------------------------------
    def _read_plan(self):
        gl = self.gl
        text = gl.strip_comments(self.plan.read_text(encoding="utf-8", errors="replace"))
        self.plan_sections = gl.sections(text)
        self.design_floor = design_floor(gl, self.plan_sections)
        sheets = SHEET_RE.findall(gl.mask_fences(self.plan_sections.get(0, "")))
        if sheets and (len(sheets) != 1 or not re.fullmatch(r"from [1-9][0-9]*", sheets[0])):
            raise Refusal("§0 Build sheets must occur once as `from N` (positive increment number)")
        self.sheet_floor = int(sheets[0].split()[1]) if sheets else None
        fails: list[str] = []
        incs = gl.increments(self.plan_sections.get(9, ""), fails, self.plan)
        self.inc_blocks = {n: (title, block) for n, title, block in incs}
        if not incs:
            # SPEC-0011 CYCLE_DRIVER_NAMES_A_PLAN_WITHOUT_INCREMENTS: an empty
            # cycle would read as "nothing to do"
            raise Refusal(f"{self.rel(self.plan)}: §9 holds no increments, so there is no cycle to "
                          f"drive; write the plan's §9 (protocol.grill), or name the plan that has "
                          f"one with --plan")
        graph, efforts, defect, _libs, _refs = gl.plan_graph(incs, fails)
        numbers = [n for n, *_ in graph]
        if defect or len(set(numbers)) < len(numbers):
            raise Refusal(f"{self.rel(self.plan)}: §9 has dependency defects or duplicate increment "
                          f"numbers; grill-lint.py names them")
        self.graph = graph
        self.order = {n: i for i, n in enumerate(numbers)}
        self.deps = {n: list(dict.fromkeys(d)) for n, _t, d, *_ in graph}
        self.phase = {n: (ph.split()[0] if ph else "") for n, *_, ph, _f in graph}
        self.contracts = {n: {c.split("/", 1)[1] for c in refs} for n, _t, _d, _l, refs, *_ in graph}
        self.tokens = gl.file_tokens(graph)
        self.label = gl.effort_labels(graph, efforts)
        self.own_greens = {r: [g for g in numbers if self.phase[g] in ("GREEN", "prose")
                               and r in self.deps[g] and self.contracts[g] & self.contracts[r]]
                           for r in numbers if self.phase[r] == "RED"}

    def _known(self, n: str, where: str) -> int:
        if not n.isdigit() or int(n) not in self.order:
            raise Refusal(f"{where}: increment {n} is not in §9 of {self.rel(self.plan)}")
        return int(n)

    def _read_record(self):
        self.red: dict[int, dict[str, str]] = {}
        self.tests: dict[int, set[str]] = {}
        self.wrong: dict[int, str] = {}
        self.design: dict[int, dict] = {}
        self.reviews: list[dict] = []
        self.ruled: set[tuple[str, int, str, str]] = set()
        self.expected: set[str] = set()
        self.not_run: set[str] = set()
        self.fails: set[tuple[int, str]] = set()
        if not self.record_path.is_file():
            return
        shown = self.rel(self.record_path)
        extra: list[tuple[str, int, str, str]] = []
        for i, raw in enumerate(read_utf8(self.record_path, shown).splitlines(), 1):
            line = raw.strip()
            if not line or line.startswith("#"):
                continue
            where = f"{shown}:{i}"
            kind, _, rest = line.partition(" ")
            rest = rest.strip()
            if kind not in KINDS:
                raise Refusal(f"{where}: unknown kind {kind!r} ({', '.join(KINDS)})")
            if not rest:
                raise Refusal(f"{where}: {kind} carries nothing")
            if kind in ("design", "challenge", "resolution", "resolved", "review"):
                self._read_design_line(kind, rest, where, extra)
            elif kind == "red":
                f = rest.split(" ", 2)
                if len(f) < 3 or not SHA_RE.match(f[1]):
                    raise Refusal(f"{where}: red is `red <increment> <sha256> <path>`")
                self.red.setdefault(self._known(f[0], where), {})[f[2]] = f[1]
            elif kind in ("test", "wrong", "fail"):
                f = rest.split(" ", 1)
                if len(f) < 2:
                    raise Refusal(f"{where}: {kind} is `{kind} <increment> <text>`")
                n = self._known(f[0], where)
                if kind == "test":
                    self.tests.setdefault(n, set()).add(f[1])
                elif kind == "wrong":
                    self.wrong[n] = f[1]
                else:
                    self.fails.add((n, f[1]))
            elif kind == "ruled":
                f = rest.split(" ", 3)
                if len(f) < 4 or not SHA_RE.match(f[2]):
                    raise Refusal(f"{where}: ruled is `ruled <ruling> <increment> <sha256> <path>`")
                self.ruled.add((f[0], self._known(f[1], where), f[2], f[3]))
            elif kind == "expected-red":
                self.expected.add(rest)
            else:
                self.not_run.add(rest)
        for kind, n, value, where in extra:
            if n not in self.design:
                raise Refusal(f"{where}: {kind} for increment {n}, which has no design line")
            if kind == "resolved":
                self.design[n]["resolved"].append(value)
            elif self.design[n][kind]:
                raise Refusal(f"{where}: a second {kind} for increment {n}")
            else:
                self.design[n][kind] = value

    def _read_design_line(self, kind: str, rest: str, where: str, extra: list):
        """`design N <sha256> <evidence>`, `challenge N <ref>`, `resolution N <ref>`,
        `resolved N <spawn>`, `review N <spawn> <role> <revision> <verdict> [<cause>...]`."""
        if kind == "design":
            f = rest.split(" ", 2)
            if len(f) < 3 or not SHA_RE.match(f[1]) or not meaningful(f[2]):
                raise Refusal(f"{where}: design is `design <increment> <sha256> <evidence>`")
            n = self._known(f[0], where)
            if n in self.design:
                raise Refusal(f"{where}: a second design line for increment {n}")
            self.design[n] = dict(increment=n, digest=f[1], evidence=f[2], challenge="",
                                  resolution="", resolved=[])
        elif kind in ("challenge", "resolution", "resolved"):
            f = rest.split(" ", 1)
            if len(f) < 2 or not meaningful(f[1]):
                raise Refusal(f"{where}: {kind} is `{kind} <increment> <reference>`")
            extra.append((kind, self._known(f[0], where), f[1], where))
        else:
            f = rest.split(" ")
            if (len(f) < 5 or f[2] not in ("reviewer", "security") or not REVISION_RE.match(f[3])
                    or f[4] not in ("accepted", "blocked") or (f[4] == "blocked") != (len(f) > 5)
                    or not all(CAUSE_RE.match(c) for c in f[5:])):
                raise Refusal(f"{where}: review is `review <increment> <spawn> reviewer|security "
                              f"<revision> accepted|blocked [<origin>:<key>...]`, causes only when blocked")
            n = self._known(f[0], where)
            if any(r["increment"] == n and r["spawn"] == f[1] for r in self.reviews):
                raise Refusal(f"{where}: a second review line for increment {n} from {f[1]}")
            self.reviews.append(dict(increment=n, spawn=f[1], role=f[2], revision=f[3],
                                     verdict=f[4], causes=f[5:]))

    def _read_spawns(self):
        self.in_flight: dict[int, tuple[str, str]] = {}
        log = self.plan.parent / "spawns.jsonl"
        self.spawns: list[dict] = []
        if not log.is_file():
            return
        for i, raw in enumerate(read_utf8(log, self.rel(log)).splitlines(), 1):
            if not raw.strip():
                continue
            try:
                row = json.loads(raw)
            except ValueError:
                row = None
            if not isinstance(row, dict):
                raise Refusal(f"{self.rel(log)}:{i}: not a JSON object")
            self.spawns.append(row)

    def _read_questions(self):
        self.entries: list[dict] = []
        qdir = self.unit_dir / "questions"
        if not qdir.is_dir():
            return
        files = sorted(qdir.glob("batch-*.md"),
                       key=lambda p: (int(m.group(1)) if (m := re.search(r"(\d+)", p.stem)) else 0, p.name))
        for path in files:
            text = path.read_text(encoding="utf-8", errors="replace")
            ruled = set(re.findall(r"^###\s+R(\d+\.\d+)\b", text, re.M))
            for m in re.finditer(r"^##\s+Q(\d+\.\d+)\b.*?$(.*?)(?=^##\s|\Z)", text, re.M | re.S):
                body = dict((k.lower(), v.strip()) for k, v in
                            re.findall(r"^-\s*(where|work held|proposed reading):(.*)$", m.group(2), re.M | re.I))
                self.entries.append({
                    "id": "Q" + m.group(1), "key": tuple(int(x) for x in m.group(1).split(".")),
                    "file": f"questions/{path.name}", "ruled": m.group(1) in ruled,
                    "provisional": body.get("proposed reading", "").lower().startswith("provisional"),
                    "text": f"{body.get('where', '')} {body.get('work held', '')}"})

    def _read_commits(self):
        log = git(self.top, "log", "--format=%s", "HEAD")
        named_slugs = None
        if log.returncode == 0:
            named_slugs = {s for line in log.stdout.splitlines()
                           if (m := GREEN_SUBJECT.match(line)) for s in SLUG_RE.findall(m.group(1))}
        self.committed: set[int] = set()
        self.unknown: list[int] = []
        for n in self.order:
            if named_slugs is None or not self.contracts[n]:
                self.unknown.append(n)
            elif self.contracts[n] <= named_slugs:
                self.committed.add(n)

    # ---- derived state ---------------------------------------------------------
    def recorded(self) -> set[int]:
        return {n for n in self.red if n not in self.wrong}

    def lane_live(self, r: int) -> bool:
        """An observed RED holds its files as a live lane until its own GREEN commits."""
        return not any(g in self.committed for g in self.own_greens.get(r, []))

    def satisfied(self, d: int, n: int) -> bool:
        if self.phase[d] == "RED":
            og = self.own_greens.get(d, [])
            if n in og:
                return d in self.recorded()
            return any(g in self.committed for g in og)
        return d in self.committed

    def touches(self, e: dict, n: int) -> int:
        """0, or the condition (1, or 2 for its own RED's test) an entry holds n under."""
        text = e["text"]
        if any(p in text for p in self.red.get(n, {})):
            return 2
        if n in named(text) or any(t in text for t in self.tokens[n]) \
                or self.contracts[n] & set(SLUG_RE.findall(text)):
            return 1
        return 0

    def governed(self, n: int) -> bool:
        return self.design_floor is not None and n >= self.design_floor and self.phase[n] in ("RED", "GREEN")

    def visual_design(self, n: int) -> list[Path]:
        """The design leaves a §9 row's optional `Visual design:` line names,
        relative to docs/graph/ (`design/x.md`, or `docs/graph/design/x.md`, bare
        or in backticks); a path that is not a file under docs/graph/design/ is
        refused."""
        value = self.gl.fields(self.inc_blocks[n][1]).get("Visual design", "")
        graph = self.plan.parent.parent
        root = (graph / "design").resolve()
        leaves: set[Path] = set()
        for name in re.split(r"[,\s]+", value.strip()):
            name = name.strip("`")
            if not name or name.lower() == "none":
                continue
            path = (graph / name.removeprefix("docs/graph/")).resolve()
            if root not in path.parents:
                raise Refusal(f"increment {n}: Visual design {name} is outside docs/graph/design/")
            if not path.is_file():
                raise Refusal(f"increment {n}: Visual design {name}: no such file under docs/graph/design/")
            leaves.add(path)
        return sorted(leaves)

    def design_basis(self, n: int) -> tuple[str, str, str]:
        return self._design_basis(n, True)

    def legacy_digest(self, n: int) -> str:
        """The digest design-v1 recorded: a row recorded before design-v2 stays
        ready until its inputs change, so no plant's recorded design goes stale
        by upgrading."""
        return self._design_basis(n, False)[1]

    def _design_basis(self, n: int, narrow: bool) -> tuple[str, str, str]:
        title, block = self.inc_blocks[n]
        f = self.gl.fields(block)
        value = f.get("Design", "")
        m = RISK_RE.fullmatch(value)
        if not m or not meaningful(m.group(2)):
            raise Refusal(f"increment {n}: name `Design: routine — basis` or `consequential — basis` in §9")
        risk, basis = m.groups()
        refs: dict[str, set[str]] = {}
        for sid, slug in self.gl.CONTRACT_REF_RE.findall(f.get("Spec contracts", "")):
            refs.setdefault(sid, set()).add(slug)
        # RED/GREEN may contain an authorized contained reproduction instead of a spec;
        # its plan basis and evidence are the governing artifacts in that lane.
        parts = ["design-v2" if narrow else "design-v1", str(n), title, block.strip()]
        parts += [f"§{s}: {(design_section if narrow and s in (6, 11) else str.strip)(self.plan_sections.get(s, ''))}"
                  for s in (4, 6, 8, 11)]
        consequential = self.label[n] in ("medium-hard", "hard")
        for sid, slugs in sorted(refs.items()):
            candidates = sorted((self.plan.parent.parent / "specs").glob(sid + "-*.md"))
            if len(candidates) != 1:
                raise Refusal(f"increment {n}: expected one spec {sid} in {self.plan.parent.parent / 'specs'}")
            content, trust = spec_design(self.gl, candidates[0], slugs)
            consequential = consequential or trust
            parts += [sid] + content
        if consequential and risk != "consequential":
            raise Refusal(f"increment {n}: hard or trust design requires consequential classification")
        sheet = self.sheet_path(n)
        if narrow and sheet.is_file():   # the authored part only; the projection is never hashed
            parts += ["build-sheet-v1", sha256(sheet)]
        leaves = self.visual_design(n)
        if leaves:  # appended only when named, so a row without the line keeps its digest
            root = (self.plan.parent.parent / "design").resolve()  # a symlinked design/ still names design/x.md
            parts += ["visual-design-v1"] + [x for p in leaves for x in ("design/" + p.relative_to(root).as_posix(), sha256(p))]
        digest = hashlib.sha256(json.dumps(parts, ensure_ascii=False).encode()).hexdigest()
        return risk, digest, basis

    def review_holds(self, n: int) -> list[str]:
        acknowledged = set(self.design.get(n, {}).get("resolved", []))
        rows = [r for r in self.reviews if r["increment"] == n and r["verdict"] == "blocked"]
        seen: dict[str, set[str]] = {}
        holds = []
        for r in rows:
            for cause in r["causes"]:
                revisions = seen.setdefault(cause, set())
                revisions.add(r["revision"])
                if r["spawn"] not in acknowledged and (cause.split(":", 1)[0] in UPSTREAM or len(revisions) > 1):
                    holds.append(f"{cause} ({r['spawn']})")
        return sorted(set(holds))

    def design_hold(self, n: int) -> str:
        if not self.governed(n):
            return ""
        try:
            risk, digest, _ = self.design_basis(n)
        except (Refusal, OSError, UnicodeError) as e:
            why = str(e)
            return why[len(f"increment {n}: "):] if why.startswith(f"increment {n}: ") else why
        if self.sheet_required(n):   # the sheet's own gaps first: they say what to write
            probs = self.sheet_problems(n)
            if probs:
                return "build sheet: " + probs[0]
        row = self.design.get(n)
        if not row:
            return "no reconciled design recorded"
        if row["digest"] not in (digest, self.legacy_digest(n)):
            return "approved design is stale; reconcile affected changes and record-design again"
        if risk == "consequential" and not meaningful(row["challenge"]):
            return "independent consequential design challenge not recorded"
        holds = self.review_holds(n)
        return "reopen causal decision: " + ", ".join(holds) if holds else ""

    def state(self):
        nums = sorted(self.order, key=self.order.get)
        recorded = self.recorded()
        unruled = sorted((e for e in self.entries if not e["ruled"]), key=lambda e: (e["file"], e["key"]))
        holding = [e for e in unruled if not e["provisional"]]
        held: dict[int, str] = {}
        for n in nums:
            why = []
            for e in holding:
                c = self.touches(e, n)
                if c == 1:
                    why.append((1, f"condition 1: unruled {e['id']} in {e['file']} touches it"))
                elif c == 2:
                    path = next(p for p in sorted(self.red[n]) if p in e["text"])
                    why.append((2, f"condition 2: unruled {e['id']} in {e['file']} questions its test {path}"))
            if n in self.wrong:
                why.append((2, f"condition 2: its RED failed for the wrong reason: {self.wrong[n]}"))
            for fn, tid in sorted(self.fails):
                if fn == n:
                    why.append((3, f"condition 3: tip failure {tid} attributed to it"))
            if why:
                held[n] = min(why, key=lambda w: w[0])[1]
            elif n not in self.committed or (self.governed(n) and self.review_holds(n)):
                design = self.design_hold(n)
                via = next((d for d in self.deps[n] if d in held), None)
                if design:
                    held[n] = f"design readiness: {design}"
                elif via is not None:
                    prefix = "design readiness: " if held[via].startswith("design readiness:") else ""
                    held[n] = prefix + f"with increment {via}, which it depends on"
        unattributed = [e for e in holding if not any(self.touches(e, n) for n in nums)]

        flight: dict[int, str] = {}
        for row in self.spawns:
            role = str(row.get("role", ""))
            for n in sorted(named(str(row.get("task", ""))) & set(nums)):
                ph = self.phase[n]
                fits = (role == "tester") if ph == "RED" else (role == "implementer") if ph == "GREEN" \
                    else role not in NOT_PROSE_WORKERS
                done = (n in self.red or n in self.wrong) if ph == "RED" else n in self.committed
                if fits and not done:
                    flight[n] = f"{row.get('spawn_id', '?')} ({role}), " + \
                        ("no RED recorded" if ph == "RED" else "not committed")

        lanes: list[tuple[int, str, set[int]]] = []     # (owner, file, increments the lane admits)
        for m in sorted(flight):
            lanes += [(m, t, {m}) for t in self.tokens[m]]
        for r in sorted(recorded):
            if self.lane_live(r):
                lanes += [(r, p, {r, *self.own_greens.get(r, [])}) for p in sorted(self.red[r])]
        ready: dict[str, list[int]] = {"RED": [], "prose": [], "GREEN": []}
        waits: list[str] = []
        for n in nums:
            ph = self.phase[n]
            if ph not in ready or n in self.committed or n in held or n in flight \
                    or (ph == "RED" and (n in self.red or n in self.wrong)):
                continue
            if not all(self.satisfied(d, n) for d in self.deps[n]):
                continue
            clash = next(((m, f) for m, f, admits in lanes if n not in admits
                          for t in self.tokens[n] if self.gl.shared_file(t, f)), None)
            if clash:
                waits.append(f"waits: increment {n} — shares {clash[1]} with the live lane of increment {clash[0]}")
                continue
            ready[ph].append(n)

        expected = sorted({t for r in recorded if self.lane_live(r) for t in self.tests.get(r, ())})
        mismatches = []
        for r in sorted(recorded):
            if not self.lane_live(r):
                continue
            for p, want in sorted(self.red[r].items()):
                f = self.top / p
                now = sha256(f)[:12] if f.is_file() else "missing"
                if now != want[:12]:
                    mismatches.append(f"mismatch: {p} — increment {r} recorded {want[:12]}, now {now}")
        return held, unruled, unattributed, flight, waits, ready, expected, mismatches

    # ---- the report --------------------------------------------------------------
    def report(self) -> tuple[list[str], int]:
        held, unruled, unattributed, flight, waits, ready, expected, mismatches = self.state()
        out = [f"cycle: {self.plan.name}, unit {self.unit_dir.name} — {len(self.order)} increment(s): "
               f"{len(self.committed)} committed, {len(self.recorded())} RED observed, "
               f"{len(flight)} in flight, {len(held)} held"]
        if self.older_engine is not None:
            out.append(f"engine: {self.rel(self.gl.ENGINE_PATH)}, because {self.rel(self.older_engine)} "
                       f"predates cycle.py (no plan_graph or pack); graft the plant to reconcile its engine")
        worker = self.gl.WORKER
        for ph in ("RED", "prose", "GREEN"):
            if ready[ph]:
                for _b, describe in self.pack_ready(ready[ph], ph):
                    out.append(f"ready {ph} {worker[ph]}: {describe}")
        if not any(ready.values()):
            out.append("ready: nothing is ready to spawn")
        out += [f"in flight: increment {n} — {flight[n]}" for n in sorted(flight)]
        out += waits
        out += [f"held: increment {n} — {held[n]}" for n in sorted(held)]
        if self.committed:
            out.append("landed (inferred from commit subjects): increment(s) "
                       + ", ".join(map(str, sorted(self.committed, key=self.order.get))))
        if self.unknown:
            out.append("landed: unknown (no commit names its contracts) — increment(s) "
                       + ", ".join(map(str, self.unknown)))
        out += [f"expected-red: {t}" for t in expected] or ["expected-red: none"]
        out += [f"not run: {t}" for t in sorted(self.not_run)]
        out += mismatches
        out += [f"question: {e['id']} in {e['file']} touches no increment by number, file or contract "
                f"— the lead attributes it" for e in unattributed]
        if self.design_floor is not None:
            for role in ("reviewer", "security"):
                rows = [r for r in self.reviews if r["role"] == role]
                first = {}
                for r in rows:
                    first.setdefault(r["increment"], r["verdict"])
                accepted = sum(v == "accepted" for v in first.values())
                blocked = sum(r["verdict"] == "blocked" for r in rows)
                out.append(f"review outcomes ({role}): {accepted}/{len(first)} recorded first passes accepted; "
                           f"{blocked} blocking pass(es) among {len(rows)} recorded; unrecorded not counted")
            # what the ratios leave out is named, never dropped: a landed GREEN with no reviewer outcome
            reviewed = {r["increment"] for r in self.reviews if r["role"] == "reviewer"}
            unrecorded = [n for n in sorted(self.committed, key=self.order.get)
                          if self.governed(n) and self.phase[n] == "GREEN" and n not in reviewed]
            if unrecorded:
                out.append("review unrecorded: increment(s) " + ", ".join(map(str, unrecorded))
                           + " landed with no recorded reviewer outcome; the first-pass ratios leave them out")
            for n in sorted({r["increment"] for r in self.reviews}, key=self.order.get):
                rows = [r for r in self.reviews if r["increment"] == n]
                blocking = [r for r in rows if r["verdict"] == "blocked"]
                if blocking:
                    out.append(f"correction rounds: increment {n} — {len(blocking)} blocking pass(es) recorded")
                seen: set[str] = set()
                for r in blocking:
                    if seen:   # a cause first named after an earlier blocking pass: the fix may have brought it
                        out += [f"cause after a fix: increment {n} — {c} ({r['spawn']}), first named after "
                                f"an earlier blocking pass" for c in r["causes"] if c not in seen]
                    seen.update(r["causes"])
        why = []
        if unruled:
            why.append("unruled " + ", ".join(e["id"] + (" (provisional)" if e["provisional"] else "")
                                              for e in unruled))
        ruling_held = [n for n in held if not held[n].startswith("design readiness:")]
        if ruling_held:
            why.append("held increments " + ", ".join(map(str, sorted(ruling_held))))
        design_held = sorted(n for n in held if held[n].startswith("design readiness:"))
        if why:
            out.append(f"ruling pass: owed — {'; '.join(why)}")
        elif design_held:
            out.append("ruling pass: not owed — no unruled question entry; increment(s) "
                       + ", ".join(map(str, design_held)) + " held for design readiness (record-design)")
        else:
            out.append("ruling pass: not owed — no unruled question entry and nothing held")
        return out, 1 if mismatches else 0

    def pack_ready(self, members: list[int], ph: str):
        """The batches of `delegation.effort-scale`; with CYCLE_PACK_AFFINITY=1 the
        opt-in context-affinity arm (a unit joins the batch before it only when
        both cite a common spec), when the plant's engine supports it."""
        import inspect
        kw = {}
        if os.environ.get("CYCLE_PACK_AFFINITY") == "1" \
                and "specs" in inspect.signature(self.gl.pack).parameters:
            kw["specs"] = {n: {c.split("/")[0] for c in self._refs_of(n)} for n in members}
        return self.gl.pack(members, ph, self.tokens, self.label, self.order, [], **kw)

    def direct_eligibility(self, members: list[int], brief) -> str:
        """What the tools can establish about `tiers.direct-execution` for a batch:
        one increment, one file, no spec contract, no trust claim. Whether the
        change is mechanical stays the lead's judgment, so the answer is at most
        a candidate."""
        if len(members) != 1:
            return "not eligible: a batch of several increments is a spawn"
        n = members[0]
        files = self.tokens.get(n, [])
        if len(files) != 1:
            return f"not eligible: increment {n} names {len(files)} files, not one"
        if self._refs_of(n):
            return f"not eligible: increment {n} cites a spec contract, so it is not the contained lane"
        if brief is None:
            return "not established: brief.py is not beside cycle.py, so trust claims were not read"
        try:
            reasons = brief.trust_reasons({0: files})
        except Exception:
            return "not established: the trust claims could not be read"
        if reasons:   # the same fail-closed reading `brief.py --direct` refuses on
            return f"not eligible: {reasons[0]}"
        return f"candidate: one file ({files[0]}), no spec contract, no trust claim; the lead confirms the change is mechanical"

    def _refs_of(self, n: int) -> set[str]:
        f = self.gl.fields(self.inc_blocks[n][1])
        return {f"{sid}/{slug}" for sid, slug in self.gl.CONTRACT_REF_RE.findall(f.get("Spec contracts", ""))}

    def next_actions(self) -> list[str]:
        """`--next`: for each batch the report names ready, the one spawn it
        authorizes, with everything the tools already decide filled in (role,
        kind, label, model class, effort, evidence owed, design state, and the
        record command that follows its handback). Only the task line, the
        routing rationale and the task part stay the lead's judgment; the
        lines name them and decide none. Nothing runs."""
        try:
            spec = importlib.util.spec_from_file_location("cypress_brief", HERE / "brief.py")
            brief = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(brief)
        except Exception:
            brief = None
        ready = self.state()[5]
        kinds = {"RED": "red", "GREEN": "increment", "prose": ""}
        then = {"RED": "cycle.py record-red N --unit U --file F --test ID (one per increment)",
                "GREEN": "cycle.py record-tip --unit U after the batch tip run",
                "prose": "none: a prose batch records no RED"}
        moves = {"RED": "in flight → RED observed (record-red) or wrong (record-red --wrong) or held (question entry)",
                 "GREEN": "in flight → committed (landed) → tip (record-tip; a failure is attributed with --fail) "
                          "→ review outcome (record-review, where the plan has a readiness floor)",
                 "prose": "in flight → committed"}
        out: list[str] = []
        for ph in ("RED", "prose", "GREEN"):
            for members, describe in self.pack_ready(ready[ph], ph):
                nums = ",".join(map(str, members))
                m = re.search(r"hardest (\S+?)[,)]", describe)
                label = m.group(1) if m else ""
                role, kind = self.gl.WORKER[ph], kinds[ph]
                merged_note = ""
                if ph == "RED" and brief is not None:
                    try:   # the merged path is the default where no tester is owed (tiers.execution-paths)
                        owed, _h, cites = brief.who_writes_the_test(self.plan, nums, "", False)
                        if cites and not owed:
                            role, kind = "implementer", "merged"
                            merged_note = " (no tester owed: one implementer writes the test, sees it fail, then the code)"
                    except (Exception, SystemExit):
                        pass
                extra = ""
                files = sorted({f for n in members for f in self.tokens.get(n, [])})
                try:
                    on_trust = bool(brief.trust_reasons({0: files})) if brief is not None and files else True
                except Exception:
                    on_trust = True
                if role in ("tester", "implementer") and on_trust:
                    extra = "; effort and model: decided at compose (a trust path, or one not ruled out)"
                elif brief is not None and role in ("tester", "implementer"):
                    try:
                        effort = brief.derive_effort(role, "increment" if kind == "merged" else kind, label, False, [])
                        if kind == "merged":
                            effort = effort.replace(f"{role} increment", f"{role} merged", 1)
                        cls = brief.derive_class(role, brief.PICKED[0]) if brief.PICKED[0] else ""
                        extra = f"; effort: {effort}" + (f"; model: {cls}" if cls else "")
                    except (SystemExit, Exception):
                        extra = "; effort: unread (run brief.py --kind)"
                shared = sorted(set.intersection(*(set(self.tokens[n]) for n in members))) if len(members) > 1 else []
                specs = sorted(set.intersection(*({c.split("/")[0] for c in self._refs_of(n)} for n in members))) \
                    if len(members) > 1 else []
                affinity = ("; affinity: " + (f"shared files {', '.join(shared[:3])}" if shared else "")
                            + (" and " if shared and specs else "") + (f"specs {', '.join(specs)}" if specs else "")
                            ) if (shared or specs) else ("; affinity: none shared, size follows the effort table"
                                                          if len(members) > 1 else "")
                extra += affinity
                ready_design = "ready" if self.design_floor is not None else "no readiness floor"
                owed = ""
                if brief is not None:
                    try:
                        n_owed = len(brief.evidence_owed(self.plan, nums))
                        owed = f"; evidence owed: {n_owed} item(s)" if n_owed else "; evidence owed: none"
                    except Exception:
                        owed = ""
                out.append(f"next: spawn {role} for increments {nums} (kind {kind or 'prose'}, label {label or 'unlabelled'})"
                           f"{merged_note}{extra}; design: {ready_design}{owed}")
                role_arg = role if ph != "prose" else "<the role the batch's files call for>"
                out.append(f"  compose: python3 docs/graph/brief.py --role {role_arg}"
                           + (f" --kind {kind}" if kind else "")
                           + (f" --label {label}" if label and label != "unlabelled" else "")
                           + f" --increments {nums} --unit {self.unit_dir.name} --spawn-id <mint> --task <task line> --route <route> --part <file>")
                out.append(f"  after the handback: {then[ph]}")
                out.append(f"  transitions: {moves[ph]}")
                out.append(f"  direct execution: {self.direct_eligibility(members, brief)}")
        if out:
            out.append("judgment left to the lead: the task line, the routing rationale, the task part, a security-path flag, "
                       "and any increment the lead holds or reclassifies")
        else:
            out.append("next: nothing to spawn; resolve the held lines above or run the ruling pass if owed")
        return out

    # ---- the build sheet, the gate and the precheck (plan 9.1) -------------------
    def sheet_path(self, n: int) -> Path:
        return self.unit_dir / "build" / f"increment-{n}.md"

    def sheet_required(self, n: int) -> bool:
        """A completed sheet is owed where it pays: a governed row whose design is
        consequential, or a RED or GREEN whose test and code go to two workers."""
        if not self.governed(n) or self.sheet_floor is None or n < self.sheet_floor:
            return False
        value = self.gl.fields(self.inc_blocks[n][1]).get("Design", "")
        m = RISK_RE.fullmatch(value)
        if m and m.group(1) == "consequential":
            return True
        if self.phase[n] == "RED" and self.own_greens.get(n):
            return True
        return self.phase[n] == "GREEN" and any(n in g for g in self.own_greens.values())

    def sheet_problems(self, n: int) -> list[str]:
        """Why the authored sheet does not yet let the increment start."""
        p = self.sheet_path(n)
        if not p.is_file():
            return [f"no build sheet ({self.rel(p)}; cycle.py sheet {n} --unit {self.unit_dir.name} --init)"]
        text = read_utf8(p, self.rel(p))
        out = []
        for head in SHEET_SECTIONS:
            if not re.search(rf"^## {re.escape(head)}\s*$", text, re.M):
                out.append(f"the build sheet has no `## {head}` section")
        opened = [l.strip() for l in text.splitlines() if re.match(r"^\s*(?:-\s*)?open:", l, re.I)]
        if opened:
            out.append(f"the build sheet holds {len(opened)} open decision(s): {opened[0][:80]}")
        dec = re.search(r"^## Decisions\s*$(.*?)(?=^## |\Z)", text, re.M | re.S)
        for line in (dec.group(1).splitlines() if dec else []):
            if line.strip().startswith("-") and "none" != line.strip("- ").strip().lower() \
                    and not re.search(r"§6|ADR-\d+|adr-\d+", line):
                out.append(f"a decision in the build sheet has no home in §6 or an ADR: {line.strip()[:80]}")
        return out

    def projection(self, n: int) -> list[str]:
        """What `sheet N` prints at brief time and never stores: the contracts to read
        and how, the change map, the evidence and the gate, then the authored sheet."""
        title, block = self.inc_blocks[n]
        f = self.gl.fields(block)
        slugs = [s for _sid, s in self.gl.CONTRACT_REF_RE.findall(f.get("Spec contracts", ""))]
        out = [f"build sheet: increment {n} — {title}",
               "contracts: " + (f"python3 docs/graph/spec-lint.py --slice --refs {' '.join(slugs)}" if slugs
                                else "none (a contained-lane row: its cause, boundary and evidence are in the row)")]
        files = sorted(self.tokens.get(n, []))
        out.append("change map: " + (", ".join(files) if files else "no file named in the row"))
        if files and (HERE / "source-index.py").is_file():
            out.append("  callers, consumers and covering tests: python3 docs/graph/source-index.py affected-tests "
                       + " ".join(files))
        fx = {k.split("(")[0].strip(): v.strip() for k, v in f.items()}
        ev = "; ".join(f"{k}: {fx[k]}" for k in ("Tests to write", "Run", "Review") if fx.get(k))
        out.append("evidence: " + (ev or "the row names none"))
        out.append(f"gate: {f.get('Gate', 'not named')}  (cycle.py gate {n} --unit {self.unit_dir.name})")
        p = self.sheet_path(n)
        need = self.sheet_required(n)
        if p.is_file():
            probs = self.sheet_problems(n)
            out.append(f"authored part: {self.rel(p)}" + (" — " + "; ".join(probs) if probs else " — complete"))
        else:
            out.append("authored part: " + ("owed (consequential, or test and code split between two workers): "
                                            f"cycle.py sheet {n} --unit {self.unit_dir.name} --init"
                                            if need else "not owed for this row (routine, contained, or before the plan's `Build sheets:` floor)"))
        return out

    def init_sheet(self, n: int) -> str:
        p = self.sheet_path(n)
        if p.exists():
            raise Refusal(f"{self.rel(p)} already exists")
        p.parent.mkdir(parents=True, exist_ok=True)
        title = self.inc_blocks[n][0]
        p.write_text(SHEET_TEMPLATE.format(n=n, title=title), encoding="utf-8")
        return f"wrote {self.rel(p)}: fill each section; an `open:` line holds the increment until it is answered"

    def run_gate(self, n: int, log_dir: Path) -> tuple[int, list[str]]:
        """Run the commands the row's `Gate:` names in backticks, quietly: one line
        per command with what it ran and the counts it reports, and on failure the
        failing tests by class and the full log's path. Zero tests collected fails."""
        import datetime as _dt
        f = self.gl.fields(self.inc_blocks[n][1])
        cmds = re.findall(r"`([^`]+)`", f.get("Gate", ""))
        if not cmds:
            raise Refusal(f"increment {n}: its `Gate:` names no command in backticks")
        log_dir.mkdir(parents=True, exist_ok=True)
        lines, worst = [], 0
        for i, cmd in enumerate(cmds, 1):
            r = subprocess.run(cmd, shell=True, cwd=str(self.top), capture_output=True, text=True)
            text = r.stdout + r.stderr
            stamp = _dt.datetime.now().strftime("%Y%m%dT%H%M%S")
            log = log_dir / f"increment-{n}-{i}-{stamp}.log"
            log.write_text(text, encoding="utf-8")
            counts, zero = gate_counts(text)
            ok = r.returncode == 0 and not zero
            lines.append(f"{'pass' if ok else 'FAIL'}: `{cmd}` exit {r.returncode}; {counts}"
                         + ("" if ok else f"; log {self.rel(log)}"))
            if zero:
                lines.append("  no test was collected: a gate that ran nothing has not passed")
            if not ok:
                worst = 1
                lines += ["  " + x for x in gate_failures(text)[:20]]
        return worst, lines

    def precheck(self, n: int, log_dir: Path) -> tuple[int, list[str]]:
        """The author's own check before handback, in one call: the gate, the diff
        against the row's files, and the acceptance items of its sheet as questions.
        The reviewer reads it as the author's claim and runs its own checklist."""
        rc, out = self.run_gate(n, log_dir)
        named = set(self.tokens.get(n, []))
        r = git(self.top, "status", "--porcelain", "--untracked-files=all")
        changed = sorted({l[3:].split(" -> ")[-1].strip('"') for l in r.stdout.splitlines()} if r.returncode == 0 else set())
        outside = [p for p in changed if not any(self.gl.shared_file(p, t) for t in named)
                   and not p.startswith("docs/graph/plans/")]
        out.append("scope: " + (f"{len(outside)} changed file(s) outside the row's files, each owing a reason in the "
                                f"handback: {', '.join(outside[:8])}" if outside else "every changed file is one the row names"))
        p = self.sheet_path(n)
        if p.is_file():
            acc = re.search(r"^## Acceptance\s*$(.*?)(?=^## |\Z)", read_utf8(p, self.rel(p)), re.M | re.S)
            items = [l.strip()[1:].strip() for l in (acc.group(1).splitlines() if acc else []) if l.strip().startswith("-")]
            if items:
                out.append("answer in the handback, each with its evidence (the author's claim; the reviewer checks it):")
                out += [f"  - {x}" for x in items]
        return rc, out


    # ---- writes ----------------------------------------------------------------
    def write_record(self):
        rows: list[tuple] = []
        rows += [(0, n, p, f"red {n} {s} {p}") for n, files in self.red.items() for p, s in files.items()]
        rows += [(1, n, t, f"test {n} {t}") for n, ts in self.tests.items() for t in ts]
        rows += [(2, n, "", f"wrong {n} {why}") for n, why in self.wrong.items()]
        rows += [(3, n, f"{rid} {p}", f"ruled {rid} {n} {s} {p}") for rid, n, s, p in self.ruled]
        rows += [(4, 0, t, f"expected-red {t}") for t in self.expected]
        rows += [(5, 0, t, f"not-run {t}") for t in self.not_run]
        rows += [(6, n, t, f"fail {n} {t}") for n, t in self.fails]
        for n, r in self.design.items():
            rows.append((7, n, "0", f"design {n} {r['digest']} {r['evidence']}"))
            rows += [(7, n, str(k), f"{kind} {n} {r[kind]}")
                     for k, kind in ((1, "challenge"), (2, "resolution")) if r[kind]]
            rows += [(7, n, "3 " + x, f"resolved {n} {x}") for x in sorted(r["resolved"])]
        rows += [(8, i, "", " ".join(["review", str(r["increment"]), r["spawn"], r["role"],
                                      r["revision"], r["verdict"], *r["causes"]]))
                 for i, r in enumerate(self.reviews)]
        text = "\n".join([HEADER] + [r[3] for r in sorted(rows)]) + "\n"
        self.unit_dir.mkdir(parents=True, exist_ok=True)
        tmp = self.record_path.with_name(f".{self.record_path.name}.tmp")
        tmp.write_text(text, encoding="utf-8")
        os.replace(tmp, self.record_path)

    def record_red(self, n: int, files: list[str], tests: list[str], wrong: str | None, ruling: str | None) -> str:
        shown = self.rel(self.plan)
        if n not in self.order:
            raise Refusal(f"{shown}: increment {n} is not in §9")
        if self.phase[n] != "RED":
            raise Refusal(f"{shown}: increment {n} is {self.phase[n] or 'without a Phase:'}, not a RED")
        rec = self.rel(self.record_path)
        if wrong is not None:
            if files or tests:
                raise Refusal(f"{rec}: --wrong records no files and no test ids")
            if not wrong.strip():
                raise Refusal(f"{rec}: --wrong needs the reason")
            self.red.pop(n, None)
            self.tests.pop(n, None)
            self.wrong[n] = " ".join(wrong.split())
            self.write_record()
            return f"recorded: increment {n} — the RED failed for the wrong reason, in {rec}"
        if not files or not tests:
            raise Refusal(f"{rec}: record-red needs at least one --file and one --test")
        new: dict[str, str] = {}
        for f in files:
            p = Path(f) if Path(f).is_absolute() else Path.cwd() / f
            try:
                rp = str(p.resolve().relative_to(self.top))
            except ValueError:
                raise Refusal(f"{f}: outside the work tree {self.top}")
            if not p.is_file():
                raise Refusal(f"{f}: no such file")
            new[rp] = sha256(p)
        old = self.red.get(n, {})
        if old and old != new:
            if not ruling:
                raise Refusal(f"{rec}: increment {n} already has RED hashes that differ; a re-record "
                              f"after a ruling names it with --ruling RID")
            for p, s in old.items():
                if new.get(p) != s:
                    self.ruled.add((ruling, n, s, p))
        self.red[n] = new
        self.tests[n] = {" ".join(t.split()) for t in tests if t.strip()}
        self.wrong.pop(n, None)
        self.write_record()
        return f"recorded: increment {n} — {len(new)} file(s), {len(self.tests[n])} test id(s) in {rec}"

    def record_tip(self, not_run: list[str], fails: list[list[str]]) -> str:
        rec = self.rel(self.record_path)
        attributed = set()
        for n, tid in fails:
            attributed.add((self._known(n, rec), " ".join(tid.split())))
        expected = self.state()[6]
        self.expected = set(expected)
        self.not_run = {" ".join(t.split()) for t in not_run if t.strip()}
        self.fails = attributed
        self.write_record()
        return (f"recorded: tip — {len(self.expected)} expected-red, {len(self.not_run)} not run, "
                f"{len(self.fails)} failure(s) attributed in {rec}")

    def record_design(self, nums: list[int], evidence: str, challenge: str, resolution: str) -> str:
        evidence, challenge, resolution = (" ".join(v.split()) for v in (evidence, challenge, resolution))
        if not meaningful(evidence):
            raise Refusal("record-design needs the reconciled design evidence reference")
        new = {}
        for n in dict.fromkeys(nums):
            if n not in self.order or not self.governed(n):
                raise Refusal(f"increment {n}: not governed by the plan's design readiness floor")
            risk, digest, _ = self.design_basis(n)
            if risk == "consequential" and not meaningful(challenge):
                raise Refusal(f"increment {n}: consequential design needs --challenge evidence")
            if any(not e["ruled"] and not e["provisional"] and self.touches(e, n) for e in self.entries):
                raise Refusal(f"increment {n}: resolve its held questions before recording readiness")
            holds = self.review_holds(n)
            if holds and not meaningful(resolution):
                raise Refusal(f"increment {n}: resolve causal findings with --resolution: {', '.join(holds)}")
            resolved = set(self.design.get(n, {}).get("resolved", []))
            if holds:
                resolved.update(r["spawn"] for r in self.reviews if r["increment"] == n and r["verdict"] == "blocked")
            new[n] = dict(increment=n, digest=digest, evidence=evidence, challenge=challenge,
                          resolution=resolution, resolved=sorted(resolved))
        self.design.update(new)
        self.write_record()
        return "recorded: design readiness for increments " + ", ".join(map(str, new))

    def record_review(self, n: int, spawn: str, revision: str, verdict: str, causes: list[str]) -> str:
        if not spawn or any(c.isspace() for c in spawn):
            raise Refusal("record-review --spawn is one spawn id, without spaces")
        if n not in self.order or not self.governed(n):
            raise Refusal(f"increment {n}: not governed by the plan's design readiness floor")
        rows = [r for r in self.spawns if r.get("spawn_id") == spawn and r.get("unit") == self.unit_dir.name
                and isinstance(r.get("increments"), list) and n in r["increments"]
                and r.get("role") in ("reviewer", "security") and r.get("review_revision") == revision]
        if not rows:
            raise Refusal(f"{spawn}: no matching independent review brief for increment {n}, this unit and revision")
        if any(r["increment"] == n and r["spawn"] == spawn for r in self.reviews):
            raise Refusal(f"{spawn}: outcome already recorded for increment {n}")
        if not REVISION_RE.fullmatch(revision) or (verdict == "blocked") != bool(causes) \
                or not all(CAUSE_RE.fullmatch(c) for c in causes):
            raise Refusal("record-review needs a 40/64 hex revision and stable ORIGIN:KEY causes only for blocked")
        self.reviews.append(dict(increment=n, spawn=spawn, role=rows[-1]["role"], revision=revision,
                                 verdict=verdict, causes=sorted(set(causes))))
        self.write_record()
        return f"recorded: {rows[-1]['role']} {verdict} for increment {n} ({spawn})"


def evidence_identity(top: Path, command: str, env: str, inputs: list[str]) -> str:
    """What a check's result depends on, as one hash: the command, the stated
    environment, and the bytes (not the commit) of every input file, a directory
    taken file by file. A changed input, command or environment is a new identity."""
    h = hashlib.sha256()
    h.update(json.dumps([command, env], ensure_ascii=False).encode() + b"\0")
    for name in sorted(inputs):
        p = (top / name)
        files = sorted(f for f in p.rglob("*") if f.is_file() and ".git" not in f.parts) if p.is_dir() \
            else [p] if p.is_file() else []
        if not files:
            raise Refusal(f"evidence input {name}: no such file or directory")
        for f in files:
            h.update(f.relative_to(top).as_posix().encode() + b"\0" + f.read_bytes() + b"\0")
    return h.hexdigest()


SHEET_SECTIONS = ("Interfaces", "Shared values", "Decisions", "Acceptance")
SHEET_TEMPLATE = """# Build sheet: increment {n} — {title}

<!-- The authored part of this increment's build sheet (plan 9.1). The contract
text, the change map, the evidence and the gate are printed by
`cycle.py sheet {n} --unit <unit>` at brief time and are not copied here. An
`open:` line holds the increment until it is answered; a decision's home is a
§6 row or an ADR, and this file points at it. -->

## Interfaces
- <each interface the spec or §6 fixes that this increment adds or changes: name, parameters, types, errors; or "none">
- callees: <path:start-end of each existing function or endpoint it calls>

## Shared values
- <value> — owner: <file> — fixed by the contract (pin it in the test from the spec's §8 cases) | free (assert the behavior it drives, never the value)

## Decisions
- <decision> → <§6 row or ADR-NNNN>
- open: <a question still unanswered; the increment is held until it is answered>

## Acceptance
- <each reviewer checklist item that applies, written as a check the implementer answers before handback>
"""


def gate_counts(text: str) -> tuple[str, bool]:
    """(the counts a test runner reported, whether it collected nothing), read from
    pytest, JUnit/Maven/Gradle, Jest/Vitest and go test summaries; `counts not read`
    when none matches, which is not a failure by itself."""
    found = []
    zero = False
    m = re.findall(r"(\d+) (passed|failed|skipped|errors?|deselected|xfailed)", text)
    if re.search(r"=+ .*(passed|failed|error|no tests ran).* =+", text):
        if m:
            found.append(", ".join(f"{a} {b}" for a, b in m[-4:]))
        if re.search(r"no tests ran|collected 0 items", text):
            zero = True
    mv = re.findall(r"Tests run: (\d+), Failures: (\d+), Errors: (\d+), Skipped: (\d+)", text)
    if mv:
        t = mv[-1]
        found.append(f"{t[0]} run, {t[1]} failures, {t[2]} errors, {t[3]} skipped")
        zero = zero or t[0] == "0"
    js = re.search(r"Tests:\s+(.*?\d+ total)", text)
    if js:
        found.append(js.group(1))
        zero = zero or bool(re.search(r"\b0 total", js.group(1)))
    if re.search(r"^ok\s+\S+", text, re.M) or re.search(r"^FAIL\s+\S+", text, re.M):
        found.append("go test: " + ", ".join(re.findall(r"^(ok|FAIL)\s+\S+", text, re.M)[:3]))
    if re.search(r"no tests to run|No tests found", text):
        zero = True
    return ("; ".join(found) or "counts not read"), zero


def gate_failures(text: str) -> list[str]:
    """Each failing test with its class: `error` (the test did not run to its
    assertion: an import, a fixture, a compile error) or `assertion` (it ran and
    the behavior differed), so a RED failing for the wrong reason shows."""
    out = []
    for m in re.finditer(r"^(FAILED|ERROR) (\S+)(?: - (.*))?$", text, re.M):
        msg = m.group(3) or ""
        cls = "error" if m.group(1) == "ERROR" or ("Error" in msg and "AssertionError" not in msg) else "assertion"
        out.append(f"{cls}: {m.group(2)}" + (f" — {m.group(3)[:120]}" if m.group(3) else ""))
    for m in re.finditer(r"^\[ERROR\]\s+(\S+)\s.*?<<< (FAILURE|ERROR)!", text, re.M):
        out.append(f"{'assertion' if m.group(2) == 'FAILURE' else 'error'}: {m.group(1)}")
    if not out:
        tail = [l for l in text.strip().splitlines() if l.strip()][-8:]
        out = ["(no test summary read; the last lines of the log follow)"] + tail
    return out


def known_roles() -> set[str]:
    """The roles a result may be recorded by: every agent the graph's roster holds,
    and `session` for the orchestrating session itself."""
    roles = {"session"}
    for f in (HERE / "agents").glob("*.md"):
        m = re.search(r"^name:\s*(\S+)\s*$", f.read_text(encoding="utf-8", errors="replace"), re.M)
        if m:
            roles.add(m.group(1))
    return roles


def evidence_main(argv: list[str]) -> int:
    """`cycle.py evidence record|check`: reuse of a check result whose inputs have
    not changed (`delegation.evidence-reuse`). A record holds the command, the
    identity, the result, the role that ran it, when, and how long it stays fresh;
    a check says `reuse` only when every one of those still holds, and `run: <reason>`
    otherwise. Every doubt answers `run`."""
    import datetime
    import platform
    ap = argparse.ArgumentParser(prog="cycle.py evidence")
    ap.add_argument("action", choices=("record", "check"))
    ap.add_argument("--unit", required=True)
    ap.add_argument("--plan", default=str(HERE / "plans" / "grill.md"))
    ap.add_argument("--command", required=True, help="the exact command the check ran")
    ap.add_argument("--input", action="append", default=[],
                    help="a plant-relative file or directory the result depends on")
    ap.add_argument("--tree", action="store_true",
                    help="every file git tracks and every untracked file it does not ignore, outside "
                         "docs/graph/plans/; ignored inputs (installed dependencies, env files, generated code) "
                         "are not in it and belong in --env")
    ap.add_argument("--env", default="",
                    help="what the result depends on outside the inputs: runtime and dependency versions, "
                         "flags, ignored files; the interpreter and platform are added to it. Required to "
                         "record; a check without it tries each environment recorded for the same command, "
                         "still bound to this interpreter and platform")
    ap.add_argument("--result", choices=("pass", "fail"), help="record: the result, required")
    ap.add_argument("--by", default="", help="record: the role that ran it (a roster role or `session`), required")
    ap.add_argument("--fresh-for", type=int, default=0, help="record: seconds the result stays valid")
    ap.add_argument("--external", action="store_true",
                    help="record: the result depends on external state, time, credentials, a deployment or "
                         "nondeterminism; it is never reused")
    ap.add_argument("--not-by", action="append", default=[],
                    help="check: refuse a record made by this role (independence)")
    a = ap.parse_args(argv)
    try:
        plan = Path(a.plan)
        if "/" in a.unit or a.unit in ("", ".", ".."):
            raise Refusal(f"--unit {a.unit!r}: one directory name under the plan's directory")
        if a.action == "record" and not a.env.strip():
            raise Refusal("record needs --env: what the result depends on outside its inputs")
        if a.env and not a.env.strip():
            raise Refusal("--env cannot be blank")
        top = HERE.parent.parent.resolve()
        for name in a.input:
            if Path(name).is_absolute() or ".." in Path(name).parts:
                raise Refusal(f"evidence input {name}: give a path relative to the plant root")
        inputs = list(a.input)
        if a.tree:
            r = subprocess.run(["git", "-C", str(top), "ls-files", "--cached", "--others", "--exclude-standard"],
                               capture_output=True, text=True)
            if r.returncode != 0:
                raise Refusal("--tree needs a git checkout at the plant root")
            # the plans hold this ledger and the batch record, which change with every record
            inputs += [p for p in r.stdout.splitlines()
                       if p and not p.startswith("docs/graph/plans/") and (top / p).is_file()]
        if not inputs:
            raise Refusal("name the inputs with --input, or take the whole tree with --tree")
        here = f" | python {platform.python_version()} | {platform.platform()}"
        path = plan.parent / a.unit / "evidence.jsonl"
        raw = []
        for line in path.read_text(encoding="utf-8").splitlines() if path.is_file() else []:
            try:
                raw.append(json.loads(line))
            except ValueError:
                raw.append(None)
        if a.env:
            envs = [a.env.strip()]
        else:   # the environments recorded for this command, re-bound to this interpreter and platform
            envs = sorted({str(r.get("env", "")).split(" | python ")[0] for r in raw
                           if isinstance(r, dict) and r.get("command") == a.command and r.get("env")})
        idents = {evidence_identity(top, a.command, e + here, inputs): e for e in envs}
        env = (a.env.strip() + here) if a.env else ""
        ident = next(iter(idents), "") if a.env else ""
        now = datetime.datetime.now(datetime.timezone.utc)
        if a.action == "record":
            if a.result is None:
                raise Refusal("record needs --result pass|fail")
            if a.by not in known_roles():
                raise Refusal(f"record needs --by ROLE, a roster role or `session` (got {a.by!r})")
            if a.fresh_for <= 0 and not a.external:
                raise Refusal("record needs --fresh-for SECONDS (how long the result stays valid), or --external")
            rec = dict(id=ident, command=a.command, env=env,
                       inputs=sorted(a.input) + (["--tree"] if a.tree else []), result=a.result,
                       by=a.by, fresh_for=a.fresh_for, external=a.external,
                       at=now.isoformat(timespec="seconds"))
            path.parent.mkdir(parents=True, exist_ok=True)
            with open(path, "a", encoding="utf-8") as fh:
                fh.write(json.dumps(rec, ensure_ascii=False) + "\n")
            print(f"recorded: {a.result} by {a.by} {ident[:12]} ({a.command})")
            return 0
        rows = []
        for r in raw:
            try:
                if not isinstance(r, dict):
                    raise ValueError
                if r.get("id") in idents:
                    r["_at"] = datetime.datetime.fromisoformat(r["at"])
                    rows.append(r)
            except (ValueError, KeyError, TypeError):
                print(f"run: the ledger {path.name} holds a malformed record; nothing is reused from it")
                return 1
        ident = rows[0]["id"] if rows else (ident or "none")
        if not rows:
            print(f"run: no recorded result for these inputs, command and environment ({ident[:12]})")
            return 1
        if any(r.get("external") for r in rows):
            print(f"run: a recorded result depends on external state ({ident[:12]})")
            return 1
        if any(r.get("result") != "pass" for r in rows):   # mixed results on one identity: nondeterminism
            print(f"run: these inputs have a recorded failure, so a pass on them is not trusted ({ident[:12]})")
            return 1
        roles = known_roles()
        usable = [r for r in rows if r.get("by") in roles and r.get("by") not in a.not_by]
        if not usable:
            print(f"run: no recorded result here was made by a known role outside "
                  f"{', '.join(a.not_by) or 'the excluded ones'} ({ident[:12]})")
            return 1
        r = max(usable, key=lambda x: x["_at"])
        age = (now - r["_at"]).total_seconds()
        if age > int(r.get("fresh_for", 0)):
            print(f"run: the recorded result is {int(age)} s old, fresh for {r.get('fresh_for')} s ({ident[:12]})")
            return 1
        print(f"reuse: pass by {r['by']} at {r['at']}, same inputs, command and environment ({ident[:12]})")
        return 0
    except Refusal as e:
        print(f"cycle: {e}", file=sys.stderr)
        return 2


def main(argv: list[str]) -> int:
    if argv and argv[0] == "evidence":
        return evidence_main(argv[1:])
    cmd = argv[0] if argv and argv[0] in ("record-red", "record-tip", "record-design", "record-review",
                                          "sheet", "gate", "precheck") else None
    ap = argparse.ArgumentParser(prog=f"cycle.py{' ' + cmd if cmd else ''}", description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    if cmd == "record-red":
        ap.add_argument("increment", type=int)
        ap.add_argument("--file", action="append", default=[])
        ap.add_argument("--test", action="append", default=[])
        ap.add_argument("--wrong")
        ap.add_argument("--ruling")
    elif cmd == "record-tip":
        ap.add_argument("--not-run", action="append", default=[])
        ap.add_argument("--fail", nargs=2, action="append", default=[], metavar=("N", "ID"))
    elif cmd == "record-design":
        ap.add_argument("increments", nargs="+", type=int)
        ap.add_argument("--evidence", required=True)
        ap.add_argument("--challenge", default="")
        ap.add_argument("--resolution", default="")
    elif cmd == "record-review":
        ap.add_argument("increment", type=int)
        ap.add_argument("--spawn", required=True)
        ap.add_argument("--revision", required=True)
        ap.add_argument("--verdict", choices=("accepted", "blocked"), required=True)
        ap.add_argument("--cause", action="append", default=[])
    elif cmd in ("sheet", "gate", "precheck"):
        ap.add_argument("increment", type=int)
        if cmd == "sheet":
            ap.add_argument("--init", action="store_true", help="write the authored part's skeleton")
    if not cmd:
        ap.add_argument("--next", action="store_true",
                        help="after the report, the spawn each ready batch authorizes, parameters filled in")
    ap.add_argument("--unit", required=True, help="the unit of work: docs/graph/plans/<unit>/")
    ap.add_argument("--plan", default=str(HERE / "plans" / "grill.md"))
    args = ap.parse_args(argv[1:] if cmd else argv)
    try:
        if "/" in args.unit or args.unit in ("", ".", ".."):
            raise Refusal(f"--unit {args.unit!r}: one directory name under the plan's directory")
        cyc = Cycle(Path(args.plan), args.unit)
        if cmd == "record-red":
            print(cyc.record_red(args.increment, args.file, args.test, args.wrong, args.ruling))
            return 0
        if cmd == "record-tip":
            print(cyc.record_tip(args.not_run, args.fail))
            return 0
        if cmd == "record-design":
            print(cyc.record_design(args.increments, args.evidence, args.challenge, args.resolution))
            return 0
        if cmd in ("sheet", "gate", "precheck"):
            if args.increment not in cyc.order:
                raise Refusal(f"increment {args.increment} is not in §9")
            if cmd == "sheet":
                print(cyc.init_sheet(args.increment) if args.init else "\n".join(cyc.projection(args.increment)))
                return 0
            rc, lines = (cyc.run_gate if cmd == "gate" else cyc.precheck)(args.increment, cyc.unit_dir / "gates")
            print("\n".join(lines))
            return rc
        if cmd == "record-review":
            print(cyc.record_review(args.increment, args.spawn, args.revision, args.verdict, args.cause))
            return 0
        lines, rc = cyc.report()
        if getattr(args, "next", False):
            lines += cyc.next_actions()
    except Refusal as e:
        print(f"cycle: {e}", file=sys.stderr)
        return 2
    print("\n".join(lines))
    return rc


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
