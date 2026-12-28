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
  - git: every §9 contract needs a GREEN subject with the same spec ID
    and slug on the current branch. An explicit child repository path
    restricts the search to that checkout. Unqualified rows search the
    plant and its immediate repositories. Subjects follow `test-first.cycle` (`feat(<scope>): <slug> — implements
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
  python3 docs/graph/cycle.py lanes --unit UNIT
  python3 docs/graph/cycle.py close-lane N --unit UNIT --assignment HASH --outcome returned|cancelled|superseded --evidence REF
  python3 docs/graph/cycle.py start-spec SPEC-NNNN --unit UNIT --approval REF --gate COMMAND [--exclude N=REASON]...
  python3 docs/graph/cycle.py complete-spec SPEC-NNNN --unit UNIT --gate COMMAND [--row-gate COMMAND ...] [--timeout S]
  python3 docs/graph/cycle.py gate|precheck N --unit UNIT [--timeout S] [--rerun] [--by ROLE] [--not-by ROLE]...
  python3 docs/graph/cycle.py precheck N,M --unit UNIT --spawn ID --by implementer [--plan P]
  python3 docs/graph/cycle.py evidence record|check --unit UNIT --command CMD --input PATH... [--env E]
      [--result pass|fail] [--by ROLE] [--fresh-for SECONDS | --external] [--not-by ROLE]...
  python3 docs/graph/cycle.py record-red N --unit UNIT --file PATH... --test ID... [--ruling RID]
  python3 docs/graph/cycle.py record-red N --unit UNIT --wrong "REASON"
  python3 docs/graph/cycle.py test-size [--largest N]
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

The nearest grill-lint.py with plan parsing, packing and canonical increment
references reads the plan. The plant's copy precedes the seed template under
docs/graph/templates/; a report read through the template names it on an
`engine:` line after the header. A plan whose §9 holds no increments is
refused, as are duplicate live fields and IDs that differ only by leading zeros.

The report (stdout), in this order: the `cycle:` header; `ready RED tester:`
(or `ready RED implementer:` for a single authorized mechanical pair),
`ready prose writer:`, `ready GREEN implementer:` per batch, or `ready: nothing
is ready to spawn`; `in flight:`; `waits:`; `held:` with the one condition of
`delegation.waves` that holds it; `expected-red:`; `not run:`; `mismatch:`;
`question:` for an unruled entry it cannot attribute; `ruling pass:`.
The report writes nothing. Exit 0; 1 when a recorded RED file no longer
matches its hash (the GREEN is re-briefed from the recorded RED); 2 with one
stderr line `cycle: <file>[:<line>]: <reason>` on malformed input or a
refused write, and no report.

`--accepted` checks landed, governed GREENs only, even when that set is empty.
Freeze one approved, governed spec in a fresh unit with `start-spec` before
dispatch. `complete-spec` rechecks that scope, current reviews and recorded
RED inputs around the explicit integration command. Supply a distinct
authorized `--row-gate COMMAND` for each GREEN command without current
complete proof, unless it is the integration command. Exit 1 for an outstanding
obligation or a non-passing test, 2 for invalid or changed scope. Follow-up
and owner sign-offs stay separate. `lanes` lists individual reservations.
Only close one after confirming the writer stopped. No closure claims work.

`gate N` and `precheck N` check the associated recorded RED files before running
or reusing evidence and again before handback. They run through that ledger: a recorded pass for the same command, tree, authored sheet and
environment also needs recorded execution proof for a behavioral gate. An interpreted run is recorded (a timeout, an interruption or an uninterpretable
result never is), and a run that cannot show a test executed has not passed; a non-test gate says
`non-test` in its `Gate:` line. `precheck` sorts the files changed since the worker's brief was
composed into the row's own, the dirty-before and another lane's, says when git cannot
attribute them, and weighs the row's tests against its code. `test-size` weighs the whole project's. `--accepted` makes the report exit 1 while a landed governed GREEN has no current accepted outcome.

`record-red`, `record-tip`, `record-design` and `record-review` update the
batch record atomically. Its line format lives in `delegation.green-self-test`
in method/delegation-cycle-economy.md. Scope, lane closures, execution logs
and verification evidence are separate from that record.
A plan whose §0 carries `Design readiness: from N` governs its RED and GREEN
increments from N (`specify.implementation-readiness`). A routine design line
suffices until a causal hold needs an explicit resolution. A row's optional `Visual design:` line
names docs/graph/design/ leaves whose bytes join that design, so a changed leaf
holds the increment; a path outside that directory is refused. The record says
the design was reconciled; the tool does not judge whether it is right.
  cycle.py record-design N [N ...] --unit U --evidence REF [--challenge REF] [--resolution REF]
  cycle.py record-review N --unit U --spawn ID --revision HASH --verdict accepted|blocked [--cause ORIGIN:KEY]...
"""

import argparse
from contextlib import contextmanager
import fcntl
import hashlib
import importlib.util
import json
import os
import re
import runpy
import shlex
import stat
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
KINDS = ("red", "test", "wrong", "ruled", "expected-red", "not-run", "fail",
         "design", "challenge", "resolution", "resolved", "review", "review-input")
HEADER = "# batch record (delegation.green-self-test): written by cycle.py record-red and record-tip"
DESIGN_RE = re.compile(r"^\s*-\s*Design readiness:\s*(.*?)\s*$", re.M)
SHEET_RE = re.compile(r"^\s*-\s*Build sheets:\s*(.*?)\s*$", re.M)
RISK_RE = re.compile(r"^(routine|consequential)\s+[—–-]\s+(.+)$")
CAUSE_RE = re.compile(r"^(requirement|design|specialist|context|plan|implementation|integration|verification|capability|emergent):[a-z0-9][a-z0-9-]*$")
REVISION_RE = re.compile(r"^(?:[0-9a-f]{40}|[0-9a-f]{64})$")
UPSTREAM = {"requirement", "design", "specialist", "context", "plan", "capability"}
# An id is grill-lint.py's INC_ID: a number, optionally lettered (`35d4`).
POSITIVE_INC_ID = r"[1-9][0-9]*(?:[a-z][a-z0-9]*)?"
SHA_RE = re.compile(r"^[0-9a-f]{64}$")
SLUG_RE = re.compile(r"\b[A-Z][A-Z0-9_]{2,}\b")
GREEN_SUBJECT = re.compile(r"^(?:feat|fix)\([^)]*\): (.+?) — (?:implements|fixes|adds regression for) (SPEC-\d+)\s*$")
# Children of the plant root never searched for a nested code repository.
NOT_CODE = {"tmp", "build", "dist", "out", "target", "node_modules"}
TEST_PATH_RE = re.compile(r"(^|/)(tests?|__tests__|e2e|fixtures|testdata|androidTest)(/|$)|(^|/)test_[^/]*$"
                          r"|[._-](test|spec)\.[^/]+$|(Tests?|IT)\.\w+$")
NOT_OURS_RE = re.compile(r"^(docs/graph|\.[\w-]+)/|(^|/)(node_modules|vendor|third_party|dist|build|target|generated)/|\.min\.")
CODE_EXT = frozenset("c cc cpp cs cu css dart ex go groovy h hpp java js jsx kt kts lua m mjs php pl py rb rs scala scss "
                     "sh sql svelte swift ts tsx vue".split())
TEST_CASE_RE = (r"^[[:space:]]*(@(Test|ParameterizedTest|RepeatedTest)([^A-Za-z]|$)|(async )?def test_|func Test"
                r"|#\[(tokio::)?test\]|(it|test|testWidgets)(\.[a-z]+)?\()")     # POSIX: git grep on macOS has no \s or \b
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
            required = ("plan_graph", "pack", "inc_key", "ordered_tests", "canonical_inc",
                        "increment_refs", "legacy_increments", "floor_rows", "valid_phase")
            if all(hasattr(mod, attr) for attr in required):
                mod.ENGINE_PATH = path
                return mod, older
            older = older or path
    if older is not None:
        raise Refusal(f"{rel(older)}: predates cycle.py (no plan_graph or pack), and so does every "
                      f"engine beside it; graft the plant")
    raise Refusal(f"{HERE / 'grill-lint.py'}: not found beside cycle.py")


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


def own_blocks(text: str, own: set[str], every: set[str], n: str, gl=None) -> str:
    """A shared section as one increment's design reads it (design-v3): a block
    (a table row, a list item, a fenced block or a paragraph) that names other
    contracts or increments, and none of this one's, belongs to them and is left
    out. A block that names none is shared and stays, so a doubt holds."""
    gl = gl or grill_lint()[0]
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
        contracts = {w for w in re.findall(r"\b[A-Z][A-Z0-9_]*\b", body) if w in every}
        incs = gl.increment_refs(body)
        if body.strip() and (not (contracts or incs) or contracts & own or str(n) in incs):
            out.append(body)
    return "\n".join(out)


def design_floor(gl, sections: dict) -> str | None:
    """Absent is a legacy plan; malformed is not a waiver."""
    values = DESIGN_RE.findall(gl.mask_fences(sections.get(0, "")))
    if not values:
        return None
    if len(values) != 1 or not re.fullmatch(rf"from 0*{POSITIVE_INC_ID}", values[0]):
        raise Refusal("§0 Design readiness must occur once as `from N` (positive increment number)")
    return gl.canonical_inc(values[0].split()[1])


def meaningful(value: str) -> bool:
    return bool(value.strip()) and not value.strip().startswith("<") and value.strip().lower() not in {"none", "n/a", "pending", "tbd", "—"}


def evidence_ref(value: str) -> bool:
    return meaningful(value) and value.isprintable()


def digest_json(value) -> str:
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def publish_record(path: Path, record: dict):
    """No torn or overwritten attestations, even with concurrent writers."""
    if path.resolve() != path:
        raise Refusal(f"linked evidence path: {path}")
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, mode="w", encoding="utf-8") as f:
        json.dump(record, f, sort_keys=True, indent=2)
        f.write("\n")
        f.flush()
        try:
            os.link(f.name, path)
        except FileExistsError:
            raise Refusal(f"{path.name} already exists, preserve the original evidence") from None


CHECK_RUN_RE = re.compile(r"(- \*\*Check:\*\*[ \t]*run\b)(.*)", re.I)


def _without_run_result(rest: str) -> str:
    """spec-lint reads a run's result from the first arrow after its first
    command. Keep what precedes it, later commands and their arrows included,
    and drop a bare date recorded in front of the arrow."""
    spans = [m.span() for m in re.finditer(r"(`+).+?\1", rest)]
    if "`" in rest and not spans:
        return rest
    for arrow in re.finditer(r"→|->", rest):
        at = arrow.start()
        if any(a <= at < b for a, b in spans):
            continue
        if spans and at < spans[0][1]:
            continue
        # Pre-kinds plans recorded plain commands, arrow spaced on both sides.
        if not spans and not (rest[:at].endswith((" ", "\t")) and rest[arrow.end():].startswith((" ", "\t"))):
            continue
        rest = rest[:at]
        break
    return re.sub(r"[ \t]*\(\d{4}-\d{2}-\d{2}\)$", "", rest.rstrip(" \t"))


def _without_results(gl, body: str) -> str:
    """Only recorded results change during execution. Preserve commands,
    including arrows inside backticks, and leave examples untouched."""
    lines = body.splitlines(keepends=True)
    for i, hidden in enumerate(gl.fenced(lines)):
        if not hidden:
            text = lines[i].rstrip("\r\n")
            end = lines[i][len(text):]
            if run := CHECK_RUN_RE.fullmatch(text):
                text = run[1] + _without_run_result(run[2])
            text = re.sub(r"^(- \*\*Check:\*\*[ \t]*review)\b[ \t]*(?:[—–:,-]|(?=(?:pending|confirmed)\b)).*",
                          r"\1", text, flags=re.I)
            lines[i] = text.rstrip(" \t") + end if text.startswith("- **Check:**") else text + end
    return "".join(lines).strip()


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
    remainder, cursor = [], 0
    for i, m in enumerate(matches):
        slug = m.group(1)
        end = matches[i + 1].start() if i + 1 < len(matches) else len(body)
        # Stop at the next non-contract subsection, e.g. declared values.
        heading = re.search(r"^(?:###\s|####[ \t]+Declared values,)", gl.mask_fences(body[m.end():end]), re.M)
        if heading:
            end = m.end() + heading.start()
        remainder.append(body[cursor:m.start()])
        cursor = end
        selected[slug] = None if slug in selected else _without_results(gl, body[m.start():end])
    # Shared constraints and declared values are outside named contract blocks.
    remainder.append(body[cursor:])
    if extra := _without_results(gl, "".join(remainder)):
        common.append(f"§4: {extra}")
        shared.append(f"§4: {extra}")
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
        common = shared + [f"§{k}: {v if k == 5 else own_blocks(v, slugs, set(selected), own, gl)}"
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
        self._confirmations = {}
        self._scope_source = None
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
        self._plan_source = raw
        text = gl.strip_comments(raw)
        self.plan_sections = gl.sections(text)
        self.design_floor = design_floor(gl, self.plan_sections)
        sheets = SHEET_RE.findall(gl.mask_fences(self.plan_sections.get(0, "")))
        if sheets and (len(sheets) != 1 or not re.fullmatch(rf"from 0*{POSITIVE_INC_ID}", sheets[0])):
            raise Refusal("§0 Build sheets must occur once as `from N` (positive increment number)")
        self.sheet_floor = gl.canonical_inc(sheets[0].split()[1]) if sheets else None
        if hasattr(gl, "plan_floors"):
            try:
                gl.plan_floors(self.plan_sections.get(0, ""))
            except ValueError as exc:
                raise Refusal(str(exc)) from exc
        if self.sheet_floor and (not self.design_floor or gl.inc_key(self.sheet_floor) < gl.inc_key(self.design_floor)):
            raise Refusal("§0 Build sheets require Design readiness from the same or an earlier increment")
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
            for reason in fails:
                if "is written twice" in reason:
                    raise Refusal(f"{self.rel(self.plan)}: {reason}")
            raise Refusal(f"{self.rel(self.plan)}: §9 has dependency defects or duplicate increment "
                          f"numbers; grill-lint.py names them")
        self.graph = graph
        self.order = {n: i for i, n in enumerate(numbers)}
        self.deps = {n: list(dict.fromkeys(d)) for n, _t, d, *_ in graph}
        self.phase = {n: (ph.split()[0] if ph else "") for n, *_, ph, _f in graph}
        try:
            legacy = gl.legacy_increments(self.plan_sections.get(0, ""), numbers)
            self.design_rows = gl.floor_rows(numbers, self.design_floor, legacy)
            self.sheet_rows = gl.floor_rows(numbers, self.sheet_floor, legacy)
        except ValueError as exc:
            raise Refusal(str(exc)) from exc
        for n, *_, phase, _ in graph:
            if n in self.design_rows and not gl.valid_phase(phase):
                raise Refusal(f"§9 increment {n}: invalid Phase: {phase or '(absent)'}. "
                              "Use RED, GREEN or prose. Split mixed phases.")
        self.qualified = {n: set(refs) for n, _t, _d, _l, refs, *_ in graph}
        self.contracts = {n: {c.split("/", 1)[1] for c in refs} for n, _t, _d, _l, refs, *_ in graph}
        self.tokens = gl.file_tokens(graph)
        self.label = gl.effort_labels(graph, efforts)
        self.own_greens = {r: [g for g in numbers if self.phase[g] in ("GREEN", "prose")
                               and r in self.deps[g] and self.qualified[g] & self.qualified[r]]
                           for r in numbers if self.phase[r] == "RED"}

    def _known(self, n: str, where: str) -> str:
        n = self.gl.canonical_inc(n)
        if n not in self.order:
            raise Refusal(f"{where}: increment {n} is not in §9 of {self.rel(self.plan)}")
        return n

    def _read_record(self):
        self._blank_record()
        self._record_source = self._current_record()
        if self._record_source is not None:
            self._parse_record(self._record_source, self.rel(self.record_path))

    def _current_record(self):
        if self.record_path.is_file():
            return read_utf8(self.record_path, self.rel(self.record_path))
        return None

    def _blank_record(self):
        self.red: dict[str, dict[str, str]] = {}
        self.tests: dict[str, set[str]] = {}
        self.wrong: dict[str, str] = {}
        self.design: dict[str, dict] = {}
        self.reviews: list[dict] = []
        self.review_inputs = {}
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
            elif kind == "review-input":
                parts = rest.split()
                if len(parts) != 3 or not SHA_RE.fullmatch(parts[2]):
                    raise Refusal(f"{where}: review-input needs increment, spawn and SHA-256")
                key = (self._known(parts[0], where), parts[1])
                if key in self.review_inputs:
                    raise Refusal(f"{where}: duplicate review-input")
                self.review_inputs[key] = parts[2]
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
        self._spawn_source = read_utf8(log, self.rel(log)) if log.is_file() else ""
        self._parse_spawns(self._spawn_source, self.rel(log))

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
                row["increments"] = [self.gl.canonical_inc(str(n)) for n in row["increments"]]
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

    def _path_root(self, path: str) -> Path:
        return self._children.get(path.partition("/")[0], self.top)

    @staticmethod
    def _green_refs(subject):
        match = GREEN_SUBJECT.match(subject)
        return {f"{match[2]}/{slug}" for slug in SLUG_RE.findall(match[1])} if match else set()

    def _read_commits(self):
        roots = list(self._commit_roots())
        self._children = {p.name: p for p in roots[1:]}
        histories = self._histories = {}
        for root in roots:
            marker = root / ".git"
            if marker.is_symlink() or not (marker.is_dir() or marker.is_file()):
                continue
            log = git(root, "log", "--format=%s", "HEAD")
            if log.returncode:
                continue
            refs = histories[root] = set()
            for line in log.stdout.splitlines():
                refs.update(self._green_refs(line))
        # A child-qualified path binds the evidence to that checkout. A RED
        # naming only a local test follows its GREEN's repository. Older plans
        # with no repository paths keep the umbrella-wide search.
        scopes = {n: {self._path_root(p) for p in paths} - {self.top}
                  for n, paths in self.tokens.items()}
        combined = set().union(*histories.values())
        self.committed: set[str] = set()
        self.unknown: list[str] = []
        for n in self.order:
            targets = scopes[n] or set().union(*(scopes[g] for g in self.own_greens.get(n, [])))
            if not histories or not self.qualified[n] or targets - histories.keys():
                self.unknown.append(n)
            elif self.qualified[n] <= (set().union(*(histories[p] for p in targets)) if targets else combined):
                self.committed.add(n)

        # Keep the old inference for other units and out-of-scope history.
        self._landings = None
        self.uncredited = []
        path = self.unit_dir / "spec-scope.json"
        if path.exists() or path.is_symlink():
            self._read_landings(path)

    def _landing_targets(self, rows):
        """Check each owner once, including bare names and files yet to be created."""
        groups = {}
        for n, row in rows.items():
            if row["phase"] != "GREEN":
                continue
            names = self.gl.path_pieces(self.graph[self.order[n]][-1])
            if not names:
                raise Refusal(f"increment {n}: name the files to land in Files touched")
            groups.setdefault(self._path_root(names[0]), {})[n] = names
        for group in groups.values():
            root = self._file_owner({p for names in group.values() for p in names}, review=True)
            yield root, {n: {str((self.top / p).relative_to(root)) for p in names}
                         for n, names in group.items()}

    def _landing_bases(self, rows):
        bases = {}
        for root, files in self._landing_targets(rows):
            head = self._review_git(root, "rev-parse", "--verify", "HEAD").strip()
            for n in files:
                bases[n] = dict(root=self.rel(root), base=head)
        return bases

    def _read_landings(self, path):
        """A subject in earlier history or in a sibling's diff cannot land this row."""
        if path.resolve() != path or not path.is_file():
            raise Refusal("recover the original local spec-scope.json")
        try:
            record = json.loads(path.read_text(encoding="utf-8"))
            scope, approval = record["scope"], record["approval"]
            rows, bases = scope["rows"], scope["landings"]
            if (not evidence_ref(approval) or record["digest"] != digest_json([approval, scope])
                    or scope["unit"] != self.unit_dir.name or scope["plan"] != self.plan.name
                    or bases.keys() != {n for n, row in rows.items() if row["phase"] == "GREEN"}
                    or not bases or any(not REVISION_RE.fullmatch(b["base"]) or not isinstance(b["root"], str)
                                        for b in bases.values())):
                raise ValueError
        except (ValueError, KeyError, TypeError, AttributeError):
            raise Refusal("invalid scope or missing landing bases. Recover the approved original "
                          "or start-spec under fresh approval in a new unit") from None

        self._landings = bases
        inferred = self.committed.intersection(rows)
        self.committed.difference_update(rows)
        for n, row in rows.items():
            if self.phase.get(n) != row["phase"] or sorted(self.qualified[n]) != row.get("obligations"):
                raise Refusal(f"increment {n}: scope changed. Reconcile under fresh approval")

        for root, files in self._landing_targets(rows):
            base = bases[next(iter(files))]["base"]
            if any(bases[n] != dict(root=self.rel(root), base=base) for n in files):
                raise Refusal(f"{root.name}: restore the approved checkout before continuing")
            if git(root, "--no-replace-objects", "merge-base", "--is-ancestor", base, "HEAD").returncode:
                raise Refusal(f"{root.name}: return to the approved history at {base[:10]} "
                              "or start-spec under fresh approval in a new unit")
            # Only descendants of the approved tip count, even across a merge.
            # Count each qualified slug on the diff that actually names it.
            covered = {n: set() for n in files}
            touched = {n: set() for n in files}
            log = self._review_git(root, "log", "--ancestry-path", "--format=%H%x00%s", f"{base}..HEAD")
            for line in log.splitlines():
                rev, _, subject = line.partition("\0")
                refs = self._green_refs(subject)
                if not refs or not any(self.qualified[n] & refs for n in files):
                    continue
                changed = set(self._review_git(root, "diff", "--no-ext-diff", "--no-renames",
                                               "--name-only", "-z", rev + "^1", rev, "--").split("\0"))
                for n, paths in files.items():
                    if paths & changed and self.qualified[n] & refs:
                        covered[n].update(refs)
                        touched[n].update(changed & paths)
            self.committed.update(n for n, paths in files.items()
                                  if self.qualified[n] <= covered[n] and paths <= touched[n])

        # An own GREEN can carry the RED's landing. Its test observation
        # and the last consumer's lane are still separate obligations.
        for n in rows:
            if self.phase[n] == "RED":
                owners = (g for g in self.own_greens[n] if g in bases and g in self.committed)
                if self.qualified[n] <= set().union(*(self.qualified[g] for g in owners)):
                    self.committed.add(n)
        self.uncredited = sorted((inferred & bases.keys()) - self.committed, key=self.order.get)

    # ---- derived state ---------------------------------------------------------
    def recorded(self) -> set[str]:
        return {n for n in self.red if n not in self.wrong}

    def lane_live(self, r: str) -> bool:
        """Exclusivity through the last consumer. Proof survives release."""
        owners = self.own_greens.get(r, [])
        return not owners or any(g not in self.committed for g in owners)

    def red_digest(self, path: str) -> str:
        f = self.top / path
        if not f.is_file() or f.resolve() != f or not f.is_relative_to(self.top):
            return "missing"
        return sha256(f)

    def _current_review(self, n, checks):
        # Shared only within one observation. Never carry a diff across commands.
        if n not in checks:
            checks[n] = self.review_checks(n)
        return checks[n]

    def _prerequisites(self, targets, held, checks):
        """Return the usable edges into these targets, including their upstream chain.

        A landing is a historical fact. A prerequisite can lose its acceptance
        later. Follow only required paths, and check a shared revision once per
        observation. RED users outside the owning pair need a released owner,
        which can come later in the plan. A cycle cannot release itself.
        """
        pending, seen = list(targets), set()
        while pending:
            d, n = pending.pop()
            if d in held:
                continue
            if self.phase[d] == "RED" and n not in self.own_greens[d]:
                pending.extend((g, n) for g in self.own_greens[d] if g not in seen)
            if d in seen or (self.phase[d] != "RED" and d not in self.committed):
                continue
            seen.add(d)
            if self.governed(d):
                pending.extend((p, d) for p in self.deps[d])

        released, recorded = set(), self.recorded()

        def available(d, n):
            if d not in released:
                return False
            if self.phase[d] != "RED":
                return True
            owners = self.own_greens[d]
            if self.test_owner(d) == "none" and (n in owners or not any(self.governed(g) for g in owners)):
                return True
            return d in recorded if n in owners else any(g in released for g in owners)

        waiting = sorted(seen, key=self.order.get)
        while waiting:
            later = []
            for d in waiting:
                if self.governed(d):
                    if not all(available(p, d) for p in self.deps[d]):
                        later.append(d)
                        continue
                    if self.phase[d] == "GREEN" and any(why for why, _ in self._current_review(d, checks).values()):
                        continue
                released.add(d)
            if len(later) == len(waiting):
                break
            waiting = later
        return available

    def satisfied(self, d: str, n: str, held=()) -> bool:
        return self._prerequisites([(d, n)], held, {})(d, n)

    def touches(self, e: dict, n: str) -> int:
        """0, or the condition (1, or 2 for its own RED's test) an entry holds n under."""
        text = e["text"]
        if any(p in text for p in self.red.get(n, {})):
            return 2
        if n in self.gl.increment_refs(text) or any(t in text for t in self.tokens[n]) \
                or self.contracts[n] & set(SLUG_RE.findall(text)):
            return 1
        return 0

    def governed(self, n: str) -> bool:
        return n in self.design_rows and self.phase[n] in ("RED", "GREEN")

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
            shared.update({s: own_blocks(shared[s], own, every, n, self.gl) for s in (6, 8, 11)})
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
        if not row and risk != "routine":
            return "no reconciled design recorded"
        # A routine line can stand for a design record, never for a resolution.
        # design-v2 read every shared section whole: a row recorded under it stays ready
        # until its inputs change, so an upgrade holds nothing.
        # design-v1 never hashed the sheet: it stays valid for a row that owes and holds no
        # sheet, and for no row whose sheet is required or has been written since
        if row and row["digest"] not in (digest, self._design_basis(n, 2)[1]) and (self.sheet_required(n) or self.sheet_path(n).is_file()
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
            assigned = author or row.get("role") == "tester" or (
                row.get("role") == "implementer" and row.get("kind") == "merged")
            if assigned and isinstance(unit, str) and unit:
                if isinstance(ids, list) and ids and all(re.fullmatch(POSITIVE_INC_ID, n) for n in ids):
                    return set(ids)
                if unit != local:
                    return set()
            return set(self.gl.increment_refs(str(row.get("task", "")))) & self.order.keys()
        valid_unit = isinstance(unit, str) and unit.strip() and "/" not in unit and unit not in (".", "..")
        if valid_unit and unit != local:
            # A different unit changes the evidence ledger, not the physical
            # checkout. Reserve named rows without importing its precheck grant.
            return set(ids) if author and isinstance(ids, list) and all(
                re.fullmatch(POSITIVE_INC_ID, n) for n in ids) else set()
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

    def _lane_key(self, pos: int, row: dict, n: str) -> str:
        return digest_json([self.plan.name, pos, row, n])

    def _reservations(self):
        """Close a single occurrence, never all rows sharing an id, task or lane."""
        folder = self.plan.parent / "lane-closures"
        if folder.is_symlink() or (folder.exists() and not folder.is_dir()):
            raise Refusal("unsafe lane-closures directory")
        closed = {p.stem for p in folder.glob("*.json")}
        for pos, row in enumerate(self.spawns, 1):
            role = str(row.get("role", ""))
            for n in sorted(self._flight_targets(row), key=self.gl.inc_key):
                key = self._lane_key(pos, row, n)
                if key in closed:
                    path = folder / (key + ".json")
                    if path.is_symlink() or not path.is_file():
                        raise Refusal(f"unsafe lane closure: {key}")
                    try:
                        data = json.loads(path.read_text(encoding="utf-8"))
                        if not (data["assignment"] == key and data["increment"] == n
                                and data["outcome"] in ("returned", "cancelled", "superseded")
                                and evidence_ref(data["evidence"])):
                            raise ValueError
                    except (KeyError, ValueError, TypeError, AttributeError):
                        raise Refusal(f"invalid lane closure: {key}") from None
                    continue
                # An amended plan cannot retroactively invalidate a well-formed
                # log. Retain the visible lane until reconciled, never guess a
                # replacement target from the task or revive the old offer.
                if n not in self.phase:
                    yield n, pos, key, (f"reconcile: increment {n} left this plan. Check the old assignment before dispatch.")
                    continue
                ph = self.phase[n]
                if ph != "GREEN" and ("first_case" in row or "precheck_basis" in row):
                    if n not in self.committed:
                        yield n, pos, key, ("was assigned as GREEN, reconcile the old lane before dispatch. "
                                     "Check lanes and close the original assignment once the writer stops")
                    continue
                red_writer = role == "tester" or (role == "implementer" and row.get("kind") == "merged")
                fits = red_writer if ph == "RED" else (role == "implementer") if ph == "GREEN" \
                    else role not in NOT_PROSE_WORKERS
                done = (n in self.red or n in self.wrong) if ph == "RED" else n in self.committed
                if ph == "RED" and row.get("unit") and row["unit"] != self.unit_dir.name:
                    # No other unit's observation satisfies this unit's RED.
                    done = not self.lane_live(n)
                if fits and not done:
                    yield n, pos, key, f"{row.get('spawn_id', '?')} ({role}), " + \
                        ("no RED recorded" if ph == "RED" else "not committed")

    def lanes(self):
        return [f"increment {n} row {pos} assignment {key} — {reason}"
                for n, pos, key, reason in self._reservations()]

    def close_lane(self, n: str, assignment: str, outcome: str, evidence: str) -> str:
        if not evidence_ref(evidence) or outcome not in ("returned", "cancelled", "superseded"):
            raise Refusal("close-lane needs the actual outcome and a single-line evidence reference")
        if not any((n, assignment) == (target, key) for target, _, key, _ in self._reservations()):
            raise Refusal("no matching outstanding assignment. Recheck lanes before closing")
        publish_record(self.plan.parent / "lane-closures" / (assignment + ".json"),
                       dict(assignment=assignment, increment=n, outcome=outcome, evidence=evidence))
        return f"released assignment {assignment} for increment {n}. No landing or verdict inferred"

    def write_lanes(self, flight):
        """One ownership map for --next, author dispatch and repairs."""
        lanes = [(m, t, {m}) for m in sorted(flight, key=self.gl.inc_key) for t in self.tokens[m]]
        for r in sorted(self.recorded(), key=self.gl.inc_key):
            if self.lane_live(r):
                lanes += [(r, p, {r, *self.own_greens.get(r, [])}) for p in sorted(self.red[r])]
        return lanes

    def lane_conflict(self, targets, lanes):
        return next(((m, f) for m, f, admits in lanes for target in targets if target not in admits
                     for t in self.tokens[target] if self.gl.shared_file(t, f)), None)

    def state(self, *, checks=None):
        nums = sorted(self.order, key=self.order.get)
        recorded = self.recorded()
        unruled, holding, unattributed = self.question_state()
        held: dict[str, str] = {}
        for n in nums:
            why = self.ruling_hold(n, holding)
            if why:
                held[n] = why
                continue
            if n not in self.committed or (self.governed(n) and self.review_holds(n)):
                if design := self.design_hold(n):
                    held[n] = f"design readiness: {design}"
                    continue
            # A committed row may still be downstream of a newly failed tip.
            if via := next((d for d in self.deps[n] if d in held), None):
                prefix = "design readiness: " if held[via].startswith("design readiness:") else ""
                held[n] = prefix + f"with increment {via}, which it depends on"

        flight: dict[str, str] = {}
        waits: list[str] = []
        for n, _, _, reason in self._reservations():
            if n in self.phase:
                flight[n] = reason
            else:
                waits.append(reason)

        lanes = self.write_lanes(flight)
        ready: dict[str, list[str]] = {"RED": [], "prose": [], "GREEN": []}
        edges = ((d, n) for n in nums if n not in self.committed and n not in held
                 for d in self.deps[n])
        satisfied = self._prerequisites(edges, held, {} if checks is None else checks)
        for n in nums:
            ph = self.phase[n]
            if ph not in ready or n in self.committed or n in held or n in flight \
                    or (ph == "RED" and (n in self.red or n in self.wrong or self.test_owner(n) == "none")):
                continue
            if not all(satisfied(d, n) for d in self.deps[n]):
                continue
            targets = [n]
            if ph == "RED" and self.test_owner(n) == "merged":
                g, = self.own_greens[n]
                if g in held or g in flight or g in self.committed or not all(
                        d == n or satisfied(d, g) for d in self.deps[g]):
                    waits.append(f"waits: increment {n} — its merged GREEN {g} is not available")
                    continue
                targets.append(g)
            clash = self.lane_conflict(targets, lanes)
            if clash:
                waits.append(f"waits: increment {n} — shares {clash[1]} with the live lane of increment {clash[0]}")
                continue
            ready[ph].append(n)

        # A first landing ends the failure exemption, even while another
        # consumer is still using the test file.
        expected = sorted({t for r in recorded if not any(g in self.committed for g in self.own_greens.get(r, ()))
                           for t in self.tests.get(r, ())})
        mismatches = []
        for r in sorted(recorded, key=self.gl.inc_key):
            for p, want in sorted(self.red[r].items()):
                now = self.red_digest(p)
                if now != want:
                    mismatches.append(f"mismatch: {p} — increment {r} recorded {want[:12]}, now {now[:12]}")
        return held, unruled, unattributed, flight, waits, ready, expected, mismatches

    # ---- the report --------------------------------------------------------------
    def report(self, *, accepted_only=False, show_next=False) -> tuple[list[str], int]:
        observed = {}
        held, unruled, unattributed, flight, waits, ready, expected, mismatches = self.state(checks=observed)
        scope = self.checked_scope() if show_next else None
        if scope:
            ready = {phase: [n for n in ids if n in scope["rows"]] for phase, ids in ready.items()}
        out = [f"cycle: {self.plan.name}, unit {self.unit_dir.name} — {len(self.order)} increment(s): "
               f"{len(self.committed)} committed, {len(self.recorded())} RED observed, "
               f"{len(flight)} in flight, {len(held)} held"]
        if self.older_engine is not None:
            out.append(f"engine: {self.rel(self.gl.ENGINE_PATH)}, because {self.rel(self.older_engine)} "
                       f"predates cycle.py (no plan_graph or pack); graft the plant to reconcile its engine")
        worker = self.gl.WORKER
        for ph in ("RED", "prose", "GREEN"):
            if ready[ph]:
                for batch, describe in self.pack_ready(ready[ph], ph):
                    role = "implementer" if ph == "RED" and self.test_owner(batch[0]) == "merged" else worker[ph]
                    out.append(f"ready {ph} {role}: {describe}")
        if not any(ready.values()):
            out.append("ready: nothing is ready to spawn")
        out += [f"in flight: increment {n} — {flight[n]}" for n in sorted(flight, key=self.gl.inc_key)]
        out += waits
        out += [f"held: increment {n} — {held[n]}" for n in sorted(held, key=self.gl.inc_key)]
        if self.committed:
            out.append("landed (inferred from commit subjects): increment(s) "
                       + ", ".join(map(str, sorted(self.committed, key=self.order.get))))
        for n in self.uncredited:
            out.append(f"landing: increment {n} — earlier or unrelated subject not credited. "
                       "Land the row's files and contracts after approval or reconcile earlier work with the owner")
        if self.unknown:
            out.append("landed: unknown (no commit names its contracts) — increment(s) "
                       + ", ".join(map(str, self.unknown)))
        out += [f"expected-red: {t}" for t in expected] or ["expected-red: none"]
        out += [f"not run: {t}" for t in sorted(self.not_run)]
        out += mismatches
        out += [f"question: {e['id']} in {e['file']} touches no increment by number, file or contract "
                f"— the lead attributes it" for e in unattributed]
        queue = self.review_queue(observed) if self.design_floor is not None else {}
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
                if scope and n not in scope["rows"]:
                    continue
                action = self.review_handoff(n, checks, held)
                if action:
                    handoffs.append(f"handoff: increment {n} — {action}")
            out += handoffs
            if any(ready.values()) or not handoffs:
                out += self.next_actions(ready)
        if accepted_only:
            out.append(f"acceptance scope: {len(self.committed.intersection(queue))} landed governed GREEN(s) "
                       "only. Use complete-spec for whole-spec delivery.")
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
        def pack(rows):
            return self.gl.pack(rows, ph, self.tokens, self.label, self.order, [], **kw)

        if ph != "RED":
            return pack(members)
        # A mechanical exception authorizes just one pair. Keep independent
        # REDs batched, in plan order, on each side of the exception.
        batches, pending = [], []
        for n in members:
            if self.test_owner(n) == "merged":
                batches.extend(pack(pending))
                pending = []
                batches.extend(pack([n]))
            else:
                pending.append(n)
        return batches + pack(pending)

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
        return self.qualified[n]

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
            if scope := self.checked_scope():
                ready = {phase: [n for n in ids if n in scope["rows"]] for phase, ids in ready.items()}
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
                        members = members + self.own_greens[members[0]]
                        nums = ",".join(members)
                        if any(self.label[n] == "medium-low" for n in members):
                            label = "medium-low"
                        merged_note = " (mechanical pair: one implementer sees the test fail before writing the code)"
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
                if kind == "merged":
                    out.append(f"  after the handback: record both observations, then {then['GREEN']}")
                    out.append(f"  transitions: observed RED → {moves['GREEN']}")
                else:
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

    def _once(self, rows):
        """Logged rows in issue order, an older brief.py's repeat of one dispatch
        left out by brief.py's own rule. Without that rule, every row."""
        same = getattr(self._brief(), "same_dispatch", None)
        seen = {}
        for row in rows:
            earlier = seen.setdefault(row.get("spawn_id"), [])
            if same and any(same(first, row) for first in earlier):
                continue
            earlier.append(row)
            yield row

    def _dispatches(self, spawn: str) -> list:
        return list(self._once(r for r in self.spawns if r.get("spawn_id") == spawn))

    def test_owner(self, n: str) -> str:
        """The one determination of who writes a RED's test (`tiers.execution-paths`):
        `none` (the row cites no test, so no RED writer is owed), `merged` (a test is
        owed and one implementer writes it and the code), `tester` (independent
        authorship is owed) or `unread` (brief.py or the plan could not be read, which
        every consumer treats as `tester`). Scheduling, the brief's authorization and
        the build sheet's eligibility all read it, so they cannot disagree."""
        if self.phase[n] != "RED":
            owners = {self.test_owner(r) for r, gs in self.own_greens.items() if n in gs}
            return next((o for o in ("tester", "unread", "merged") if o in owners), "none")
        r = n
        cache = self.__dict__.setdefault("_owner", {})
        if r not in cache:
            brief = self._brief()
            try:
                owed, _h, cites = brief.who_writes_the_test(self.plan, str(r), False, cycle=self)
                cache[r] = ("none" if not cites else "tester" if owed or len(self.own_greens[r]) != 1
                            else "merged")
            except (Exception, SystemExit):
                cache[r] = "unread"
        return cache[r]

    def sheet_required(self, n: str) -> bool:
        """A completed sheet is owed where it pays: a governed row whose design is
        consequential, or a RED or GREEN whose test and code go to two workers (an
        independent tester is owed). A merged or no-test RED/GREEN pair, however many
        plan rows it has, owes none for that reason."""
        if not self.governed(n) or n not in self.sheet_rows:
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
            if n in greens or n == red:
                for path, want in self.red.get(red, {}).items():
                    if self.red_digest(path) != want:
                        raise Refusal(f"RED {red} changed: {path} (any later write to a recorded test file, a "
                                      f"planned new case included: record-red {red} again with --ruling RID, "
                                      "then review the GREEN anew)")

    def _review_inputs(self, n: str) -> str:
        """Fingerprint the actual RED observations, including replacements."""
        self.check_red_inputs(n)
        reds = {r for r, owners in self.own_greens.items() if n in owners}
        if not reds:
            return ""
        return digest_json([[r, self.red.get(r), sorted(self.tests.get(r, ())),
                             sorted(entry for entry in self.ruled if entry[1] == r)] for r in sorted(reds)])

    def _check_landed_red(self, n):
        """A locally restored test may differ from both HEAD and the index."""
        for r, owners in self.own_greens.items():
            if n not in owners:
                continue
            for path in self.red.get(r, {}):
                root = self._file_owner([path], review=True)
                rel = str((self.top / path).relative_to(root))
                head = self._review_git(root, "rev-parse", "--verify", "HEAD").strip()
                if self._review_change(root, [rel], head):
                    raise Refusal(f"RED {r} differs from the committed or staged test: {path}")

    def _stale_review(self, n, last):
        try:
            current = self._review_inputs(n)
            if current and n in self.committed:
                self._check_landed_red(n)
        except (Refusal, OSError, ValueError) as exc:
            return str(exc)
        original = self.review_inputs.get((n, last["spawn"]))
        if original is None:
            # Records written before review-input have no binding across
            # rulings. Keep unaffected historic reviews readable.
            if not any(n in self.own_greens.get(r, []) for _, r, _, _ in self.ruled):
                return ""
        if current != original:
            return f"RED basis changed since {last['spawn']}. Rerun and review"
        return ""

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

    def gate_scope(self, n):
        """One binding for gate, precheck and whole-spec verification."""
        title, block = self.inc_blocks[n]
        block = re.sub(r"^([ \t]*-[ \t]*Gate:.*`)[ \t]+non-test[ \t]*$", r"\1", block, flags=re.M | re.I)
        row_digest = hashlib.sha256(json.dumps([title, block]).encode()).hexdigest()
        return [self.rel(self.plan), self.unit_dir.name, n, row_digest]

    def gate_identity(self, n, command, current):
        inputs = self.gate_inputs(n, command)
        env = GATE_ENV + evidence_here()
        ident = evidence_identity(self.top, command, env, inputs, tree=True, snapshot=current)
        return ident, env, inputs + ["--tree"]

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
        self.check_red_inputs(n)
        for cmd in cmds:   # all of them, before the first one runs
            word = self.unrunnable(cmd)
            if word:
                raise Refusal(f"increment {n}: `{word}` in `Gate:` is no command, file or shell builtin; "
                              "backticks in `Gate:` are commands, so name anything else without them")
        required_proof = NONTEST_PROOF if nontest else BEHAVIORAL_PROOF
        log_dir.mkdir(parents=True, exist_ok=True)
        ledger = self.unit_dir / "evidence.jsonl"
        scope = self.gate_scope(n)

        def snapshot(command: str) -> tuple[str, str, list[str]] | None:
            try:
                current = tree_tokens(self.top)
                if "group_tree" in o and current != o["group_tree"]:
                    return None
                return self.gate_identity(n, command, current)
            except (Refusal, OSError, ValueError):
                return None  # uncertain inputs: run without reuse or recording

        def current_author():
            if "refresh_author" not in o:
                return True
            try:
                o["refresh_author"]()
                return True
            except (Refusal, ValueError, OSError) as exc:
                lines.append(f"scope: NOT ESTABLISHED — {exc}. Reconcile the original assignment.")
                return False

        lines, worst = [], 0
        for i, cmd in enumerate(cmds, 1):
            if i > 1 and "validate_group" in o:
                o["validate_group"]()
            before = snapshot(cmd)
            if not before and "group_tree" in o:
                raise Refusal(f"increment {n}: grouped inputs changed or unavailable before the gate")
            if before and not o["rerun"]:
                verdict, why = ledger_verdict(ledger, {before[0]}, o["not_by"], required_proof="" if nontest else required_proof,
                                              gate_scope=scope)
                if verdict == "reuse":
                    lines.append(f"reused: `{cmd}` — {why}")
                    if not current_author():
                        return 1, lines
                    continue
            res = run_logged(cmd, self.top, log_dir, f"increment-{n}-{i}", o["timeout"])
            self.check_red_inputs(n)  # a command cannot rewrite the recorded check and claim a pass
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
            # Keep failures as a veto on the starting identity, even after
            # cancellation of the assignment or a change to the inputs.
            if before and status == "fail":
                ident, env, inputs = before
                record_evidence(ledger, ident, cmd, env, inputs, "fail", o["by"], o["fresh_for"], gate_scope=scope)
            if not current_author():
                return 1, lines
            if before and ok:
                if snapshot(cmd) != before:
                    if "group_tree" in o:
                        lines[-1] = f"NOT ESTABLISHED: `{cmd}` changed or lost its inputs during grouped precheck"
                        return 1, lines
                    lines[-1] += "; inputs changed or unavailable, pass not recorded"
                    continue
                ident, env, inputs = before
                record_evidence(ledger, ident, cmd, env, inputs,
                                "pass", o["by"], o["fresh_for"], proof=required_proof, gate_scope=scope,
                                complete=gate_status(res, nontest, integration=True)[0] == "pass")
        self.check_red_inputs(n)  # includes reuse before handback
        return worst, lines

    def spawn_row(self, n: str, spawn: str = "") -> dict | None:
        """The brief that started this increment's work: the named spawn, else the latest
        implementer or tester brief of this unit naming the increment."""
        rows = [r for r in self.spawns if r.get("unit") == self.unit_dir.name
                and isinstance(r.get("increments"), list) and n in r["increments"]
                and (r.get("spawn_id") == spawn if spawn else r.get("role") in ("implementer", "tester"))]
        return rows[-1] if rows else None

    def _author(self, n: str, spawn: str) -> dict | None:
        """A missing explicit ID cannot turn into an unbound worktree check."""
        row = self.spawn_row(n)
        if row is None and not spawn:
            return None
        if not row or not row.get("spawn_id") or (spawn and spawn != row["spawn_id"]):
            raise Refusal(f"increment {n}: name the current author assignment")
        positions = [pos for pos, r in enumerate(self.spawns, 1) if r.get("spawn_id") == row["spawn_id"]]
        if len(positions) != 1:
            raise Refusal(f"increment {n}: ambiguous author assignment")
        key = self._lane_key(positions[0], row, n)
        folder = self.plan.parent / "lane-closures"
        path = folder / (key + ".json")
        if folder.is_symlink() or (folder.exists() and not folder.is_dir()) or path.is_symlink() or path.exists():
            raise Refusal(f"increment {n}: assignment closed or closure uncertain. Check lanes")
        return row

    def _scope_root(self, ids) -> Path:
        """Resolve the assignment before files exist. A bare name can make it mixed."""
        names = {p for n in ids if str(n) in self.order
                 for p in self.gl.path_pieces(self.graph[self.order[str(n)]][-1])}
        return self._file_owner(names)

    def _file_owner(self, names, *, review=False) -> Path:
        """One binding for dispatch, handback and verification, even in a non-Git umbrella."""
        roots = {self._path_root(p) for p in names}
        if len(roots) > 1:
            raise Refusal("the assignment spans multiple checkouts")
        root = next(iter(roots), self.top)
        for name in names:
            path = self.top / name
            if not path.is_relative_to(root) or ".." in path.parts:
                raise Refusal(f"ambiguous assignment path: {name}")
            parent = root
            for part in path.relative_to(root).parts[:-1]:
                parent /= part
                if parent.is_symlink() or (parent / ".git").exists() or (parent / ".git").is_symlink():
                    raise Refusal(f"linked directory or nested checkout in {name}")
        if review or root != self.top:
            if (root not in self._histories or (root / ".git").is_symlink()
                    or self._review_git(root, "rev-parse", "--show-toplevel").rstrip("\n") != str(root)):
                raise Refusal(f"cannot establish the assignment checkout at {root.name}")
            if (root / ".git").is_file():
                directory = self._review_git(root, "rev-parse", "--absolute-git-dir")
                if any(self._review_git(other, "rev-parse", "--absolute-git-dir") == directory
                       for other in self._histories if other != root):
                    raise Refusal(f"{root.name} shares another checkout's Git directory")
            if (root != self.top and self.top in self._histories
                    and self._review_git(self.top, "ls-files", "-z", "--", *names)):
                raise Refusal("assignment files tracked in both parent and child")
        return root

    def _scope_status(self, root: Path, *, strict=False) -> set[str]:
        """Keep both sides of renames, in the same plant-relative form as the plan."""
        flags = ("-c", "core.fileMode=true", "--no-optional-locks") if strict else ("--no-optional-locks",)
        status = self._review_git(root, *flags, "status", "--porcelain=v1", "-z",
                                  "--untracked-files=all").split("\0")
        prefix = "" if root == self.top else root.name + "/"
        changed, i = set(), 0
        while i < len(status) and status[i]:
            xy, path = status[i][:2], status[i][3:]
            changed.add(prefix + path)
            if "R" in xy or "C" in xy:
                i += 1
                changed.add(prefix + status[i])
            i += 1
        return changed

    def child_baseline(self, ids) -> dict:
        """Only an umbrella assignment may fall back to the legacy baseline."""
        try:
            root = self._scope_root(ids)
            if root == self.top:
                return {}
            return dict(base_root=root.name, base_head=self._review_git(root, "rev-parse", "--verify", "HEAD").strip(),
                        base_dirty=sorted(self._scope_status(root)))
        except (Refusal, OSError):
            return {"base_root": None}

    def _baseline(self, n: str, spawn: str):
        row = self._author(n, spawn)
        root = self._scope_root([n])
        if row is None and root == self.top:
            return {}, root
        if not row or row.get("base_root", ".") != str(root.relative_to(self.top)):
            raise Refusal("missing or changed checkout for the brief's baseline")
        base, dirty = row.get("base_head"), row.get("base_dirty")
        if not (isinstance(base, str) and REVISION_RE.fullmatch(base)
                and isinstance(dirty, list) and all(isinstance(p, str) and p
                    and (root == self.top or p.startswith(root.name + "/")) for p in dirty)):
            raise Refusal(f"incomplete baseline for {root.name}")
        if git(root, "--no-replace-objects", "merge-base", "--is-ancestor", base, "HEAD").returncode != 0:
            raise Refusal(f"the brief's HEAD {base[:10]} is not an ancestor of {root.name}'s HEAD")
        return row, root

    def scope(self, n: str, spawn: str = "") -> tuple[bool, list[str]]:
        """(established, lines): the files changed since this worker's brief was composed
        (the commits since its recorded HEAD and the working tree), sorted into the row's
        own files, mechanical plan artifacts, files dirty before the brief, files another
        live lane names, and the rest, which owe a reason. Attribution that git cannot
        support is said so; it is never reported as clean."""
        try:
            row, root = self._baseline(n, spawn)
            base, dirty = row.get("base_head"), set(row.get("base_dirty", ()))
            changed = self._scope_status(root)
            note = ""
            if base:
                diff = self._review_git(root, "diff", "--name-only", "--no-renames", "-z", base, "HEAD")
                prefix = "" if root == self.top else root.name + "/"
                changed.update(prefix + x for x in diff.split("\0") if x)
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
                            f"handback: {', '.join(outside)}" if outside else
                            "attributable files within row" if siblings else
                            "every attributable changed file is one the row names")]
        if pre:
            out.append(f"  not attributed — dirty before the brief was composed: {', '.join(pre)}")
        for m, paths in sibling.items():
            out.append(f"  same assignment — check increment {m}: {', '.join(paths)}")
        if other:
            out.append(f"  not attributed — files another live lane names: {', '.join(other)}")
        if note:
            out.append(f"  limit: {note}")
        return not note or bool(base), out

    def test_size(self, n: str) -> tuple[int, int, int] | None:
        """(test lines, code lines, tests ordered) of this increment and its own RED: net
        lines over the files their rows name (`test-first.budget`), from the first brief
        that names them. None where git cannot say."""
        names = {n} | {r for r, greens in self.own_greens.items() if n in greens}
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
        return test, code, max(self.gl.ordered_tests(self.gl.fields(self.inc_blocks[m][1]).get("Tests to write (RED)", "")) for m in names)

    def test_budget(self, n: str) -> list[str]:
        """The increment's tests against its code. It informs, and never fails."""
        size = self.test_size(n)
        if size is None:
            return ["test size: NOT ESTABLISHED — git cannot compare this work with its start"]
        test, code, ordered = size
        out = [f"test size: {test:+d} test lines, {code:+d} code lines; {ordered} test(s) ordered"]
        return out

    def precheck(self, n: str, log_dir: Path, opts: dict | None = None) -> tuple[int, list[str]]:
        """The author's own check before handback, in one call: the gate (reused when the
        ledger holds a valid pass), the diff attributable to this worker against the
        row's files, and the acceptance items of its sheet as questions. The reviewer
        reads it as the author's claim and judges the evidence it names."""
        options = opts or {}
        spawn = options.get("spawn", "")
        current = self
        grouped = "validate_group" in options

        def validate(c):
            if n not in c.order:
                raise Refusal("assigned row no longer exists")
            row, root = c._baseline(n, spawn)
            if "precheck_basis" in row:
                c.validate_group(row["spawn_id"], row["increments"])
            return row, root, c.inc_blocks[n]

        def refresh():
            nonlocal current
            current = None
            fresh = Cycle(self.plan, self.unit_dir.name)
            if validate(fresh) != expected:
                raise Refusal("assignment changed during precheck")
            current = fresh

        # A bad assignment cannot justify starting an expensive gate. Check
        # again between commands and before attributing the result. A grouped
        # caller already checks every member, including on the way out.
        if not grouped and (spawn or self.spawn_row(n)):
            try:
                expected = validate(self)
            except (Refusal, ValueError, OSError) as exc:
                return 1, [f"scope: NOT ESTABLISHED — {exc}. Reconcile the original assignment."]
            options = dict(options, refresh_author=refresh)
        rc, out = self.run_gate(n, log_dir, options)
        if current is None:
            return 1, out
        _, lines = current.scope(n, spawn)
        out += lines
        if lines and lines[0].startswith("scope: NOT ESTABLISHED"):
            rc = max(rc, 1)
        out += current.test_budget(n)
        p = current.sheet_path(n)
        if p.is_file():
            items = current.sheet_items(current.sheet_text(n), "Acceptance")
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
                    or not all(self.satisfied(d, n, held) for d in self.deps[n])):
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
                or any(self._author(n, spawn) is not rows[0] for n in ids)):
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
                       or not isinstance(r.get("trust_by_increment", {}), dict)
                       or n in r.get("trust_by_increment", {}) for r in self.assignments(n))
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

    @staticmethod
    def _review_git(root: Path, *args: str) -> str:
        try:
            result = git(root, "--no-replace-objects", "--literal-pathspecs", *args)
        except OSError as exc:
            raise Refusal(f"cannot run git {args[0]} in {root.name}") from exc
        if result.returncode:
            raise Refusal(f"git {args[0]} could not verify the review in {root.name}")
        return result.stdout

    def review_scope(self, n: str) -> tuple[Path, list[str]]:
        """One checkout and its exact, tracked, checkout-relative files, or Refusal.
        Landing can search unqualified history. A review cannot borrow that history
        or substitute an approximate file token for its exact path."""
        files = self.graph[self.order[n]][-1]
        names = list(dict.fromkeys(self.gl.path_pieces(files)))
        if not names:
            raise Refusal("no exact review files in Files touched")
        root = self._file_owner(names, review=True)
        if n in self.committed and not self.qualified[n] <= self._histories[root]:
            raise Refusal(f"the reviewed files and the landing do not share a checkout at {root.name}")
        # A deletion is reviewable only where the approved row declares it.
        deleted = set(self.gl.path_pieces(self.gl.fields(self.inc_blocks[n][1]).get("Files deleted", "")))
        if stray := deleted.difference(names):
            raise Refusal(f"Files deleted names a file not in Files touched: {min(stray)}")
        paths, present = [], []
        for name in names:
            # Brackets, parentheses and $ are route names. git reads them
            # literally, and glob characters stay refused.
            if any(part in (".", "..", ".git") or not re.fullmatch(r"[\w.+@$()\[\]-]+", part)
                   for part in name.split("/")):
                raise Refusal(f"review needs an exact relative file: {name}")
            path = self.top / name
            rel = str(path.relative_to(root))
            if name in deleted:
                if path.is_symlink() or path.exists():
                    raise Refusal(f"planned deletion still present: {name}")
                if not self._review_git(root, "log", "-1", "--format=%H", "HEAD", "--", rel):
                    raise Refusal(f"planned deletion of a file never tracked: {name}")
            elif path.is_symlink() or not path.is_file():
                raise Refusal(f"missing or linked review file: {name}")
            else:
                present.append(rel)
            paths.append(rel)
        tracked = self._review_git(root, "ls-files", "-z", "--", *paths)
        if sorted(tracked.split("\0")[:-1]) != sorted(present):
            raise Refusal("review needs exact tracked files without conflicts")
        return root, paths

    def review_candidate(self, n: str, rev: str) -> dict | None:
        """Only a tree verified against the index at dispatch gets a pre-commit binding."""
        if not self.governed(n) or self.phase[n] != "GREEN":
            return None
        try:
            root, paths = self.review_scope(n)
            tree = self._review_git(root, "rev-parse", "--verify", f"{rev}^{{tree}}").strip()
        except Refusal:
            # Unknown revisions can still be briefed, but cannot count as trees.
            return None
        if tree != rev:
            return None
        base = self._review_git(root, "rev-parse", "--verify", "HEAD").strip()
        candidate = dict(base=base, root=self.rel(root), paths=sorted(paths))
        if self._review_change(root, paths, rev, candidate, landed=False):
            raise Refusal(f"increment {n}: reviewed tree differs from the index or working files")
        return candidate

    _pending_commit = object()  # a verified staged repair of a previously landed row

    def _review_change(self, root: Path, paths: list[str], rev: str, candidate=None, *, landed=True):
        """Check the exact branch commit or a staged tree bound by its independent brief."""
        run = self._review_git
        if not REVISION_RE.fullmatch(rev):
            raise Refusal("not an exact revision")
        staged = False
        if candidate is None:
            # Comparing the full merge base also rejects abbreviated IDs and tag objects.
            if run(root, "merge-base", rev, "HEAD").strip() != rev:
                raise Refusal("not an exact ancestor commit")
        else:
            base = candidate.get("base") if isinstance(candidate, dict) else None
            if (not isinstance(base, str) or not REVISION_RE.fullmatch(base)
                    or candidate.get("root") != self.rel(root) or candidate.get("paths") != sorted(paths)):
                raise Refusal("reviewed checkout or paths changed")
            head = run(root, "rev-parse", "--verify", "HEAD").strip()
            staged = head == base and (not landed or run(root, "rev-parse", "HEAD^{tree}").strip() != rev)
            if staged:
                if run(root, "rev-parse", "--verify", f"{rev}^{{tree}}").strip() != rev:
                    raise Refusal("not an exact staged tree")
            elif rev not in run(root, "log", "--format=%T", "--ancestry-path", f"{base}..{head}").splitlines():
                # A recheck can be issued on the same staged tree just after
                # commit. Its dispatch base must itself still be on this branch.
                if (run(root, "merge-base", base, head).strip() != base
                        or run(root, "rev-parse", "--verify", f"{base}^{{tree}}").strip() != rev):
                    raise Refusal("reviewed tree did not land on this branch")
        # Before commit the entire index must be the proposed tree. Once it
        # lands, unrelated changes need not invalidate these scoped paths.
        comparisons = [("--cached", rev)]
        if not staged:
            comparisons.append((rev, "HEAD"))
        scope = [] if staged else paths
        for ends in comparisons:
            diff = run(root, "diff", "--no-ext-diff", "--no-textconv", "--no-renames", "--name-only", "-z",
                       "--ignore-submodules=none", *ends, "--", *scope)
            if diff:
                return diff.partition("\0")[0]
        # Compare actual bytes too. Git diff alone trusts skip-worktree and
        # assume-unchanged, and may apply a clean filter to different bytes.
        tree = {}
        for entry in run(root, "ls-tree", "-z", rev, "--", *paths).split("\0")[:-1]:
            meta, path = entry.split("\t", 1)
            tree[path] = meta
        # A reviewed deletion is absent from both the revision and the disk.
        present = [p for p in paths if os.path.lexists(root / p)]
        if gone := [p for p in paths if p not in present and p in tree]:
            return gone[0]
        blobs = run(root, "hash-object", "--no-filters", "--", *present).splitlines() if present else []
        if len(blobs) != len(present):
            raise Refusal("cannot read all review files")
        for path, blob in zip(present, blobs):
            mode = "100755" if (root / path).stat().st_mode & stat.S_IXUSR else "100644"
            if tree.get(path) != f"{mode} blob {blob}":
                return path
        return self._pending_commit if staged and landed else ""

    def _review_round(self, n: str) -> tuple[dict, dict]:
        """Resolve active requests by issue order and their replies by return order."""
        # A late reply to a superseded request cannot reopen or close this round.
        requests = {}
        for row in self._once(self.assignments(n)):
            role = row.get("role")
            if role in ("reviewer", "security") and not row.get("direct") and n in row["increments"]:
                if role == "reviewer":
                    requests.pop("security", None)
                requests[role] = row
        # Keep verdict-only history readable where no such request was logged.
        latest = {}
        for row in self.reviews:
            if row["increment"] != n:
                continue
            role = row["role"]
            request = requests.get(role)
            if request and (request.get("spawn_id") != row["spawn"]
                            or request.get("review_revision") != row["revision"]):
                continue
            if role == "reviewer":
                # Security must also return after the current reviewer.
                latest.pop("security", None)
            elif "reviewer" in requests and (not request or "reviewer" not in latest):
                continue
            latest[role] = row
        return requests, latest

    def review_checks(self, n: str) -> dict:
        """In pass order, map each owed role to (hold reason, current outcome or None).
        Only a current block can contribute findings to a joint fix round."""
        requests, latest = self._review_round(n)
        checks = {}
        changes = {}
        scope_error = None
        if latest:
            try:
                root, paths = self.review_scope(n)
            except Refusal as exc:
                scope_error = str(exc)
        for role in self.review_roles(n):
            last = latest.get(role)
            if role == "security" and "reviewer" in requests and role in requests:
                if requests[role].get("review_revision") != requests["reviewer"].get("review_revision"):
                    checks[role] = ("request security on the same revision as the latest reviewer", None)
                    continue
            if not last and role in requests:
                checks[role] = (f"awaiting {role} outcome for {requests[role].get('spawn_id')} "
                                "on the current review", None)
                continue
            if not last:
                checks[role] = (f"no recorded {role} outcome" +
                                (" after the latest review" if role == "security" and "reviewer" in latest else ""), None)
                continue
            if scope_error is not None:
                checks[role] = (f"cannot bind {role} to the reviewed files: {scope_error}", None)
                continue
            rev = last["revision"]
            trees = requests.get(role, {}).get("review_trees", {})
            candidate = trees.get(n) if isinstance(trees, dict) else None
            key = (rev, digest_json(candidate))
            if key not in changes:
                try:
                    changes[key] = self._review_change(root, paths, rev, candidate, landed=n in self.committed)
                except (Refusal, OSError):
                    changes[key] = None
            if changes[key] is None:
                checks[role] = (f"the {role} outcome's revision {rev[:10]} cannot be verified in {root.name}", None)
            elif changes[key] and changes[key] is not self._pending_commit:
                changed = (root / changes[key]).relative_to(self.top)
                checks[role] = (f"the {role} {last['verdict']} {rev[:10]}, and "
                                f"{changed} has changed since; review the change", None)
            elif len(self._dispatches(last["spawn"])) > 1:
                checks[role] = (f"ambiguous {role} assignment {last['spawn']}. Request fresh review", None)
            elif reason := self._stale_review(n, last):
                checks[role] = (reason, None)
            elif last["verdict"] == "blocked":
                checks[role] = (f"the last recorded {role} pass ({last['spawn']}) is blocked", last)
            elif changes[key] is self._pending_commit:
                checks[role] = ("reviewed repair is still staged", last)
            else:
                checks[role] = ("", last)
        return checks

    def review_queue(self, observed=None) -> dict:
        # A review may be recorded before the session commits. Acceptance is
        # evaluated only for landed rows. Neither operation schedules a worker.
        active = set(self.committed) | {r["increment"] for r in self.reviews}
        checks = {} if observed is None else observed
        return {n: self._current_review(n, checks) for n in sorted(active, key=self.order.get)
                if self.governed(n) and self.phase[n] == "GREEN"}

    def acceptance_holds(self, queue=None) -> list[str]:
        """Only current accepted outcomes for this landed GREEN count."""
        if queue is None:
            queue = self.review_queue()
        return [f"increment {n}: {reason}" for n, checks in queue.items() if n in self.committed
                for reason, _ in checks.values() if reason]

    def _checked_requirements(self, sid, path, clean, trust, closing):
        """One installed reader for sign-offs, evidence and §10 column ownership.
        Declarations are still distinct from actual review and a fresh gate."""
        reader = self.gl.ENGINE_PATH.with_name("spec-lint.py")
        if not reader.is_file():
            raise Refusal("need the installed spec-lint.py to check sign-offs")
        rules = runpy.run_path(str(reader))
        text = self.gl.mask_fences(clean)
        meta = self.gl.sections(text).get(0, "")
        try:
            if len(lines := rules["SIGNOFF_RE"].findall(meta)) != 1:
                raise Refusal("need one §0 Sign-offs line")
            _, missing = rules["signed"](meta)
            declarations = rules["trust_declarations"](meta)
            if declarations not in ([], ["yes"], ["no"]):
                raise Refusal("reconcile §0 Trust path declarations")
            if trust and not rules["confirmed"](lines[0], "security"):
                missing.append("security")
            form = rules["scope_evidence"](path, text, self.top, closing)
            if closing:
                self._confirmations[sid] = form["confirmations"]
            if ("tester" in missing and not trust and form["kinds_spec"] and form["kind"]
                    and "test" not in form["kind"].values()):
                missing.remove("tester")
            if missing:
                raise Refusal("missing applicable sign-offs: " + ", ".join(missing))
            tests = self.gl.sections(clean).get(10, "")
            return rules["scope_tests"](tests, self.gl.mask_fences(tests), closing)
        except KeyError:
            raise Refusal("spec-lint.py predates these scope checks. Reconcile this engine") from None
        except ValueError as exc:
            raise Refusal(f"{sid}: {exc}") from None

    def _approved_inputs(self, sid, closing):
        matches = list((self.plan.parent.parent / "specs").glob(sid + "-*.md"))
        if len(matches) != 1 or matches[0].resolve() != matches[0]:
            raise Refusal(f"{sid}: need a unique local spec")
        path, = matches
        raw = self.spec_text(path)
        _, declared, trust, shared, sections = _design_index(self.gl, path, raw)
        clean = self.gl.strip_comments(raw)
        if closing and self.gl.spec_status(clean) == "draft":
            raise Refusal(f"{sid}: still draft. Reconcile status against actual execution evidence")
        if not declared or None in declared.values():
            raise Refusal(f"{sid}: missing or duplicate contracts")
        tests = self._checked_requirements(sid, path, clean, trust, closing)
        return declared, digest_json([path.name, shared, sections, declared, tests.strip()])

    def _spec_scope(self, spec, command, excluded, *, closing=False):
        """Freeze requirements, not progress ticks. No command is read from the plant."""
        if not re.fullmatch(r"SPEC-[0-9]{4}", spec) or (command is not None and not evidence_ref(command)):
            raise Refusal("name SPEC-NNNN and an explicit, approved one-line integration command")
        declared, identity = self._approved_inputs(spec, closing)
        requirements = {spec: identity}
        linked = set()
        for n in self.order:
            field = self.gl.fields(self.inc_blocks[n][1]).get("Spec contracts", "")
            if spec in field:
                if self.unresolved_contract(n) or not any(sid == spec for sid, _ in self.contract_refs(n)):
                    raise Refusal(f"increment {n}: unresolved {spec} clause")
                linked.add(n)
        if not isinstance(excluded, dict) or any(
                n not in linked or self.governed(n) or not isinstance(reason, str) or not evidence_ref(reason)
                for n, reason in excluded.items()):
            raise Refusal("only superseded historical rows may be excluded, each with a reason")
        required = linked - excluded.keys()
        pending = list(required)
        while pending:
            for dep in self.deps[pending.pop()]:
                if dep not in required:
                    required.add(dep)
                    pending.append(dep)
        if required.intersection(excluded):
            raise Refusal("cannot exclude an active dependency")
        rows, covered = {}, set()
        for n in sorted(required, key=self.order.get):
            phase = self.phase[n]
            if not self.governed(n) or self.unresolved_contract(n):
                raise Refusal(f"increment {n}: whole-spec scope requires governed, resolved RED/GREEN rows")
            for sid, _ in self.contract_refs(n):
                if sid not in requirements:
                    requirements[sid] = self._approved_inputs(sid, closing)[1]
            if phase == "GREEN":
                covered.update(slug for sid, slug in self.contract_refs(n) if sid == spec)
            elif not required.intersection(self.own_greens[n]):
                raise Refusal(f"increment {n}: unowned RED")
            rows[n] = dict(phase=phase, design=self.design_basis(n)[1],
                           deps=self.deps[n], obligations=sorted(self.qualified[n]))
        if not covered or covered != declared.keys():
            raise Refusal(f"{spec}: GREEN coverage differs from original contracts: "
                          + ", ".join(sorted(covered ^ declared.keys())))
        return dict(schema="cypress.spec-scope/1", spec=spec, unit=self.unit_dir.name,
                    plan=self.plan.name, floors=[self.design_floor, self.sheet_floor],
                    requirements=requirements, landings=self._landings,
                    gate_sha256=digest_json(command), rows=rows, excluded=excluded)

    def start_spec(self, spec, approval, command, exclusions=()):
        if command is None or not evidence_ref(approval):
            raise Refusal("cite the existing authorization for this scope and integration gate")
        excluded = {}
        for entry in exclusions:
            n, sep, reason = entry.partition("=")
            if not sep or n in excluded:
                raise Refusal("--exclude requires a distinct historical N=REASON")
            excluded[n] = reason
        scope = self._spec_scope(spec, command, excluded)
        if (self.red or self.wrong or self.reviews or self.fails or self.not_run or
                any(r.get("unit") == self.unit_dir.name and r.get("role") in
                    ("implementer", "tester", "reviewer", "security") for r in self.spawns)):
            raise Refusal("scope must precede implementation, tests and review. Use a fresh unit")
        for n in scope["rows"]:
            if reason := self.design_hold(n):
                raise Refusal(f"increment {n}: {reason}")
        path = self.unit_dir / "spec-scope.json"
        scope["landings"] = self._landing_bases(scope["rows"])
        # Serialize against both briefing and RED/tip writers. Take the
        # spawn lock first, in the same order used for a governed issue.
        log = self.plan.parent / "spawns.jsonl"
        with log.open("ab") as guard:
            fcntl.flock(guard, fcntl.LOCK_SH)
            with self._publishing():
                if read_utf8(log, self.rel(log)) != self._spawn_source:
                    raise Refusal("assignments changed during approval. Reread the unit and retry")
                publish_record(path, dict(approval=approval, scope=scope, digest=digest_json([approval, scope])))
        return f"scope recorded: {spec} increments {', '.join(scope['rows'])} in {self.rel(path)}. No test run"

    def checked_scope(self, spec=None, command=None):
        """Check approval at issue and at close. Only the closing caller supplies a command."""
        closing = spec is not None
        path = self.unit_dir / "spec-scope.json"
        if not closing and not path.exists() and not path.is_symlink():
            return None
        if path.resolve() != path or not path.is_file():
            raise Refusal("missing approved scope. Establish it with start-spec before implementation")
        try:
            self._scope_source = read_utf8(path, self.rel(path))
            record = json.loads(self._scope_source)
            approval, saved = record["approval"], record["scope"]
            if not evidence_ref(approval) or record["digest"] != digest_json([approval, saved]):
                raise ValueError
            excluded = saved["excluded"]
            sid, gate = saved["spec"], saved["gate_sha256"]
            if not isinstance(sid, str) or not isinstance(gate, str) or not re.fullmatch("[0-9a-f]{64}", gate):
                raise ValueError
        except (ValueError, KeyError, TypeError, AttributeError):
            raise Refusal("invalid scope record. Recover the approved original") from None
        scope = self._spec_scope(spec if closing else sid, command, excluded, closing=closing)
        if not closing:
            scope["gate_sha256"] = gate
        if saved != scope:
            raise Refusal("scope, obligations, plan, design or gate changed. Reconcile under fresh approval")
        self._scope_digest = record["digest"]
        return scope

    def _tip_inputs(self, reasons):
        """Check each owning checkout. The graph is control data, checked separately."""
        heads = {}
        for root in self._commit_roots():
            if root not in self._histories:
                if root != self.top or (root / ".git").exists():
                    reasons.append(f"cannot establish a tested tip for {root.name}")
                continue
            heads[str(root)] = self._review_git(root, "rev-parse", "--verify", "HEAD").strip()
            changed = self._scope_status(root, strict=True)
            prefix = "" if root == self.top else root.name + "/"
            flags = self._review_git(root, "ls-files", "-v", "-z")
            changed.update(prefix + row[2:] for row in flags.split("\0") if row and row[0] != "H")
            # An untracked independent checkout appears once in its parent.
            # Check its files above/below in the checkout that owns them.
            for path in sorted(changed):
                if path.startswith("docs/graph/"):
                    continue
                if root == self.top and path.endswith("/") and self.top / path in self._histories:
                    continue
                reasons.append(f"{path}: dirty or hidden product input. Establish a clean tip before verification")
                break
        return heads

    def _row_proof(self, rows, command, supplied, reasons):
        """Only explicit CLI strings can become executable. Plan and ledger are evidence."""
        declared = {}
        for n, row in rows.items():
            if row["phase"] != "GREEN" or "Gate" not in self.gl.fields(self.inc_blocks[n][1]):
                continue
            commands, nontest = self.gate_commands(n)
            for cmd in commands:
                declared.setdefault(cmd, []).append((n, nontest))
        if command in supplied or len(set(supplied)) != len(supplied) or set(supplied) - declared.keys():
            raise Refusal("--row-gate needs a distinct exact GREEN command other than --gate")
        # The integration run covers an identical row once. Its failure
        # must veto a prior row pass on every matching starting identity.
        fresh = {cmd: cmd for cmd in (*supplied, command)}
        runs, reused, final_bindings = [], [], []
        ledger = self.unit_dir / "evidence.jsonl"
        if not declared:
            return [(command, False, [])], reused
        raw = ledger_rows(ledger) if declared.keys() - fresh.keys() else []
        try:
            tree = tree_tokens(self.top)
        except (Refusal, OSError, ValueError):
            tree = None  # nested or unknown input set requires explicit execution
        for cmd, needs in declared.items():
            bindings = []
            for n, nontest in needs:
                try:
                    if tree is None:
                        raise Refusal("no reusable checkout identity")
                    ident, env, inputs = self.gate_identity(n, cmd, tree)
                    if cmd in fresh:
                        bindings.append((ident, env, inputs, self.gate_scope(n)))
                        continue
                    verdict, why = ledger_verdict(ledger, {ident}, [], raw, gate_scope=self.gate_scope(n),
                                                  required_proof="" if nontest else BEHAVIORAL_PROOF,
                                                  complete=True)
                except (Refusal, OSError, ValueError) as exc:
                    verdict, why = "run", str(exc)
                if cmd not in fresh and verdict != "reuse":
                    reasons.append(f"increment {n}: {why}. Check `{cmd}` and authorize --row-gate if appropriate")
                elif cmd not in fresh:
                    reused.append((n, ident))
            if cmd == command:
                final_bindings = bindings
            elif cmd in fresh:
                runs.append((fresh[cmd], all(non for _, non in needs), bindings))
        runs.append((command, False, final_bindings))
        return runs, reused

    def _completion(self, spec, command, row_gates):
        scope = self.checked_scope(spec, command)
        observed = {}
        held, unruled, _, flight, *_ = self.state(checks=observed)
        reasons = []
        if unruled or self.not_run or self.fails:
            reasons.append("resolve outstanding questions, tip omissions or failures in this unit")
        evidence, reviewers = {}, {}
        for n, row in scope["rows"].items():
            why = held.get(n) or flight.get(n) or self.design_hold(n)
            if not why and row["phase"] == "RED":
                if self.test_owner(n) != "none" and (n not in self.recorded() or not self.tests.get(n)):
                    why = "missing expected RED observation"
                else:
                    self.check_red_inputs(n)
            elif not why:
                if n not in self.committed:
                    why = "GREEN has not landed"
                else:
                    checks = self._current_review(n, observed)
                    why = next((msg for msg, _ in checks.values() if msg), "")
                    if not why:
                        for role, (_, verdict) in checks.items():
                            matching = self._dispatches(verdict["spawn"])
                            if (len(matching) != 1 or matching[0].get("unit") != self.unit_dir.name
                                    or matching[0].get("role") != role or n not in matching[0].get("increments", [])
                                    or matching[0].get("review_revision") != verdict["revision"]):
                                reasons.append(f"increment {n}: missing or ambiguous {role} assignment")
                        for sid, slug in self.contract_refs(n):
                            reviewers.setdefault((sid, slug), set()).add(checks["reviewer"][1]["spawn"])
                            reviewers.setdefault((sid, None), set()).add(checks["reviewer"][1]["spawn"])
                        root, paths = self.review_scope(n)
                        evidence[n] = (self.rel(root), paths, checks, self._review_inputs(n))
            if why:
                reasons.append(f"increment {n}: {why}")
        # A Check receipt naming a different, otherwise valid reviewer
        # cannot establish this obligation. Only bind in-scope contracts.
        covered = {ref for n in scope["rows"] for ref in self.contract_refs(n)}
        for sid, confirmations in self._confirmations.items():
            for slug, spawn in confirmations:
                if slug and (sid, slug) not in covered:
                    continue
                if spawn not in reviewers.get((sid, slug), ()):
                    reasons.append(f"{sid}/{slug or 'declared values'}: no current accepted reviewer {spawn}")
        heads = self._tip_inputs(reasons)
        runs, reused = self._row_proof(scope["rows"], command, row_gates, reasons)
        return reasons, digest_json([self._scope_digest, evidence, heads, reused]), len(evidence), runs, reused

    def complete_spec(self, spec, command, timeout, row_gates=()):
        """Revalidate scope and inputs around every authorized command."""
        if timeout <= 0:
            raise Refusal("positive --timeout in seconds required")
        reasons, before, greens, runs, reused = self._completion(spec, command, row_gates)
        if reasons:
            print("\n".join(f"held: {why}" for why in reasons))
            return 1
        logs = self.unit_dir / "gates"
        if logs.resolve() != logs:
            raise Refusal("linked gates directory")
        logs.mkdir(exist_ok=True)
        for n, ident in reused:
            print(f"increment {n}: reused complete gate {ident[:12]}")
        for i, (cmd, nontest, bindings) in enumerate(runs, 1):
            label = f"row-gate-{i}" if i < len(runs) else "integration"
            res = run_logged(cmd, self.top, logs, label, timeout)
            status, summary = gate_status(res, nontest, integration=True)
            print(f"{label} {status}: {summary} — {self.rel(res['log'])}")
            if status == "fail":
                # Veto an older cached pass on the starting identity even
                # when this explicit run failed while changing its inputs.
                for ident, env, inputs, scope in bindings:
                    record_evidence(self.unit_dir / "evidence.jsonl", ident, cmd, env, inputs,
                                    "fail", "session", 0, gate_scope=scope)
            if status != "pass":
                return 1
            fresh = Cycle(self.plan, self.unit_dir.name)
            reasons, after, *_ = fresh._completion(spec, command, row_gates)
            if reasons or before != after:
                print("held: integration inputs or evidence changed during the gate", *reasons, sep="\n")
                return 1
        print(f"{spec}: {greens} governed GREEN(s) verified at this tip ({after[:12]}). "
              "Follow-up pending. No status, sign-off or release permission granted.")
        return 0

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
        if any(why for why, _ in checks.values()):
            return "commit the reviewed candidate unchanged before acceptance"
        return ""


    # ---- writes ----------------------------------------------------------------
    @contextmanager
    def _publishing(self):
        # Replacing a record changes its inode. Lock the stable directory
        # and compare the bytes used by this decision after acquiring it.
        self.unit_dir.mkdir(parents=True, exist_ok=True)
        directory = os.open(self.unit_dir, os.O_RDONLY)
        try:
            fcntl.flock(directory, fcntl.LOCK_EX)
            if self._current_record() != self._record_source:
                raise Refusal("batch record changed during this decision. Reread the unit and retry")
            yield
        finally:
            os.close(directory)

    @contextmanager
    def issuing(self, error):
        """Used inside the brief ledger lock, after composition and before issue."""
        try:
            with self._publishing():
                scope = self.unit_dir / "spec-scope.json"
                current = read_utf8(scope, self.rel(scope)) if scope.is_file() else None
                if (scope.is_symlink() or current != self._scope_source
                        or read_utf8(self.plan, self.rel(self.plan)) != self._plan_source
                        or any(read_utf8(p, self.rel(p)) != text for p, text in self.specs.items())):
                    raise Refusal("scope, plan or specification changed during composition. Recheck cycle.py --next")
                yield
        except Refusal as exc:
            raise error(str(exc)) from None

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
        rows += [(9, n, spawn, f"review-input {n} {spawn} {fingerprint}")
                 for (n, spawn), fingerprint in self.review_inputs.items()]
        text = "\n".join([HEADER] + [r[3] for r in sorted(rows, key=lambda r: (r[0], self.gl.inc_key(r[1]) if isinstance(r[1], str) else (r[1],), r[2]))]) + "\n"
        with self._publishing():
            with tempfile.NamedTemporaryFile(dir=self.unit_dir, prefix=".batch-record.",
                                             mode="w", encoding="utf-8", delete_on_close=False) as tmp:
                tmp.write(text)
                tmp.flush()
                os.replace(tmp.name, self.record_path)
            self._record_source = text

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
            if n in self.recorded():
                raise Refusal("cannot discard an observed RED with --wrong. Replace it with --ruling")
            self.red.pop(n, None)
            self.tests.pop(n, None)
            self.wrong[n] = " ".join(wrong.split())
            self.write_record()
            return f"recorded: increment {n} — the RED failed for the wrong reason, in {rec}"
        if not files or not any(t.strip() for t in tests):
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
        test_ids = {" ".join(t.split()) for t in tests if t.strip()}
        if old and (old != new or self.tests.get(n) != test_ids):
            if not ruling or not evidence_ref(ruling) or len(ruling.split()) != 1:
                raise Refusal(f"{rec}: increment {n} already has RED hashes or test IDs that differ; a re-record "
                              f"after a ruling names it with --ruling RID")
            for p, s in old.items():
                if new.get(p) != s or self.tests.get(n) != test_ids:
                    self.ruled.add((ruling, n, s, p))
        self.red[n] = new
        self.tests[n] = test_ids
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
        rows = [r for r in self.assignments(n) if r.get("spawn_id") == spawn and not r.get("direct")
                and n in r["increments"] and r.get("role") in ("reviewer", "security")
                and r.get("review_revision") == revision]
        if not rows:
            raise Refusal(f"{spawn}: no matching independent review brief for increment {n}, this unit and revision")
        if len(self._dispatches(spawn)) != 1:
            raise Refusal(f"{spawn}: ambiguous historical id. Reconcile and request a fresh independent review")
        if any(r["increment"] == n and r["spawn"] == spawn for r in self.reviews):
            raise Refusal(f"{spawn}: outcome already recorded for increment {n}")
        if not REVISION_RE.fullmatch(revision) or (verdict == "blocked") != bool(causes) \
                or not all(CAUSE_RE.fullmatch(c) for c in causes):
            raise Refusal("record-review needs a 40/64 hex revision and stable ORIGIN:KEY causes only for blocked")
        trees = rows[0].get("review_trees", {})
        if verdict == "accepted" and isinstance(trees, dict) and n in trees:
            root, paths = self.review_scope(n)
            if self._review_change(root, paths, revision, trees[n], landed=False):
                raise Refusal(f"{spawn}: reviewed tree changed since dispatch. Request fresh review")
        if verdict == "accepted" and (fingerprint := self._review_inputs(n)):
            supplied = rows[0].get("review_inputs", {})
            # Older briefs with no observed RED have no digest to bind.
            # Persist the empty basis so any later observation stales them.
            observed = any(r in self.red and n in owners for r, owners in self.own_greens.items())
            if not isinstance(supplied, dict) or (n in supplied or observed) and supplied.get(n) != fingerprint:
                raise Refusal(f"{spawn}: RED evidence changed or unbound since dispatch. Request fresh review")
            self.review_inputs[n, spawn] = fingerprint
        self.reviews.append(dict(increment=n, spawn=spawn, role=rows[-1]["role"], revision=revision,
                                 verdict=verdict, causes=sorted(set(causes))))
        self.write_record()
        return f"recorded: {rows[-1]['role']} {verdict} for increment {n} ({spawn})"


BEHAVIORAL_PROOF = "behavioral-test:v4"  # v3 accepted conflicting totals and lost prefixed failures
NONTEST_PROOF = "non-test:v1"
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
                   *, required_proof: str = "", gate_scope: list[str] | None = None, complete=False) -> tuple[str, str]:
    """(`reuse`|`run`, the reason) for a check identity: every doubt answers `run`
    (`verify.reuse`): no record, a malformed ledger, external state, a recorded failure,
    no usable role, missing proof, or stale."""
    import datetime
    raw = ledger_rows(path) if raw is None else raw
    rows = []
    for r in raw:
        try:
            if (not isinstance(r, dict)
                    or not all(isinstance(r.get(k), str) and r[k].strip() for k in ("id", "command", "env", "by"))
                    or not re.fullmatch(r"[a-f0-9]{64}", r["id"])
                    or not isinstance(r.get("inputs"), list) or not r["inputs"]
                    or not all(isinstance(p, str) and p for p in r["inputs"])
                    or type(r.get("external")) is not bool or type(r.get("fresh_for")) is not int
                    or r.get("result") not in ("pass", "fail")):
                raise ValueError
            at = datetime.datetime.fromisoformat(r["at"])
            if at.tzinfo is None:
                raise ValueError
            if r["id"] in idents:
                rows.append(r | {"_at": at})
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
        # A legacy proof can hide earlier component failures even if this
        # declaration now allows a non-test gate. Keep its failure veto above.
        usable = [r for r in usable if r.get("gate_scope") == gate_scope
                  and r.get("proof") in (NONTEST_PROOF, BEHAVIORAL_PROOF)]
        if not usable:
            return "run", f"no matching pass for this plan, unit and increment ({tag})"
    if required_proof:
        usable = [r for r in usable if r.get("proof") == required_proof]
        if not usable:
            return "run", f"no eligible result demonstrates required test execution ({tag})"
    if complete:
        usable = [r for r in usable if r.get("complete") is True]
        if not usable:
            return "run", f"no pass establishes complete execution ({tag})"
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
                    gate_scope: list[str] | None = None, complete=False) -> None:
    import datetime
    rec = dict(id=ident, command=command, env=env, inputs=inputs, result=result, by=by,
               fresh_for=fresh_for, external=external,
               at=datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"))
    if proof:
        rec["proof"] = proof
    if gate_scope is not None:
        rec["gate_scope"] = gate_scope
        if complete:
            rec["complete"] = True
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
PARTIAL_SUITE = re.compile(
    r"\b(?:[1-9]\d*\s+(?:skipped|pending|todo|deselected|xfailed)|skipped[:=]\s*[1-9]\d*)\b", re.I)


# A Go package line needs both its package and the runner's timing/cache
# field. "ok done" and TAP's "ok 1 ... # SKIP" establish no Go execution.
GO_RE = re.compile(r"^ok\s+\S+\s+(?:\d+(?:\.\d+)?s|\(cached\))(?:\s+.*)?$")
RAN_RE = re.compile(r"^Ran (\d+) tests?(?: in [\d.]+s)?$")
OK_RE = re.compile(r"^OK(?: \(([^)]*)\))?$")
INTERRUPT_RE = re.compile(r"\b(?:KeyboardInterrupt|Interrupted)\b")
PY_COUNT = r"(\d+) (passed|failed|skipped|errors?|deselected|xfailed|xpassed|warnings?|reruns?|subtests? passed)"
# pytest -q omits the '=' border. Require a whole timed summary in that case.
PY_SUMMARY = re.compile(rf"(?:=+ )?{PY_COUNT}(?:, {PY_COUNT})*"
                        r"(?: in [\d.]+s(?: \([\d:]+\))?)?(?: =+)?$")
MVN_COUNTS = re.compile(r"Tests run: (\d+), Failures: (\d+), Errors: (\d+), Skipped: (\d+)")
GRADLE_COUNTS = re.compile(r"(\d+) tests? completed(?:, (\d+) failed)?(?:, (\d+) skipped)?$")
JS_COUNTS = re.compile(r"(?:Tests:\s+(.*?(\d+) total)|Tests\s+(\d+ (?:passed|failed|skipped|todo|expected fail)\b.*\((\d+)\)))$")
RUST_COUNTS = re.compile(
    r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; "
    r"\d+ measured; (\d+) filtered out; finished in [\d.]+s$")


# CI wrappers can prefix a component's own output while returning the last
# suite's exit status. Retain explicit negative evidence even without counts.
# Each alternative is the shape of a whole runner summary, never a failure word
# near a marker: ordinary log lines in a passing suite must not veto it.
_ITEM = r"\d+ [a-z]+(?: [a-z]+)?"           # "2 passed", "1 expected fail"
_TIMED = r" in [\d.]+s(?: \([\d:]+\))?"
_BAD = r"[1-9]\d* (?:failed|errors?)"
FAILED_SUITE = re.compile(
    rf"(?:^|\s)Test(?:s| Suites):\s+(?:{_ITEM}, )*[1-9]\d* failed(?:,|\s*$)"              # Jest
    rf"|(?:^|\s)Test(?:s| Files)\s+(?:{_ITEM} \| )*[1-9]\d* failed\s*(?:\||\(\d+\))"       # Vitest
    rf"|(?:^|\s)={{2,}} (?:{_ITEM}, )*{_BAD}(?:, {_ITEM})*(?:{_TIMED})? ={{2,}}"            # pytest
    rf"|(?:^|\s)(?:{_ITEM}, )*{_BAD}(?:, {_ITEM})*{_TIMED}\s*$"                             # pytest -q
    r"|(?:^|\s)FAILED \((?:failures|errors|unexpected successes)="                           # unittest
    r"|(?:^|\s)(?:FAILED|ERROR) [^\s:]+\.\w+::\S+")


class GateEvidence:
    """One bounded reader for the full log. Display truncation never decides a verdict."""
    def __init__(self):
        import collections
        self.found = collections.deque(maxlen=8)
        self.executed = self.bad = 0
        self.pending = None
        self.empty = None       # first line of a target that had nothing to run
        self.adverse = {}

    def add(self, line, number):
        line = line.strip()
        if not line:
            return
        if INTERRUPT_RE.search(line):
            self.adverse.setdefault("interrupted", number)
        if re.search(r"no tests ran|collected 0 items|no tests to run|No tests found", line):
            self.adverse.setdefault("no-tests", number)
        if PARTIAL_SUITE.search(line):
            self.adverse.setdefault("incomplete", number)
        if re.match(r"^\?\s+\S+\s+\[no test files\]", line):
            self.empty = self.empty or number
        if (re.match(r"^(?:FAILED \(|FAIL(?:\s|$))", line) or MVN_RE.match(line)
                or ("failed" in line or "error" in line or "FAILED" in line or "ERROR" in line)
                and FAILED_SUITE.search(line)):
            self.adverse.setdefault("fail", number)

        # unittest's count and final verdict are separate, adjacent nonblank
        # lines. Associate skips with that suite only, even inside a wrapper.
        if self.pending is not None:
            total, start = self.pending
            self.pending = None
            if ok := OK_RE.fullmatch(line):
                skipped = re.search(r"skipped=(\d+)", ok[1] or "")
                count = int(skipped[1]) if skipped else 0
                self.count(f"{total} ran" + (f", {count} skipped" if skipped else ""), total - count, 0, start)
                return
            if not line.startswith("FAILED ("):
                self.adverse.setdefault("unfinished", start)
        if match := RAN_RE.fullmatch(line):
            self.pending = (int(match[1]), number)
        elif GO_RE.fullmatch(line):
            self.count("go test: ok", int("no test" not in line), 0, number)
        elif match := MVN_COUNTS.search(line):
            total, failures, errors, skipped = map(int, match.groups())
            self.count(match[0], total - skipped, failures + errors, number)
        elif match := GRADLE_COUNTS.fullmatch(line):
            total, failures, skipped = map(int, match.groups("0"))
            self.count(line, total - skipped, failures, number)
        elif match := RUST_COUNTS.fullmatch(line):
            passed, failed, ignored, filtered = map(int, match.groups()[1:])
            if ignored or filtered:
                self.adverse.setdefault("incomplete", number)
            label = f"Rust: {passed} passed, {failed} failed"
            if match[1] == "ok" and not (passed or failed or ignored or filtered):
                self.found.append(label)        # an empty doc-test or bin target
                self.empty = self.empty or number
            else:
                self.count(label, passed + failed, failed or int(match[1] == "FAILED"), number)
        elif match := JS_COUNTS.fullmatch(line):
            pairs = re.findall(r"(\d+) (passed|failed|skipped|todo|pending|expected fail)\b", line)
            counts = {k: int(v) for v, k in pairs}
            if len(counts) != len(pairs) or sum(counts.values()) != int(match[2] or match[4]):
                self.adverse.setdefault("unfinished", number)
            failed = counts.get("failed", 0)
            ran = counts.get("passed", 0) + failed + counts.get("expected fail", 0)
            self.count(match[1] or match[3], ran, failed, number)
        elif ((" in " in line or (line.startswith("=") and line.endswith("=")))
              and PY_SUMMARY.fullmatch(line)):
            counts = {k.rstrip("s"): int(v) for v, k in re.findall(PY_COUNT, line)}
            executed = sum(counts.get(key, 0) for key in ("passed", "failed", "xfailed", "xpassed"))
            self.count(line.strip("= ").split(" in ", 1)[0], executed,
                       counts.get("failed", 0) + counts.get("error", 0), number)

    def count(self, label, ran, bad, number):
        self.found.append(label)
        self.executed += max(0, ran)
        self.bad += bad
        if bad:
            self.adverse.setdefault("fail", number)
        if ran <= 0:
            self.adverse.setdefault("incomplete", number)
        if ran < 0:
            self.adverse.setdefault("unfinished", number)

    def result(self):
        if self.pending is not None:
            self.adverse.setdefault("unfinished", self.pending[1])
        # Empty targets are harmless beside tests that ran, not on their own.
        if self.empty and not self.executed:
            self.adverse.setdefault("incomplete", self.empty)
        return dict(counts="; ".join(self.found) or "counts not read",
                    executed=self.executed if self.found else None, bad=self.bad or int("fail" in self.adverse),
                    recognized=bool(self.found), none="no-tests" in self.adverse, adverse=self.adverse)



def _gate_process(cmd, cwd, fh, timeout):
    """The driver owns its separate process group until it reaps the shell."""
    import signal
    import threading

    proc = None
    interrupted = None
    saved = {}

    def stop():
        if proc is not None and proc.returncode is None:
            try:
                if hasattr(os, "killpg"):
                    os.killpg(proc.pid, signal.SIGKILL)
                else:
                    proc.kill()
            except ProcessLookupError:
                pass  # the shell exited before cancellation

    def cancel(signum, _frame):
        nonlocal interrupted
        interrupted = signum
        stop()

    timed_out = False
    try:
        # Cover the window between spawning the child and receiving its PID.
        if threading.current_thread() is threading.main_thread():
            for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
                if signal.getsignal(sig) != signal.SIG_IGN:
                    saved[sig] = signal.signal(sig, cancel)
        proc = subprocess.Popen(cmd, shell=True, cwd=str(cwd), stdout=fh, stderr=subprocess.STDOUT,
                                start_new_session=hasattr(os, "killpg"))
        if interrupted:
            stop()
        try:
            rc = proc.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            timed_out = True
            stop()
            rc = proc.wait()
    finally:
        for sig, previous in saved.items():
            signal.signal(sig, previous)
    if interrupted:
        print("cycle: gate interrupted. No result recorded", file=sys.stderr)
        raise SystemExit(128 + interrupted)
    return rc, timed_out


def run_logged(cmd: str, cwd: Path, log_dir: Path, stem: str, timeout: int, cap: int = 20) -> dict:
    """Run `cmd` with its output streamed to a new log (exclusive create, so closely
    repeated or concurrent runs never overwrite one another) and read the log line by
    line: the summary lines and a tail for interpretation, the first `cap` failures and
    their total. Memory stays bounded however much the command prints. A timeout kills
    the whole process group."""
    import datetime as _dt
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
    with fh:
        rc, timed_out = _gate_process(cmd, cwd, fh, timeout)
    tail, failures, total = collections.deque(maxlen=8), [], 0
    evidence = GateEvidence()
    with open(log, encoding="utf-8", errors="replace") as fh:
        for number, line in enumerate(fh, 1):
            line = re.sub(r"\x1b\[[0-9;]*m", "", line.rstrip("\n"))
            if line.strip():
                tail.append(line)
            evidence.add(line, number)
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
    return dict(rc=rc, timed_out=timed_out, log=log, evidence=evidence.result(),
                failures=failures, failure_total=total or len(failures))


def gate_read(text: str) -> dict:
    """Read captured text with the same rules as a streamed gate log."""
    reader = GateEvidence()
    for number, line in enumerate(text.splitlines(), 1):
        reader.add(re.sub(r"\x1b\[[0-9;]*m", "", line), number)
    return reader.result()


def gate_status(res: dict, nontest: bool, *, integration=False) -> tuple[str, str]:
    """(status, summary): `pass` (a test run shown to execute, or a declared non-test
    gate that exited 0), `fail`, `interrupted`, `timeout`, `no-tests` (a runner collected nothing),
    `incomplete` (a skipped or empty component at integration) or `not-demonstrated`
    (exit 0 but no test execution shown). Only pass and fail can enter the ledger."""
    r = res.get("evidence") or gate_read(res["summary"])
    if res["timed_out"]:
        return "timeout", f"killed at the timeout; no result; {r['counts']}"
    adverse = r["adverse"]
    if "interrupted" in adverse or res["rc"] < 0 or res["rc"] in (130, 137, 143):
        return "interrupted", f"interrupted or incomplete; {r['counts']}"
    if res["rc"] != 0:
        return "fail", r["counts"]
    if "fail" in adverse:
        return "fail", f"exit 0 yet failures or errors were reported at log line {adverse['fail']}"
    if nontest:
        return "pass", r["counts"] if r["recognized"] else "non-test gate"
    if "unfinished" in adverse:
        return "incomplete", f"missing verdict or inconsistent counts at log line {adverse['unfinished']}"
    if "no-tests" in adverse:
        return "no-tests", r["counts"]
    if integration and "incomplete" in adverse:
        return "incomplete", f"skipped or empty component at log line {adverse['incomplete']}"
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


def test_size_main(argv: list[str]) -> int:
    """The size of the project's tests (`test-first.budget`): test and code lines, and the
    lines one test takes, over the plant and each repository directly under it. The graph,
    tool folders, vendored and generated code do not count. A report: it blocks nothing."""
    ap = argparse.ArgumentParser(prog="cycle.py test-size", description=test_size_main.__doc__)
    ap.add_argument("--largest", type=int, default=0, metavar="N", help="also name the N largest test files")
    a = ap.parse_args(argv)
    top, files, code, cases = HERE.parent.parent, {}, 0, 0
    for repo in [top] + sorted(d for d in top.iterdir() if d.is_dir()):
        if not (repo / ".git").exists():
            continue
        for pattern in ("", TEST_CASE_RE):
            r = git(repo, "grep", "--untracked", "-I", "-c", "-z", "-E", pattern, "--",
                    *(f"*.{e}" for e in sorted(CODE_EXT)))
            if r.returncode > 1:
                print(f"cycle: git cannot count {repo.name}: {(r.stderr.strip().splitlines() or ['?'])[-1]}", file=sys.stderr)
                return 2
            for path, n in (line.split("\0") for line in r.stdout.splitlines() if line.count("\0") == 1):
                if NOT_OURS_RE.search(path):
                    continue
                if not TEST_PATH_RE.search(path):
                    code += 0 if pattern else int(n)
                elif pattern:
                    cases += int(n)
                else:
                    files[(repo / path).relative_to(top).as_posix()] = int(n)
    test = sum(files.values())
    print(f"test size: {test} test lines, {code} code lines ({test / max(1, code):.2f} to 1)"
          + (f"; {cases} tests, {test / cases:.0f} lines each" if cases else ""))
    for path, n in sorted(files.items(), key=lambda x: -x[1])[:a.largest]:
        print(f"  {n:6} {path}")
    return 0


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
        if not a.command.strip():
            raise Refusal("--command cannot be blank")
        if a.action == "record" and not a.env.strip():
            raise Refusal("record needs --env: what the result depends on outside its inputs")
        if a.env and not a.env.strip():
            raise Refusal("--env cannot be blank")
        top = HERE.parent.parent.resolve()
        for name in a.input:
            if not name or Path(name).is_absolute() or ".." in Path(name).parts:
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
                                          "sheet", "gate", "precheck", "lanes", "close-lane",
                                          "start-spec", "complete-spec") else None
    ap = argparse.ArgumentParser(prog=f"cycle.py{' ' + cmd if cmd else ''}", description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    if cmd in ("start-spec", "complete-spec"):
        ap.add_argument("spec", help="one whole SPEC-NNNN, including its original obligations")
        ap.add_argument("--gate", required=True, help="authorized integration test command, explicit on both calls")
        if cmd == "start-spec":
            ap.add_argument("--approval", required=True, help="reference to approval of the scope and gate")
            ap.add_argument("--exclude", action="append", default=[], metavar="N=REASON",
                            help="superseded historical row only, never a current dependency or contract")
        else:
            ap.add_argument("--timeout", type=int, default=1800)
            ap.add_argument("--row-gate", action="append", default=[], metavar="COMMAND",
                            help="explicitly run this distinct declared GREEN gate once before integration. Repeatable")
    elif cmd == "close-lane":
        ap.add_argument("increment")
        ap.add_argument("--assignment", required=True, help="exact reservation key printed by lanes")
        ap.add_argument("--outcome", required=True, choices=["returned", "cancelled", "superseded"])
        ap.add_argument("--evidence", required=True, help="reference proving that this writer stopped")
    elif cmd == "record-red":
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
        if hasattr(args, "increment"):
            args.increment = ",".join(cyc.gl.canonical_inc(i) for i in args.increment.split(","))
        if cmd == "lanes":
            print("\n".join(cyc.lanes()) or "no outstanding assignments")
            return 0
        if cmd == "close-lane":
            print(cyc.close_lane(args.increment, args.assignment, args.outcome, args.evidence))
            return 0
        if cmd == "start-spec":
            print(cyc.start_spec(args.spec, args.approval, args.gate, args.exclude))
            return 0
        if cmd == "complete-spec":
            return cyc.complete_spec(args.spec, args.gate, args.timeout, args.row_gate)
        if cmd == "record-red":
            print(cyc.record_red(args.increment, args.file, args.test, args.wrong, args.ruling))
            return 0
        if cmd == "record-tip":
            print(cyc.record_tip(args.not_run, args.fail))
            return 0
        if cmd == "record-design":
            print(cyc.record_design([cyc.gl.canonical_inc(i) for i in args.increments], args.evidence, args.challenge, args.resolution))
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
    except (Refusal, OSError, UnicodeError) as e:
        print(f"cycle: {e}", file=sys.stderr)
        return 2
    print("\n".join(lines))
    return rc


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
