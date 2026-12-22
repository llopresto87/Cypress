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
    appears in the slug of a GREEN commit subject on the current branch of
    the plant or of any git repository directly under the plant root, in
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
  python3 docs/graph/cycle.py --unit UNIT [--plan P] [--next] [--accepted]
  python3 docs/graph/cycle.py gate|precheck N --unit UNIT [--timeout S] [--rerun] [--by ROLE] [--not-by ROLE]...
  python3 docs/graph/cycle.py precheck N,M --unit UNIT --spawn ID --by implementer [--plan P]
  python3 docs/graph/cycle.py evidence record|check --unit UNIT --command CMD --input PATH... [--env E]
      [--result pass|fail] [--by ROLE] [--fresh-for SECONDS | --external] [--not-by ROLE]...
  python3 docs/graph/cycle.py record-red N --unit UNIT --file PATH... --test ID... [--ruling RID]
  python3 docs/graph/cycle.py record-red N --unit UNIT --wrong "REASON"
  python3 docs/graph/cycle.py test-size [--allow LINES --owner WORDS]
  python3 docs/graph/cycle.py record-tip --unit UNIT [--not-run ID]... [--fail N ID]...

`--next` adds, per ready batch, the spawn it authorizes with every parameter the
tools decide filled in (role, kind, label, effort, model class, evidence owed, the
record command after the handback) and names what stays the lead's judgment.
For governed GREENs with a commit or verdict, it lists pending review handoffs.
These are advice. Only actual checks and recorded verdicts establish evidence.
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

`gate N` and `precheck N` run through that ledger: a recorded pass for the same command, tree, authored sheet and
environment also needs recorded execution proof for a behavioral gate. An interpreted run is recorded (a timeout, an interruption or an uninterpretable
result never is), and a run that cannot show a test executed has not passed; a non-test gate says
`non-test` in its `Gate:` line. `precheck` sorts the files changed since the worker's brief was
composed into the row's own, the dirty-before and another lane's, says when git cannot
attribute them, and weighs the row's tests against its code. `test-size` weighs the whole project's. `--accepted` makes the report exit 1 while a landed governed GREEN has no current accepted outcome.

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
import datetime
import hashlib
import importlib.util
import json
import os
import re
import shlex
import stat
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
# An id is grill-lint.py's INC_ID: a number, optionally lettered (`35d4`).
POSITIVE_INC_ID = r"[1-9][0-9]*(?:[a-z][a-z0-9]*)?"
NAMED_RE = re.compile(r"\bincrements?\s+(\d+(?:[a-z][a-z0-9]*)?(?:\s*(?:,|and|to|-|–)\s*\d+(?:[a-z][a-z0-9]*)?)*)\b", re.I)
SHA_RE = re.compile(r"^[0-9a-f]{64}$")
SLUG_RE = re.compile(r"\b[A-Z][A-Z0-9_]{2,}\b")
GREEN_SUBJECT = re.compile(r"^(?:feat|fix)\([^)]*\): (.+?) — (?:implements|fixes|adds regression for) SPEC-\d+\s*$")
# Children of the plant root never searched for a nested code repository.
NOT_CODE = {"tmp", "build", "dist", "out", "target", "node_modules"}
TEST_PATH_RE = re.compile(r"(^|/)(tests?|__tests__|e2e|fixtures|testdata|androidTest)(/|$)|(^|/)test_[^/]*$"
                          r"|[._-](test|spec)\.[^/]+$|(Tests?|IT)\.\w+$")
NOT_OURS_RE = re.compile(r"^(docs/graph|\.[\w-]+)/|(^|/)(node_modules|vendor|third_party|dist|build|target|generated)/|\.min\.")
CODE_EXT = frozenset("c cc cpp cs cu css dart ex go groovy h hpp java js jsx kt kts lua m mjs php pl py rb rs scala scss "
                     "sh sql svelte swift ts tsx vue".split())
TEST_FLOOR = 60   # added test lines under which size is not a question (`test-first.budget`)
SIZE_RECORD = Path(".cypress") / "test-size.json"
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


def grill_lint(rel=str, engines=None):
    """(the first engine with plan_graph, pack and increment ordering, the older engine it
    passed over or None). SPEC-0011 CYCLE_DRIVER_FALLS_BACK_TO_THE_TEMPLATE_ENGINE.
    `engines` replaces the nearest-first list: cycle-export.py passes only the
    seed's own template, never a copy that sits in the plant it reads."""
    sys.dont_write_bytecode = True      # the report writes nothing, not even a bytecode cache
    older = None
    for path in (ENGINES if engines is None else engines):
        if path.is_file():
            spec = importlib.util.spec_from_file_location("cypress_grill_lint", path)
            mod = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(mod)
            if all(hasattr(mod, attr) for attr in ("plan_graph", "pack", "inc_key")):
                mod.ENGINE_PATH = path
                return mod, older
            older = older or path
    if older is not None:
        raise Refusal(f"{rel(older)}: predates cycle.py (no plan_graph or pack), and so does every "
                      f"engine beside it; graft the plant")
    raise Refusal(f"{HERE / 'grill-lint.py'}: not found beside cycle.py")


def named(text: str) -> set[str]:
    """Increment ids a text names: `increment 7`, `increments 3, 4`, `1-8`, `35d4`."""
    out: set[str] = set()
    for m in NAMED_RE.finditer(text or ""):
        parts = re.split(r"\s*(?:,|and)\s*", m.group(1))
        for p in parts:
            r = re.split(r"\s*(?:to|-|–)\s*", p)
            if len(r) == 2 and r[0].isdigit() and r[1].isdigit() and 0 <= int(r[1]) - int(r[0]) <= 1000:
                out.update(map(str, range(int(r[0]), int(r[1]) + 1)))
            else:  # a lettered endpoint (`35d4`) names itself; no expansion
                out.update(x for x in r if x)
    return out


def git(top: Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(["git", "-C", str(top), *args], capture_output=True, text=True, errors="replace")


def line_changes(repo: Path, base: str) -> dict[str, int]:
    """Net lines each file of `repo` gained since `base`, the working tree and new files included."""
    diff = git(repo, "diff", base, "--numstat", "--no-renames", "-z")
    new = git(repo, "ls-files", "--others", "--exclude-standard", "-z")
    if diff.returncode or new.returncode:
        raise Refusal(f"git cannot compare {repo.name} with {base[:10]}")
    out = {}
    for rec in diff.stdout.split("\0"):
        part = rec.split("\t", 2)
        if len(part) == 3 and part[0].isdigit():      # a binary file reads `-`
            out[part[2]] = int(part[0]) - int(part[1])
    for path in filter(None, new.stdout.split("\0")):
        try:
            out[path] = (repo / path).read_bytes().count(b"\n")
        except OSError:
            continue
    return out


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


def own_blocks(text: str, own: set[str], every: set[str], n: str) -> str:
    """A shared section as one increment's design reads it (design-v3): a block
    (a table row, a list item, a fenced block or a paragraph) that names other
    contracts or increments, and none of this one's, belongs to them and is left
    out. A block that names none is shared and stays, so a doubt holds."""
    blocks, cur, fence = [], [], False
    for line in text.splitlines():
        s = line.strip()
        if s.startswith("```"):
            if not fence and cur and cur[-1].strip():
                blocks.append(cur)
                cur = []
            cur.append(line)
            fence = not fence
            if not fence:
                blocks.append(cur)
                cur = []
            continue
        if not fence and (not s or s.startswith("|") or re.match(r"(?:[-*]|\d+\.)\s", line)):
            blocks.append(cur)
            cur = []
        if s or fence:
            cur.append(line)
    blocks.append(cur)
    out = []
    for b in blocks:
        body = "\n".join(b)
        named = {w for w in re.findall(r"\b[A-Z][A-Z0-9_]*\b", body) if w in every}
        incs = {x for m in re.finditer(r"\bincrements?\s+((?:\d+[a-z]?\d*(?:\s*(?:,|and|to|–|-)\s*)?)+)", body, re.I)
                for x in re.findall(r"\d+[a-z]?\d*", m.group(1))}
        if body.strip() and (not (named or incs) or named & own or str(n) in incs):
            out.append(body)
    return "\n".join(out)


def design_floor(gl, sections: dict) -> str | None:
    """Absent is a legacy plan; malformed is not a waiver."""
    values = DESIGN_RE.findall(gl.mask_fences(sections.get(0, "")))
    if not values:
        return None
    if len(values) != 1 or not re.fullmatch(rf"from {POSITIVE_INC_ID}", values[0]):
        raise Refusal("§0 Design readiness must occur once as `from N` (positive increment number)")
    return values[0].split()[1]


def meaningful(value: str) -> bool:
    return bool(value.strip()) and not value.strip().startswith("<") and value.strip().lower() not in {"none", "n/a", "pending", "tbd", "—"}


def _design_index(gl, path: Path, raw: str):
    """Parse common design sections and contract blocks once per spec snapshot."""
    text = gl.strip_comments(raw)
    status = gl.spec_status(text)
    if status not in {"draft", "active", "implemented"}:
        raise Refusal(f"{path.name}: design spec status {status!r} cannot authorize work")
    secs = gl.sections(text)
    meta = gl.mask_fences(secs.get(0, ""))
    trust = bool(re.search(r"^\s*-\s*\*\*Trust path:\*\*\s*yes\b", meta, re.M | re.I))
    # A tick in §0 records who checked, not what was designed: design-v3 leaves it out.
    common = [line.strip() for line in meta.splitlines()
              if re.match(r"^\s*-\s*\*\*(Trust path|Contract form|Sign-offs):\*\*", line, re.I)]
    shared = [line for line in common if "sign-offs" not in line.lower()]
    body = secs.get(4, "")
    matches = list(gl.CONTRACT_DECL_RE.finditer(gl.mask_fences(body)))
    selected = {}
    for i, m in enumerate(matches):
        slug = m.group(1)
        end = matches[i + 1].start() if i + 1 < len(matches) else len(body)
        # Stop at the next non-contract subsection, e.g. declared values.
        heading = re.search(r"^###\s", gl.mask_fences(body[m.end():end]), re.M)
        if heading:
            end = m.end() + heading.start()
        block = body[m.start():end].strip()
        # Only the result on a Check line changes during ordinary execution.
        block = re.sub(r"(^\s*-\s*\*\*Check:\*\*\s*run[^\n]*?)\s*→[^\n]*$", r"\1", block, flags=re.M)
        block = re.sub(r"(^\s*-\s*\*\*Check:\*\*\s*review)\s*[—–-][^\n]*$", r"\1", block, flags=re.M)
        selected[slug] = None if slug in selected else block
    # Ticking an acceptance criterion records progress, not a design change.
    secs[9] = re.sub(r"^(\s*-\s*)\[[xX]\]", r"\1[ ]", secs.get(9, ""), flags=re.M)
    common += [f"§{n}: {secs.get(n, '').strip()}" for n in (1, 2, 3, 5, 6, 7, 8, 9)]
    parts = {n: secs.get(n, "").strip() for n in (1, 2, 3, 5, 6, 7, 8, 9)}
    return common, selected, trust, shared, parts


def spec_design(gl, path: Path, slugs: set[str], *, cycle=None, own: str = "") -> tuple[list[str], bool]:
    """A duplicate invalidates only a decision that needs that contract. With `own`
    (an increment id) the shared sections are read as design-v3 reads them."""
    if cycle is None:
        index = _design_index(gl, path, read_utf8(path, str(path)))
    else:
        if path not in cycle.design_specs:
            cycle.design_specs[path] = _design_index(gl, path, cycle.spec_text(path))
        index = cycle.design_specs[path]
    common, selected, trust, shared, sections = index
    if own:
        common = shared + [f"§{k}: {v if k == 5 else own_blocks(v, slugs, set(selected), own)}"
                           for k, v in sections.items()]
    for slug, block in selected.items():
        if block is None and slug in slugs:
            raise Refusal(f"{path.name}: duplicate contract {slug}")
    missing = slugs - selected.keys()
    if missing:
        raise Refusal(f"{path.name}: missing design contracts {', '.join(sorted(missing))}")
    return common + [selected[s] for s in sorted(slugs)], trust


class Cycle:
    def __init__(self, plan: Path, unit: str, *, plan_text: str | None = None):
        self.plan = plan.resolve()
        if not self.plan.is_file():
            raise Refusal(f"{plan}: no plan")
        # A graph inside a non-Git umbrella may itself sit in an unrelated checkout.
        self.top = next((d for d in self.plan.parents if (d / "docs" / "graph").is_dir()), None)
        if self.top is None:
            r = git(self.plan.parent, "rev-parse", "--show-toplevel")
            self.top = Path(r.stdout.strip()).resolve() if r.returncode == 0 else self.plan.parent
        self.unit_dir = self.plan.parent / unit
        self.record_path = self.unit_dir / "batch-record.txt"
        self.gl, self.older_engine = grill_lint(self.rel)
        # One decision snapshot, just like the plan, records and questions.
        # Never share it across a gate, another process or a revalidation.
        self.specs: dict[Path, str] = {}
        self.design_specs = {}
        self.owner_inputs = {}
        if plan_text is None:
            self._read_plan()
        else:
            self._parse_plan(plan_text)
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
    def spec_text(self, path: Path) -> str:
        if path not in self.specs:
            self.specs[path] = read_utf8(path, str(path))
        return self.specs[path]

    def _read_plan(self):
        self._parse_plan(self.plan.read_text(encoding="utf-8", errors="replace"))

    def _parse_plan(self, raw: str):
        """The plan's decisions from its text; no file is touched (cycle-export.py
        feeds it text it read through the plant-root confinement)."""
        gl = self.gl
        text = gl.strip_comments(raw)
        self.plan_sections = gl.sections(text)
        self.design_floor = design_floor(gl, self.plan_sections)
        sheets = SHEET_RE.findall(gl.mask_fences(self.plan_sections.get(0, "")))
        if sheets and (len(sheets) != 1 or not re.fullmatch(rf"from {POSITIVE_INC_ID}", sheets[0])):
            raise Refusal("§0 Build sheets must occur once as `from N` (positive increment number)")
        self.sheet_floor = sheets[0].split()[1] if sheets else None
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

    def _known(self, n: str, where: str) -> str:
        if n not in self.order:
            raise Refusal(f"{where}: increment {n} is not in §9 of {self.rel(self.plan)}")
        return n

    def _read_record(self):
        self._blank_record()
        if not self.record_path.is_file():
            return
        shown = self.rel(self.record_path)
        self._parse_record(read_utf8(self.record_path, shown), shown)

    def _blank_record(self):
        self.red: dict[str, dict[str, str]] = {}
        self.tests: dict[str, set[str]] = {}
        self.wrong: dict[str, str] = {}
        self.design: dict[str, dict] = {}
        self.reviews: list[dict] = []
        self.ruled: set[tuple[str, str, str, str]] = set()
        self.expected: set[str] = set()
        self.not_run: set[str] = set()
        self.fails: set[tuple[str, str]] = set()

    def _parse_record(self, text: str, shown: str):
        """The batch record's lines from its text (state initialised by _read_record)."""
        extra: list[tuple[str, str, str, str]] = []
        for i, raw in enumerate(text.splitlines(), 1):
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
        self.in_flight: dict[str, tuple[str, str]] = {}
        log = self.plan.parent / "spawns.jsonl"
        self.spawns: list[dict] = []
        if not log.is_file():
            return
        self._parse_spawns(read_utf8(log, self.rel(log)), self.rel(log))

    def _parse_spawns(self, text: str, shown: str):
        for i, raw in enumerate(text.splitlines(), 1):
            if not raw.strip():
                continue
            try:
                row = json.loads(raw)
            except ValueError:
                row = None
            if not isinstance(row, dict):
                raise Refusal(f"{shown}:{i}: not a JSON object")
            # Compare numeric, legacy string and lettered log entries as plan IDs.
            if isinstance(row.get("increments"), list):
                row["increments"] = [str(n) for n in row["increments"]]
            self.spawns.append(row)

    def _read_questions(self):
        self.entries: list[dict] = []
        qdir = self.unit_dir / "questions"
        if not qdir.is_dir():
            return
        files = sorted(qdir.glob("batch-*.md"),
                       key=lambda p: (int(m.group(1)) if (m := re.search(r"(\d+)", p.stem)) else 0, p.name))
        self._parse_questions([(p.name, p.read_text(encoding="utf-8", errors="replace")) for p in files])

    def _parse_questions(self, files: list[tuple[str, str]]):
        """Question entries from (file name, text) pairs already in batch order."""
        self.entries = []
        for name, text in files:
            ruled = set(re.findall(r"^###\s+R(\d+\.\d+)\b", text, re.M))
            for m in re.finditer(r"^##\s+Q(\d+\.\d+)\b.*?$(.*?)(?=^##\s|\Z)", text, re.M | re.S):
                body = dict((k.lower(), v.strip()) for k, v in
                            re.findall(r"^-\s*(where|work held|proposed reading):(.*)$", m.group(2), re.M | re.I))
                self.entries.append({
                    "id": "Q" + m.group(1), "key": tuple(int(x) for x in m.group(1).split(".")),
                    "file": f"questions/{name}", "ruled": m.group(1) in ruled,
                    "provisional": body.get("proposed reading", "").lower().startswith("provisional"),
                    "text": f"{body.get('where', '')} {body.get('work held', '')}"})

    def _commit_roots(self):
        """Read only the umbrella and its immediate, independent worktrees."""
        yield self.top
        try:
            children = sorted(self.top.iterdir())
        except OSError:
            return
        for child in children:
            if child.name.startswith(".") or child.name in NOT_CODE or child.is_symlink():
                continue
            if child.is_dir() and (child / ".git").exists():
                yield child

    def _read_commits(self):
        named_slugs = set()
        has_history = False
        for root in self._commit_roots():
            marker = root / ".git"
            if marker.is_symlink() or not (marker.is_dir() or marker.is_file()):
                continue
            log = git(root, "log", "--format=%s", "HEAD")
            if log.returncode:
                continue
            has_history = True
            for line in log.stdout.splitlines():
                if match := GREEN_SUBJECT.match(line):
                    named_slugs.update(SLUG_RE.findall(match.group(1)))
        self.committed: set[str] = set()
        self.unknown: list[str] = []
        for n in self.order:
            if not has_history or not self.contracts[n]:
                self.unknown.append(n)
            elif self.contracts[n] <= named_slugs:
                self.committed.add(n)

    # ---- derived state ---------------------------------------------------------
    def recorded(self) -> set[str]:
        return {n for n in self.red if n not in self.wrong}

    def lane_live(self, r: str) -> bool:
        """An observed RED holds its files as a live lane until its own GREEN commits."""
        return not any(g in self.committed for g in self.own_greens.get(r, []))

    def satisfied(self, d: str, n: str) -> bool:
        if self.phase[d] == "RED" and self.test_owner(d) == "none":
            return True     # no test is owed, so there is no RED to wait for
        if self.phase[d] == "RED":
            og = self.own_greens.get(d, [])
            if n in og:
                return d in self.recorded()
            return any(g in self.committed for g in og)
        return d in self.committed

    def touches(self, e: dict, n: str) -> int:
        """0, or the condition (1, or 2 for its own RED's test) an entry holds n under."""
        text = e["text"]
        if any(p in text for p in self.red.get(n, {})):
            return 2
        if n in named(text) or any(t in text for t in self.tokens[n]) \
                or self.contracts[n] & set(SLUG_RE.findall(text)):
            return 1
        return 0

    def governed(self, n: str) -> bool:
        return self.design_floor is not None and self.gl.inc_key(n) >= self.gl.inc_key(self.design_floor) and self.phase[n] in ("RED", "GREEN")

    def visual_design(self, n: str) -> list[Path]:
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

    def design_basis(self, n: str) -> tuple[str, str, str]:
        return self._design_basis(n, 3)

    def legacy_digest(self, n: str | int) -> str:
        """The digest design-v1 recorded: a row recorded before design-v2 stays
        ready until its inputs change, so no plant's recorded design goes stale
        by upgrading."""
        return self._design_basis(str(n), 1)[1]

    def _design_basis(self, n: str, version: int) -> tuple[str, str, str]:
        narrow = version > 1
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
        parts = [f"design-v{version}", str(n), title, block.strip()]
        shared = {s: (design_section if narrow and s in (6, 11) else str.strip)(self.plan_sections.get(s, ""))
                  for s in (4, 6, 8, 11)}
        if version > 2:
            own = set().union(*refs.values()) if refs else set()
            every = {slug for b in self.inc_blocks.values()
                     for _sid, slug in self.gl.CONTRACT_REF_RE.findall(self.gl.fields(b[1]).get("Spec contracts", ""))}
            shared.update({s: own_blocks(shared[s], own, every, n) for s in (6, 8, 11)})
        parts += [f"§{s}: {v}" for s, v in shared.items()]
        consequential = self.label[n] in ("medium-hard", "hard")
        for sid, slugs in sorted(refs.items()):
            candidates = sorted((self.plan.parent.parent / "specs").glob(sid + "-*.md"))
            if len(candidates) != 1:
                raise Refusal(f"increment {n}: expected one spec {sid} in {self.plan.parent.parent / 'specs'}")
            content, trust = spec_design(self.gl, candidates[0], slugs, cycle=self,
                                         own=str(n) if version > 2 else "")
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

    def review_holds(self, n: str) -> list[str]:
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

    def design_hold(self, n: str) -> str:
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
        if not row:   # a routine row has nothing to reconcile: its own `Design:` line is the record
            return "" if risk == "routine" else "no reconciled design recorded"
        # design-v2 read every shared section whole: a row recorded under it stays ready
        # until its inputs change, so an upgrade holds nothing.
        # design-v1 never hashed the sheet: it stays valid for a row that owes and holds no
        # sheet, and for no row whose sheet is required or has been written since
        if row["digest"] not in (digest, self._design_basis(n, 2)[1]) and (self.sheet_required(n) or self.sheet_path(n).is_file()
                                        or row["digest"] != self.legacy_digest(n)):
            return "approved design is stale; reconcile affected changes and record-design again"
        if risk == "consequential" and not meaningful(row["challenge"]):
            return "independent consequential design challenge not recorded"
        holds = self.review_holds(n)
        return "reopen causal decision: " + ", ".join(holds) if holds else ""

    def question_state(self):
        """(the unruled question entries, those that hold work, those that touch no
        increment), from the question files and the plan alone."""
        unruled = sorted((e for e in self.entries if not e["ruled"]), key=lambda e: (e["file"], e["key"]))
        holding = [e for e in unruled if not e["provisional"]]
        return unruled, holding, [e for e in holding if not any(self.touches(e, n) for n in self.order)]

    def ruling_hold(self, n: str, holding: list) -> str:
        """The hold condition of `delegation.waves` 1-3 that holds increment n, or ""
        (from the plan, the batch record and the question files alone: no git, no
        file read). The cycle report and cycle-export.py both read it here."""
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
        return min(why, key=lambda w: w[0])[1] if why else ""

    def _flight_targets(self, row: dict) -> set[str]:
        """Structured author assignments take precedence over names in free text."""
        cue, group = "first_case" in row, "precheck_basis" in row
        unit, ids = row.get("unit"), row.get("increments")
        author = row.get("role") == "implementer" and row.get("kind") == "increment"
        local = self.unit_dir.name
        if not (cue or group):
            # Legacy rows carry no checked grant. Preserve their task fallback
            # and never let a malformed historical entry disable other units.
            if author and isinstance(unit, str) and unit:
                if unit != local:
                    return set()
                if isinstance(ids, list) and ids and all(re.fullmatch(POSITIVE_INC_ID, n) for n in ids):
                    return set(ids)
            return named(str(row.get("task", ""))) & self.order.keys()
        valid_unit = isinstance(unit, str) and unit.strip() and "/" not in unit and unit not in (".", "..")
        if valid_unit and unit != local:
            return set()   # assignment validation is local to the selected unit
        kind = "first-case" if cue else "grouped precheck"
        if not (author and valid_unit and not (cue and group)
                and isinstance(ids, list) and all(re.fullmatch(POSITIVE_INC_ID, n) for n in ids)
                and len(set(ids)) == len(ids)):
            raise Refusal(f"spawns.jsonl: invalid {kind} assignment")
        if cue:
            item, design = row["first_case"], row.get("design")
            if not (type(item) is int and item > 0 and len(ids) == 1
                    and isinstance(design, dict) and design.keys() == set(ids)
                    and isinstance(design[ids[0]], str) and SHA_RE.fullmatch(design[ids[0]])):
                raise Refusal("spawns.jsonl: invalid first-case assignment")
        elif group and (len(ids) < 2 or not SHA_RE.fullmatch(str(row["precheck_basis"]))):
            raise Refusal("spawns.jsonl: invalid grouped precheck assignment")
        return set(ids)

    def state(self):
        nums = sorted(self.order, key=self.order.get)
        recorded = self.recorded()
        unruled, holding, unattributed = self.question_state()
        held: dict[str, str] = {}
        for n in nums:
            why = self.ruling_hold(n, holding)
            if why:
                held[n] = why
            elif n not in self.committed or (self.governed(n) and self.review_holds(n)):
                design = self.design_hold(n)
                via = next((d for d in self.deps[n] if d in held), None)
                if design:
                    held[n] = f"design readiness: {design}"
                elif via is not None:
                    prefix = "design readiness: " if held[via].startswith("design readiness:") else ""
                    held[n] = prefix + f"with increment {via}, which it depends on"

        flight: dict[str, str] = {}
        waits: list[str] = []
        for row in self.spawns:
            role = str(row.get("role", ""))
            for n in sorted(self._flight_targets(row), key=self.gl.inc_key):
                # An amended plan cannot retroactively invalidate a well-formed
                # log. Retain the visible lane until reconciled, never guess a
                # replacement target from the task or revive the old offer.
                if n not in self.phase:
                    waits.append(f"reconcile: increment {n} left this plan. Check the old assignment before dispatch.")
                    continue
                ph = self.phase[n]
                if ph != "GREEN" and ("first_case" in row or "precheck_basis" in row):
                    if n not in self.committed:
                        flight[n] = ("was assigned as GREEN, reconcile the old lane before dispatch. "
                                     "Use a fresh unit for replacement work")
                    continue
                fits = (role == "tester") if ph == "RED" else (role == "implementer") if ph == "GREEN" \
                    else role not in NOT_PROSE_WORKERS
                done = (n in self.red or n in self.wrong) if ph == "RED" else n in self.committed
                if fits and not done:
                    flight[n] = f"{row.get('spawn_id', '?')} ({role}), " + \
                        ("no RED recorded" if ph == "RED" else "not committed")

        lanes: list[tuple[str, str, set[str]]] = []     # (owner, file, increments the lane admits)
        for m in sorted(flight, key=self.gl.inc_key):
            lanes += [(m, t, {m}) for t in self.tokens[m]]
        for r in sorted(recorded, key=self.gl.inc_key):
            if self.lane_live(r):
                lanes += [(r, p, {r, *self.own_greens.get(r, [])}) for p in sorted(self.red[r])]
        ready: dict[str, list[str]] = {"RED": [], "prose": [], "GREEN": []}
        for n in nums:
            ph = self.phase[n]
            if ph not in ready or n in self.committed or n in held or n in flight \
                    or (ph == "RED" and (n in self.red or n in self.wrong or self.test_owner(n) == "none")):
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
        for r in sorted(recorded, key=self.gl.inc_key):
            if not self.lane_live(r):
                continue
            for p, want in sorted(self.red[r].items()):
                f = self.top / p
                now = sha256(f)[:12] if f.is_file() else "missing"
                if now != want[:12]:
                    mismatches.append(f"mismatch: {p} — increment {r} recorded {want[:12]}, now {now}")
        return held, unruled, unattributed, flight, waits, ready, expected, mismatches

    # ---- the report --------------------------------------------------------------
    def report(self, *, accepted_only=False, show_next=False) -> tuple[list[str], int]:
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
        out += [f"in flight: increment {n} — {flight[n]}" for n in sorted(flight, key=self.gl.inc_key)]
        out += waits
        out += [f"held: increment {n} — {held[n]}" for n in sorted(held, key=self.gl.inc_key)]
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
        queue = self.review_queue() if self.design_floor is not None else {}
        acceptance = self.acceptance_holds(queue)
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
            out += [f"acceptance held: {h}" for h in acceptance if "no recorded reviewer outcome" not in h]
            for n in sorted({r["increment"] for r in self.reviews}, key=self.order.get):
                rows = [r for r in self.reviews if r["increment"] == n]
                blocking = [r for r in rows if r["verdict"] == "blocked"]
                if blocking:
                    out.append(f"correction rounds: increment {n} — {len(blocking)} blocking pass(es) recorded")
                seen: set[str] = set()
                first_revision = blocking[0]["revision"] if blocking else None
                for r in blocking:
                    if r["revision"] != first_revision:  # two roles on the first revision are still one review round
                        out += [f"cause after a fix: increment {n} — {c} ({r['spawn']}), first named after "
                                f"an earlier blocking pass" for c in r["causes"] if c not in seen]
                    seen.update(r["causes"])
        why = []
        if unruled:
            why.append("unruled " + ", ".join(e["id"] + (" (provisional)" if e["provisional"] else "")
                                              for e in unruled))
        ruling_held = [n for n in held if not held[n].startswith("design readiness:")]
        if ruling_held:
            why.append("held increments " + ", ".join(sorted(ruling_held, key=self.gl.inc_key)))
        design_held = sorted((n for n in held if held[n].startswith("design readiness:")), key=self.gl.inc_key)
        if why:
            out.append(f"ruling pass: owed — {'; '.join(why)}")
        elif design_held:
            out.append("ruling pass: not owed — no unruled question entry; increment(s) "
                       + ", ".join(design_held) + " held for design readiness (record-design)")
        else:
            out.append("ruling pass: not owed — no unruled question entry and nothing held")
        if show_next:
            handoffs = []
            for n, checks in queue.items():
                action = self.review_handoff(n, checks, held)
                if action:
                    handoffs.append(f"handoff: increment {n} — {action}")
            out += handoffs
            if any(ready.values()) or not handoffs:
                out += self.next_actions(ready)
        return out, 1 if mismatches or (accepted_only and acceptance) else 0

    def pack_ready(self, members: list[str], ph: str):
        """The batches of `delegation.effort-scale`; with CYCLE_PACK_AFFINITY=1 the
        opt-in context-affinity arm (a unit joins the batch before it only when
        both cite a common spec), when the plant's engine supports it."""
        import inspect
        kw = {}
        if os.environ.get("CYCLE_PACK_AFFINITY") == "1" \
                and "specs" in inspect.signature(self.gl.pack).parameters:
            kw["specs"] = {n: {c.split("/")[0] for c in self._refs_of(n)} for n in members}
        return self.gl.pack(members, ph, self.tokens, self.label, self.order, [], **kw)

    def plan_flag(self) -> str:
        """Commands run at the plant root. Preserve a non-default plan across the handoff."""
        if self.plan == (HERE / "plans/grill.md").resolve():
            return ""
        return " --plan " + shlex.quote(self.rel(self.plan))

    def direct_eligibility(self, members: list[str], brief, reasons=None) -> str:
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
        if self.unresolved_contract(n):
            return f"not eligible: increment {n} has unresolved spec references"
        if self._refs_of(n):
            return f"not eligible: increment {n} cites a spec contract, so it is not the contained lane"
        if brief is None:
            return "not established: brief.py is not beside cycle.py, so trust claims were not read"
        try:
            if reasons is None:
                reasons = brief.trust_reasons({0: files}, cycle=self)
        except Exception:
            return "not established: the trust claims could not be read"
        if reasons:   # the same fail-closed reading `brief.py --direct` refuses on
            return f"not eligible: {reasons[0]}"
        return f"candidate: one file ({files[0]}), no spec contract, no trust claim; the lead confirms the change is mechanical"

    def _refs_of(self, n: str) -> set[str]:
        return {f"{sid}/{slug}" for sid, slug in self.contract_refs(n)}

    def next_actions(self, ready=None) -> list[str]:
        """`--next`: for each batch the report names ready, the one spawn it
        authorizes, with everything the tools already decide filled in (role,
        kind, label, model class, effort, evidence owed, design state, and the
        record command that follows its handback). Only the task line, the
        routing rationale and the task part stay the lead's judgment; the
        lines name them and decide none. Nothing runs."""
        brief = self._brief()
        if ready is None:
            ready = self.state()[5]
        kinds = {"RED": "red", "GREEN": "increment", "prose": ""}
        then = {"RED": "cycle.py record-red N --unit U --file F --test ID (one per increment)",
                "GREEN": "review the tested diff, record each governed verdict with cycle.py record-review, "
                         "then cycle.py record-tip --unit U after the batch tip run",
                "prose": "none: a prose batch records no RED"}
        moves = {"RED": "in flight → RED observed (record-red) or wrong (record-red --wrong) or held (question entry)",
                 "GREEN": "implement and test → precheck → reviewer → security if owed before fixes "
                          "→ clean review → commit → tip (--fail names failures)",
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
                    if {self.test_owner(m) for m in members} == {"merged"}:   # the one determination (test_owner)
                        role, kind = "implementer", "merged"
                        merged_note = " (no tester owed: one implementer writes the test, sees it fail, then the code)"
                extra = ""
                files = sorted({f for n in members for f in self.tokens.get(n, [])})
                reasons = None
                if role in ("tester", "implementer") and brief is not None and files:
                    try:
                        reasons = brief.trust_reasons({0: files}, cycle=self)
                    except Exception:
                        pass  # Unknown is never a clearance.
                on_trust = reasons is None or bool(reasons)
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
                        n_owed = len(brief.evidence_owed(self.plan, nums, self))
                        owed = f"; evidence owed: {n_owed} item(s)" if n_owed else "; evidence owed: none"
                    except Exception:
                        owed = ""
                out.append(f"next: spawn {role} for increments {nums} (kind {kind or 'prose'}, label {label or 'unlabelled'})"
                           f"{merged_note}{extra}; design: {ready_design}{owed}")
                role_arg = role if ph != "prose" else "<the role the batch's files call for>"
                out.append(f"  compose: python3 docs/graph/brief.py --role {role_arg}"
                           + (f" --kind {kind}" if kind else "")
                           + (f" --label {label}" if label and label != "unlabelled" else "")
                           + f" --increments {nums} --unit {self.unit_dir.name}{self.plan_flag()} --spawn-id <mint> --task <task line> --route <route> --part <file>")
                out.append(f"  after the handback: {then[ph]}")
                out.append(f"  transitions: {moves[ph]}")
                out.append(f"  direct execution: {self.direct_eligibility(members, brief, reasons)}")
        if out:
            out.append("judgment left to the lead: the task line, the routing rationale, the task part, a security-path flag, "
                       "and any increment the lead holds or reclassifies")
        else:
            out.append("next: nothing to spawn; resolve the held lines above or run the ruling pass if owed")
        return out

    # ---- the build sheet, the gate and the precheck (plan 9.1) -------------------
    def sheet_path(self, n: str) -> Path:
        return self.unit_dir / "build" / f"increment-{n}.md"

    def _brief(self):
        """brief.py beside this file, or None (its absence is a doubt, never a pass)."""
        if not hasattr(self, "_brief_mod"):
            try:
                spec = importlib.util.spec_from_file_location("cypress_brief", HERE / "brief.py")
                self._brief_mod = importlib.util.module_from_spec(spec)
                spec.loader.exec_module(self._brief_mod)
            except Exception:
                self._brief_mod = None
        return self._brief_mod

    def test_owner(self, n: str) -> str:
        """The one determination of who writes a RED's test (`tiers.execution-paths`):
        `none` (the row cites no test, so no RED writer is owed), `merged` (a test is
        owed and one implementer writes it and the code), `tester` (independent
        authorship is owed) or `unread` (brief.py or the plan could not be read, which
        every consumer treats as `tester`). Scheduling, the brief's authorization and
        the build sheet's eligibility all read it, so they cannot disagree."""
        r = n if self.phase[n] == "RED" else next((x for x, gs in self.own_greens.items() if n in gs), None)
        if r is None:
            return "none"
        cache = self.__dict__.setdefault("_owner", {})
        if r not in cache:
            brief = self._brief()
            try:
                owed, _h, cites = brief.who_writes_the_test(self.plan, str(r), "", False, cycle=self)
                cache[r] = "none" if not cites else "tester" if owed else "merged"
            except (Exception, SystemExit):
                cache[r] = "unread"
        return cache[r]

    def sheet_required(self, n: str) -> bool:
        """A completed sheet is owed where it pays: a governed row whose design is
        consequential, or a RED or GREEN whose test and code go to two workers (an
        independent tester is owed). A merged or no-test RED/GREEN pair, however many
        plan rows it has, owes none for that reason."""
        if not self.governed(n) or self.sheet_floor is None or self.gl.inc_key(n) < self.gl.inc_key(self.sheet_floor):
            return False
        value = self.gl.fields(self.inc_blocks[n][1]).get("Design", "")
        m = RISK_RE.fullmatch(value)
        if m and m.group(1) == "consequential":
            return True
        split = (self.phase[n] == "RED" and self.own_greens.get(n)) \
            or (self.phase[n] == "GREEN" and any(n in g for g in self.own_greens.values()))
        return bool(split) and self.test_owner(n) in ("tester", "unread")

    def _plan_rows(self, section: int) -> int:
        """Data rows of a plan section's first table (header and separator excluded)."""
        rows = [l for l in self.plan_sections.get(section, "").splitlines() if l.strip().startswith("|")]
        return max(0, len(rows) - 2)

    def sheet_text(self, n: str) -> str:
        p = self.sheet_path(n)
        return re.sub(r"<!--.*?-->", "", read_utf8(p, self.rel(p)), flags=re.S)

    @staticmethod
    def sheet_items(text: str, heading: str) -> list[str] | None:
        match = re.search(rf"^## {re.escape(heading)}[ \t]*$(.*?)(?=^## |\Z)", text, re.M | re.S)
        if not match:
            return None
        return [line.strip()[1:].strip() for line in match[1].splitlines() if line.strip().startswith("-")]

    def assignments(self, n: str):
        """Briefs for this row and its own REDs, never another unit or a mere prerequisite."""
        reds = {r for r, greens in self.own_greens.items() if n in greens}
        for row in self.spawns:
            nums = row.get("increments")
            if row.get("unit") == self.unit_dir.name and isinstance(nums, list):
                if n in nums or any(r in nums for r in reds):
                    yield row

    def check_red_inputs(self, n: str) -> None:
        for red, greens in self.own_greens.items():
            if n in greens:
                for path, want in self.red.get(red, {}).items():
                    f = self.top / path
                    if not f.is_file() or sha256(f) != want:
                        raise Refusal(f"RED {red} changed: {path}")

    def check_first_case(self, n: str, item: int, state) -> None:
        """A pointer can narrow attention only on the first dispatch of a ready GREEN."""
        if n not in state[5]["GREEN"] or not self.sheet_required(n) or self.unresolved_contract(n):
            raise Refusal("--first-case needs a ready GREEN with resolved contract references that owes a build sheet")
        if any(r.get("role") == "implementer" and (n in r["increments"] or r.get("kind") == "merged")
               for r in self.assignments(n)):
            raise Refusal("--first-case needs a first dispatch")
        self.check_red_inputs(n)
        text = self.sheet_text(n)
        items = self.sheet_items(text, "Acceptance") or []
        if (len(re.findall(r"^## Acceptance[ \t]*$", text, re.M)) != 1
                or not 1 <= item <= len(items) or SHEET_NA_RE.match(items[item - 1])):
            raise Refusal("--first-case needs a numbered check in one Acceptance section")

    def sheet_problems(self, n: str) -> list[str]:
        """Why the authored sheet does not yet let the increment start. Mechanical only:
        every section holds content of the right form or a justified `n/a — <why>`,
        no template placeholder remains, every shared value is classified, every
        decision resolves to a §6 row or filed ADR, a user-facing interface names its
        visual direction, and no `open:` line stands. Whether the design is right is
        the architect's and the reviewer's."""
        p = self.sheet_path(n)
        if not p.is_file():
            return [f"no build sheet ({self.rel(p)}; cycle.py sheet {n} --unit {self.unit_dir.name}{self.plan_flag()} --init)"]
        text = self.sheet_text(n)
        out = []
        secs: dict[str, list[str]] = {}
        for head in SHEET_SECTIONS:
            items = self.sheet_items(text, head)
            if items is None:
                out.append(f"the build sheet has no `## {head}` section")
                continue
            secs[head] = items
        opened = [l.strip() for l in text.splitlines() if re.match(r"^\s*(?:-\s*)?open:", l, re.I)]
        if opened:
            out.append(f"the build sheet holds {len(opened)} open decision(s): {opened[0][:80]}")
        decision_files = self.gl.decision_files(self.plan.parent.parent / "decisions")
        rows6 = self._plan_rows(6)
        row_visual = {Path(x).name for x in re.findall(r"[\w./-]+\.md", self.gl.fields(self.inc_blocks[n][1]).get("Visual design", ""))}
        for head, items in secs.items():
            items = [x for x in items if not re.match(r"open:", x, re.I)]
            if head == "Decisions" and not items and opened:
                continue
            if not items:
                out.append(f"`## {head}` is empty: write the design, or `n/a — <why it does not apply>`")
                continue
            for x in items:
                bare = SHEET_PLACEHOLDER_RE.sub("", re.sub(r"`[^`]*`", "", x))
                if len(bare) != len(re.sub(r"`[^`]*`", "", x)):
                    out.append(f"`## {head}` still holds a template placeholder: {x[:70]}")
                    continue
                na = SHEET_NA_RE.match(x)
                if na is not None:
                    if len(na.group(1).split()) < 3:
                        out.append(f"`## {head}`: `n/a` needs a reason of at least three words: {x[:70]}")
                    continue
                if x.strip(" .").lower() in ("none", "n/a", "tbd", "todo", "pending", "—", "-"):
                    out.append(f"`## {head}` says `{x}` without a reason: write `n/a — <why it does not apply>`")
                elif head == "Shared values":
                    if "owner:" not in x or not SHEET_CLASS_RE.search(x):
                        out.append("a shared value needs `owner: <file>` and a class (fixed by the contract | free | "
                                   f"external | iteration-only): {x[:70]}")
                    elif (clash := self._owner_clash(n, x)):
                        out.append(clash)
                elif head == "Interfaces" and re.search(r"\(user-facing\)", x):
                    ref = re.search(r"visual:\s*(\S+)", x)
                    leaf = (ref.group(1).strip("`,.;") if ref else "")
                    if not ref:
                        out.append(f"a user-facing interface names no visual direction (`visual: design/<leaf>.md`, "
                                   f"or `visual: n/a — <why>`): {x[:70]}")
                    elif leaf.lower() != "n/a":
                        graph = self.plan.parent.parent
                        if not (graph / leaf.removeprefix("docs/graph/")).is_file() \
                                or not leaf.removeprefix("docs/graph/").startswith("design/"):
                            out.append(f"visual direction {leaf} is not a file under docs/graph/design/")
                        elif Path(leaf).name not in row_visual:
                            out.append(f"visual direction {leaf} is not named by the row's `Visual design:` line, "
                                       f"so a change to it would not hold the increment")
                elif head == "Decisions":
                    refs6 = re.findall(r"§6 row (\d+)", x)
                    adrs = re.findall(r"(?<![\w.-]:)\bADR-(\d{4})\b", x, re.I)
                    qual = re.search(r"[\w.-]+:ADR-\d{4}", x)
                    if not (refs6 or adrs or qual):
                        out.append(f"a decision in the build sheet has no home in §6 or an ADR: {x[:80]}")
                    for r in refs6:
                        if not 1 <= int(r) <= rows6:
                            out.append(f"the build sheet cites §6 row {r}, but §6 holds {rows6} row(s): {x[:60]}")
                    for a in adrs:
                        if f"ADR-{a}" not in decision_files:
                            out.append(f"the build sheet cites ADR-{a}, which is not filed under docs/graph/decisions/")
                elif head == "Acceptance" and len(x.split()) < 3:
                    out.append(f"an acceptance item is not a check ({len(x.split())} word(s)): {x[:60]}")
        return out

    def _owner_clash(self, n: str, item: str) -> str:
        """A shared value one sheet of this unit gives to a different owner than another's
        (two homes for one fact: the duplicate ownership that costs test amendments)."""
        def parts(x):
            m = re.match(r"(.+?)\s+[—–-]+\s+owner:\s*(\S+)", x)
            return (m.group(1).strip().strip("`").lower(), m.group(2).strip("`,.;")) if m else None
        mine = parts(item)
        if not mine:
            return ""
        for other in sorted((self.unit_dir / "build").glob("increment-*.md")):
            if other == self.sheet_path(n):
                continue
            sec = re.search(r"^## Shared values\s*$(.*?)(?=^## |\Z)", re.sub(r"<!--.*?-->", "", other.read_text(encoding="utf-8", errors="replace"), flags=re.S), re.M | re.S)
            for line in (sec.group(1).splitlines() if sec else []):
                theirs = parts(line.strip()[1:].strip()) if line.strip().startswith("-") else None
                if theirs and theirs[0] == mine[0] and theirs[1] != mine[1]:
                    return (f"shared value `{mine[0]}` is owned by {mine[1]} here and by {theirs[1]} in {other.name}: "
                            f"one fact has one home")
        return ""

    def contract_refs(self, n: str) -> list[tuple[str, str]]:
        fields = self.gl.fields(self.inc_blocks[n][1])
        return self.gl.CONTRACT_REF_RE.findall(fields.get("Spec contracts", ""))

    def unresolved_contract(self, n: str) -> bool:
        """A missing structured link is not evidence that the row is contained."""
        field = self.gl.fields(self.inc_blocks[n][1]).get("Spec contracts", "").strip()
        remainder, matched = self.gl.CONTRACT_REF_RE.subn("", field)
        if not matched:
            explicit = r"none(?:\s*\(contained[ -]lane\)|\s*[—–-]\s*contained[ -]lane(?:\s*\(tiers\.contained-lane\))?)?"
            return re.fullmatch(explicit, field, re.I) is None
        return bool(re.search(r"\bSPEC-\d+", remainder, re.I))

    def contract_read(self, nums: list[str]) -> str:
        """Report unresolved rows alongside one ordered read of the known slugs."""
        slugs = dict.fromkeys(slug for n in nums for _, slug in self.contract_refs(n))
        missing = [n for n in nums if self.unresolved_contract(n)]
        lines = []
        if missing:
            lines.append("contracts: unresolved in §9 increment(s) " + ", ".join(missing)
                         + ". Read those rows and governing specs. Resolve authority and ambiguity before acting.")
        if slugs:
            lines.append(f"contracts: python3 docs/graph/spec-lint.py --slice --refs --body {' '.join(slugs)}")
        return "\n".join(lines) or "contracts: none named (check the row's cause, boundary and evidence)"

    def contract_label(self, n: str) -> str:
        labels = [f"{sid}/{slug}" for sid, slug in self.contract_refs(n)]
        if self.unresolved_contract(n):
            labels.append("unresolved (read §9 and governing spec)")
        return ", ".join(labels) or "none (see row)"

    def brief_maps(self, nums: list[str | int]) -> dict[str, dict]:
        """One bounded index request per worker, never shared across briefs."""
        tool = HERE / "source-index.py"
        groups = {n: sorted(self.tokens[n]) for n in map(str, nums) if self.tokens.get(n)}
        if not groups or not tool.is_file():
            return {}
        try:
            r = subprocess.run([sys.executable, str(tool), "--brief-maps"], cwd=str(self.top),
                               capture_output=True, text=True, input=json.dumps(list(groups.values())),
                               timeout=120, check=True)
            rows = json.loads(r.stdout)
            if isinstance(rows, list) and len(rows) == len(groups) and all(
                    isinstance(pair[q][k], list) and isinstance(pair[q]["incomplete"], list)
                    for pair in rows for q, k in (("impact", "dependents"), ("affected-tests", "tests"))):
                return dict(zip(groups, rows))
        except (OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError):
            pass
        return {}  # Earlier or unavailable reader. Keep the two original queries and fallback.

    def projection(self, n: str | int, *, batch: bool = False, maps: dict | None = None,
                   shown=None, handback=()) -> list[str]:
        """A single row owns its evidence, gate and sheet even when the brief shares a spec read."""
        n = str(n)
        title, block = self.inc_blocks[n]
        f = self.gl.fields(block)
        out = [f"build sheet: increment {n} — {title}",
               "contracts: " + self.contract_label(n) if batch else self.contract_read([n])]
        files = sorted(self.tokens.get(n, []))
        out.append("change map: " + (", ".join(files) if files else "no file named in the row"))
        if files and (HERE / "source-index.py").is_file():
            if maps is None:
                maps = self.brief_maps([n])
            out += self.change_map(files, ran=maps.get(n), n=n, shown=shown)
        fx = {k.split("(")[0].strip(): v.strip() for k, v in f.items()}
        evidence = [(k, fx[k]) for k in ("Tests to write", "Run", "Review") if fx.get(k)]
        ev = "; ".join(f"{k}: {v}" for k, v in evidence if (n, k, v) not in handback)
        if ev or not evidence:
            out.append("evidence: " + (ev or "the row names none"))
        out.append(f"gate: {f.get('Gate', 'not named')}  (cycle.py gate {n} --unit {self.unit_dir.name}{self.plan_flag()})")
        p = self.sheet_path(n)
        need = self.sheet_required(n)
        if p.is_file():
            probs = self.sheet_problems(n)
            out.append(f"authored part: {self.rel(p)}" + (" — " + "; ".join(probs) if probs else " — complete"))
        else:
            out.append("authored part: " + ("owed (consequential, or test and code split between two workers): "
                                            f"cycle.py sheet {n} --unit {self.unit_dir.name}{self.plan_flag()} --init"
                                            if need else "not owed for this row (routine, contained, or before the plan's `Build sheets:` floor)"))
        return out

    def change_map(self, files: list[str], cap: int = 8, *, ran=None, n=None, shown=None) -> list[str]:
        """The row's files' direct dependents and covering tests, read from source-index.py
        at brief time (never stored): confirmed (`certain`) apart from inferred (`maybe`),
        with what the index could not resolve. An orientation, not a read boundary; a
        failing index prints the command that would have answered."""
        tool = HERE / "source-index.py"
        cmd = f"python3 docs/graph/source-index.py {{}} {' '.join(files)}"
        try:
            if ran is None:
                shown = None  # Older readers answer each row separately.
                ran = {}
                for q, extra in (("impact", ["--depth", "1"]), ("affected-tests", [])):
                    r = subprocess.run([sys.executable, str(tool), q, *extra, "--json", *files], cwd=str(self.top),
                                       capture_output=True, text=True, timeout=120)
                    ran[q] = json.loads(r.stdout)
            deps = ran["impact"].get("dependents", [])
            sure = sorted({d["path"] for d in deps if d.get("link") == "certain"})
            maybe = sorted({d["path"] for d in deps if d.get("link") != "certain"} - set(sure))
            tests = ran["affected-tests"].get("tests", [])
            tnames = sorted({(t.get("path") if isinstance(t, dict) else str(t)) for t in tests})
            gaps = sorted({str(i.get("subject")) for q in ran.values() for i in q.get("incomplete", [])})
        except Exception:
            return ["  callers, consumers and covering tests (the index did not answer here): " + cmd.format("affected-tests")]

        def row(label, items, query):
            more = f" (+{len(items) - cap} more: {cmd.format(query)})" if len(items) > cap else ""
            return f"  {label}: " + (", ".join(items[:cap]) + more if items else "none found")
        lines = [row("confirmed dependents", sure, "impact"),
                 row("inferred candidates (maybe, unconfirmed)", maybe, "impact"),
                 row("covering tests", tnames, "affected-tests"),
                 "  unresolved: " + (", ".join(gaps[:cap]) if gaps else "none reported")]
        if shown is not None:
            # Check both the full answer behind the cap and any path-specific commands.
            answer = ran, tuple(lines)
            for prior, previous in shown.items():
                if prior != n and previous == answer:
                    return [f"  same results as increment {prior}"]
            shown[n] = answer
        if shown is None or len(shown) == 1:
            lines[-1] += "; the map is where to start reading, not where to stop"
        return lines

    def init_sheet(self, n: str) -> str:
        p = self.sheet_path(n)
        if p.exists():
            raise Refusal(f"{self.rel(p)} already exists")
        p.parent.mkdir(parents=True, exist_ok=True)
        title = self.inc_blocks[n][0]
        p.write_text(SHEET_TEMPLATE.format(n=n, title=title), encoding="utf-8")
        return f"wrote {self.rel(p)}: fill each section; an `open:` line holds the increment until it is answered"

    def gate_commands(self, n: str) -> tuple[list[str], bool]:
        f = self.gl.fields(self.inc_blocks[n][1])
        gate = f.get("Gate", "")
        cmds = re.findall(r"`([^`]+)`", gate)
        if not cmds:
            raise Refusal(f"increment {n}: its `Gate:` names no command in backticks")
        # Only a declaration outside the commands can waive test execution.
        nontest = bool(re.search(r"\bnon-test\b", re.sub(r"`[^`]*`", "", gate), re.I))
        return cmds, nontest

    def unrunnable(self, command: str) -> str:
        """The first word of a `Gate:` span when the shell that would run it
        cannot find it: a backticked identifier in the line's prose. A span whose
        first word only the shell can expand, or that sets PATH, is not judged."""
        m = re.match(r"""\s*((?:[A-Za-z_]\w*=(?:'[^']*'|"[^"]*"|[^\s'"$`]*)\s+)*)([^\s;|&<>]*)""", command)
        assigns, word = m.groups()
        if not word or "PATH=" in assigns or word[0] in "({!$\"'~\\" or "$" in word or "=" in word:
            return ""
        found = subprocess.run(["/bin/sh", "-c", 'command -v -- "$1"', "sh", word], cwd=str(self.top),
                               capture_output=True, check=False).returncode == 0
        return "" if found else word

    def gate_inputs(self, n: str, command: str) -> list[str]:
        """--tree excludes plans. Bind this row's authored sheet explicitly,
        even when optional. Decline other literal plan inputs. Callers must
        still force a rerun for hidden dependencies."""
        sheet = self.sheet_path(n)
        try:
            mode = sheet.lstat().st_mode
        except FileNotFoundError:
            inputs = []
        else:
            if not stat.S_ISREG(mode):
                raise Refusal(f"increment {n}: the sheet is not a regular file")
            inputs = [sheet.relative_to(self.top).as_posix()]
        if "plans/" in command and any("plans/" in w and w not in inputs for w in shlex.split(command)):
            raise Refusal(f"increment {n}: a plan input is outside this row's automatic gate")
        return inputs

    def run_gate(self, n: str, log_dir: Path, opts: dict | None = None) -> tuple[int, list[str]]:
        """Run the commands the row's `Gate:` names in backticks, quietly, through the
        evidence ledger. Reuse needs the same command, tree, authored sheet and
        environment (`verify.reuse`). Otherwise the command runs under a timeout with
        its output streamed to a log. Only a stable, interpreted pass can be reused.
        One line per command; a failure names its tests by class, how many
        more there are, and the log. A run that cannot show it executed a test has not
        passed (a non-test gate says `non-test` in its `Gate:` line)."""
        o = dict(timeout=1800, rerun=False, by="session", fresh_for=900, not_by=[]) | (opts or {})
        cmds, nontest = self.gate_commands(n)
        for cmd in cmds:   # all of them, before the first one runs
            word = self.unrunnable(cmd)
            if word:
                raise Refusal(f"increment {n}: `{word}` in `Gate:` is no command, file or shell builtin; "
                              "backticks in `Gate:` are commands, so name anything else without them")
        required_proof = "" if nontest else BEHAVIORAL_PROOF
        log_dir.mkdir(parents=True, exist_ok=True)
        ledger = self.unit_dir / "evidence.jsonl"
        # Bind a pass even when the sheet is absent. Vetoes still apply to
        # every result on the same command, environment and input identity.
        # The trailing non-test waiver changes the proof needed, not
        # the operation. A behavioral pass still suffices in that direction.
        title, block = self.inc_blocks[n]
        block = re.sub(r"^([ \t]*-[ \t]*Gate:.*`)[ \t]+non-test[ \t]*$", r"\1", block, flags=re.M | re.I)
        row_digest = hashlib.sha256(json.dumps([title, block]).encode()).hexdigest()
        scope = [self.rel(self.plan), self.unit_dir.name, n, row_digest]

        def snapshot(command: str) -> tuple[str, str, list[str]] | None:
            try:
                inputs = self.gate_inputs(n, command)
                env = GATE_ENV + evidence_here()
                current = tree_tokens(self.top)
                if "group_tree" in o and current != o["group_tree"]:
                    return None
                ident = evidence_identity(self.top, command, env, inputs, tree=True, snapshot=current)
                return ident, env, inputs + ["--tree"]
            except (Refusal, OSError, ValueError):
                return None  # uncertain inputs: run without reuse or recording

        lines, worst = [], 0
        for i, cmd in enumerate(cmds, 1):
            if i > 1 and "validate_group" in o:
                o["validate_group"]()
            before = snapshot(cmd)
            if not before and "group_tree" in o:
                raise Refusal(f"increment {n}: grouped inputs changed or unavailable before the gate")
            if before and not o["rerun"]:
                verdict, why = ledger_verdict(ledger, {before[0]}, o["not_by"], required_proof=required_proof,
                                              gate_scope=scope)
                if verdict == "reuse":
                    lines.append(f"reused: `{cmd}` — {why}")
                    continue
            res = run_logged(cmd, self.top, log_dir, f"increment-{n}-{i}", o["timeout"])
            status, summary = gate_status(res, nontest)
            ok = status == "pass"
            lines.append(f"{'pass' if ok else 'FAIL' if status in ('fail', 'timeout') else 'NOT ESTABLISHED'}: "
                         f"`{cmd}` exit {res['rc']}; {summary}" + ("" if ok else f"; log {self.rel(res['log'])}"))
            if status == "no-tests":
                lines.append("  no test was collected: a gate that ran nothing has not passed")
            elif status == "not-demonstrated":
                lines.append("  the process succeeded but no test execution was shown (nothing ran, only skips, or an "
                             "unrecognized format): behavioral verification is not established; for a compiler, formatter "
                             "or other non-test gate say `non-test` in the row's `Gate:`")
            if not ok:
                worst = 1
                shown, total = res["failures"], res["failure_total"]
                lines += ["  " + x for x in shown]
                if status == "fail" and total and not any(x.startswith("assertion:") for x in shown) and not total > len(shown):
                    lines.append("  every failure is an error and none an assertion: the test may never have reached the "
                                 "contract (an import, fixture or locator problem), which is a wrong RED, not an observed one")
                if total > len(shown):
                    lines.append(f"  … {total - len(shown)} more failure(s) not shown; all of them are in {self.rel(res['log'])}")
            if before and status in ("pass", "fail"):
                # A changed input leaves neither endpoint proved. Keep a failure
                # as a veto on the starting identity even if the command wrote files.
                if ok and snapshot(cmd) != before:
                    if "group_tree" in o:
                        lines[-1] = f"NOT ESTABLISHED: `{cmd}` changed or lost its inputs during grouped precheck"
                        return 1, lines
                    lines[-1] += "; inputs changed or unavailable, pass not recorded"
                    continue
                ident, env, inputs = before
                record_evidence(ledger, ident, cmd, env, inputs,
                                status, o["by"], o["fresh_for"], proof=required_proof if ok else "", gate_scope=scope)
        return worst, lines

    def spawn_row(self, n: str, spawn: str = "") -> dict | None:
        """The brief that started this increment's work: the named spawn, else the latest
        implementer or tester brief of this unit naming the increment."""
        rows = [r for r in self.spawns if r.get("unit") == self.unit_dir.name
                and isinstance(r.get("increments"), list) and n in r["increments"]
                and (r.get("spawn_id") == spawn if spawn else r.get("role") in ("implementer", "tester"))]
        return rows[-1] if rows else None

    def scope(self, n: str, spawn: str = "") -> tuple[bool, list[str]]:
        """(established, lines): the files changed since this worker's brief was composed
        (the commits since its recorded HEAD and the working tree), sorted into the row's
        own files, mechanical plan artifacts, files dirty before the brief, files another
        live lane names, and the rest, which owe a reason. Attribution that git cannot
        support is said so; it is never reported as clean."""
        def run(*args):
            r = git(self.top, *args)
            if r.returncode != 0:
                raise Refusal(f"git {' '.join(args[:2])} failed: {(r.stderr.strip().splitlines() or ['?'])[-1]}")
            return r.stdout
        try:
            status = run("status", "--porcelain=v1", "-z", "--untracked-files=all").split("\0")
            changed, i = set(), 0
            while i < len(status) and status[i]:
                xy, path = status[i][:2], status[i][3:]
                changed.add(path)
                if "R" in xy or "C" in xy:      # the next field is the origin path
                    i += 1
                    changed.add(status[i])
                i += 1
            row = self.spawn_row(n, spawn)
            base, dirty = (row or {}).get("base_head"), set((row or {}).get("base_dirty") or [])
            note = ""
            if base:
                if git(self.top, "merge-base", "--is-ancestor", base, "HEAD").returncode != 0:
                    note = f"the brief's HEAD {base[:10]} is not an ancestor of HEAD (history rewritten): commits are not attributed"
                else:
                    changed |= {x for x in run("diff", "--name-only", "--no-renames", "-z", base, "HEAD").split("\0") if x}
            else:
                note = "no lane baseline recorded for this increment's brief: commits made since the work began are not visible here"
        except Refusal as e:
            return False, [f"scope: NOT ESTABLISHED — {e}; no clean-scope claim is made"]
        named = set(self.tokens.get(n, []))
        _, _, _, flight, *_ = self.state()
        siblings = {m: self.tokens.get(m, []) for m in (row or {}).get("increments", [])
                    if m != n and "precheck_basis" in row and self.spawn_row(m) is row}
        # A file another writer also names cannot be safely attributed
        # to a sibling just because this brief mentions it.
        others = {t for m in set(flight) | {r for r in self.recorded() if self.lane_live(r)}
                  if m != n and m not in siblings for t in self.tokens.get(m, [])}
        own, mech, pre, other, outside = [], [], [], [], []
        sibling: dict[str, list[str]] = {}
        for p in sorted(changed):
            if p.startswith("docs/graph/plans/"):
                mech.append(p)
            elif any(self.gl.shared_file(p, t) for t in named):
                own.append(p)
            elif p in dirty:
                pre.append(p)
            elif any(self.gl.shared_file(p, t) for t in others):
                other.append(p)
            elif m := next((m for m, ts in siblings.items() if any(self.gl.shared_file(p, t) for t in ts)), None):
                sibling.setdefault(m, []).append(p)
            else:
                outside.append(p)
        out = ["scope: " + (f"{len(outside)} changed file(s) outside the row's files, each owing a reason in the "
                            f"handback: {', '.join(outside[:8])}" if outside else
                            "attributable files within row" if siblings else
                            "every attributable changed file is one the row names")]
        if pre:
            out.append(f"  not attributed — dirty before the brief was composed: {', '.join(pre[:6])}")
        for m, paths in sibling.items():
            out.append(f"  same assignment — check increment {m}: {', '.join(paths)}")
        if other:
            out.append(f"  not attributed — files another live lane names: {', '.join(other[:6])}")
        if note:
            out.append(f"  limit: {note}")
        return not note or bool(base), out

    def test_size(self, n: str) -> tuple[int, int, bool] | None:
        """(test lines, code lines, whether one worker wrote both) this increment and its
        own RED add, net, over the files their rows name (`test-first.budget`), from the
        first brief that names them. None where git cannot say."""
        f = self.gl.fields(self.inc_blocks[n][1])
        own = set(self.gl.CONTRACT_REF_RE.findall(f.get("Spec contracts", "")))
        names = {n}
        for m, (_t, block) in self.inc_blocks.items():
            g = self.gl.fields(block)
            if g.get("Phase", "").strip() == "RED" and re.search(rf"\bincrements? [^;]*\b{re.escape(m)}\b", f.get("Depends on", "")) \
                    and own & set(self.gl.CONTRACT_REF_RE.findall(g.get("Spec contracts", ""))):
                names.add(m)
        rows = [r for r in self.spawns if r.get("unit") == self.unit_dir.name and r.get("base_head")
                and isinstance(r.get("increments"), list) and names & set(map(str, r["increments"]))]
        base = rows[0]["base_head"] if rows else "HEAD"
        try:
            changes = line_changes(self.top, base)
        except Refusal:
            return None
        tokens = {t for m in names for t in self.tokens.get(m, [])}
        test = code = 0
        for p, lines in changes.items():
            if p.startswith("docs/graph/") or not any(self.gl.shared_file(p, t) for t in tokens):
                continue
            if TEST_PATH_RE.search(p):
                test += lines
            else:
                code += lines
        return test, code, any(set(map(str, r.get("merged") or [])) & names for r in rows)

    def test_budget(self, n: str) -> tuple[bool, list[str]]:
        """(the author must cut it, lines) for `test-first.budget`."""
        size = self.test_size(n)
        if size is None:
            return False, ["test size: NOT ESTABLISHED — git cannot compare this work with its start"]
        test, code, merged = size
        out = [f"test size: {test:+d} test lines, {code:+d} code lines"]
        if test <= max(TEST_FLOOR, code) or meaningful(self.gl.fields(self.inc_blocks[n][1]).get("Test budget", "")):
            return False, out
        out.append("  over budget: the tests are bigger than what they test. Keep one case per way it can really fail, "
                   "share setup, drop exact wording, positions and inputs nobody can send (test-first.budget)"
                   + ("; cut before handback, or give the row `Test budget: <why this one needs more>`" if merged
                      else "; name it in the handback, and the review decides what goes"))
        return merged, out

    def precheck(self, n: str, log_dir: Path, opts: dict | None = None) -> tuple[int, list[str]]:
        """The author's own check before handback, in one call: the gate (reused when the
        ledger holds a valid pass), the diff attributable to this worker against the
        row's files, and the acceptance items of its sheet as questions. The reviewer
        reads it as the author's claim and judges the evidence it names."""
        rc, out = self.run_gate(n, log_dir, opts)
        options = opts or {}
        spawn = options.get("spawn", "")
        row = self.spawn_row(n, spawn)
        try:
            current = self
            if row and "precheck_basis" in row and "validate_group" not in options:
                # A single check can run on a batch member. Never let a
                # later amendment retroactively cover an out-of-lane edit.
                current = Cycle(self.plan, self.unit_dir.name)
                if current.validate_group(row.get("spawn_id", ""), row["increments"]) != row["precheck_basis"]:
                    raise Refusal("assignment changed during precheck")
            _, lines = current.scope(n, spawn)
        except (Refusal, ValueError, OSError) as exc:
            lines = [f"scope: NOT ESTABLISHED — {exc}. Reconcile the original assignment."]
        out += lines
        if lines and lines[0].startswith("scope: NOT ESTABLISHED"):
            rc = max(rc, 1)
        cut, lines = self.test_budget(n)
        out += lines
        rc = max(rc, int(cut))
        p = self.sheet_path(n)
        if p.is_file():
            items = self.sheet_items(self.sheet_text(n), "Acceptance")
            if items:
                if "validate_group" in options:
                    out.append("handback with evidence per item for independent review:")
                else:
                    out.append("answer in the handback, each with its evidence (the author's claim; the reviewer checks it):")
                out += [f"  - {x}" for x in items]
        return rc, out

    def group_basis(self, row: dict, *, dispatch: bool = False) -> str:
        """Bind one existing assignment. Never turn a list of IDs into a new batch."""
        ids = [str(n) for n in row["increments"]]
        base, dirty = row.get("base_head"), row.get("base_dirty")
        if not (row.get("role") == "implementer" and row.get("kind") == "increment"
                and row.get("unit") == self.unit_dir.name and len(set(ids)) == len(ids) >= 2
                and all(re.fullmatch(POSITIVE_INC_ID, n) and self.phase.get(n) == "GREEN" for n in ids)
                and isinstance(base, str) and REVISION_RE.fullmatch(base)
                and isinstance(dirty, list) and all(isinstance(p, str) for p in dirty)
                and git(self.top, "merge-base", "--is-ancestor", base, "HEAD").returncode == 0):
            raise Refusal("grouped precheck needs one current GREEN implementer assignment with a lane baseline")
        held, _, _, _, _, ready, *_ = self.state()
        parts = [self.rel(self.plan), self.unit_dir.name, row["spawn_id"], base, dirty]
        for n in ids:
            if self.unresolved_contract(n):
                raise Refusal(f"increment {n}: resolve the contract before grouped precheck")
            if (n in held or (dispatch and n not in ready["GREEN"])
                    or not all(self.satisfied(d, n) for d in self.deps[n])):
                raise Refusal(f"increment {n}: held or prerequisites not met")
            for cmd in self.gate_commands(n)[0]:
                self.gate_inputs(n, cmd)
            self.check_red_inputs(n)
            if self.governed(n) and (not isinstance(row.get("design"), dict)
                                     or row["design"].get(n) != self.design_basis(n)[1]
                                     or (n in self.committed and self.design_hold(n))):
                raise Refusal(f"increment {n}: reconcile the design before precheck")
            sheet = self.sheet_path(n)
            parts.append([n, self.inc_blocks[n], self.design.get(n),
                          sha256(sheet) if sheet.is_file() else None,
                          {r: [self.red.get(r), sorted(self.tests.get(r, ()))]
                           for r, gs in self.own_greens.items() if n in gs}])
        return hashlib.sha256(json.dumps(parts, sort_keys=True).encode()).hexdigest()

    def offer_group(self, row: dict) -> str:
        """An optional fast path. Older, incomplete and ineligible briefs stay single."""
        try:
            if ("first_case" in row or not re.fullmatch(r"[a-zA-Z0-9_][a-zA-Z0-9._-]*", row["spawn_id"])
                    or self.unit_dir.name.startswith("-")
                    or any(c in self.rel(self.plan) + self.unit_dir.name for c in "\r\n`")
                    or any(r.get("spawn_id") == row["spawn_id"] for r in self.spawns)):
                return ""
            basis = self.group_basis(row, dispatch=True)
            tree_tokens(self.top)    # a group needs one identifiable checkout
            return basis
        except (Refusal, OSError, ValueError):
            return ""

    def validate_group(self, spawn: str, ids: list[str]) -> str:
        """One binding for running a batch and for attributing a sibling's changes."""
        rows = [r for r in self.spawns if r.get("spawn_id") == spawn]
        if (len(rows) != 1 or rows[0].get("increments") != ids or not rows[0].get("precheck_basis")
                or any(self.spawn_row(n) is not rows[0] for n in ids)):
            raise Refusal("name exactly the current grouped assignment in brief order")
        if self.group_basis(rows[0]) != rows[0]["precheck_basis"]:
            raise Refusal("grouped precheck inputs changed since dispatch")
        return rows[0]["precheck_basis"]

    def precheck_group(self, ids: list[str], opts: dict) -> int:
        """Validate all rows up front. Recheck the assignment after each row."""
        spawn = opts["spawn"]
        if not spawn or opts["by"] != "implementer":
            raise Refusal("grouped precheck requires --spawn ID --by implementer")

        try:
            c, expected = self, self.validate_group(spawn, ids)

            def revalidate():
                current = Cycle(self.plan, self.unit_dir.name)
                if current.validate_group(spawn, ids) != expected:
                    raise Refusal("grouped precheck assignment changed during verification")
                return current

            opts = dict(opts, group_tree=tree_tokens(self.top), validate_group=revalidate)
            for i, n in enumerate(ids):
                print(f"precheck: increment {n}", flush=True)
                rc, lines = c.precheck(n, c.unit_dir / "gates", opts)
                print("\n".join(lines), flush=True)
                if rc:
                    if ids[i + 1:]:
                        print("pending: " + ",".join(ids[i + 1:]))
                    return rc
                c = revalidate()
        except (OSError, ValueError) as e:
            raise Refusal(f"grouped precheck: {e}") from e
        return 0

    def review_roles(self, n: str) -> list[str]:
        """Retain a security obligation even when a later map no longer names it."""
        roles = ["reviewer"]
        explicit = any(r.get("security_path") or r.get("trust") or r.get("role") == "security"
                       for r in self.assignments(n))
        # Either record already mandates the stronger review. A new trust
        # scan can add no obligation and must never remove an existing one.
        if explicit or any(r["increment"] == n and r["role"] == "security" for r in self.reviews):
            return ["reviewer", "security"]
        brief = self._brief()
        try:
            trust = brief is None or any(
                reason != "the plant marks no trust path, so the doubt is read as one"
                for reason in brief.trust_reasons({n: self.tokens.get(n, [])}, cycle=self))
        except Exception:
            trust = True
        if trust:
            roles.append("security")
        return roles

    def review_checks(self, n: str) -> dict:
        """In pass order, map each owed role to (hold reason, current outcome or None).
        Only a current block can contribute findings to a joint fix round."""
        # record-review preserves verdict order in the batch record. Security
        # must account for the latest review, including blocking findings.
        latest = {}
        for row in self.reviews:
            if row["increment"] == n:
                if row["role"] == "reviewer":
                    latest.pop("security", None)
                latest[row["role"]] = row
        checks = {}
        for role in self.review_roles(n):
            last = latest.get(role)
            if not last:
                checks[role] = (f"no recorded {role} outcome" +
                                (" after the latest review" if role == "security" and "reviewer" in latest else ""), None)
                continue
            rev = last["revision"]
            paths = self.tokens.get(n, [])
            diff = git(self.top, "diff", "--name-only", "-z", rev, "--", *paths)
            if diff.returncode:
                checks[role] = (f"the {role} outcome's revision {rev[:10]} cannot be read by git", None)
            elif diff.stdout.strip("\0"):
                checks[role] = (f"the {role} {last['verdict']} {rev[:10]}, and "
                                f"{diff.stdout.split(chr(0))[0]} has changed since; review the change", None)
            elif last["verdict"] == "blocked":
                checks[role] = (f"the last recorded {role} pass ({last['spawn']}) is blocked", last)
            else:
                checks[role] = ("", last)
        return checks

    def review_queue(self) -> dict:
        # A review may be recorded before the session commits. Acceptance is
        # evaluated only for landed rows. Neither operation schedules a worker.
        active = set(self.committed) | {r["increment"] for r in self.reviews}
        return {n: self.review_checks(n) for n in sorted(active, key=self.order.get)
                if self.governed(n) and self.phase[n] == "GREEN"}

    def acceptance_holds(self, queue=None) -> list[str]:
        """Only current accepted outcomes for this landed GREEN count."""
        if queue is None:
            queue = self.review_queue()
        return [f"increment {n}: {reason}" for n, checks in queue.items() if n in self.committed
                for reason, _ in checks.values() if reason]

    def review_handoff(self, n: str, checks: dict, held: dict) -> str:
        """Next unresolved step, never a delivery claim or permission to edit."""
        if n in held or self.review_holds(n):
            return "resolve the hold before proceeding"
        for role, (_, row) in checks.items():
            if row is None:
                if role == "security":
                    return "security on the reviewed diff with all reviewer findings before fixing"
                return "reviewer on the current diff"
        causes = sorted({cause for _, row in checks.values() for cause in row["causes"]})
        if causes:
            return ("one fix round for " + ", ".join(causes)
                    + " (classify, apply test-first and recovery limits, then recheck the change)")
        return ""


    # ---- writes ----------------------------------------------------------------
    def write_record(self):
        rows: list[tuple] = []
        rows += [(0, n, p, f"red {n} {s} {p}") for n, files in self.red.items() for p, s in files.items()]
        rows += [(1, n, t, f"test {n} {t}") for n, ts in self.tests.items() for t in ts]
        rows += [(2, n, "", f"wrong {n} {why}") for n, why in self.wrong.items()]
        rows += [(3, n, f"{rid} {p}", f"ruled {rid} {n} {s} {p}") for rid, n, s, p in self.ruled]
        rows += [(4, "", t, f"expected-red {t}") for t in self.expected]
        rows += [(5, "", t, f"not-run {t}") for t in self.not_run]
        rows += [(6, n, t, f"fail {n} {t}") for n, t in self.fails]
        for n, r in self.design.items():
            rows.append((7, n, "0", f"design {n} {r['digest']} {r['evidence']}"))
            rows += [(7, n, str(k), f"{kind} {n} {r[kind]}")
                     for k, kind in ((1, "challenge"), (2, "resolution")) if r[kind]]
            rows += [(7, n, "3 " + x, f"resolved {n} {x}") for x in sorted(r["resolved"])]
        rows += [(8, i, "", " ".join(["review", str(r["increment"]), r["spawn"], r["role"],
                                      r["revision"], r["verdict"], *r["causes"]]))
                 for i, r in enumerate(self.reviews)]
        text = "\n".join([HEADER] + [r[3] for r in sorted(rows, key=lambda r: (r[0], self.gl.inc_key(r[1]) if isinstance(r[1], str) else (r[1],), r[2]))]) + "\n"
        self.unit_dir.mkdir(parents=True, exist_ok=True)
        tmp = self.record_path.with_name(f".{self.record_path.name}.tmp")
        tmp.write_text(text, encoding="utf-8")
        os.replace(tmp, self.record_path)

    def record_red(self, n: str, files: list[str], tests: list[str], wrong: str | None, ruling: str | None) -> str:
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

    def record_design(self, nums: list[str], evidence: str, challenge: str, resolution: str) -> str:
        evidence, challenge, resolution = (" ".join(v.split()) for v in (evidence, challenge, resolution))
        if not meaningful(evidence):
            raise Refusal("record-design needs the reconciled design evidence reference")
        new = {}
        for n in dict.fromkeys(nums):
            if n not in self.order or not self.governed(n):
                raise Refusal(f"increment {n}: not governed by the plan's design readiness floor")
            risk, digest, _ = self.design_basis(n)
            if self.sheet_required(n) and (probs := self.sheet_problems(n)):
                raise Refusal(f"increment {n}: its required build sheet is not complete: {probs[0]}")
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

    def record_review(self, n: str, spawn: str, revision: str, verdict: str, causes: list[str]) -> str:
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


BEHAVIORAL_PROOF = "behavioral-test:v1"
GATE_ENV = "cycle gate (ignored files and installed dependencies are not in the tree identity)"


def evidence_here() -> str:
    import platform
    return f" | python {platform.python_version()} | {platform.platform()}"


def tree_tokens(top: Path) -> list[tuple[str, str]]:
    """(path, token) for every file git tracks or sees untracked outside docs/graph/plans/
    (the plans hold the ledgers and logs, which change with every record). A tracked file
    git reports clean is identified by its mode and blob id without reading it. A
    modified, untracked or flag-hidden file (assume-unchanged, skip-worktree) is identified
    by mode and bytes. Ignored files belong in the stated environment."""
    def run(*args):
        r = subprocess.run(["git", "-C", str(top), *args], capture_output=True)
        if r.returncode != 0:
            raise Refusal(f"--tree needs a git checkout at the plant root (git {args[0]} failed)")
        return r.stdout.decode("utf-8", "surrogateescape")
    if run("rev-parse", "--show-prefix").rstrip("\n"):
        raise Refusal("--tree needs the plant root to be the checkout root")
    nested = "--tree cannot cover a nested checkout. Name complete inputs with --input or rerun."
    # A plant may ignore a whole sibling project. Check only for root markers,
    # never run Git or inspect source inside the child to infer its inputs.
    if any((d / ".git").exists() for d in top.iterdir() if d.name != ".git" and d.is_dir()):
        raise Refusal(nested)
    blobs = {}
    for rec in run("ls-files", "-s", "-z").split("\0"):
        if rec:
            meta, path = rec.split("\t", 1)
            mode, sha, _stage = meta.split()
            if mode == "160000":   # even if a submodule is absent or reports clean
                raise Refusal(nested)
            blobs[path] = mode + ":" + sha
    hidden = {rec[2:] for rec in run("ls-files", "-v", "-z").split("\0") if rec and rec[0] != "H"}
    # Honor the actual executable bit even in a checkout that ignores
    # local mode changes. This override applies only to our read.
    changed = run("-c", "core.fileMode=true", "diff", "--name-only", "-z")
    bytes_of = {x for x in changed.split("\0") if x} | hidden \
        | {x for x in run("ls-files", "--others", "--exclude-standard", "-z").split("\0") if x}
    out = []
    for path in sorted(set(blobs) | bytes_of):
        if path.endswith("/"):  # ls-files --others collapses embedded repositories
            raise Refusal(nested)
        if path.startswith("docs/graph/plans/"):
            continue
        f = top / path
        if path in bytes_of or path not in blobs:
            if f.is_file():
                mode = stat.S_IMODE(f.stat().st_mode)
                out.append((path, f"sha256:{mode:o}:" + hashlib.sha256(f.read_bytes()).hexdigest()))
            elif path in blobs:
                out.append((path, "deleted"))
        else:
            out.append((path, "blob:" + blobs[path]))
    return out


def evidence_identity(top: Path, command: str, env: str, inputs: list[str], tree: bool = False,
                      *, snapshot=None) -> str:
    """What a check's result depends on, as one hash: the command, the stated
    environment, the mode and bytes of each named input (directories file by file),
    and with `tree` every file git sees (`tree_tokens`). A changed input, command or
    environment is a new identity."""
    h = hashlib.sha256()
    h.update(json.dumps([command, env], ensure_ascii=False).encode() + b"\0")
    for name in sorted(inputs):
        p = (top / name)
        files = sorted(f for f in p.rglob("*") if f.is_file() and ".git" not in f.parts) if p.is_dir() \
            else [p] if p.is_file() else []
        if not files:
            raise Refusal(f"evidence input {name}: no such file or directory")
        for f in files:
            # Keep file boundaries unambiguous even for binary inputs.
            part = [f.relative_to(top).as_posix(), stat.S_IMODE(f.stat().st_mode), sha256(f)]
            h.update(json.dumps(part).encode() + b"\0")
    if tree:
        h.update(b"tree\0")
        for path, token in tree_tokens(top) if snapshot is None else snapshot:
            h.update(path.encode("utf-8", "surrogateescape") + b"\0" + token.encode() + b"\0")
    return h.hexdigest()


def ledger_rows(path: Path) -> list:
    raw = []
    try:
        lines = path.read_text(encoding="utf-8").splitlines() if path.is_file() else []
        for line in lines:
            raw.append(json.loads(line))
    except (OSError, ValueError):
        return [None]   # a partial ledger cannot establish a reusable pass
    return raw


def ledger_verdict(path: Path, idents: set, not_by: list, raw: list | None = None,
                   *, required_proof: str = "", gate_scope: list[str] | None = None) -> tuple[str, str]:
    """(`reuse`|`run`, the reason) for a check identity: every doubt answers `run`
    (`verify.reuse`): no record, a malformed ledger, external state, a recorded failure,
    no usable role, missing proof, or stale."""
    import datetime
    raw = ledger_rows(path) if raw is None else raw
    rows = []
    for r in raw:
        try:
            if (not isinstance(r, dict) or not isinstance(r.get("id"), str)
                    or not isinstance(r.get("by"), str)):
                raise ValueError
            if r.get("id") in idents:
                r["_at"] = datetime.datetime.fromisoformat(r["at"])
                if r["_at"].tzinfo is None:
                    raise ValueError
                rows.append(r)
        except (ValueError, KeyError, TypeError):
            return "run", f"the ledger {path.name} holds a malformed record; nothing is reused from it"
    tag = (rows[0]["id"] if rows else next(iter(idents), "none"))[:12]
    if not rows:
        return "run", f"no recorded result for these inputs, command and environment ({tag})"
    if any(r.get("external") for r in rows):
        return "run", f"a recorded result depends on external state ({tag})"
    if any(r.get("result") != "pass" for r in rows):   # mixed results on one identity: nondeterminism
        return "run", f"these inputs have a recorded failure, so a pass on them is not trusted ({tag})"
    roles = known_roles()
    usable = [r for r in rows if r.get("by") in roles and r.get("by") not in not_by]
    if not usable:
        return "run", (f"no recorded result here was made by a known role outside "
                       f"{', '.join(not_by) or 'the excluded ones'} ({tag})")
    # Proof qualifies an individual pass. Failures and external results veto the whole identity.
    if gate_scope is None:
        # A v11 behavioral gate carried proof but no row scope.
        usable = [r for r in usable if "gate_scope" not in r and "proof" not in r]
        if not usable:
            return "run", f"only row-scoped passes are available. Check the original gate ({tag})"
    else:
        usable = [r for r in usable if r.get("gate_scope") == gate_scope]
        if not usable:
            return "run", f"no matching pass for this plan, unit and increment ({tag})"
    if required_proof:
        usable = [r for r in usable if r.get("proof") == required_proof]
        if not usable:
            return "run", f"no eligible result demonstrates required test execution ({tag})"
    r = max(usable, key=lambda x: x["_at"])
    age = (datetime.datetime.now(datetime.timezone.utc) - r["_at"]).total_seconds()
    if age < 0:
        return "run", f"the recorded result is dated in the future ({tag})"
    ttl = r.get("fresh_for")
    if type(ttl) is not int or ttl <= 0:
        return "run", f"the recorded result has invalid freshness ({tag})"
    if age > ttl:
        return "run", f"the recorded result is {int(age)} s old, fresh for {ttl} s ({tag})"
    return "reuse", f"pass by {r['by']} at {r['at']}, same inputs, command and environment ({tag})"


def record_evidence(path: Path, ident: str, command: str, env: str, inputs: list, result: str,
                    by: str, fresh_for: int, external: bool = False, *, proof: str = "",
                    gate_scope: list[str] | None = None) -> None:
    import datetime
    rec = dict(id=ident, command=command, env=env, inputs=inputs, result=result, by=by,
               fresh_for=fresh_for, external=external,
               at=datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"))
    if proof:
        rec["proof"] = proof
    if gate_scope is not None:
        rec["gate_scope"] = gate_scope
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "a", encoding="utf-8") as fh:
        fh.write(json.dumps(rec, ensure_ascii=False) + "\n")


SHEET_SECTIONS = ("Interfaces", "Shared values", "Decisions", "Acceptance")
SHEET_PLACEHOLDER_RE = re.compile(r"<(?!\s)[^<>\n]*(?<!\s)>")      # an unfilled `<slot>`; code in backticks is not read
SHEET_NA_RE = re.compile(r"^n/a\s*(?:[—–-]\s*(.*))?$", re.I)
SHEET_CLASS_RE = re.compile(r"\b(?:fixed by the contract|free|external|iteration-only)\b", re.I)
SHEET_TEMPLATE = """# Build sheet: increment {n} — {title}

<!-- The authored part of this increment's build sheet (plan 9.1). The contract
text, the change map (callers, consumers, callees, covering tests), the evidence
and the gate are printed by `cycle.py sheet {n} --unit <unit>` at brief time and
are not copied here. Each section holds its design, or one line `n/a — <why it
does not apply>`; do not invent content to fill a section. An `open:` line holds
the increment until it is answered; a decision's home is a §6 row or an ADR, and
this file points at it. -->

## Interfaces
- <each interface the spec or §6 fixes that this increment adds or changes: name, parameters, types, errors>; mark a screen or output people use `(user-facing)` and add `visual: design/<leaf>.md` (a leaf the row's `Visual design:` line names) or `visual: n/a — <why>`

## Shared values
- <value> — owner: <file> — fixed by the contract (pin it in the test from the spec's §8 cases) | free (assert the behavior it drives, never the value) | external (cite the authority) | iteration-only

## Decisions
- <decision> → <§6 row N or ADR-NNNN>
- open: <a question still unanswered; the increment is held until it is answered>

## Acceptance
<!-- For a joint boundary cite the §10 case and keep its conditions together at the decision. -->
- <each reviewer checklist item that applies, written as a check the implementer answers before handback>
"""


FAIL_RE = re.compile(r"^(FAILED|ERROR) (\S+)(?: - (.*))?$")
MVN_RE = re.compile(r"^\[ERROR\]\s+(\S+)\s.*?<<< (FAILURE|ERROR)!")
SUMMARY_RE = re.compile(r"passed|failed|skipped|error|no tests ran|collected 0 items|Tests run:|Tests:|^ok\s|^FAIL\s|"
                        r"^Ran \d+ tests?|^OK\b|^FAILED \(|no tests to run|No tests found|no test files|Interrupted|KeyboardInterrupt")


def run_logged(cmd: str, cwd: Path, log_dir: Path, stem: str, timeout: int, cap: int = 20) -> dict:
    """Run `cmd` with its output streamed to a new log (exclusive create, so closely
    repeated or concurrent runs never overwrite one another) and read the log line by
    line: the summary lines and a tail for interpretation, the first `cap` failures and
    their total. Memory stays bounded however much the command prints. A timeout kills
    the whole process group."""
    import datetime as _dt
    import signal
    import collections
    stamp = _dt.datetime.now().strftime("%Y%m%dT%H%M%S")
    k = 0
    while True:
        log = log_dir / f"{stem}-{stamp}-{os.getpid()}{'' if not k else f'-{k}'}.log"
        try:
            fh = open(log, "xb")
            break
        except FileExistsError:
            k += 1
    timed_out = False
    with fh:
        proc = subprocess.Popen(cmd, shell=True, cwd=str(cwd), stdout=fh, stderr=subprocess.STDOUT,
                                start_new_session=hasattr(os, "killpg"))
        try:
            rc = proc.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            timed_out = True
            try:
                os.killpg(proc.pid, signal.SIGKILL) if hasattr(os, "killpg") else proc.kill()
            except OSError:
                proc.kill()
            rc = proc.wait()
    summary, tail, failures, total = collections.deque(maxlen=60), collections.deque(maxlen=8), [], 0
    with open(log, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            line = line.rstrip("\n")
            if line.strip():
                tail.append(line)
            if SUMMARY_RE.search(line):
                summary.append(line)
            m, v = FAIL_RE.match(line), MVN_RE.match(line)
            if m or v:
                total += 1
                if len(failures) < cap:
                    if m:
                        msg = m.group(3) or ""
                        cls = "error" if m.group(1) == "ERROR" or ("Error" in msg and "AssertionError" not in msg) else "assertion"
                        failures.append(f"{cls}: {m.group(2)}" + (f" — {msg[:120]}" if msg else ""))
                    else:
                        failures.append(f"{'assertion' if v.group(2) == 'FAILURE' else 'error'}: {v.group(1)}")
    if not failures:
        failures = ["(no test summary read; the last lines of the log follow)"] + list(tail)
    return dict(rc=rc, timed_out=timed_out, log=log, summary="\n".join(summary), failures=failures,
                failure_total=total or len(failures))


def gate_read(text: str) -> dict:
    """What a test runner's summary lines establish: the counts as printed, how many
    tests executed (None when no recognized summary), and the failures and errors
    reported. Recognized: pytest, unittest, JUnit/Maven/Gradle, Jest/Vitest, go test.
    Anything else is `recognized: False`, never guessed."""
    found, executed, bad, recognized = [], 0, 0, False
    text = re.sub(r"\x1b\[[0-9;]*m", "", text)   # colour codes split the words matched below
    m = re.findall(r"(\d+) (passed|failed|skipped|errors?|deselected|xfailed|xpassed)", text)
    if re.search(r"=+ .*(passed|failed|error|no tests ran|skipped|deselected).* =+", text) or re.search(r"no tests ran|collected 0 items", text):
        recognized = True
        c = {}
        for num, kind in m[-5:]:
            c[kind.rstrip("s") if kind.startswith("error") else kind] = int(num)
        found.append(", ".join(f"{a} {b}" for a, b in m[-5:]))
        executed += c.get("passed", 0) + c.get("failed", 0) + c.get("xfailed", 0) + c.get("xpassed", 0)
        bad += c.get("failed", 0) + c.get("error", 0)
    mv = re.findall(r"Tests run: (\d+), Failures: (\d+), Errors: (\d+), Skipped: (\d+)", text)
    if mv:
        t = [int(x) for x in mv[-1]]
        recognized = True
        found.append(f"{t[0]} run, {t[1]} failures, {t[2]} errors, {t[3]} skipped")
        executed += t[0] - t[3]
        bad += t[1] + t[2]
    js = re.search(r"Tests:\s+(.*?\d+ total)", text)
    if js:
        recognized = True
        found.append(js.group(1))
        n = {k: int(v) for v, k in re.findall(r"(\d+) (passed|failed)", js.group(1))}
        executed += n.get("passed", 0) + n.get("failed", 0)
        bad += n.get("failed", 0)
    vt = re.findall(r"^\s*Tests\s+(\d+ (?:passed|failed|skipped|todo)\b.*\(\d+\))\s*$", text, re.M)
    if vt:
        recognized = True
        found.append(vt[-1])
        n = {k: int(v) for v, k in re.findall(r"(\d+) (passed|failed)", vt[-1])}
        executed += n.get("passed", 0) + n.get("failed", 0)
        bad += n.get("failed", 0)
    ut = re.findall(r"^Ran (\d+) tests?", text, re.M)
    if ut:
        recognized = True
        sk = re.search(r"skipped=(\d+)", text)
        found.append(f"{ut[-1]} ran" + (f", {sk.group(1)} skipped" if sk else ""))
        executed += int(ut[-1]) - (int(sk.group(1)) if sk else 0)
        bad += 1 if re.search(r"^FAILED \(", text, re.M) else 0
    go = re.findall(r"^(ok|FAIL)\s+(\S+)(.*)$", text, re.M)
    if go:
        recognized = True
        found.append("go test: " + ", ".join(k for k, _p, _r in go[:3]))
        executed += sum(1 for k, _p, r in go if k == "ok" and "no test files" not in r)
        bad += sum(1 for k, _p, _r in go if k == "FAIL")
    return dict(counts="; ".join(x for x in found if x) or "counts not read",
                executed=executed if recognized else None, bad=bad, recognized=recognized,
                none=bool(re.search(r"no tests ran|collected 0 items|no tests to run|No tests found", text)))


def gate_status(res: dict, nontest: bool) -> tuple[str, str]:
    """(status, summary): `pass` (a test run shown to execute, or a declared non-test
    gate that exited 0), `fail`, `interrupted`, `timeout`, `no-tests` (a runner collected nothing),
    or `not-demonstrated` (exit 0 but no test execution shown). Only the first two
    are recorded as evidence."""
    r = gate_read(res["summary"])
    if res["timed_out"]:
        return "timeout", f"killed at the timeout; no result; {r['counts']}"
    if res["rc"] < 0 or res["rc"] in (130, 137, 143) or re.search(r"Interrupted|KeyboardInterrupt", res["summary"]):
        return "interrupted", f"interrupted or incomplete; {r['counts']}"
    if res["rc"] != 0:
        return "fail", r["counts"]
    if r["bad"]:
        return "fail", f"exit 0 yet failures or errors were reported; {r['counts']}"
    if nontest:
        return "pass", r["counts"] if r["recognized"] else "non-test gate"
    if r["none"] or (r["recognized"] and r["executed"] == 0 and "no tests" in r["counts"]):
        return "no-tests", r["counts"]
    if r["executed"]:
        return "pass", r["counts"]
    return "not-demonstrated", r["counts"] if r["recognized"] else "counts not read"


def known_roles() -> set[str]:
    """The roles a result may be recorded by: every agent the graph's roster holds,
    and `session` for the orchestrating session itself."""
    roles = {"session"}
    for f in (HERE / "agents").glob("*.md"):
        m = re.search(r"^name:\s*(\S+)\s*$", f.read_text(encoding="utf-8", errors="replace"), re.M)
        if m:
            roles.add(m.group(1))
    return roles


def project_size(top: Path) -> tuple[list[int], list[int]]:
    """([test lines, code lines], the net lines of each not committed yet) of the plant and
    of each repository directly under it. The graph, tool folders, vendored and generated
    code do not count."""
    def kind(path: str) -> int | None:
        if NOT_OURS_RE.search(path) or path.rsplit(".", 1)[-1].lower() not in CODE_EXT:
            return None
        return 0 if TEST_PATH_RE.search(path) else 1
    total, pending = [0, 0], [0, 0]
    for repo in [top] + sorted(d for d in top.iterdir() if d.is_dir()):
        if not (repo / ".git").exists():
            continue
        r = git(repo, "grep", "--untracked", "-I", "-c", "-z", "", "--", *(f"*.{e}" for e in sorted(CODE_EXT)))
        if r.returncode > 1:
            raise Refusal(f"git cannot count {repo.name}: {(r.stderr.strip().splitlines() or ['?'])[-1]}")
        for path, n in (line.split("\0") for line in r.stdout.splitlines() if line.count("\0") == 1):
            if (k := kind(path)) is not None:
                total[k] += int(n)
        for path, n in line_changes(repo, "HEAD").items():
            if (k := kind(path)) is not None:
                pending[k] += n
    return total, pending


def test_size_main(argv: list[str]) -> int:
    """The project's own limit on test code (`test-first.budget`). It may hold as many test
    lines as code lines, plus a slack. One committed past that keeps the excess as its limit,
    in .cypress/test-size.json: it falls as tests are cut and never rises, and the owner's
    words add room beside it. Exit 1 when work not committed yet adds tests past the limit;
    the shell guard asks this before a commit. Exit 2 when it cannot count."""
    ap = argparse.ArgumentParser(prog="cycle.py test-size", description=test_size_main.__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--allow", type=int, metavar="LINES", help="room for LINES more; needs --owner")
    ap.add_argument("--owner", default="", metavar="WORDS", help="the owner's own words asking for more tests")
    a = ap.parse_args(argv)
    top = HERE.parent.parent
    path = top / SIZE_RECORD
    try:
        if a.allow is not None and (a.allow <= 0 or not a.owner.strip()):
            raise Refusal("--allow needs a positive number and --owner \"<the owner's words>\"")
        (test, code), (new_test, new_code) = project_size(top)
        try:
            rec = json.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}
            recorded, raised = rec.get("limit"), rec.setdefault("raised", [])
            room = sum(x["lines"] for x in raised)
            if recorded is not None and (type(recorded) is not int or recorded < 0):
                raise ValueError("limit is not a count")
        except (OSError, ValueError, AttributeError, KeyError, TypeError) as e:
            raise Refusal(f"{SIZE_RECORD}: {e}; restore it from git") from e
        slack = max(300, code // 20)
        committed = (test - new_test) - (code - new_code)
        limit = max(slack, committed if recorded is None else min(recorded, committed))
        if a.allow is not None:
            raised.append({"date": datetime.date.today().isoformat(), "lines": a.allow, "owner": a.owner.strip()})
            room += a.allow
        # a project inside its slack needs no record
        if a.allow is not None or limit != recorded and (path.is_file() or limit > slack):
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps(dict(rec, limit=limit), indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    except Refusal as e:
        print(f"cycle: {e}", file=sys.stderr)
        return 2
    allowed = code + limit + room
    print(f"test size: {test} test lines, {code} code lines ({test / max(1, code):.2f} to 1); limit {allowed} test lines")
    if test <= allowed + TEST_FLOOR or new_test <= 0:
        return 0
    print(f"over by {test - allowed}: this work adds {new_test} test lines to a project whose tests have outgrown its code. "
          f"Cut tests before committing: keep one case per way the behavior can really fail, share setup, drop exact "
          f"wording, positions, repeated variants and inputs nobody can send (test-first.budget). Only the owner raises the "
          f"limit: cycle.py test-size --allow LINES --owner \"<their words>\"")
    return 1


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
        # Compare all candidate environments against one observation of the checkout.
        snapshot = tree_tokens(top) if a.tree else None
        if not inputs and not a.tree:
            raise Refusal("name the inputs with --input, or take the whole tree with --tree")
        here = evidence_here()
        path = plan.parent / a.unit / "evidence.jsonl"
        raw = ledger_rows(path)
        if a.env:
            envs = [a.env.strip()]
        else:   # the environments recorded for this command, re-bound to this interpreter and platform
            envs = sorted({str(r.get("env", "")).split(" | python ")[0] for r in raw
                           if isinstance(r, dict) and r.get("command") == a.command and r.get("env")})
        idents = {evidence_identity(top, a.command, e + here, inputs, a.tree, snapshot=snapshot): e for e in envs}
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
            record_evidence(path, ident, a.command, env, rec['inputs'], a.result, a.by, a.fresh_for, a.external)
            print(f"recorded: {a.result} by {a.by} {ident[:12]} ({a.command})")
            return 0
        verdict, why = ledger_verdict(path, set(idents) or {ident or "none"}, a.not_by, raw)
        print(f"{verdict}: {why}")
        return 0 if verdict == "reuse" else 1
    except (Refusal, OSError) as e:
        print(f"cycle: {e}", file=sys.stderr)
        return 2


def main(argv: list[str]) -> int:
    if argv and argv[0] == "evidence":
        return evidence_main(argv[1:])
    if argv and argv[0] == "test-size":
        return test_size_main(argv[1:])
    cmd = argv[0] if argv and argv[0] in ("record-red", "record-tip", "record-design", "record-review",
                                          "sheet", "gate", "precheck") else None
    ap = argparse.ArgumentParser(prog=f"cycle.py{' ' + cmd if cmd else ''}", description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    if cmd == "record-red":
        ap.add_argument("increment")
        ap.add_argument("--file", action="append", default=[])
        ap.add_argument("--test", action="append", default=[])
        ap.add_argument("--wrong")
        ap.add_argument("--ruling")
    elif cmd == "record-tip":
        ap.add_argument("--not-run", action="append", default=[])
        ap.add_argument("--fail", nargs=2, action="append", default=[], metavar=("N", "ID"))
    elif cmd == "record-design":
        ap.add_argument("increments", nargs="+")
        ap.add_argument("--evidence", required=True)
        ap.add_argument("--challenge", default="")
        ap.add_argument("--resolution", default="")
    elif cmd == "record-review":
        ap.add_argument("increment")
        ap.add_argument("--spawn", required=True)
        ap.add_argument("--revision", required=True)
        ap.add_argument("--verdict", choices=("accepted", "blocked"), required=True)
        ap.add_argument("--cause", action="append", default=[])
    elif cmd in ("sheet", "gate", "precheck"):
        ap.add_argument("increment", help="N or an offered assignment N,M with --spawn ID --by implementer"
                         if cmd == "precheck" else "N")
        if cmd == "sheet":
            ap.add_argument("--init", action="store_true", help="write the authored part's skeleton")
        else:
            ap.add_argument("--timeout", type=int, default=1800, help="seconds a gate command may run before it is killed")
            ap.add_argument("--rerun", action="store_true", help="run the gate even where the ledger holds a valid pass")
            ap.add_argument("--by", default="session", help="the role recording the result (a roster role or `session`)")
            ap.add_argument("--fresh-for", type=int, default=900, help="seconds a recorded pass stays reusable")
            ap.add_argument("--not-by", action="append", default=[], help="do not reuse a pass recorded by this role")
            if cmd == "precheck":
                ap.add_argument("--spawn", default="", help="the brief whose composition-time HEAD bounds the scope (default: the latest of this increment)")
    if not cmd:
        ap.add_argument("--accepted", action="store_true",
                        help="exit 1 while any landed governed GREEN lacks a current, accepted recorded outcome")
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
            grouped = cmd == "precheck" and "," in args.increment
            if not grouped and args.increment not in cyc.order:
                raise Refusal(f"increment {args.increment} is not in §9")
            if cmd == "sheet":
                print(cyc.init_sheet(args.increment) if args.init else "\n".join(cyc.projection(args.increment)))
                return 0
            if args.by not in known_roles():
                raise Refusal(f"--by {args.by!r}: a roster role or `session`")
            opts = dict(timeout=args.timeout, rerun=args.rerun, by=args.by, fresh_for=args.fresh_for,
                        not_by=args.not_by, spawn=getattr(args, "spawn", ""))
            if grouped:
                return cyc.precheck_group(args.increment.split(","), opts)
            rc, lines = (cyc.run_gate if cmd == "gate" else cyc.precheck)(args.increment, cyc.unit_dir / "gates", opts)
            print("\n".join(lines))
            return rc
        if cmd == "record-review":
            print(cyc.record_review(args.increment, args.spawn, args.revision, args.verdict, args.cause))
            return 0
        lines, rc = cyc.report(accepted_only=getattr(args, "accepted", False),
                               show_next=getattr(args, "next", False))
    except Refusal as e:
        print(f"cycle: {e}", file=sys.stderr)
        return 2
    print("\n".join(lines))
    return rc


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
