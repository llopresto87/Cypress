#!/usr/bin/env python3
"""brief.py — compose a delegation brief from the plant's canonical templates.

The caller supplies only what is task-specific: the role, the spawn id, the
exact task line, the routing evidence, the effort and the task part. The two
canonical blocks of templates/prompts/graph-session-bootstrap.md and the
HANDBACK block of templates/prompts/handback-payload.md are copied byte for
byte, with their slots filled, so a brief carries them verbatim by
construction and neither the caller nor the worker reads the templates.
`--charter` prepends the role's effective prompt (the charter body, frontmatter dropped, then
each always_loads node and the plant's role adaptation, as agent_compose.py composes them)
for a host whose spawn has no agent type to carry it (Prime Agent); Claude Code, Codex and
opencode agent types carry it, and the flag is refused there. Step 1 routes with
`--role`, so the worker's route leaves out what its system prompt carries, and
a task line whose route loads no expertise.* or subsystem.* node is named on
stderr. A `security` brief, and
any brief composed with `--security-path` (a RED for a security contract), also
carries the SECURITY PATH block of method/security-controls.md byte for byte
(`test-first.security-path`). A `reviewer` brief checks the files changed
(uncommitted, in the plant and in each repository directly under it) and the
files its task part names with `graph-lint.py --trust-claims`; a claimed file
prints `SECURITY PASS REQUIRED after this review: <files>` to the caller and is
logged with the spawn. `--kind KIND[,KIND] [--label LABEL]` derives the spawn's effort
from the role and task kind table of `method/delegation-model-classes.md`
(`delegation.effort`) and prints `effort: <value> (<reason>)` for the caller to
pass as the spawn's effort; of several kinds, `fix`, `mechanical` or `amend`
wins; `--effort` given verbatim is logged as it is. The class table beside it
gives the kind's model class: `model: <class> (<reason>)` and a `Model:` brief
line appear only where it differs from the role's `model:`.

  python3 docs/graph/brief.py --role tester --spawn-id orchestrator.3.tester.1 \
      --task "<exact task line>" --route "<agent-lint line or rationale>" \
      [--kind KIND [--label LABEL] | --effort "<value (reason)>"] [--charter] --part FILE|- [--out PATH] [--retry]
      [--emulated "<reason>"] [--plan PATH] [--increments N[,N] --unit U [--alone "<reason>"]]
  python3 docs/graph/brief.py --log

Exit 0 and the brief on stdout; exit 2 with one stderr line on an unknown role,
a missing template, or a slot left unfilled. With `--out PATH` the brief is
written to PATH and stdout carries only a three-line spawn prompt that points
at it: where the spawn prompt stays in the caller's context, the brief then
never enters it, and the file is the brief's record beside the handbacks.

Each new spawn appends one JSON line to `spawns.jsonl` beside the plan. The
brief and direct writers reserve each ID once, including across roles.
`direct.N` belongs to the session. Use a fresh path for `--out`. To recover
identical output, repeat the original composition with `--retry`. This adds
no dispatch. Continue an existing worker on its host with the same ID
(`delegation.continuation`). A new worker needs a new ID.
`--log` prints the log as the delivery's attribution lines, then the Session
metrics lines the log and the token ledger decide, in the form
session-metrics.py reads: `- Spawns:` (role×count class/effort), `- Serial
waits:` (issue groups: compositions more than ISSUE_GAP seconds apart are two
issues) and `- Tokens:` (the ledger's sums, a count any record lacks `not
recorded`, or `not recorded: <reason>`). It exits 1 with no spawn logged, and
1 with a BLOCK line for each trust review missing a later `security` request
for the same unit, increments and revision. Cycle checks the verdict. The
A later review of the same unit and increment replaces the earlier request,
so only the latest review of each increment owes one. Rows an older brief.py
repeated for one dispatch (same ID, role and assignment) count once. The log
shows other historical collisions separately, excludes those IDs from the
metrics and blocks until `--reconcile ID --evidence REF` records the check in
`reconciled.jsonl`, leaving both ledgers as they are. A reconciled ID still
supplies no security request or review. For planned direct
edits the reviewer supplies `--reviews-direct direct.1,direct.2`. A missing
review blocks delivery even when `--owner-order` assigned the edit.

`--increments N[,N] --unit U` names the §9 increments the brief batches; when
they are fewer than the batch table gives their phase and hardest label and
`cycle.py`'s ready increments of that phase would join the batch `pack` makes,
stderr carries one `brief: batch notice — ...` line naming the table's number
and the spawn record gains a `notice` field. It never refuses: a security
brief, `--security-path`, `--alone REASON` (a concurrency GREEN batched alone)
prints no notice; an unknown increment or unreadable plan prints one
`brief: batch notice skipped — <reason>` line and logs nothing. A briefed
increment whose §9 row carries `Run:` or `Review:` adds an `Evidence this
hand-back owes` section after the handback block: the run command with its
result, or the review confirmation (`grill.increment-shape`). Without the
flags nothing changes.

`--first-case ITEM` points the first `--role implementer --kind increment`
dispatch for one ready GREEN to a settled check in its required build sheet.
ITEM counts Acceptance bullets from one. The caller chooses the case.

`--role implementer --kind merged --increments RED,GREEN --unit U` is the
mechanical exception to independent test authorship. The RED must explicitly
say `Test authorship: mechanical`; both rows must cite the same single contract,
be in the low-risk band, and clear the trust, risk and §10 checks. Uncertainty
keeps the tester. A merged handback records the failing and passing runs.

`--tokens SPAWN_ID --usage FILE|-` appends the spawn's host-reported token
counts to `tokens.jsonl` beside the spawn log, one record per logged spawn_id
(keys: spawn_id, model, input, cache_write, cache_write_5m, cache_write_1h,
cache_read, output, source). A count the usage object does not give is the
literal `not recorded`; nothing is estimated and no price is stored.
`--tokens SPAWN_ID --transcript PATH` reads a Claude Code subagent transcript
instead: each message counts once, from the last record carrying its id.
Only a complete set of reported models identifies the work. Known 5m and
1h cache writes together cannot exceed a reported total.
Exit 0 with one `tokens:` line. Exit 2 names an unlogged, direct, ambiguous
or already recorded spawn_id, a key outside the schema, or invalid usage.
"""

import argparse
import datetime
import fcntl
import hashlib
import importlib.util
import json
import re
import shlex
import stat
import subprocess
import sys
from contextlib import contextmanager, nullcontext
from copy import copy
from pathlib import Path

GRAPH = Path(__file__).resolve().parent
BOOTSTRAP = GRAPH / "templates" / "prompts" / "graph-session-bootstrap.md"
HANDBACK = GRAPH / "templates" / "prompts" / "handback-payload.md"
CONTROLS = GRAPH / "method" / "security-controls.md"
AGENTS = GRAPH / "agents"
MODEL_CLASSES = GRAPH / "method" / "delegation-model-classes.md"
LABELS = {"low": "low", "medium-low": "low", "medium": "medium", "medium-hard": "high", "hard": "high"}
EFFORTS = ["low", "medium", "high"]
PICKED = [""]  # the one kind derive_effort read, for derive_class
LIGHT = ("fix", "mechanical", "amend")  # win over trust and red-trust when several kinds fit


def fenced(path: Path, head: str, text: str | None = None) -> str:
    if text is None:
        text = path.read_text(encoding="utf-8")
    m = re.search(r"```\n(" + re.escape(head) + r".*?)```", text, re.S)
    if not m:
        raise SystemExit(f"brief: no fenced {head} block in {path}")
    return m.group(1)


def composer():
    """agent_compose.py beside this file, loaded by path: the one reader of a
    charter's frontmatter and the one composer of its prompt."""
    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location("cypress_agent_compose", GRAPH / "agent_compose.py")
    try:
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
    except (OSError, ImportError, AttributeError) as e:
        raise SystemExit(f"brief: this needs docs/graph/agent_compose.py beside this file ({e}); re-run install.sh")
    return mod


def charter_parts(role: str) -> tuple[dict, str]:
    """(meta, body) of the one charter whose `name` is `role`, read through the
    composer's parser, so a quoted or otherwise valid spelling reads the same
    here as in the composition. Only `name` selects: the brief's permission,
    class and effort rules are keyed by the name, so an id or alias that would
    bypass them is not accepted, and two charters of one name stop the brief."""
    mod = composer()
    hits = [c for c in mod._charters(str(GRAPH)) if c[2].get("name") == role]
    if not hits:
        raise SystemExit(f"brief: no agent charter named {role!r} in {AGENTS}")
    if len(hits) > 1:
        raise SystemExit(f"brief: {len(hits)} agent charters are named {role!r} "
                         f"({', '.join(c[0] for c in hits)}) in {AGENTS}; the name must be unique")
    return hits[0][2], hits[0][3].strip()


def charter(role: str) -> str:
    return charter_parts(role)[1]


def effective_charter(role: str) -> str:
    """The role's whole system prompt for a host whose spawn has no agent type
    (Prime Agent): its charter body, each node its `always_loads:` names, and its
    plant adaptation, from agent_compose.py beside this file, the one composer
    the Claude Code, Codex and opencode projections call. A composition that cannot be
    made (an id no node carries, an invalid adaptation) stops the brief, because a
    base-only prompt would not carry what the plant bound to this role."""
    mod = composer()
    try:
        return mod.effective_text(str(GRAPH), role)
    except mod.ComposeError as e:
        raise SystemExit(f"brief: the {role} prompt cannot be composed: {e}")


def charter_head(role: str) -> dict:
    return charter_parts(role)[0]


def table_rows(cell: str) -> dict:
    """{(role, kind): value} from a role and task kind table of `delegation.effort`;
    the effort table's kind cell carries `: description`, the class table's does not."""
    text = MODEL_CLASSES.read_text(encoding="utf-8") if MODEL_CLASSES.is_file() else ""
    return {(r, k): e.strip() for r, k, e in
            re.findall(r"^\| ([\w-]+) \| `([\w-]+)`" + cell + r"\| ([^|]+)\|$", text, re.M)}


def effort_rows() -> dict:
    """{(role, kind): effort} from the role and task kind table."""
    return table_rows(":[^|]*")


def class_rows() -> dict:
    """{(role, kind): model class} from the class table beside it."""
    return table_rows(" ")


def derive_class(role: str, kind: str, header: dict | None = None) -> str:
    """`<class> (<role> <kind>, definition default <model>)` for the one kind the
    effort derivation picked, when its class row differs from the role's `model:`; else ""."""
    want = class_rows().get((role, kind))
    meta = header if header is not None else charter_head(role)
    default = str(meta.get("model") or "")
    if not want or want == default:
        return ""
    return f"{want} ({role} {kind}, definition default {default or 'none'})"


def derive_effort(role: str, kind: str, label: str, security_path: bool, trust: list,
                  header: dict | None = None) -> str:
    """`<value> (<reason>)` by `delegation.effort`'s three rules; exit 2 on an unknown kind or label.
    """
    if role == "implementer" and security_path:
        return "medium (implementer security path; capped at medium)"
    if role == "security" or security_path:
        return "high (security path)"
    if role == "reviewer" and kind == "recheck-wide" and trust:
        return "high (reviewer recheck-wide, trust path)"
    rows = effort_rows()
    if kind == "first" and trust and (role, "first-trust") in rows:
        kind = "first-trust"
    kinds = [k for k in kind.split(",") if k]
    for k in kinds:
        if (role, k) not in rows:
            known = ", ".join(x for r, x in rows if r == role) or "none"
            raise SystemExit(f"brief: no effort row for {role} --kind {k}; its kinds: {known} "
                             f"(delegation.effort)")
    over = ""
    if role == "implementer" and "trust" in kinds and len(kinds) > 1:
        over = ", over " + ", ".join(k for k in kinds if k != "trust")
        kinds = ["trust"]
    if len(kinds) > 1:
        light = [k for k in kinds if k in LIGHT]
        if not light:
            raise SystemExit(f"brief: --kind {kind} names several kinds and none of {', '.join(LIGHT)}, "
                             f"which win over the rest; name one (delegation.effort)")
        over = ", over " + ", ".join(k for k in kinds if k != light[0])
        kinds = light[:1]
    kind = kinds[0] if kinds else ""
    PICKED[0] = kind
    if kind:
        value = rows[(role, kind)]
        when = re.fullmatch(r"(\w+); (\w+) when labelled ([\w-]+(?: or [\w-]+)*)", value)
        if when:
            if label and label not in LABELS:
                raise SystemExit(f"brief: {role} --kind {kind} reads --label, one of {', '.join(LABELS)}")
            base, up, hard = when.group(1), when.group(2), when.group(3).split(" or ")
            got = up if label in hard else base
            return f"{got} ({role} {kind}, label {label})" if label else f"{got} ({role} {kind})"
        by_label = re.fullmatch(r"by label(?:, at most (\w+))?", value)
        if by_label:
            if label not in LABELS:
                raise SystemExit(f"brief: {role} --kind {kind} reads --label, one of {', '.join(LABELS)}")
            cap, got = by_label.group(1), LABELS[label]
            if cap and EFFORTS.index(got) > EFFORTS.index(cap):
                return f"{cap} ({role} {kind}, label {label}, capped at {cap})"
            return f"{got} ({role} {kind}, label {label})"
        return f"{value} ({role} {kind}{over})"
    meta = header if header is not None else charter_head(role)
    head = re.search(r"^(\w+)$", str(meta.get("effort") or ""))
    return f"{head.group(1)} ({role} definition default)" if head else ""


def changed_paths(plant: Path, part: str) -> list[str]:
    """Plant-relative paths a review covers: the uncommitted changes in the
    plant and in each repository directly under it, and the existing files
    the task and part name."""
    paths = set()
    repos = [plant] + sorted(d for d in plant.iterdir() if (d / ".git").exists())
    for repo in repos:
        try:
            r = subprocess.run(["git", "-C", str(repo), "status", "--porcelain=v1", "-z", "--untracked-files=all"],
                               capture_output=True, timeout=60)
        except (OSError, subprocess.SubprocessError):
            continue
        prefix = "" if repo == plant else repo.name + "/"
        # Porcelain -z puts the original name in a separate, unprefixed
        # field after a rename or copy. Either endpoint can carry trust.
        if r.returncode:
            continue
        records = iter(r.stdout.decode("utf-8", errors="replace").split("\0"))
        for entry in records:
            if entry:
                paths.add(prefix + entry[3:])
                if "R" in entry[:2] or "C" in entry[:2]:
                    paths.add(prefix + next(records))
    if any(q in part for q in "`'\""):
        try:
            gl = _load("cypress_grill_lint", "grill-lint.py")
            names = gl.file_tokens([("review", part)])["review"]
        except (OSError, ImportError, AttributeError):
            names = []  # Older installs still use the slashed-path reader below.
        paths.update(name for name in names if "/" not in name and (plant / name).is_file())
    for tok in re.findall(r"[\w.-]+(?:/[\w.-]+)+", part):
        tok = tok.rstrip(".")
        if (plant / tok).is_file():
            paths.add(tok)
    return sorted(paths)


def trust_claims(paths: list[str]) -> list[str]:
    """The paths a `trust: true` crosscut claims (`graph-lint.py --trust-claims`)."""
    if not paths:
        return []
    try:
        r = subprocess.run([sys.executable, str(GRAPH / "graph-lint.py"), "--trust-claims", *paths],
                           capture_output=True, text=True, timeout=60)
        return sorted(json.loads(r.stdout)["claims"])
    except (OSError, ValueError, KeyError, subprocess.SubprocessError):
        return []


def spawn_log(plan: Path) -> Path:
    return plan.parent / "spawns.jsonl"


class LogError(Exception):
    """Refuse an attribution that cannot be established from the records."""


# What an older brief.py could change when it logged one dispatch again.
RECOMPOSED = ("at", "base_dirty", "notice")


def same_dispatch(first: dict, again: dict) -> bool:
    """A repeat from before IDs were reserved. A row carrying a composition
    digest was reserved once, so its repeat is a collision."""
    if "composition_sha256" in first or "composition_sha256" in again:
        return False
    return ({k: v for k, v in first.items() if k not in RECOMPOSED}
            == {k: v for k, v in again.items() if k not in RECOMPOSED})


class Ledger:
    """Physical rows in issue order, plus an index only for unique identities."""

    def __init__(self, path: Path, *, missing=False):
        self.path = path
        self.rows = {}
        self.unique = {}
        self.ambiguous = set()
        self.errors = []
        self.separator = b""
        if missing:
            return
        try:
            f = path.open("rb")
        except FileNotFoundError:
            return
        with f:
            for i, line in enumerate(f, 1):
                self.separator = b"" if line.endswith(b"\n") else b"\n"
                if not line.strip():
                    continue
                try:
                    row = json.loads(line.decode("utf-8"))
                except ValueError:
                    row = None
                if not isinstance(row, dict):
                    self.errors.append(f"line {i} is not a JSON record")
                    continue
                sid = row.get("spawn_id")
                if not isinstance(sid, str) or not sid.strip():
                    self.errors.append(f"line {i} has no spawn_id")
                    continue
                self.rows[i] = row
                if sid in self.unique:
                    if same_dispatch(self.unique[sid], row):
                        continue
                    self.ambiguous.add(sid)
                    del self.unique[sid]
                elif sid not in self.ambiguous:
                    self.unique[sid] = row

    def append(self, rows: list[dict]):
        # A complete last record can lack its newline. Never append through a torn one.
        if rows:
            data = "".join(json.dumps(r, ensure_ascii=False) + "\n" for r in rows)
            with self.path.open("ab") as f:
                f.write(self.separator + data.encode("utf-8"))


@contextmanager
def locked_logs(plan: Path, *, write=False, mint=False):
    """One lock for both append-only files. No lockfile to strand on interruption."""
    path = spawn_log(plan)
    if mint:
        path.parent.mkdir(parents=True, exist_ok=True)
    try:
        lock = path.open("ab" if mint else "rb")
    except FileNotFoundError:
        if mint:
            raise
        # No spawn to attribute. A reader must not create either file.
        yield Ledger(path, missing=True), Ledger(token_ledger(plan))
        return
    with lock:
        fcntl.flock(lock, fcntl.LOCK_EX if write or mint else fcntl.LOCK_SH)
        spawns, tokens = Ledger(path), Ledger(token_ledger(plan))
        if write or mint:
            for log in (spawns, tokens):
                if log.errors:
                    raise LogError(f"{log.path} {log.errors[0]}; reconcile it before appending")
        yield spawns, tokens


def read_logs(plan: Path) -> tuple[Ledger, Ledger]:
    with locked_logs(plan) as snapshots:
        return snapshots


def read_log(plan: Path) -> list[dict]:
    return list(read_logs(plan)[0].rows.values())


def reconciliations(plan: Path) -> Path:
    return plan.parent / "reconciled.jsonl"


def occurrences(sid: str, *ledgers: Ledger) -> str:
    """Bind a reconciliation to the rows it looked at. Another one reopens it."""
    rows = [[r for r in ledger.rows.values() if r["spawn_id"] == sid] for ledger in ledgers]
    return hashlib.sha256(json.dumps(rows, sort_keys=True).encode()).hexdigest()


def reconciled(plan: Path, *ledgers: Ledger) -> dict:
    """spawn_id -> evidence, for collisions checked as they stand now. An
    unreadable line settles nothing."""
    try:
        lines = reconciliations(plan).read_bytes().split(b"\n")
    except FileNotFoundError:
        return {}
    out = {}
    for line in lines:
        try:
            row = json.loads(line.decode("utf-8"))
            sid, evidence = row["spawn_id"], row["evidence"]
            if row["rows"] == occurrences(sid, *ledgers):
                out[sid] = evidence
        except (ValueError, KeyError, TypeError):
            continue
    return out


def reconcile(argv: list) -> int:
    """`--reconcile ID --evidence REF`: record that a collision was checked
    against its handbacks. Neither ledger changes."""
    rp = argparse.ArgumentParser(prog="brief.py --reconcile")
    rp.add_argument("--reconcile", required=True, metavar="SPAWN_ID")
    rp.add_argument("--evidence", required=True, help="where the handbacks for each occurrence were checked")
    rp.add_argument("--plan", default=str(GRAPH / "plans" / "grill.md"))
    a = rp.parse_args(argv)
    sid, plan, evidence = a.reconcile, Path(a.plan), a.evidence.strip()
    if not evidence or not single_line(evidence):
        raise LogError("--evidence needs one line naming what was checked")
    with locked_logs(plan, write=True) as (log, tokens):
        if sid not in log.ambiguous | tokens.ambiguous:
            raise LogError(f"{sid} is not an ambiguous spawn_id in {log.path} or its token ledger")
        if sid in reconciled(plan, log, tokens):
            raise LogError(f"{sid} is already reconciled as it stands")
        row = {"spawn_id": sid, "rows": occurrences(sid, log, tokens), "evidence": evidence,
               "at": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")}
        with reconciliations(plan).open("a+b") as f:
            # A torn last line stays unreadable. Start this record on its own line.
            if f.tell():
                f.seek(-1, 2)
                if f.read(1) != b"\n":
                    f.write(b"\n")
            f.write((json.dumps(row, ensure_ascii=False) + "\n").encode("utf-8"))
    print(f"reconciled: {sid}. It stays out of the metrics and supplies no request or review")
    return 0


def record_spawn(plan: Path, rec: dict, body="", retry=False, *, expected_rows=None, decision=None):
    """Reserve and publish once, after composition and before returning a prompt."""
    with (locked_logs(plan, write=True, mint=not retry) as (log, tokens),
          decision.issuing(LogError) if decision else nullcontext()):
        if expected_rows is not None and expected_rows != len(log.rows):
            raise LogError("the assignment log changed during composition. Recheck cycle.py --next")
        if rec.get("direct"):
            # Count neither lines nor direct rows: old logs can have gaps or
            # a specialist already occupying a direct ordinal.
            highest = max((int(m[1]) for ledger in (log, tokens) for r in ledger.rows.values()
                           if (m := re.fullmatch(r"direct\.([0-9]+)", r["spawn_id"]))), default=0)
            rec["spawn_id"] = f"direct.{highest + 1}"
        sid = rec["spawn_id"]
        if sid in log.ambiguous or sid in tokens.ambiguous:
            raise LogError(f"ambiguous spawn_id {sid}; reconcile the records first")
        prior = log.unique.get(sid)
        if retry:
            # Older unscoped rows bind kind only in the composition digest.
            if prior and "kind" not in prior and not rec.get("increments"):
                rec.pop("kind", None)

            def assignment(row):
                return {k: v for k, v in row.items() if k not in RECOMPOSED}
            if not prior or assignment(prior) != assignment(rec):
                raise LogError(f"--retry needs the exact original composition of {sid}")
        elif prior:
            raise LogError(f"spawn_id {sid} is already logged for role {prior.get('role')!r}; "
                           "mint a new ID, use --retry for identical output, or continue the worker on its host")
        elif sid in tokens.unique:
            raise LogError(f"spawn_id {sid} already has a token record; reconcile it before attribution")
        if rec.get("brief"):
            dest = Path(rec["brief"])
            if dest.name in (log.path.name, tokens.path.name, reconciliations(plan).name):
                raise LogError("--out cannot name a ledger")
            if retry and dest.exists():
                if dest.read_bytes() != body.encode("utf-8"):
                    raise LogError(f"--retry would overwrite a changed brief at {dest}")
            else:
                dest.parent.mkdir(parents=True, exist_ok=True)
                with dest.open("x", encoding="utf-8") as f:
                    f.write(body)
        if retry:
            print(f"brief: recovered {sid}; no new spawn or request logged", file=sys.stderr)
        else:
            rec["at"] = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
            log.append([rec])


NR = "not recorded"
COUNTS = ("input", "cache_write", "cache_write_5m", "cache_write_1h", "cache_read", "output")
TOKEN_KEYS = ("spawn_id", "model") + COUNTS + ("source",)


def token_ledger(plan: Path) -> Path:
    return plan.parent / "tokens.jsonl"


def transcript_header(path: Path) -> tuple[str, str] | None:
    """Only the opening line of the first user prompt identifies the worker."""
    with path.open(encoding="utf-8") as f:
        for line in f:
            if not line.strip():
                continue
            row = json.loads(line)
            if not isinstance(row, dict) or row.get("type") != "user":
                continue
            message = row.get("message")
            text = message.get("content") if isinstance(message, dict) else message
            if isinstance(text, list):
                text = next((b.get("text") for b in text if isinstance(b, dict) and b.get("type") == "text"), "")
            if isinstance(text, str):
                opening = text.partition("\n")[0].removesuffix("\r")
                m = re.fullmatch(r"You are `([^`]+)`, a CYPRESS specialist\. spawn_id: (\S+)", opening)
                if m:
                    return m[1], m[2]
            break
    return None


def whole_count(value) -> bool:
    return type(value) is int and value >= 0


def cache_overflow(row: dict) -> bool:
    """Known cache-write buckets are a lower bound, even with one missing."""
    total = row.get("cache_write")
    parts = (row.get("cache_write_5m"), row.get("cache_write_1h"))
    return whole_count(total) and sum(v for v in parts if whole_count(v)) > total


def usage_rows(ledger: Ledger) -> dict:
    """Keep independent fields usable without trusting a contradictory split."""
    if ledger.errors:
        return {}
    return {sid: (dict(row, cache_write=NR, cache_write_5m=NR, cache_write_1h=NR)
                  if cache_overflow(row) else row)
            for sid, row in ledger.unique.items()}


def log_time(value) -> datetime.datetime:
    # fromisoformat also accepts a bare date and supplies midnight.
    if not isinstance(value, str) or not re.search(r"[Tt ]\d{2}", value):
        raise ValueError("missing time of day")
    return datetime.datetime.fromisoformat(value.replace("Z", "+00:00"))


def single_line(value) -> bool:
    return isinstance(value, str) and (not value or value.splitlines() == [value])


def transcript_records(path: Path):
    """Yield the host row, its assistant message (if any) and replay keys."""
    # Only physical newlines delimit JSONL. A message may contain U+2028.
    with path.open(encoding="utf-8") as f:
        for line in f:
            try:
                r = json.loads(line)
            except ValueError:
                continue
            if not isinstance(r, dict):
                continue
            m = r.get("message")
            if r.get("type") != "assistant" or not isinstance(m, dict):
                yield r, None, ()
                continue
            if m.get("model") == "<synthetic>":
                continue
            mid = m.get("id")
            if mid is not None and type(mid) not in (str, int):
                raise ValueError("invalid assistant message id")
            # A local message ID alone is insufficient across files.
            keys = []
            uid, request = r.get("uuid"), r.get("requestId")
            if isinstance(uid, str) and uid.strip():
                keys.append(("uuid", uid))
            if isinstance(request, str) and request.strip() and mid not in (None, ""):
                keys.append(("request", request, mid))
            yield r, m, keys


def transcript_usage(path: Path, *, events: set | None = None) -> dict:
    """Sum a field only if every final assistant message reports it. Earlier
    stream records can identify a replay but their counts are provisional."""
    last = {}
    stamps = []
    for r, m, keys in transcript_records(path):
        if m is not None:
            if events is not None:
                events.update(keys)
            mid = m.get("id")
            # A missing ID cannot alias any host ID or another anonymous row.
            last[object() if mid in (None, "") else mid] = m
        try:
            stamps.append(log_time(r["timestamp"]))
        except (KeyError, ValueError):
            pass
    out = {"source": "claude-code transcript"}
    if len(stamps) >= 2 and len({s.tzinfo is None for s in stamps}) == 1:
        out["seconds"] = int((max(stamps) - min(stamps)).total_seconds())
    host = {"input": ("input_tokens",), "cache_write": ("cache_creation_input_tokens",),
            "cache_write_5m": ("cache_creation", "ephemeral_5m_input_tokens"),
            "cache_write_1h": ("cache_creation", "ephemeral_1h_input_tokens"),
            "cache_read": ("cache_read_input_tokens",), "output": ("output_tokens",)}
    models = []
    reported = {key: [] for key in host}
    for m in last.values():
        usage = m.get("usage")
        if usage is None:
            continue
        if not isinstance(usage, dict):
            raise ValueError("invalid assistant usage")
        model = m.get("model")
        if model not in (None, ""):
            if not single_line(model):
                raise ValueError("invalid assistant model")
            if model.strip() and model.strip() != NR:
                models.append(model)
        counts = {}
        for key, where in host.items():
            v = usage
            for w in where:
                if not isinstance(v, dict):
                    raise ValueError(f"invalid {where[0]} in assistant usage")
                if w not in v:
                    v = NR
                    break
                v = v[w]
            if v == NR:
                continue
            if not whole_count(v):
                raise ValueError(f"{where[-1]} is not a whole number")
            counts[key] = v
        if cache_overflow(counts):
            raise ValueError("assistant cache write buckets exceed cache_creation_input_tokens")
        for key, value in counts.items():
            reported[key].append(value)
    for key, values in reported.items():
        if values:  # Keep partial usage distinct from a transcript with none.
            out[key] = sum(values) if len(values) == len(last) else NR
    # A partial model list would attribute every count to the known subset.
    if models and len(models) == len(last):
        out["model"] = ", ".join(sorted(set(models)))
    return out


def record_tokens(argv: list) -> int:
    tp = argparse.ArgumentParser(prog="brief.py --tokens")
    tp.add_argument("--tokens", required=True, metavar="SPAWN_ID")
    src = tp.add_mutually_exclusive_group(required=True)
    src.add_argument("--usage", help="a JSON usage object, or - for stdin")
    src.add_argument("--transcript", help="a Claude Code subagent transcript")
    tp.add_argument("--plan", default=str(GRAPH / "plans" / "grill.md"))
    a = tp.parse_args(argv)
    sid, plan = a.tokens, Path(a.plan)
    try:
        if a.transcript:
            header = transcript_header(Path(a.transcript))
            usage = transcript_usage(Path(a.transcript))
        else:
            usage = json.loads(sys.stdin.read() if a.usage == "-" else Path(a.usage).read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        print(f"brief: --tokens could not read the usage: {e}", file=sys.stderr)
        return 2
    if not isinstance(usage, dict):
        print("brief: --tokens takes a JSON object", file=sys.stderr)
        return 2
    extra = sorted(set(usage) - set(TOKEN_KEYS[1:]) - {"seconds"})
    if extra:
        print(f"brief: --tokens: {', '.join(extra)} is outside the ledger's keys "
              f"({', '.join(TOKEN_KEYS[1:])}); no price is stored", file=sys.stderr)
        return 2
    for k in ("model", "source"):
        if not single_line(usage.get(k, NR)):
            print(f"brief: --tokens: {k} must be single-line text", file=sys.stderr)
            return 2
    for k in (*COUNTS, "seconds"):
        v = usage.get(k, NR)
        if v != NR and not whole_count(v):
            print(f"brief: --tokens: {k} is {v!r}, not a whole number or {NR!r}", file=sys.stderr)
            return 2
    if cache_overflow(usage):
        print("brief: --tokens: cache write buckets exceed cache_write", file=sys.stderr)
        return 2
    rec = {k: usage.get(k, NR) for k in TOKEN_KEYS}
    rec["spawn_id"] = sid
    if whole_count(usage.get("seconds")):
        rec["seconds"] = usage["seconds"]
    with locked_logs(plan, write=True) as (log, ledger):
        if sid in log.ambiguous:
            raise LogError(f"ambiguous spawn_id {sid}; reconcile the spawn log before recording usage")
        if sid not in log.unique:
            raise LogError(f"spawn_id {sid} is not in the spawn log {log.path}")
        if log.unique[sid].get("direct"):
            raise LogError(f"{sid} is a direct edit, not a worker spawn")
        if a.transcript and header and header != (log.unique[sid].get("role"), sid):
            raise LogError(f"the transcript header does not match the logged role and spawn_id {sid}")
        if sid in ledger.unique or sid in ledger.ambiguous:
            raise LogError(f"spawn_id {sid} is already recorded in {ledger.path}; the ledger is append-only")
        ledger.append([rec])
    print(f"tokens: {sid} — {rec['model']} — input {rec['input']}, cache write {rec['cache_write']} "
          f"(5m {rec['cache_write_5m']}, 1h {rec['cache_write_1h']}), cache read {rec['cache_read']}, "
          f"output {rec['output']} — source: {rec['source']}")
    return 0


def recorded_events(log: Ledger, ledger: Ledger, transcripts: dict):
    """Stream prior event identities from the matching files still present.
    The append-only ledger itself stores no event IDs."""
    for sid in ledger.unique.keys() & log.unique.keys():
        worker = log.unique[sid]
        if worker.get("direct"):
            continue
        for role, path in transcripts.get(sid, []):
            if role != worker.get("role"):
                continue
            try:
                for _, _, keys in transcript_records(path):
                    yield from keys
            except (OSError, ValueError):
                continue


def record_all_tokens(argv: list) -> int:
    """`--tokens-all DIR`: the ledger rows of every logged spawn that has none,
    read in one call from the Claude Code subagent transcripts under DIR. A
    worker needs one matching transcript and no assistant event shared
    with another worker. Name skipped workers and never estimate usage."""
    tp = argparse.ArgumentParser(prog="brief.py --tokens-all")
    tp.add_argument("--tokens-all", required=True, metavar="DIR")
    tp.add_argument("--plan", default=str(GRAPH / "plans" / "grill.md"))
    a = tp.parse_args(argv)
    plan, root = Path(a.plan), Path(a.tokens_all)
    if not root.is_dir():
        print(f"brief: --tokens-all: {root} is not a directory", file=sys.stderr)
        return 2
    transcripts = {}
    for f in sorted(root.rglob("*.jsonl")):
        try:
            if header := transcript_header(f):
                role, sid = header
                transcripts.setdefault(sid, []).append((role, f))
        except (OSError, ValueError):
            continue
    with locked_logs(plan, write=True) as (log, ledger):
        owed = [sid for sid, r in log.unique.items() if not r.get("direct")
                and sid not in ledger.unique and sid not in ledger.ambiguous]
        missing = [f"{sid} (ambiguous ID; reconcile before attribution)"
                   for sid in sorted(log.ambiguous | ledger.ambiguous)]
        pending = {}
        owners = {}
        shared = set()

        for sid in owed:
            hit = transcripts.get(sid, [])
            if len(hit) != 1:
                missing.append(f"{sid} ({'no transcript' if not hit else 'several transcripts'})")
                continue
            role, path = hit[0]
            if role != log.unique[sid].get("role"):
                missing.append(f"{sid} (transcript role mismatch)")
                continue
            events = set()
            try:
                usage = transcript_usage(path, events=events)
            except (OSError, ValueError) as e:
                missing.append(f"{sid} (could not read usage: {e})")
                continue
            if not any(k in usage for k in COUNTS):
                missing.append(f"{sid} (no usage)")
                continue
            rec = {k: usage.get(k, NR) for k in TOKEN_KEYS}
            rec["spawn_id"] = sid
            if whole_count(usage.get("seconds")):
                rec["seconds"] = usage["seconds"]
            pending[sid] = rec
            for event in events:
                first = owners.setdefault(event, sid)
                if first != sid:
                    shared.update((first, sid))

        # Resolve all claims before appending, independent of file order.
        if owners:
            prior = recorded_events(log, ledger, transcripts)
            shared.update(owners[event] for event in prior if event in owners)
        rows = []
        for sid, rec in pending.items():
            if sid in shared:
                missing.append(f"{sid} (shared assistant event; reconcile before attribution)")
            else:
                rows.append(rec)
        ledger.append(rows)
    print(f"tokens: recorded {len(rows)} of {len(owed)} unrecorded spawn{'s' if len(owed) != 1 else ''}"
          + (f"; not recorded: {', '.join(missing)}" if missing else ""))
    return 0


def graph_inputs() -> dict:
    """Compare file identities on both sides of routing without rereading the bodies."""
    def fail(error):
        raise error

    inputs = {}
    for folder, dirs, names in GRAPH.walk(on_error=fail):
        dirs[:] = [d for d in dirs if d != "__pycache__" and not (folder == GRAPH and d == "plans")]
        for name in names:
            path = folder / name
            if path.suffix in (".jsonl", ".pyc"):
                continue
            st = path.stat()
            if stat.S_ISREG(st.st_mode):
                inputs[path] = (st.st_dev, st.st_ino, st.st_size, st.st_mtime_ns, st.st_ctime_ns)
    return inputs


def graph_state(inputs: dict) -> str:
    """Bind the route to graph nodes and tools. Plans, ledgers and caches do
    not move a route. As before, plant paths outside the graph (including
    `repo:` targets) still need the worker's stale-fact check in step 4."""
    h = hashlib.sha256()
    for path in sorted(inputs):
        h.update(path.relative_to(GRAPH).as_posix().encode() + b"\0")
        with path.open("rb") as f:
            hashlib.file_digest(f, lambda: h)
        h.update(b"\0")
    if graph_inputs() != inputs:
        raise OSError("graph changed during routing")
    return h.hexdigest()


def route_fingerprint(task: str, role: str, state: str, load: list) -> str:
    return hashlib.sha256(json.dumps([task, role, state, load], ensure_ascii=False).encode()).hexdigest()[:16]


def precompute_route(task: str, role: str):
    """One router call supplies both the route and the separate coverage warning.
    A notice still forces the worker to route. Unreadable advice never grants a route."""
    lint = GRAPH / "graph-lint.py"
    try:
        if not lint.is_file():
            return None, False
        inputs = graph_inputs()
        r = subprocess.run([sys.executable, str(lint), f"--plan-json={task}", "--role", role],
                           capture_output=True, text=True, timeout=60, cwd=str(GRAPH.parent.parent))
        doc = json.loads(r.stdout)
        # Bind the fields the brief consumes before attaching our own fingerprint.
        if (not isinstance(doc, dict) or doc.get("schema") != "cypress.plan/1"
                or doc.get("task_sha256") != hashlib.sha256(task.encode()).hexdigest()
                or not isinstance(doc.get("notices"), list) or not isinstance(doc.get("load"), list)):
            return None, False
        load = [n["id"] for n in doc["load"]]
        if not all(isinstance(i, str) and re.fullmatch(r"[a-z][a-z0-9_.-]{0,127}", i) for i in load):
            return None, False
        warn = not any(i.startswith(("expertise.", "subsystem.")) for i in load)
        if r.returncode != 0 or doc["notices"]:
            return None, warn
        return (route_fingerprint(task, role, graph_state(inputs), load), load), warn
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError):
        return None, False


def route_check(argv: list) -> int:
    """`--route-check FP --task T --role R`: `route ok` when the graph and the
    task line and role match what the fingerprint was bound to. It hashes files
    and runs no router."""
    cp = argparse.ArgumentParser(prog="brief.py --route-check")
    cp.add_argument("--route-check", required=True, metavar="FP")
    cp.add_argument("--task", required=True)
    cp.add_argument("--role", required=True)
    cp.add_argument("--plan", default=str(GRAPH / "plans" / "grill.md"))
    a = cp.parse_args(argv)
    rows = [r for r in read_log(Path(a.plan)) if r.get("route_fp") == a.route_check]
    if not rows:
        print("route stale: no spawn logged this fingerprint; run step 1")
        return 1
    r = rows[-1]
    if r.get("task") != a.task or r.get("role") != a.role:
        print("route mismatch: the task line or role differs from the one routed; run step 1")
        return 1
    try:
        state = graph_state(graph_inputs())
    except OSError:
        print("route stale: the graph changed or could not be read; run step 1")
        return 1
    if route_fingerprint(a.task, a.role, state, r.get("route_load", [])) != a.route_check:
        print("route stale: the graph changed since the brief was composed; run step 1")
        return 1
    print("route ok")
    return 0


def changed_files(argv: list) -> int:
    """`--files REF`: the delivery's "Files changed" and "Documentation created or
    updated" lists, read from git (the commits since REF, the staged, unstaged and
    untracked files) instead of written again by hand. Each path carries a
    `<purpose>` slot, the one part the session writes."""
    fp = argparse.ArgumentParser(prog="brief.py --files")
    fp.add_argument("--files", required=True, metavar="REF", help="the commit the session started from")
    a = fp.parse_args(argv)
    plant = GRAPH.parent.parent
    paths: set[str] = set()
    for args in (["diff", "--name-only", a.files], ["ls-files", "--others", "--exclude-standard"]):
        r = subprocess.run(["git", "-C", str(plant), *args], capture_output=True, text=True)
        if r.returncode != 0:
            print(f"brief: --files: git {' '.join(args)} failed: {r.stderr.strip().splitlines()[-1:] or ['?']}",
                  file=sys.stderr)
            return 2
        paths.update(p for p in r.stdout.splitlines() if p)
    docs = sorted(p for p in paths if p.startswith("docs/graph/") and not p.startswith("docs/graph/plans/sessions/"))
    code = sorted(p for p in paths if p not in docs and not p.startswith("docs/graph/plans/sessions/"))
    print("## Files changed")
    print("\n".join(f"- {p}: <purpose>" for p in code) or "- none")
    print("\n## Documentation created or updated")
    print("\n".join(f"- {p}: <what changed>" for p in docs) or "- none")
    return 0


def record_direct(argv: list) -> int:
    """`--direct UNIT --why CONDITION`: the attribution record of a unit the
    session executed itself under `tiers.direct-execution`. It is logged under
    role `session` with `direct: true`, so the attribution assertion finds the
    unit, `--log` prints it as `produced_by: session`, and the Spawns line
    counts it apart from every spawn. No specialist is named for it."""
    dp = argparse.ArgumentParser(prog="brief.py --direct")
    dp.add_argument("--direct", required=True, metavar="UNIT")
    dp.add_argument("--why", required=True, help="the tiers.direct-execution condition that held")
    dp.add_argument("--file", required=True, help="the one plant-relative file the session edited")
    dp.add_argument("--owner-order", default="", metavar="WORDS",
                    help="the owner's own words telling the session to do it itself (tiers.owner-order)")
    dp.add_argument("--plan", default=str(GRAPH / "plans" / "grill.md"))
    a = dp.parse_args(argv)
    if not a.direct.strip() or not a.why.strip():
        print("brief: --direct needs the unit and the condition that held", file=sys.stderr)
        return 2
    try:
        reasons = trust_reasons({0: [a.file]})
    except Exception as e:
        reasons = [f"the trust-path claims cannot be read ({e.__class__.__name__})"]
    order = a.owner_order.strip()
    if reasons and not order:
        print(f"brief: --direct refused for {a.file}: {reasons[0]}; spawn the worker it would have had "
              f"(tiers.direct-execution)", file=sys.stderr)
        return 2
    plan = Path(a.plan)
    rec = {"role": "session", "direct": True, "task": a.direct, "file": a.file,
           "route": f"direct: {a.why}" + (f" — owner order: {order}" if order else ""), "effort": "",
           **({"owner_order": order} if order else {}),
           "requires_security": bool(reasons), "named_review": True}
    record_spawn(plan, rec)
    print(f"{rec['spawn_id']} — produced_by: session — route: {rec['route']}")
    return 0


CLASSES = {"opus": "authoring", "sonnet": "investigation", "haiku": "investigation", "inherit": "inherit"}
ISSUE_GAP = 60  # seconds between two compositions that make them two issues, not one


def metrics_lines(log: Ledger, ledger: Ledger) -> list[str]:
    """The Session metrics lines the spawn log and the token ledger decide
    (protocols/deliver.md): Spawns, Serial waits and Tokens, in the form
    session-metrics.py reads. The lines that need judgment stay the lead's."""
    every = log.unique
    direct = [r for r in every.values() if r.get("direct")]
    last = {k: r for k, r in every.items() if not r.get("direct")}
    groups: dict[tuple, int] = {}
    for r in last.values():
        try:
            mdl = str(charter_head(r.get("role")).get("model") or "")
            cls = CLASSES.get(mdl, mdl) if mdl else "class not recorded"
        except SystemExit:
            cls = "class not recorded"
        eff = (r.get("effort") or "").split(" ")[0] or "effort not recorded"
        key = (r.get("role") or NR, cls, eff)
        groups[key] = groups.get(key, 0) + 1
    parts = [f"{role}×{n} {cls}/{eff}" for (role, cls, eff), n in sorted(groups.items())]
    if direct:  # in-session work is not a spawn and is never counted as one (tiers.direct-execution)
        parts.append(f"session×{len(direct)} direct, no spawn")
    out = [f"- Spawns: {len(last)} (" + ", ".join(parts) + ")"]
    issues: list[list[str]] = []
    prev = None
    for r in last.values():
        try:
            at = log_time(r["at"])
        except (KeyError, TypeError, ValueError):
            issues = []
            break
        if prev and (prev.tzinfo is None) != (at.tzinfo is None):
            issues = []
            break
        if prev is None or (at - prev).total_seconds() > ISSUE_GAP:
            issues.append([])
        issues[-1].append(r["spawn_id"])
        prev = at
    out.append(f"- Serial waits: {len(issues) - 1} (inferred from composition times, not handback order: "
               f"issue groups, a gap over {ISSUE_GAP} s between "
               f"compositions: " + " → ".join(" ".join(g) for g in issues) + ")" if issues else
               "- Serial waits: not recorded: a spawn log line carries no composition time")
    held = {sid: r for sid, r in usage_rows(ledger).items() if sid in last}
    if ledger.errors:
        out.append(f"- Tokens: not recorded: {ledger.path.name} {ledger.errors[0]}")
    elif not held and (ledger.ambiguous or log.ambiguous):
        out.append("- Tokens: not recorded: no unambiguous worker usage")
    elif not held:
        out.append(f"- Tokens: not recorded: no spawn has a record in the token ledger {ledger.path.name}")
    else:
        def total(k):
            vals = [r.get(k) for r in held.values()]
            ok = all(whole_count(v) for v in vals)
            return str(sum(vals)) if ok else NR
        out.append(f"- Tokens: input {total('input')}, cache write {total('cache_write')} "
                   f"(5m {total('cache_write_5m')}, 1h {total('cache_write_1h')}), cache read "
                   f"{total('cache_read')}, output {total('output')} — {len(held)} of {len(last)} "
                   f"spawn{'s' if len(last) != 1 else ''} recorded")
    timed = [r["seconds"] for r in held.values() if whole_count(r.get("seconds"))]
    if timed:  # informational: no rule, gate or decision reads it
        out.append(f"- Worker time (informational): {sum(timed)} s summed over {len(timed)} of {len(last)} "
                   f"spawns from the host's timestamps; parallel spawns overlap, so it is not elapsed time")
    return out


def batch_notice(plan: Path, unit: str, increments: str, cycle=None) -> str:
    """One notice when the briefed increments are fewer than the batch the
    table gives them while more of the same phase are ready to join
    (`delegation.effort-scale`), else ""; read through cycle.py's own state
    and grill-lint.py's own `pack`. Never a refusal: a problem is a skip line."""
    try:
        c = cycle or _load("cypress_cycle", "cycle.py").Cycle(plan, unit)
        nums = [x.strip() for x in increments.split(",") if x.strip()]
        unknown = [n for n in nums if n not in c.order]
        if not nums or unknown:
            return f"batch notice skipped — increment {', '.join(map(str, unknown)) or increments!r} is not in §9"
        ph = c.phase[nums[0]]
        if ph not in c.gl.BATCH_SIZE or any(c.label[n] is None for n in nums):
            return ""
        ready = c.state()[5].get(ph, [])
        members = sorted(set(nums) | set(ready), key=c.order.get)
        batch = next(b for b, _d in c.gl.pack(members, ph, c.tokens, c.label, c.order, []) if nums[0] in b)
        join = sorted(set(batch) - set(nums), key=c.order.get)
        hardest = max((c.label[n] for n in nums), key=list(c.gl.BATCH_SIZE["RED"]).index)
        size = c.gl.BATCH_SIZE[ph][hardest]
        if not join or len(nums) >= size:
            return ""
        return (f"batch notice — increment{'s' if len(nums) > 1 else ''} {', '.join(map(str, nums))} "
                f"{'are' if len(nums) > 1 else 'is'} {len(nums)} of the batch table's {size} for {ph} {hardest}; "
                f"ready to join it: {', '.join(map(str, join))} (delegation.effort-scale)")
    except Exception as e:  # a notice never blocks the brief (cycle.py's Refusal included)
        return f"batch notice skipped — {e}"


# What a worker may run, said in the one text every worker reads.
RUN_LINES = {
    "implementer": "Run the smallest check that answers your question: the one test your edit should turn or could "
                   "break, and not again until another such edit. When an increment is done, run its own tests and "
                   "those covering the files you changed, once. Do not run the full suite or the whole gate between "
                   "increments. Run it once, at the end of the batch, only when the task says nobody runs it after you.",
    "tester": "Run only the tests you write or change, once, to see them fail for the right reason or pass. Do not run "
              "the full suite or the whole gate unless the task names that run as your deliverable.",
    "": "Do not run the full suite or the whole gate: cite the recorded run. When a claim needs a check of its own, "
        "run the smallest one that settles it.",
}
def test_order(plan: Path, a, merged: list, cycle=None) -> str:
    """Which tests this spawn writes, said before they exist (test-first.proportionate-checks)."""
    if a.role == "implementer" and not merged:
        return ("Write no test for a finding: fix the cause and re-run what showed it. " if "fix" in a.kind else
                "Write no new test. Run the cited checks and report what you saw. ") + (
                    "Leave independent tests and fixtures unchanged. Return corrections and shipped-defect "
                    "reproductions to the tester before proceeding.")
    fields = [(n, f["Tests to write"]) for n, f in plan_fields(plan, a.increments, cycle)
              if f.get("Tests to write") and not f["Tests to write"].lower().startswith("none")]
    challenge = (" Challenge a missing risk or weak check before coding. Settle it in the plan first."
                 if a.role == "tester" else "")
    if not fields:
        return "Write only the tests the task names." + challenge
    return (f"Write what the plan cites for increment {', '.join(n for n, _f in fields)} and nothing else: "
            f"{'; '.join(f for _n, f in fields)}. One test can cover several contracts." + challenge)


HANDBACK_LINES = {
    "Run": "- increment {n} runs {value}: put that command and its result under `gates:` executed",
    "Review": "- increment {n} is reviewed for {value}: confirm it, or name what fails it, in the report body",
}


def plan_fields(plan: Path, increments: str, cycle=None) -> list[tuple[str, dict]]:
    """The §9 fields of the briefed increments; empty for a plan it cannot read, because
    what a brief adds from them never blocks it."""
    try:
        if cycle is not None and cycle.gl.ENGINE_PATH == GRAPH / "grill-lint.py":
            gl = cycle.gl
            rows = ((n, title, block) for n, (title, block) in cycle.inc_blocks.items())
        else:
            gl = _load("cypress_grill_lint", "grill-lint.py")
            text = gl.strip_comments(plan.read_text(encoding="utf-8", errors="replace"))
            rows = gl.increments(gl.sections(text).get(9, ""), None, plan.resolve())
        wanted = {x.strip() for x in increments.split(",") if x.strip()}
        return [(n, {k.split("(")[0].strip(): v.strip() for k, v in gl.fields(block).items()})
                for n, _title, block in rows if n in wanted]
    except Exception:
        return []


def evidence_owed(plan: Path, increments: str, cycle=None) -> list[tuple[str, str, str]]:
    """The evidence the briefed increments' hand-back owes, from their §9 `Run:`
    and `Review:` fields (`grill.increment-shape`): (increment, field, value), read
    through grill-lint.py's own field reader. An increment with neither, or a
    plan it cannot read, owes nothing here; the brief is composed either way."""
    return [(n, k, f[k]) for n, f in plan_fields(plan, increments, cycle) for k in HANDBACK_LINES if f.get(k)]


def _load(name: str, file: str):
    """A module beside this file, loaded by path (stdlib only, no bytecode)."""
    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location(name, GRAPH / file)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


BAND_NODE = "method/delegation-cycle-economy.md"
BAND_FIX = "restore the `**The low-risk band** is ...` line (delegation.effort-scale)"


def low_band() -> tuple[list[str], str]:
    """(the effort labels of the low-risk band, "") from its one home, the
    `**The low-risk band** is ...` line of `delegation.effort-scale`; or ([], the
    reason it cannot be read), which refuses the merged brief (fail closed)."""
    unread = "the low-risk band cannot be read: "
    try:
        text = (GRAPH / BAND_NODE).read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as e:
        why = "is missing" if isinstance(e, FileNotFoundError) else f"does not open ({e.__class__.__name__})"
        return [], f"{unread}{BAND_NODE} {why}; {BAND_FIX}"
    m = re.search(r"\*\*The low-risk band\*\* is ([^(]*)\(", text)
    if not m:
        return [], f"{unread}{BAND_NODE} has no `**The low-risk band** is` line; {BAND_FIX}"
    labels = re.findall(r"`([\w-]+)`", m.group(1))
    if not labels:
        return [], f"{unread}its line in {BAND_NODE} names no label before the first `(`; {BAND_FIX}"
    return labels, ""


UNMARKED = "the plant marks no trust path, so the doubt is read as one"


def mechanical_spec(gl, ref: str, tests: str, *, cycle=None) -> list[str]:
    """The exception needs affirmative evidence from the named spec and its §10."""
    sid, slug = ref.split("/")
    found = sorted((GRAPH / "specs").glob(f"{sid}-*.md"))
    if len(found) != 1:
        return [f"{sid} must name one readable spec"]
    try:
        sl = _load("cypress_spec_lint", "spec-lint.py")
        raw = cycle.spec_text(found[0]) if cycle else found[0].read_text(encoding="utf-8")
        text = gl.mask_fences(gl.strip_comments(raw))
        numbers = [n for n, *_ in gl.section_spans(text)]
        if numbers.count(0) != 1 or sl.trust_declarations(gl.sections(text)[0]) != ["no"]:
            return [f"{sid} must say Trust path: no once in §0"]
        if sl.CONTRACT_RE.findall(text).count(slug) != 1 or numbers.count(10) != 1:
            return [f"{ref} needs a single contract declaration and §10"]
        declaration = next(m for m in sl.CONTRACT_RE.finditer(text) if m.group(1) == slug)
        if risky_work(sl.block_after(text, declaration.end())):
            return [f"{ref} describes stateful, concurrent, migration or regression work"]
        kinds, _ = gl.spec_kinds(text)
        if kinds is not None and kinds.get(slug) != "test":
            return [f"{ref} is not a test contract"]
        rows = [r for r in sl.risk_rows(sl.section_lines(text, 10)) if slug in gl.SLUG_RE.findall(r["covers"])]
        if any(r["origin"].lower() == "bug" for r in rows):
            return [f"its test reproduces a bug ({sid} §10 origin bug)"]
        if (any(r["origin"].lower() not in ("flow", "invariant") or not sl.test_ref(r["test"])
                or risky_work(r["risk"] + " " + r["test"]) for r in rows)
                or not any(gl.cites_row(tests, r["risk"], r["test"]) for r in rows)):
            return [f"{ref} needs a matching low-risk §10 test"]
    except Exception as e:
        return [f"{sid} §10 cannot be read ({e.__class__.__name__}); check the spec and spec-lint.py"]
    return []


def risky_work(words: str) -> bool:
    return bool(re.search(r"\b(stateful|concurren\w*|migrat\w*|regression\w*|bug\w*|reproduc\w*|"
                          r"race|locking|deadlock|shipped|state transition|shared state)\b",
                          words.replace("_", " ").replace("-", " "), re.I))


def path_like(piece: str) -> bool:
    """A `Files touched:` piece that names a file or a directory, not prose."""
    return "/" in piece or bool(re.search(r"\.\w+$|[*?]", piece))


def _read_trust(files: list[str]) -> tuple[list[str], dict]:
    """Use the installed trust reader. An unreadable map never grants clearance."""
    unread = "the trust-path claims cannot be read: "
    nodes = GRAPH / "nodes"
    if not nodes.is_dir():
        return [unread + "docs/graph/nodes/ is missing; restore it, the directory graph-lint.py --trust-claims reads"], {}
    try:
        fm = _load("cypress_frontmatter", "frontmatter.py")
    except Exception as e:
        return [unread + f"frontmatter.py does not load ({e.__class__.__name__}); restore docs/graph/frontmatter.py"], {}
    marked, broken, below = False, [], []
    for p in sorted(nodes.rglob("*.md")):
        if p.name.startswith("_") or p.name == "index.md":
            continue
        rel = p.relative_to(nodes).as_posix()
        try:
            text = p.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError) as e:
            broken.append(f"nodes/{rel} does not open ({getattr(e, 'strerror', None) or e.__class__.__name__})")
            continue
        if p.parent != nodes:
            if re.search(r"^kind:\s*crosscut\s*$", text.split("\n---", 2)[0], re.M):
                below.append(f"docs/graph/nodes/{rel}")
            continue
        try:
            meta, _body = fm.parse(text, p)
        except fm.FrontmatterError as e:
            broken.append(str(e))
            continue
        if meta.get("kind") == "crosscut" and str(meta.get("trust", "")).strip().lower() == "true":
            marked = True
    out = []
    if broken:
        out.append(unread + "; ".join(broken) + "; repair it so graph-lint.py --trust-claims answers")
    if below:
        out.append(unread + ", ".join(below) + " sits below nodes/, where graph-lint.py reads no node; "
                   "move it up into docs/graph/nodes/")
    if out:
        return out, {}
    if not marked:
        return [UNMARKED], {}
    if not files:
        return [], {}
    r = None
    try:
        if any(f.startswith("-") for f in files):
            raise ValueError("ambiguous path option")
        r = subprocess.run([sys.executable, str(GRAPH / "graph-lint.py"), "--trust-claims", *files],
                           capture_output=True, text=True, timeout=60)
        claims = json.loads(r.stdout)["claims"]
        if (r.returncode != 0 or not isinstance(claims, dict) or not claims.keys() <= set(files)
                or any(not isinstance(ids, list) or not ids or not all(isinstance(s, str) and s for s in ids)
                       for ids in claims.values())):
            raise ValueError("no claims")
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError):
        why = ((r.stderr if r else "").strip().splitlines() or [""])[-1]
        return out + [unread + "graph-lint.py --trust-claims did not answer" + (f" ({why})" if why else "")
                      + "; run it and repair what it names"], {}
    return [], claims


def trust_reasons(paths: dict, *, cycle=None) -> list[str]:
    """The trust-path reasons a tester RED spawn is owed for {increment: [path]}:
    a claim of a `trust: true` crosscut (`graph-lint.py --trust-claims`), a plant
    that marks none, and every claim that cannot be read (fail closed): the nodes
    directory missing, a node that does not open or parse, a crosscut below
    `nodes/` where graph-lint.py reads no node, an increment naming no path, and
    graph-lint.py not answering. Each unread reason names what fixes it."""
    files = sorted({p for ps in paths.values() for p in ps})
    # One map for this cycle only. Claims are per path, not per request.
    # An unexpected path gets its own lookup and never inherits an all-clear.
    observed = cycle.owner_inputs if cycle is not None else {}
    if cycle is not None and "trust" not in observed:
        requested = {p for ps in cycle.tokens.values() for p in ps} | set(files)
        # Ownership also considers bare paths omitted by the lane reader.
        requested.update(p for *_, raw in cycle.graph for p in cycle.gl.path_pieces(raw) if path_like(p))
        if sum(len(p.encode()) + 1 for p in requested) <= 64 * 1024 and all(not p.startswith("-") for p in requested):
            observed["trust"] = (requested, _read_trust(sorted(requested)))
    if "trust" in observed and observed["trust"][0].issuperset(files):
        problems, claims = observed["trust"][1]
    else:
        problems, claims = _read_trust(files)
    if problems:
        return problems.copy()
    claims = {p: claims[p] for p in files if p in claims}
    out = []
    for n, ps in paths.items():
        if not ps:
            out.append(f"increment {n} names no path under Files touched, so its trust path cannot be read; "
                       f"name the files it touches")
    if claims:
        out.append("on a trust path (" + "; ".join(f"{p}: {', '.join(i)}" for p, i in sorted(claims.items())) + ")")
    return out


def who_writes_the_test(plan: Path, increments: str, security_path: bool, *, cycle=None, alone=""):
    """(reasons a tester RED spawn is owed, hardest label, increments citing a §10 test)
    for the briefed increments (`delegation.effort-scale`); no reasons means one
    implementer writes the test and the code (`tiers.execution-paths`)."""
    observed = cycle.owner_inputs if cycle is not None else {}
    gl = cycle.gl if cycle is not None else _load("cypress_grill_lint", "grill-lint.py")
    if "rows" not in observed:
        if cycle is not None:
            entries = ((n, title, block) for n, (title, block) in cycle.inc_blocks.items())
        else:
            text = gl.strip_comments(plan.read_text(encoding="utf-8", errors="replace"))
            entries = gl.increments(gl.sections(text).get(9, ""), None, plan.resolve())
        observed["rows"], observed["ambiguous"] = {}, set()
        for n, title, block in entries:
            repeated = []
            fields = gl.fields(block, repeated)
            if repeated or n in observed["rows"]:
                observed["ambiguous"].add(n)
            # A struck-out example must never activate the opt-in.
            if fields.get("Test authorship") == "mechanical" and not re.search(
                    r"(?m)^[ \t]*- Test authorship: mechanical[ \t]*$", gl.mask_fences(block)):
                observed["ambiguous"].add(n)
            observed["rows"][n] = title, fields
    rows = observed["rows"]
    wanted = [x.strip() for x in increments.split(",") if x.strip()]
    unknown = [n for n in wanted if n not in rows]
    if unknown:
        raise SystemExit(f"brief: increment {', '.join(map(str, unknown))} is not in §9 of {plan}")
    cites = [n for n in wanted if gl.ordered_tests(rows[n][1].get("Tests to write (RED)", ""))]
    if not cites:
        return [], "", []
    red = cites[0]
    if "contracts" not in observed:
        observed["contracts"] = {n: [f"{s}/{c}" for s, c in gl.CONTRACT_REF_RE.findall(f.get("Spec contracts", ""))]
                                 for n, (_, f) in rows.items()}
        observed["deps"] = {n: gl.increment_refs(f.get("Depends on", "")) for n, (_, f) in rows.items()}
    refs, deps = observed["contracts"], observed["deps"]
    greens = [g for g, (_, f) in rows.items() if f.get("Phase") == "GREEN"
              and red in deps[g] and set(refs[g]) & set(refs[red])]
    wanted += [g for g in greens if g not in wanted]
    if "band" not in observed:
        observed["band"] = low_band()
    band, band_unread = observed["band"]
    order = list(LABELS)
    labels = [rows[n][1].get("Effort", "").split()[0] if rows[n][1].get("Effort") else "" for n in wanted]
    hardest = max(labels, key=lambda x: order.index(x) if x in order else len(order))
    owed = [band_unread] if band_unread else []
    above = [x for x in labels if x not in band or x not in ("low", "medium-low")]
    if above and not band_unread:
        owed.append(f"label {above[0] or 'none'} is above the low-risk band ({', '.join(band)})")
    if security_path:
        owed.append("on a trust path (--security-path)")
    else:
        paths = {n: [p for p in gl.path_pieces(rows[n][1].get("Files touched", "")) if path_like(p)]
                 for n in wanted}
        reasons = trust_reasons(paths, cycle=cycle)
        if reasons == [UNMARKED] and all(paths.values()):
            # An unmarked plant may rely on the explicit §0 declaration checked below.
            reasons = []
        owed += reasons
    if alone or risky_work(" ".join(rows[n][0] + " " + " ".join(rows[n][1].values()) for n in wanted)):
        owed.append("stateful, concurrent, migration or regression work needs independent tests")
    f = rows[red][1]
    if f.get("Test authorship") != "mechanical" or f.get("Phase") != "RED":
        owed.append("independent by default; only a RED marked Test authorship: mechanical can merge")
    if (len(cites) != 1 or len(greens) != 1 or wanted != [red, *greens] or len(refs[red]) != 1
            or any(d not in rows or (d != red and rows[d][1].get("Phase") == "RED") for d in deps[greens[0]])
            or any(refs[n] != refs[red] or n in observed["ambiguous"] for n in wanted)):
        owed.append("the exception requires one unambiguous RED/GREEN pair for one contract")
    elif f.get("Test authorship") == "mechanical":
        owed += mechanical_spec(gl, refs[red][0], f["Tests to write (RED)"], cycle=cycle)
    return owed, hardest, cites


def build_sheet_section(plan: Path, unit: str, increments: str, role: str,
                        cycle=None, first_case: int | None = None, handback=()) -> list[str]:
    """The build sheet of each briefed increment, projected now (plan 9.1): the tester
    and implementer get the projection and the authored part's path; the reviewer and
    security get only the spec slice to read, so they judge from the spec itself and
    not from the sheet both authors worked from. Advisory: an unreadable plan adds nothing."""
    try:
        c = cycle or _load("cypress_cycle", "cycle.py").Cycle(plan, unit)
        nums = [x.strip() for x in increments.split(",") if x.strip() and x.strip() in c.order]
    except Exception:
        return []
    if not nums:
        return []
    if role in ("reviewer", "security"):
        out = ["", "## Read the contracts from the spec", "",
               "Judge the diff against the spec. Check the authors’ sheet for fidelity to it.",
               "- " + c.contract_read(nums)]
        if len(nums) > 1:
            out += [f"- increment {n}: {c.contract_label(n)}" for n in nums]
        return out
    out = ["", "## Build sheet (read it first)", ""]
    if len(nums) > 1:
        out.append(c.contract_read(nums))
    if first_case:
        out.append(f"Before editing, work through Acceptance item {first_case} in the approved sheet. "
                   "Check that the chosen interface can distinguish inputs that require different outcomes. "
                   "Raise a lost distinction now. Answer every item at handback.")
    maps = c.brief_maps(nums)
    shown = {}
    for n in nums:
        out += c.projection(n, batch=len(nums) > 1, maps=maps, shown=shown, handback=handback) + [""]
    out.append("Read beyond the map as needed. Check `git status --short` and `git diff --name-only HEAD`. "
               "Reread for edits, new regions, changes (including other lanes) or compaction. Skip unchanged repeats.")
    return out


def plan_governed(plan: Path) -> bool:
    """Whether the plan carries a design readiness floor (`Design readiness: from N`)."""
    try:
        return bool(re.search(r"^\s*-\s*Design readiness:\s*from\s+\d+", plan.read_text(encoding="utf-8"), re.M))
    except OSError:
        return False


def per_increment_lines(log: Ledger, ledger: Ledger) -> list[str]:
    """`--log --per-increment`: spawns, rework spawns and token sums by increment, from
    the spawn log's `unit` and `increments` and the token ledger. A spawn naming
    several increments is counted under their group, never split by a guess."""
    held = usage_rows(ledger)
    last = {sid: r for sid, r in log.unique.items() if not r.get("direct")}
    groups: dict[str, dict] = {}
    for sid, r in last.items():
        ids = r.get("increments")
        key = (f"{r.get('unit')} {','.join(map(str, ids))}"
               if isinstance(ids, list) and ids else "no increment named")
        g = groups.setdefault(key, {"spawns": 0, "rework": 0, "roles": {}, "tok": {}, "unrec": 0, "missing": set()})
        g["spawns"] += 1
        role = r.get("role") or NR
        g["roles"][role] = g["roles"].get(role, 0) + 1
        kind = r.get("kind")
        if isinstance(kind, str) and {"fix", "amend", "recheck", "recheck-wide"}.intersection(kind.split(",")):
            g["rework"] += 1
        t = held.get(sid)
        if not t:
            g["unrec"] += 1
            continue
        for k in COUNTS:
            if whole_count(t.get(k)):
                g["tok"][k] = g["tok"].get(k, 0) + t[k]
            else:
                g["missing"].add(k)     # an unavailable count is not a zero
    out = ["Per increment (from the spawn log and the token ledger):"]
    for key, g in sorted(groups.items()):
        roles = ", ".join(f"{k}×{v}" for k, v in sorted(g["roles"].items()))
        t = g["tok"]
        def cell(k):
            if k not in t:
                return "unavailable"
            return f"{t[k]}" + (" (partial: a spawn's count is missing)" if k in g["missing"] or g["unrec"] else "")
        out.append(f"- {key}: {g['spawns']} spawn(s) ({roles}), rework {g['rework']}; input {cell('input')}, "
                   f"cache write {cell('cache_write')}, cache read {cell('cache_read')}, output {cell('output')}"
                   + (f"; {g['unrec']} of {g['spawns']} spawn(s) with no ledger row" if g["unrec"] else ""))
    try:   # the wall-clock span the log can show, apart from summed worker time
        starts = {sid: log_time(r["at"]) for sid, r in last.items()}
        if len(starts) > 1:
            ends = [start + datetime.timedelta(seconds=seconds) for sid, start in starts.items()
                    if whole_count(seconds := held.get(sid, {}).get("seconds"))]
            span = int((max([*starts.values(), *ends]) - min(starts.values())).total_seconds())
            endpoint = "the last recorded worker end"
            if len(ends) < len(starts):
                endpoint = "the last composition or known worker end" if ends else "the last composition"
                endpoint += f" (partial: durations for {len(ends)} of {len(starts)} spawns)"
            out.append(f"- Span of the log (informational): {span} s from the first composition to {endpoint}, "
                       f"lead waiting included; token counts are context processed, not cost: cache reads "
                       f"are not uncached input and no billed cost is computed")
    except (KeyError, TypeError, ValueError, OverflowError):
        pass
    return out


def retry_view(cycle, spawn_id: str, ids: list[str]):
    """Recheck a live grant without letting its own reservation block it."""
    matches = [(pos, row) for pos, row in enumerate(cycle.spawns, 1) if row.get("spawn_id") == spawn_id]
    if len(matches) != 1:
        raise LogError(f"--retry needs one original assignment for {spawn_id}")
    pos, row = matches[0]
    if (row.get("increments") != ids or any(cycle.spawn_row(n) is not row for n in ids)
            or {n for n, i, *_ in cycle._reservations() if i == pos} != set(ids)):
        raise LogError(f"--retry needs the original live assignment for {spawn_id}")
    # Other lane closures bind the position as well as the contents of a row.
    # Leave their positions intact. The locked writer still checks the entire
    # composition against the original ledger before releasing any output.
    view = copy(cycle)
    view.spawns = cycle.spawns.copy()
    view.spawns[pos - 1] = {}
    return view, row


def group_offer(cycle, rec: dict, retry: bool) -> str:
    if not retry:
        return cycle.offer_group(rec)
    sid = rec["spawn_id"]
    if not any(r.get("spawn_id") == sid and "precheck_basis" in r for r in cycle.spawns):
        return ""  # never add an offer to a brief that had none
    try:
        view, original = retry_view(cycle, sid, list(map(str, rec["increments"])))
        # Recompute the proof with the original dirty paths. Publishing the
        # log or brief can itself have changed the checkout's status.
        basis = view.offer_group(original)
    except Exception as exc:
        raise LogError(f"cannot revalidate grouped assignment {sid}: {exc}") from exc
    if not basis or basis != original["precheck_basis"]:
        raise LogError(f"--retry grouped precheck inputs changed for {sid}")
    return basis


def governed_dispatch(plan: Path, unit: str, increments: str, role: str, kind: str,
                      alone: str, security_path: bool, first_case: int | None = None, retry_id: str = ""):
    """(approved rows, consequential, trust reasons, cycle), read from the cycle state
    `cycle.py` schedules from. Only a brief that names plan increments is plan
    work: a contained-lane defect or a mechanical fix names none and needs only
    its cause, boundary and evidence (`specify.implementation-readiness`)."""
    if role not in ("implementer", "tester") or not increments:
        return [], False, [], None
    try:
        cy = _load("cypress_cycle", "cycle.py")
        if "/" in unit or unit in (".", ".."):
            raise ValueError("--unit must be a single directory name")
        approval = plan.resolve().parent / unit / "spec-scope.json"
        scoped = approval.exists() or approval.is_symlink()
        if not plan.is_file() and not scoped:
            return [], False, [], None
        raw = plan.read_text(encoding="utf-8")
        try:
            c = cy.Cycle(plan, unit, plan_text=raw)
        except Exception:
            if scoped:
                raise
            # An old plan can still supply an advisory brief without a
            # usable cycle. Never fall back past a readiness floor.
            gl, _ = cy.grill_lint()
            sections = gl.sections(gl.strip_comments(raw))
            if ((hasattr(gl, "plan_floors") and gl.plan_floors(sections.get(0, "")))
                    or cy.design_floor(gl, sections) is not None or cy.SHEET_RE.search(sections.get(0, ""))):
                raise
            return [], False, [], None
        scope = c.checked_scope()
        if c.design_floor is None:
            return [], False, [], c
        nums = list(dict.fromkeys(x.strip() for x in increments.split(",") if x.strip()))
        if any(n not in c.order for n in nums):
            raise ValueError("brief names an increment not in §9")
        # A merged RED/GREEN must carry the design of both, even if only RED
        # was named by the caller. Trace the actual planned effect of a RED.
        greens = {g for n in nums for g in c.own_greens.get(n, [])}
        if kind == "merged":
            nums = sorted(set(nums) | greens, key=c.order.get)
        if scope and any(n not in scope["rows"] for n in nums):
            raise ValueError("brief names work outside the approved scope")
        governed = [n for n in nums if c.governed(n)]
        if not governed:
            return [], False, [], c
        affected = {n: c.tokens[n] for n in set(governed) | greens}
        trust = [reason for reason in trust_reasons(affected, cycle=c)
                 if reason != "the plant marks no trust path, so the doubt is read as one"]
        consequential = bool(trust or security_path or alone or "trust" in kind.split(","))
        if retry_id and (first_case is not None or scope):
            c, _ = retry_view(c, retry_id, nums)
        state = c.state()
        holds, flight, ready = state[0], state[3], state[5]
        repair = (role == "implementer" and "fix" in kind.split(",")) or (role == "tester" and kind == "amend")
        out = []
        for n in governed:
            why = c.design_hold(n) or (holds.get(n, "") if holds.get(n, "").startswith("design readiness:") else "")
            if why:
                raise ValueError(f"increment {n}: {why}")
            if not repair:
                if n in holds:
                    raise ValueError(f"increment {n}: {holds[n]}")
                if scope:
                    phase = c.phase[n]
                    if kind == "merged":
                        eligible = (phase == "RED" and c.test_owner(n) == "merged" and n in ready["RED"]
                                    or n in greens and any(r in ready["RED"] and c.test_owner(r) == "merged"
                                                           and n in c.own_greens[r] for r in nums if r in c.own_greens))
                    else:
                        eligible = phase == ("RED" if role == "tester" else "GREEN") and n in ready[phase]
                    if not eligible:
                        raise ValueError(f"increment {n} is not ready for this writer. Check cycle.py --next")
                elif kind != "merged" and any(c.governed(d) and c.phase[d] == "GREEN"
                                               and not c.satisfied(d, n) for d in c.deps[n]):
                    raise ValueError(f"increment {n} needs a landed, accepted dependency")
            elif scope and (n in flight or c.lane_conflict([n], c.write_lanes(flight))
                            or any(not c.satisfied(d, n, holds) for d in c.deps[n])):
                raise ValueError(f"increment {n}: reconcile live writers and prerequisites before repair")
            risk, digest, basis = c.design_basis(n)
            if consequential and risk != "consequential":
                raise ValueError(f"increment {n}: trust/concurrency work needs consequential design and an independent challenge")
            row = c.design.get(n) or {"evidence": "its §9 row (routine)", "challenge": ""}
            leaves = ", ".join(c.rel(p) for p in c.visual_design(n))
            out.append((n, risk, digest, basis, row["evidence"], row["challenge"], leaves))
        if first_case is not None:
            c.check_first_case(governed[0], first_case, state)
        return out, consequential or any(r[1] == "consequential" for r in out), trust, c
    except Exception as e:
        raise SystemExit(f"brief: design readiness refused: {e}") from None


def review_scope(row: dict):
    """Match one key per assigned increment. Only wholly unscoped rows get the legacy rule."""
    unit, ids, revision = row.get("unit"), row.get("increments"), row.get("review_revision", "")
    if unit in ("", None) and ids in ([], None) and revision in ("", None):
        return [None]
    if (not isinstance(unit, str) or not unit.strip() or not isinstance(ids, list)
            or not isinstance(revision, str)):
        return []
    nums = [re.sub(r"^0+(?=[0-9])", "", str(n)) for n in ids]
    if not all(re.fullmatch(r"[1-9][0-9]*(?:[a-z][a-z0-9]*)?", n) for n in nums):
        return []
    return [(unit, n, revision) for n in nums]


def trust_kind(role: str, kind: str) -> str:
    """Explicit assignments also survive in older scoped rows carrying only kind."""
    name = {"implementer": "trust", "tester": "red-trust", "reviewer": "first-trust"}.get(role)
    return name if name and isinstance(kind, str) and name in kind.split(",") else ""


def trust_label(kind: str, security_path: bool) -> list[str]:
    if kind:
        return ["--kind " + kind]
    return ["security path"] if security_path else []


def remember_trust(required: dict, row: dict, scope) -> list:
    """Persist each obligation by unit and increment, across review revisions."""
    kind = trust_kind(row["role"], row.get("kind", ""))
    trust = row.get("trust") or trust_label(kind, row.get("security_path", False))
    scoped = row.get("trust_by_increment", {})
    for key in scope:
        if key and (reason := trust or scoped.get(key[1])):
            required[key[:2]] = reason
    return trust


def review_evidence(a, reviewed: list, direct: dict, cycle, declared: str):
    """Return all reviewed paths, whole and partial claims for the log, and
    the evidence used to choose effort and warn for this entire review."""
    ids = a.increments.split(",") if a.increments else []
    planned = {n: cycle.tokens.get(n, []) for n in ids} if cycle else {}
    paths = sorted(set(reviewed).union(*planned.values()))
    claims = trust_claims(paths)
    for row in (r for rows in direct.values() for r in rows):
        if row.get("requires_security", bool(row.get("owner_order"))) and row["file"] not in claims:
            claims.append(row["file"])

    # Keep whole-review evidence intact. A claim inferred only from the
    # plan must not create an obligation on unclaimed siblings in a batch.
    explicit = trust_label(declared, a.security_path)
    if claims and len(ids) > 1 and not (explicit or direct or set(claims).intersection(reviewed)):
        scoped = {n: [p for p in files if p in claims] for n, files in planned.items()}
        if not all(scoped.values()):
            return paths, [], {n: ps for n, ps in scoped.items() if ps}, claims
    if claims or explicit or not ids:
        return paths, claims, {}, claims or explicit

    # An author or prior review can establish trust even on a clean tree.
    # Leave it on its original rows so a grouped review cannot widen it.
    required = {}
    for row in read_log(Path(a.plan)):
        if a.retry and row["spawn_id"] == a.spawn_id:
            break
        if row.get("role") in ("implementer", "tester", "reviewer"):
            remember_trust(required, row, review_scope(row))
    inherited = sorted({str(p) for n in ids for p in required.get((a.unit, n), [])})
    return paths, [], {}, inherited


def review_blocks(log: Ledger, settled=()) -> list[str]:
    """Requests in issue order only. Cycle owns the returned verdict on each revision."""
    security, named, reviewer, latest = {}, {}, 0, {}
    # A repeated legacy row is the same dispatch, not a later request.
    rows = {i: r for i, r in log.rows.items() if log.unique.get(r["spawn_id"], r) is r}
    for i, row in rows.items():
        if row.get("direct"):
            continue
        if row.get("role") == "reviewer":
            latest.update((key[:2], i) for key in review_scope(row) if key)
        if row["spawn_id"] in log.ambiguous:
            continue
        if row.get("role") == "security" and (scope := review_scope(row)):
            security[None] = i   # the old order-only check for unscoped reviews
            for key in scope:
                security[key] = i
        if row.get("role") == "reviewer":
            reviewer = i
            ids = row.get("reviews_direct", [])
            if isinstance(ids, list):
                named.update((sid, i) for sid in ids if isinstance(sid, str))

    blocks, required = [], {}
    for i, row in rows.items():
        sid = row["spawn_id"]
        if row.get("direct"):
            # Only ordinary edits predating named review can use any later reviewer.
            last = named.get(sid, 0) if row.get("named_review") or row.get("owner_order") else reviewer
            if last <= i or (sid in log.ambiguous and sid not in settled):
                blocks.append(f"{sid} is a direct edit of {row.get('file', 'a file')} and no reviewer spawn "
                              f"follows it with --reviews-direct {sid} (tiers.direct-execution)")
            continue
        role = row.get("role")
        if role not in ("implementer", "tester", "reviewer"):
            continue
        scope = review_scope(row)
        trust = remember_trust(required, row, scope)
        if role != "reviewer":
            continue  # only a review starts the request ordering check
        # A later review of an increment replaces this one's request for it.
        owed = [key for key in scope if (not key or latest[key[:2]] == i)
                and (trust or (key and key[:2] in required))]
        missing = [key for key in owed if security.get(key, 0) <= i]
        if missing or (trust and not scope):
            paths = trust or required[missing[0][:2]]
            label = ", ".join(map(str, paths)) if isinstance(paths, list) else str(paths)
            detail = ""
            if not scope:
                detail = " (invalid review scope)"
            elif missing[0]:
                unit, _, rev = missing[0]
                detail = f" for unit {unit}, increments {','.join(k[1] for k in missing)}, revision {rev or 'unspecified'}"
            blocks.append(f"{sid} reviewed trust-path files ({label}) and no "
                          f"security spawn follows it{detail} in the spawn log (test-first.security-path)")
        elif owed and sid not in log.ambiguous:
            requests = dict.fromkeys(log.rows[security[k]]["spawn_id"] for k in owed)
            print(f"Security requested for {sid} by {', '.join(requests)} (order only; verdict checked separately by cycle.py)")
    return blocks


def report_log(plan: Path, per_increment: bool) -> int:
    log, ledger = read_logs(plan)
    if not log.rows and not log.errors:
        print(f"brief: no spawns logged at {log.path}", file=sys.stderr)
        return 1
    blocks = [f"{log.path.name} {error}; reconcile before attribution" for error in log.errors]
    settled = reconciled(plan, log, ledger)
    for ordinal, (i, r) in enumerate(log.rows.items(), 1):
        sid = r["spawn_id"]
        print(f"- {sid} — produced_by: {r.get('role', NR)} — route: {r.get('route', NR)}"
              + (f" — effort: {r['effort']}" if r.get("effort") else "")
              + (f" — role-emulated ({r['emulated']})" if r.get("emulated") else "")
              + (f" — ambiguous ID, row {ordinal} ({log.path.name} line {i}), task: {r.get('task', NR)!r}"
                 f", unit: {r.get('unit', NR)}, increments: {r.get('increments', NR)}, "
                 f"revision: {r.get('review_revision', NR)}" if sid in log.ambiguous else ""))
    for source in (log, ledger):
        for sid in sorted(source.ambiguous - settled.keys()):
            blocks.append(f"ambiguous spawn_id {sid} in {source.path.name}; check each occurrence's handback, "
                          f"then run brief.py --reconcile {sid} --evidence REF (with the same --plan)")
    for sid, evidence in sorted(settled.items()):
        print(f"- reconciled collision {sid}: {evidence}")
    if log.errors or log.ambiguous or ledger.ambiguous:
        print("Metrics below exclude ambiguous records.")
    blocks.extend(review_blocks(log, settled))
    print("\n".join(metrics_lines(log, ledger)))
    if per_increment:
        print("\n".join(per_increment_lines(log, ledger)))
    for reason in blocks:
        print(f"BLOCK: {reason}", file=sys.stderr)
    return int(bool(blocks))


def main() -> int:
    if "--reconcile" in sys.argv[1:]:
        return reconcile(sys.argv[1:])
    if "--route-check" in sys.argv[1:]:
        return route_check(sys.argv[1:])
    if "--files" in sys.argv[1:]:
        return changed_files(sys.argv[1:])
    if "--direct" in sys.argv[1:]:
        return record_direct(sys.argv[1:])
    if "--tokens-all" in sys.argv[1:]:
        return record_all_tokens(sys.argv[1:])
    if "--tokens" in sys.argv[1:]:
        return record_tokens(sys.argv[1:])
    if "--log" in sys.argv[1:]:
        lp = argparse.ArgumentParser()
        lp.add_argument("--log", action="store_true")
        lp.add_argument("--per-increment", action="store_true")
        lp.add_argument("--plan", default=str(GRAPH / "plans" / "grill.md"))
        args = lp.parse_args()
        return report_log(Path(args.plan), args.per_increment)
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0], allow_abbrev=False)
    ap.add_argument("--role", required=True)
    ap.add_argument("--spawn-id", required=True)
    ap.add_argument("--retry", action="store_true", help="recover an identical brief without issuing a new spawn")
    ap.add_argument("--task", required=True, help="the exact task line the worker routes")
    ap.add_argument("--route", required=True, help="the agent-lint --route line, or the override rationale")
    ap.add_argument("--effort", default="", help="the effort verbatim, instead of --kind")
    ap.add_argument("--kind", default="", help="the task kind of the role's effort row (delegation.effort)")
    ap.add_argument("--label", default="", help="the hardest increment effort label, for a `by label` row")
    ap.add_argument("--charter", action="store_true",
                    help="prepend the role's charter body; Prime Agent only, whose spawn has no agent type (Claude Code, Codex and opencode agent types carry it)")
    ap.add_argument("--part", required=True, help="file holding the task part, or - for stdin")
    ap.add_argument("--out", default="", help="write the brief here and print only a pointer prompt")
    ap.add_argument("--plan", default=str(GRAPH / "plans" / "grill.md"))
    ap.add_argument("--security-path", action="store_true",
                    help="embed the SECURITY PATH block (a RED for a security contract)")
    ap.add_argument("--emulated", default="",
                    help="this spawn runs a generic host type wearing --role; the reason")
    ap.add_argument("--increments", default="", help="the §9 increments of this batch, N[,N]; with --unit")
    ap.add_argument("--unit", default="", help="the unit of work, for the batch-size notice")
    ap.add_argument("--alone", default="", help="a security or concurrency GREEN batched alone: the reason")
    ap.add_argument("--no-increment", default="",
                    help="this brief belongs to no single increment of the governed plan: the reason")
    ap.add_argument("--tester-reason", default="",
                    help="why a tester is needed on an increment with no planned RED")
    ap.add_argument("--reviews-direct", default="", metavar="ID[,ID]",
                    help="reviewer only: direct edit IDs covered by this review")
    ap.add_argument("--revision", default="", help="full reviewed commit ID or exact staged tree ID from git write-tree")
    ap.add_argument("--first-case", type=int, metavar="ITEM",
                    help="before editing, trace this settled Acceptance bullet (1-based) on one ready GREEN")
    a = ap.parse_args()
    if (not re.fullmatch(r"[a-zA-Z0-9_][a-zA-Z0-9._-]*", a.spawn_id)
            or re.fullmatch(r"direct\.[0-9]+", a.spawn_id)):
        ap.error("--spawn-id needs one identifier (letters, digits, dot, underscore or dash); direct.N is reserved")
    if a.increments:
        a.increments = ",".join(re.sub(r"^0+(?=\d)", "", n.strip()) for n in a.increments.split(","))
    if a.first_case is not None and (a.role != "implementer" or a.kind != "increment"
                                     or not re.fullmatch(r"[1-9][0-9]*(?:[a-z][a-z0-9]*)?", a.increments) or a.no_increment):
        ap.error("--first-case needs --role implementer --kind increment and one --increments N --unit U")
    if a.revision and (a.role not in ("reviewer", "security") or not a.increments
                       or not re.fullmatch(r"(?:[0-9a-f]{40}|[0-9a-f]{64})", a.revision)):
        print("brief: --revision needs an independent review role, increments/unit and a 40/64 hex fingerprint", file=sys.stderr)
        return 2
    if bool(a.increments) != bool(a.unit):
        print("brief: --increments and --unit go together", file=sys.stderr)
        return 2
    # In a plan with a readiness floor, an increment's work names its increments, so
    # its cost, rework and review outcome can be read per increment (plan 9.1, WS8).
    # Work that spans a cycle (a test amendment carrying rulings)
    # or belongs to no increment says so.
    if a.role in ("tester", "implementer", "reviewer", "security") and not a.increments \
            and a.kind != "amend" and not a.no_increment.strip() and plan_governed(Path(a.plan)):
        print("brief: this plan has a design readiness floor, so a tester, implementer, reviewer or security "
              "brief names its --increments and --unit; give --no-increment REASON for work that spans none",
              file=sys.stderr)
        return 2
    try:
        header, _ = charter_parts(a.role)
        bootstrap = BOOTSTRAP.read_text(encoding="utf-8")
        part = sys.stdin.read() if a.part == "-" else Path(a.part).read_text(encoding="utf-8")
        graph = (fenced(BOOTSTRAP, "GRAPH DISCIPLINE", bootstrap).replace("{{exact delegated task}}", a.task)
                 .replace("{{role}}", a.role))
        comp = fenced(BOOTSTRAP, "COMPANION", bootstrap)
        comp = re.sub(r"\{\{the protocol phase.*?\}\}", a.route, comp, flags=re.S)
        payload = fenced(HANDBACK, "HANDBACK")
        security = (fenced(CONTROLS, "SECURITY PATH")
                    if a.role == "security" or a.security_path else "")
    except SystemExit as e:
        print(e, file=sys.stderr)
        return 2
    plant = GRAPH.parent.parent
    if a.charter and not (plant / ".prime" / "agent").is_dir() \
            and (any((plant / ".codex/agents").glob("*.toml"))
                 or any(any((plant / d / "agents").glob("*.md")) for d in (".claude", ".opencode"))):
        print("brief: --charter is for Prime Agent, whose spawn has no agent type; on Claude Code, "
              "Codex and opencode the agent type carries the charter in its system prompt", file=sys.stderr)
        return 2
    try:
        effective = effective_charter(a.role) if a.charter else ""
    except SystemExit as e:
        print(e, file=sys.stderr)
        return 2
    if "{{" in graph + comp:
        print("brief: a bootstrap slot this tool does not fill is left in the template", file=sys.stderr)
        return 2
    request = dict(vars(a), retry=False, part=part, plan=str(Path(a.plan).resolve()),
                   out=str(Path(a.out).absolute()) if a.out else "")
    reviewed = changed_paths(plant, a.task + "\n" + part) if a.role == "reviewer" else []
    direct = {}
    if a.reviews_direct:
        log, tokens = read_logs(Path(a.plan))
        settled = reconciled(Path(a.plan), log, tokens)
        logged = {sid: [r] for sid, r in log.unique.items() if r.get("direct")}
        for r in log.rows.values():   # a reconciled collision: review every direct edit under it
            if r.get("direct") and r["spawn_id"] in log.ambiguous and r["spawn_id"] in settled:
                logged.setdefault(r["spawn_id"], []).append(r)
        for key in a.reviews_direct.split(","):
            key = key.strip()
            if key in log.ambiguous and key not in settled:
                raise LogError(f"ambiguous direct ID {key}; reconcile before review")
            if a.role != "reviewer" or key not in logged or key in direct:
                print("brief: --reviews-direct requires a reviewer and distinct logged direct IDs", file=sys.stderr)
                return 2
            direct[key] = logged[key]
        reviewed = sorted(set(reviewed).union(r["file"] for rows in direct.values() for r in rows))
    declared = trust_kind(a.role, a.kind)
    trust, scoped_trust, review_trust = [], {}, []
    merged = []
    try:
        design, consequential, design_trust, cycle = governed_dispatch(
            Path(a.plan), a.unit, a.increments, a.role, a.kind, a.alone, a.security_path, a.first_case,
            retry_id=a.spawn_id if a.retry else "")
        sheet = a.increments and a.unit and a.role in ("tester", "implementer", "reviewer", "security")
        if sheet and cycle is None:
            try:
                cycle = _load("cypress_cycle", "cycle.py").Cycle(Path(a.plan), a.unit)
            except Exception:
                pass  # Advisory projection and batch notice keep their existing fallbacks.
        if a.role == "reviewer":
            reviewed, trust, scoped_trust, review_trust = review_evidence(a, reviewed, direct, cycle, declared)
            if review_trust:
                print(f"brief: SECURITY PASS REQUIRED after this review: {', '.join(review_trust)}", file=sys.stderr)
        if a.first_case is not None and not design:
            raise SystemExit("brief: --first-case requires a governed plan increment")
        if design_trust:
            a.security_path = True
            security = security or fenced(CONTROLS, "SECURITY PATH")
        if a.kind == "merged":
            if a.role != "implementer" or not a.increments:
                raise SystemExit("brief: --kind merged reads --increments and --unit, for --role implementer "
                                 "(tiers.execution-paths)")
            try:
                owed, hardest, cites = who_writes_the_test(Path(a.plan), a.increments, a.security_path, cycle=cycle, alone=a.alone)
            except (OSError, ValueError, ImportError) as e:
                raise SystemExit(f"brief: --kind merged cannot read the plan {a.plan}: {e}")
            # an increment that cites no §10 test owes no test, so no tester, whatever
            # its label, path or wording (test-first.proportionate-checks)
            if not cites:
                raise SystemExit(f"brief: increments {a.increments} cite no §10 test; brief the GREEN "
                                 f"with --kind increment")
            if owed:
                s = "s" if "," in a.increments else ""
                raise SystemExit(f"brief: increment{s} {a.increments} owe{'' if s else 's'} a tester RED spawn: "
                                 f"{'; '.join(owed)}; compose --role tester (delegation.effort-scale)")
            merged = [x.strip() for x in a.increments.split(",") if x.strip()]
            if not a.effort:
                a.effort = derive_effort(a.role, "increment", a.label or hardest, False, [], header) \
                    .replace(f"{a.role} increment", f"{a.role} merged", 1)
        elif a.role == "tester" and a.kind == "findings":
            raise SystemExit("brief: a finding alone creates no test: brief its fix (--role implementer --kind fix, or trust,fix "
                             "with --security-path); a probe the security pass left failing is its proof")
        elif a.role == "tester" and a.increments:
            try:
                owed, _h, cites = who_writes_the_test(Path(a.plan), a.increments, a.security_path, cycle=cycle, alone=a.alone)
            except (Exception, SystemExit):  # a notice never blocks a tester brief
                owed, cites = ["unread"], []
            if not cites and owed != ["unread"] and a.kind in ("", "red", "red-trust") and not a.tester_reason.strip():
                raise SystemExit(f"brief: increments {a.increments} cite no §10 test, so no RED writer is owed "
                                 f"(test-first.proportionate-checks); brief the GREEN with --kind increment, or give "
                                 f"--tester-reason for a tester duty that is not RED writing")
            if cites and not owed:
                s = "s" if "," in a.increments else ""
                print(f"brief: increment{s} {a.increments} permits --kind merged for mechanical work; "
                      "independent tester selected", file=sys.stderr)
        if not a.effort:
            a.effort = derive_effort(a.role, a.kind, a.label, a.security_path, review_trust, header)
        if consequential and a.role == "implementer":
            # This floor applies even when the caller supplied a low label or
            # a light repair kind. Keep the existing medium implementer cap.
            a.effort = "medium (consequential design; capped at medium)"
    except SystemExit as e:
        print(e, file=sys.stderr)
        return 2
    if a.effort:
        print(f"effort: {a.effort} — pass it as this spawn's effort", file=sys.stderr)
    # A review keeps its definition's class unless the tools establish it is off every
    # trust path: the paths it covers are known, the plant marks its trust paths, and
    # the claims were read and name none. Any doubt keeps the stronger class.
    cheaper_ok = not (review_trust or a.security_path)
    if a.role == "reviewer" and cheaper_ok:
        try:
            cheaper_ok = bool(reviewed) and not trust_reasons({0: reviewed})
        except Exception:
            cheaper_ok = False
    model = derive_class(a.role, PICKED[0], header) if PICKED[0] and cheaper_ok else ""
    if model:
        print(f"model: {model} — pass it as this spawn's model", file=sys.stderr)
    out = [f"You are `{a.role}`, a CYPRESS specialist. spawn_id: {a.spawn_id}",
           f"Task line (route exactly this): {a.task}"]
    if a.effort:
        out.append(f"Effort: {a.effort}")
    if model:
        out.append(f"Model: {model}")
    if a.charter:
        out += ["", "## Your charter", "", effective]
    out += ["", "```", graph.rstrip("\n"), "```", "", "```", comp.rstrip("\n"), "```"]
    routed, warn_coverage = precompute_route(a.task, a.role)
    # The log lives beside the plan. A worker using the default log for a nested
    # plan would discard a current route. Never interpolate a multiline/code fence.
    plan = Path(a.plan)
    plan_arg = ""
    if spawn_log(plan).absolute() != spawn_log(GRAPH / "plans" / "grill.md"):
        if any(c in a.plan for c in "\r\n`"):
            routed = None
        else:
            plan_arg = " --plan " + shlex.quote(a.plan)
    if routed:
        route_block = (fenced(BOOTSTRAP, "ROUTE", bootstrap).replace("{{fingerprint}}", routed[0])
                       .replace("{{load}}", ", ".join(routed[1])).replace("{{role}}", a.role + plan_arg))
        out += ["", "```", route_block.rstrip("\n"), "```"]
    if security:
        out += ["", "```", security.rstrip("\n"), "```"]
    out += ["", "## Task", "", part.rstrip("\n"), "",
            "## Handback (fill these fields; the rules are in docs/graph/templates/prompts/handback-payload.md)",
            "", "```", payload.rstrip("\n"), "```"]
    if direct:
        out.append("Review each direct edit independently. Return a verdict and evidence per ID.")
        out.extend(f"- {key}: {r['file']} — {r['task']}" for key, rows in direct.items() for r in rows)
    if merged:
        out += ["", "## One spawn: the test first, then the code", "",
                f"- write the test increment {', '.join(map(str, cites))} cites and see it fail for the right "
                f"reason before any code (tiers.execution-paths)",
                "- then write the code that turns it green; the reviewer stays a separate spawn",
                "- in the report body, record both observations: the failing run and the passing run"]
    if a.revision:
        out += ["", f"Review only {a.revision}. Return accepted or blocked per increment with each blocking "
                "cause (ORIGIN:KEY). The session runs `cycle.py record-review`. Recheck later changes separately."]
    if design:
        out += ["", "## Reconciled design basis (verify against actual paths before editing)", ""]
        for n, risk, digest, basis, evidence, challenge, leaves in design:
            out.append(f"- increment {n}: {risk}; design {digest}"
                       + (f" (visual design: {leaves})" if leaves else "") + f"; {basis}; reconciled: {evidence}"
                       + (f"; independent challenge: {challenge}" if challenge else ""))
        out.append("Apply the relevant acceptance standard before handback; hold a consequential contradiction, not unrelated work.")
    out += ["", "## Running checks (delegation.tip-cadence)", "", RUN_LINES.get(a.role, RUN_LINES[""])]
    if a.role in ("tester", "implementer"):
        out += ["", "## Tests to write (test-first.budget)", "", test_order(Path(a.plan), a, merged, cycle)]
    if a.unit and a.role in ("implementer", "tester") and (Path(a.plan).parent / a.unit / "evidence.jsonl").is_file():
        out += ["", "## Check reuse", "",
                "Use `cycle.py gate N` or `precheck N` for gates. Rerun on hidden input or environment changes. "
                f"Other checks: `python3 docs/graph/cycle.py evidence check --unit {a.unit} --command CMD "
                "--tree --not-by implementer`. Cite only `reuse`. Exclude the actual author for independent checks."]
    owed = evidence_owed(plan, a.increments, cycle) if a.increments else []
    if sheet:
        out += build_sheet_section(plan, a.unit, a.increments, a.role, cycle, a.first_case, handback=owed)
    if owed:
        out += ["", "## Evidence this hand-back owes (its run and review contracts)", ""]
        out.extend(HANDBACK_LINES[k].format(n=n, value=v) for n, k, v in owed)
    if warn_coverage:
        print("brief: the task line routes no expertise.* or subsystem.* node; name the files it "
              "touches or their stack in --task, so the worker loads that expertise "
              "(graph-session-bootstrap.md, Stack expertise)", file=sys.stderr)
    notice = ""
    if a.increments and not (a.retry or a.alone or a.security_path or a.role == "security"):
        notice = batch_notice(Path(a.plan), a.unit, a.increments, cycle)
        if notice:
            print(f"brief: {notice}", file=sys.stderr)
        if notice.startswith("batch notice skipped"):
            notice = ""
    rec = {"spawn_id": a.spawn_id, "role": a.role, "task": a.task, "route": a.route,
           "effort": a.effort, "emulated": a.emulated, "trust": trust,
           "brief": a.out}
    if direct:
        rec["reviews_direct"] = list(direct)
    if a.kind or a.increments:
        rec["kind"] = a.kind  # A cycle-wide amendment is still rework.
    if a.increments:
        # Keep the numeric JSON contract while preserving lettered IDs verbatim.
        ids = (x.strip() for x in a.increments.split(","))
        rec.update(unit=a.unit, increments=[int(n) if n.isdecimal() else n for n in ids if n])
        if a.role in ("implementer", "tester"):   # the lane baseline cycle.py precheck bounds its scope by
            if hasattr(cycle, "child_baseline") and (baseline := cycle.child_baseline(rec["increments"])):
                rec.update(baseline)
            else:
                try:
                    head = subprocess.run(["git", "-C", str(plant), "rev-parse", "HEAD"], capture_output=True, text=True, timeout=30)
                    dirty = changed_paths(plant, "")
                    if head.returncode == 0:
                        rec["base_head"], rec["base_dirty"] = head.stdout.strip(), dirty
                except (OSError, subprocess.SubprocessError):
                    pass
    if a.revision:
        rec["review_revision"] = a.revision
        if cycle is not None:
            try:
                binding = {n: value for n in a.increments.split(",")
                           if n in cycle.order and (value := cycle._review_inputs(n))}
            except Exception as exc:
                raise LogError(f"cannot bind reviewed RED evidence: {exc}") from exc
            if binding:
                rec["review_inputs"] = binding
            try:
                trees = {n: value for n in a.increments.split(",")
                         if n in cycle.order and (value := cycle.review_candidate(n, a.revision))}
            except Exception as exc:
                raise LogError(f"cannot bind reviewed tree: {exc}") from exc
            if trees:
                rec["review_trees"] = trees
    if a.first_case:
        rec["first_case"] = a.first_case
    if a.security_path or declared:
        rec["security_path"] = True
    if scoped_trust:
        rec["trust_by_increment"] = scoped_trust
    if design:
        rec["design"] = {str(n): digest for n, _risk, digest, *_ in design}
    if (a.role == "implementer" and a.kind == "increment" and not a.first_case and "," in a.increments
            and a.spawn_id and hasattr(cycle, "offer_group") and (basis := group_offer(cycle, rec, a.retry))):
        rec["precheck_basis"] = basis
        ids = ",".join(map(str, rec["increments"]))
        out += ["", f"Before handback: `python3 docs/graph/cycle.py precheck {ids} --unit {shlex.quote(a.unit)}"
                f" --spawn {shlex.quote(a.spawn_id)} --by implementer{cycle.plan_flag()}`. "
                "Add `--rerun` for hidden inputs. Answer each row separately."]
    if notice:
        rec["notice"] = notice
    if merged:
        rec["merged"] = rec["increments"]
    if routed:
        rec["route_fp"], rec["route_load"] = routed
    body = "\n".join(out) + "\n"
    # The log and output file themselves can change git status and readiness.
    # A retry keeps the original lane baseline and logged batch notice.
    composition = json.dumps([request, body], sort_keys=True).encode()
    rec["composition_sha256"] = hashlib.sha256(composition).hexdigest()
    record_spawn(plan, rec, body, a.retry, expected_rows=len(cycle.spawns) if design else None,
                 decision=cycle if design else None)
    if a.out:
        dest = Path(a.out)
        print(f"You are `{a.role}`, a CYPRESS specialist. spawn_id: {a.spawn_id}\n"
              f"Read your brief at {dest} whole before anything else and follow it: it holds\n"
              f"your task line, the graph discipline and the handback contract.")
        return 0
    print(body, end="")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (LogError, OSError) as e:
        print(f"brief: {e}", file=sys.stderr)
        sys.exit(2)
