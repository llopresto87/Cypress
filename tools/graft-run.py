#!/usr/bin/env python3
"""graft-run: the mechanical half of a graft, run on a stage, in one command.

A graft's Phase 7 gate table has mechanical rows (a command decides) and
judgment rows (a named judge decides). The mechanical rows, and the steps that
feed them, were rebuilt by hand on every graft. This tool does them, so a
steward reads the result instead of working the procedure out again. It does
not replace the steward's ratification, and it runs no judgment gate.

WHAT IT DOES, IN ORDER

  1. copies the plant into <stage>/<plant name> (.git included; a symlink is
     copied as a link, never followed)
  2. graft-ledger.py on the copy, before anything is written: the base and the
     three-way table (ledger.txt). Survey project records with graft-shapes.py
     before and after placement. Keep both proposals and block on any change.
  3. install.sh in the copy, once, for the adapters the stamp's `tools` names
     (or --tools, see below), with --symlink only when the plant's placed protocols are links already;
     the whole output is captured (install.log), because the re-created notice
     and the source index build report the installer prints last are printed
     once and stored nowhere else
  4. graft-graph-engine.py on the copy's three engines, each keeping its config
  5. graft-audit.py over this run's backups, with --tokens derived from the
     plant (its root directory's name, its own node ids, the stamp's `seed`
     value), the three --engine pairs, and --base with the base graft-ledger
     printed (the stamped version's tag, or the commit inferred by content
     lineage); then --unfilled, which only reports
  6. growth-audit.py --plan --after-graft on the copy, then its lint, whose output
     (coverage.txt) holds the source index build report after the verdicts,
     advice and never a gate row
  7. the copy's own grill-lint.py and spec-lint.py, before step 3 with the
     plant's engines and here with the seed's, so the plans row names each
     defect the upgrade raised over plans the plant already had; then
     the copy's own graph-lint.py (and a representative --plan), agent-lint.py
     --lint and --eval, and status-register.py, where each is installed; then
     install.sh <host> --check once per adapter, which runs each wired context
     hook and names each harness entry with no graph home (RETIRED, ORPHAN)
     and each retired seed graph node, and each plant role adaptation the
     running seed cannot compose (ADAPTATION: an orphaned target, a collision,
     a broken reference, an unsupported format), which blocks the routes row
     and is left as the plant wrote it for the owner to repair; the routes row ties the graph-lint
     errors a RETIRED node causes to it, and still blocks on them; then, in the
     graft that brings the worth check to a plant with no baseline, the copy's
     worth-check.py --write-baseline once, printed as `worth: baseline holds N
     tests` (a baseline the plant has is left as it is)
  8. prints the judgment items before the table, each for the steward to settle
     and put to the owner as a numbered decision in Phase 8: the copy's own
     graph-lint.py --trust-unsettled names each crosscut node with no `trust:`
     field and each `trust: true` crosscut that claims no path, and, where the
     plant already had the check, its worth-check.py --json names the tests it
     flags that the baseline does not hold
  9. prints the gate table: one line per row of the Phase 7 table in
     protocols/graft.md, in its order, as the graft record's integrity-gate
     block gives it: `<gate id>: PASS / BLOCK / N-A — <evidence>`. A judgment
     row says `not run` and names its judge. A row this tool has no check for
     says BLOCK, never PASS.

Every tool's full output is kept under <stage>/graft-run-logs/.

WHAT IT NEVER DOES

It never writes inside the plant root: a stage inside the plant, or reached
through a symlink that lands inside it, is refused before anything is written,
and so is a stage that holds the plant or sits inside the seed. It runs no Git
command in the plant (the copy's status is read from the copy's own .git), and
the seed is only read. A symlink in the plant that resolves into the plant
itself would let a write in the copy land in the plant, so the run stops at
the copy when it finds one. It removes no test, and it converts no plant spec:
tools/spec-convert.py runs only when the steward starts it.

Usage:
  graft-run.py <plant-root> <seed-root> --stage <dir> [--tools <a,b,...>]
               [--exclude <rel>]...
--exclude names a plant path (worktree scratch, say) that step 1 leaves out of
the copy and its link scan; the report lists it. Nothing else is left out. It
refuses a path the graft reads or the install writes (the graph, the stamp, the
kernel files, the harness directories, .claude/worktrees excepted).
The stage must not exist yet, or be an empty directory. The plant stamp's
`tools` names the adapters to re-install. --tools overrides placement only.
Verification covers every host recorded after placement. With a missing stamp
or no `tools` key the run infers the adapters from the projections the plant
carries (.claude/agents/ for claude-code, .github/agents/ for github-copilot,
and so on), prints them with the --tools line that confirms them, and stops
before writing anything. The steward confirms by re-running with that line.
Exit 0 when every mechanical gate is PASS or N-A; 1 when a gate BLOCKs or a
step could not run; 2 on a malformed command line or a refused stage.
Dependency-free.
"""
import hashlib
import io
import json
import os
import re
import shutil
import runpy
import stat
import subprocess
import sys
import time
from contextlib import redirect_stdout
from pathlib import Path

# graft-audit.py owns the machinery map and loads the shared walk; neither is
# a package to import from, so both come from beside this file.
import importlib.util as _ilu
sys.dont_write_bytecode = True  # nothing lands in the seed's tools/ either
_ga_spec = _ilu.spec_from_file_location(
    "cypress_graft_audit", Path(__file__).resolve().parent / "graft-audit.py")
graft_audit = _ilu.module_from_spec(_ga_spec)
_ga_spec.loader.exec_module(graft_audit)
plant_walk = graft_audit.plant_walk

GRAPH_HOME = graft_audit.GRAPH_HOME
STAMP_REL = plant_walk.STAMP_REL
ENGINE_FILES = graft_audit.ENGINE_FILES
LOGS = "graft-run-logs"
# the Phase 7 table's rows: | `graft.gate.<id>` | asserts | command | on failure | class |
GATE_ROW = re.compile(r"^\| `(graft\.gate\.[a-z-]+)` \|(.*)\| (hard|soft|detective|judgment) \|\s*$")
JUDGE = re.compile(r"Judge: ([^|]+?)\s*\|")
KERNEL_BACKUPS = ("CLAUDE.md", "AGENTS.md", ".github/copilot-instructions.md")
ADOPTED = f"{GRAPH_HOME}/plans/adopted-instructions.md"
PLAN_TASK = "graft the new seed onto this plant and run its integrity gates"
# graft-ledger.py's row: `  <CLASS>  <plant path>  <- <seed path>`
LEDGER_ROW = re.compile(r"^  ([A-Z-]+) +(\S+)  <- (\S+)$", re.M)
DIVERGED = ("KEEP-PLANT", "MERGE")
WORTH_BASELINE = "worth-baseline.txt"   # plant state beside docs/graph/worth-check.py
COPY_ATTEMPTS = 3            # copies of the plant tried while Git's own maintenance repacks it (copy_tree)
MAINTENANCE_WAIT = 30        # seconds copy_tree waits for that maintenance's lock to clear


def parse_args(argv):
    pos, opts = [], {"stage": None, "tools": None}
    exclude = []
    i = 0
    while i < len(argv):
        a = argv[i]
        if a in ("--help", "-h"):
            print(__doc__)
            sys.exit(0)
        if a in ("--stage", "--tools", "--exclude"):
            if i + 1 >= len(argv) or argv[i + 1].startswith("-"):
                print(f"  !! {a} needs a value")
                sys.exit(2)
            if a == "--exclude":
                exclude.append(argv[i + 1])
            else:
                opts[a[2:]] = argv[i + 1]
            i += 2
            continue
        if a.startswith("--stage=") or a.startswith("--tools="):
            key, _, val = a[2:].partition("=")
            opts[key] = val
        elif a.startswith("--exclude="):
            exclude.append(a.partition("=")[2])
        elif a.startswith("-"):
            print(f"  !! unknown option {a}")
            sys.exit(2)
        else:
            pos.append(a)
        i += 1
    stage = opts["stage"]
    if len(pos) != 2 or not stage:
        print("  !! want <plant-root> <seed-root> --stage <dir> [--tools <a,b,...>] [--exclude <rel>]...")
        sys.exit(2)
    tools = None
    if opts["tools"] is not None:
        tools = [x for x in re.split(r"[,\s]+", opts["tools"]) if x]
        unknown = [x for x in tools if x not in ADAPTER_PROJECTIONS]
        if not tools or unknown:
            print(f"  !! --tools wants adapter names from {', '.join(ADAPTER_PROJECTIONS)}; "
                  f"got {opts['tools']!r}")
            sys.exit(2)
    return Path(pos[0]), Path(pos[1]), Path(stage), tools, exclude


# The projection each adapter leaves in a plant: the directory install.sh
# projects the roster into (install.sh adapter_dirs), so its presence says
# the adapter was installed. A stamp older than the `tools` key is read
# through these.
ADAPTER_PROJECTIONS = {
    "claude-code": ".claude/agents",
    "opencode": ".opencode/agents",
    "codex": graft_audit.CODEX_AGENTS.rstrip("/"),
    "github-copilot": ".github/agents",
    "prime-agent": ".prime/agent/agents",
}


def infer_adapters(plant: Path) -> list:
    """[(adapter, projection dir)] for every adapter whose projection the plant
    carries as a real directory of this plant (a symlink is another tree)."""
    found = []
    for name, sub in ADAPTER_PROJECTIONS.items():
        if name == "codex":
            entries = graft_audit.codex_agent_files(plant)
        else:
            entries = (p for p in plant_walk.files(plant, sub, "*.md")
                       if p.parent == plant / sub and p.is_file())
        if next(entries, None) is not None:
            found.append((name, sub))
    return found


def within(path: str, root: str) -> bool:
    """True when `path` is `root` or below it, by path components (a sibling
    whose name extends the root's is not below it)."""
    try:
        return os.path.commonpath([path, root]) == root
    except ValueError:  # different drives
        return False


def same_or_below(stage: str, root: str) -> bool:
    """`within` on resolved paths, and on file identity for every existing
    ancestor of the stage, so a case-insensitive or bind-mounted spelling of
    the root is caught as well."""
    if within(stage, root):
        return True
    p = Path(stage)
    for anc in (p, *p.parents):
        try:
            if anc.exists() and os.path.samefile(anc, root):
                return True
        except OSError:
            continue
    return False


def refuse_stage(plant: str, seed: str, stage: str):
    """The reason this stage is refused, or None. Paths are resolved."""
    if same_or_below(stage, plant):
        return f"the stage {stage} is inside the plant {plant}; a graft run never writes inside the plant root"
    if within(plant, stage):
        return f"the stage {stage} holds the plant {plant}; the stage must sit outside it"
    if same_or_below(stage, seed):
        return f"the stage {stage} is inside the seed {seed}; the seed is only read"
    if os.path.lexists(stage):
        if not os.path.isdir(stage) or os.listdir(stage):
            return f"the stage {stage} exists and is not an empty directory; name a new one"
    return None


# What a graft reads or the install writes, from the plant root. Leaving any of
# it out of the copy would rehearse another plant.
READ_BY_A_GRAFT = (GRAPH_HOME, STAMP_REL, *KERNEL_BACKUPS, ".claude", ".codex", ".opencode",
                   ".github", ".prime", ".agents", "opencode.json")
WORKTREES = ".claude/worktrees"   # scratch under a harness directory


def resolve_route(path: Path):
    """(every link the filesystem follows to reach `path`, where it arrives)."""
    links, todo, here = [], list(path.parts[1:]), Path(path.anchor)
    while todo:
        part = todo.pop(0)
        step = here.parent if part == ".." else here / part
        if step.is_symlink() and len(links) < 40:
            links.append(step)
            target = Path(os.readlink(step))
            if target.is_absolute():
                here, todo = Path(target.anchor), list(target.parts[1:]) + todo
            else:
                todo = list(target.parts) + todo
        else:
            here = step
    return links, here


def refuse_exclude(plant: Path, rel: str):
    """The reason this --exclude is refused, or None. Paths are compared as the
    filesystem resolves them, links under a protected directory included."""
    p = Path(rel)
    if p.is_absolute() or ".." in p.parts or not p.parts:
        return f"--exclude {rel}: want a path inside the plant, relative to its root"
    # spelled as the directory entries are: the copy matches names exactly
    at = plant
    for part in p.parts:
        if not at.is_dir() or part not in os.listdir(at):
            return f"--exclude {rel}: the plant has no such path"
        at = at / part
    plant = Path(os.path.realpath(plant))
    out = Path(os.path.realpath((plant / p).parent)) / p.name    # the entry the copy omits
    scratch = within(str(out), str(plant / WORKTREES))
    seen, todo = set(), [(plant / k, k) for k in READ_BY_A_GRAFT]
    while todo:
        path, kept = todo.pop()
        links, end = resolve_route(path)
        holds = [str(x) for x in links + [end]]
        if (any(within(h, str(out)) for h in holds)
                or (within(str(out), str(end)) and not (scratch and kept == ".claude"))):
            return f"--exclude {rel}: it would leave {kept}, or part of it, out of the rehearsal"
        if str(end) not in seen and end.is_dir():
            seen.add(str(end))
            todo += [(c, kept) for c in end.iterdir()
                     if (c.is_symlink() or c.is_dir()) and c != plant / WORKTREES]
    return None


def read_stamp(root: Path) -> dict:
    try:
        data = json.loads((root / STAMP_REL).read_text())
    except (OSError, ValueError):
        return {}
    return data if isinstance(data, dict) else {}


def gate_rows(seed: Path):
    """[(gate id, class, judge)] from the seed's Phase 7 table, in its order."""
    rows = []
    try:
        lines = (seed / "protocols/graft.md").read_text().splitlines()
    except OSError:
        return rows
    for line in lines:
        m = GATE_ROW.match(line)
        if m:
            j = JUDGE.search(line)
            rows.append((m.group(1), m.group(3), j.group(1).strip() if j else "not named"))
    return rows


def copy_tree(src: Path, dst: Path, exclude=()):
    """The plant, byte for byte: links stay links, and anything that is not a
    regular file (a socket, a fifo) is skipped, because opening one blocks.

    A commit in the plant may leave Git's detached auto-maintenance running
    (`git maintenance run --auto --detach`, a geometric repack since Git 2.5x),
    which packs the loose objects and deletes them while the copy walks
    `.git/objects`. When every copy error is a file under the plant's `.git`
    that vanished, the copy waits for Git's maintenance lock to clear and is
    made again from scratch, at most COPY_ATTEMPTS times; any other error, or
    the last attempt's, is raised."""
    def copy(s, d):
        if stat.S_ISREG(os.lstat(s).st_mode):
            shutil.copy2(s, d)
    def ignore(d, names):
        base = Path(d).relative_to(src)
        return [n for n in names if (base / n).as_posix() in exclude]
    git_dir = os.path.join(str(src), ".git") + os.sep
    for attempt in range(1, COPY_ATTEMPTS + 1):
        try:
            shutil.copytree(src, dst, symlinks=True, copy_function=copy, ignore=ignore)
            return
        except shutil.Error as e:
            errors = e.args[0] if e.args and isinstance(e.args[0], list) else []
            vanished = errors and all(isinstance(x, tuple) and len(x) == 3 and str(x[0]).startswith(git_dir)
                                      and "No such file or directory" in str(x[2]) for x in errors)
            if not vanished or attempt == COPY_ATTEMPTS:
                raise
        shutil.rmtree(dst)
        wait_for_git_maintenance(Path(git_dir))


def wait_for_git_maintenance(git_dir: Path):
    """Return once no Git maintenance or gc lock is held in `git_dir`, or after
    MAINTENANCE_WAIT seconds."""
    locks = [git_dir / "objects" / "maintenance.lock", git_dir / "gc.pid", git_dir / "gc.log.lock"]
    deadline = time.monotonic() + MAINTENANCE_WAIT
    time.sleep(0.2)
    while any(p.exists() for p in locks) and time.monotonic() < deadline:
        time.sleep(0.2)


def links_into(tree: Path, root: str) -> list:
    """Symlinks under `tree` whose target resolves inside `root`."""
    hits = []
    for d, dirs, files in os.walk(tree):
        for n in dirs + files:
            p = os.path.join(d, n)
            if os.path.islink(p) and within(os.path.realpath(p), root):
                hits.append(os.path.relpath(p, tree))
    return sorted(hits)


class Run:
    """The stage, its copy of the plant, and one log file per step."""

    def __init__(self, seed: Path, stage: Path, copy: Path):
        self.seed, self.stage, self.copy = seed, stage, copy
        self.logs = stage / LOGS
        self.env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1", GIT_OPTIONAL_LOCKS="0",
                        GIT_CEILING_DIRECTORIES=str(stage))

    def sh(self, name: str, cmd, cwd=None):
        """Run `cmd`, keep its whole output in <logs>/<name>, return (rc, text)."""
        try:
            r = subprocess.run([str(c) for c in cmd], cwd=str(cwd or self.copy), env=self.env,
                               stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                               stderr=subprocess.STDOUT)
            rc, out = r.returncode, r.stdout.decode(errors="replace")
        except OSError as e:
            rc, out = 127, f"could not run {cmd[0]}: {e}\n"
        with open(self.logs / name, "a") as f:
            f.write(f"$ {' '.join(str(c) for c in cmd)}\n{out}(exit {rc})\n\n")
        return rc, out

    def tool(self, name: str, script: str, *args):
        return self.sh(name, [sys.executable, self.seed / "tools" / script, *args])

    def git(self, *args):
        """A Git query in the COPY, through its own .git directory only."""
        gd = self.copy / ".git"
        if not gd.is_dir() or gd.is_symlink():
            return None
        try:
            r = subprocess.run(["git", f"--git-dir={gd}", f"--work-tree={self.copy}", *args],
                               cwd=str(self.copy), env=self.env, stdin=subprocess.DEVNULL,
                               capture_output=True, text=True)
        except OSError:
            return None
        return r.stdout if r.returncode == 0 else None


def rel(path: Path, root: Path) -> str:
    return path.relative_to(root).as_posix()


def bak_stamps(root: Path) -> dict:
    """{backup path: its stamp} for this plant's backups (plant_walk's edge)."""
    return {rel(p, root): graft_audit.bak_stamp(p) for p in plant_walk.files(root, pattern="*.bak-*")}


def common_prefix(stamps) -> str:
    s = sorted(stamps)
    a, b = s[0], s[-1]
    n = 0
    while n < min(len(a), len(b)) and a[n] == b[n]:
        n += 1
    return a[:n]


def node_ids(root: Path, pattern="*.md"):
    ids = set()
    for f in root.rglob(pattern) if root.is_dir() else ():
        v = graft_audit._fm_value(graft_audit._frontmatter(f), "id")
        if v:
            ids.add(v)
    return ids


def derive_tokens(copy: Path, seed: Path, stamp: dict) -> list:
    """The plant's own vocabulary: its root directory's name, the ids of the
    nodes it authored (a seed-shipped id, scaffold or machinery, is the seed's
    word and not the plant's), and the stamp's `seed` value."""
    seed_ids = set()
    for sub in ("templates", "protocols", "core", "agents", "skills"):
        seed_ids |= node_ids(seed / sub)
    own = set()
    for f in plant_walk.files(copy, GRAPH_HOME, "*.md"):
        r = rel(f, copy)
        if graft_audit.is_seed_owned_graph_path(r) or graft_audit.BAK_STAMP.search(f.name):
            continue
        v = graft_audit._fm_value(graft_audit._frontmatter(f), "id")
        if v and v not in seed_ids and re.fullmatch(r"[\w.-]+", v):
            own.add(v)
    toks = [copy.name] + sorted(own)
    if str(stamp.get("seed") or "").strip():
        toks.append(str(stamp["seed"]).strip())
    out = []
    for t in toks:
        if t and "," not in t and t not in out:
            out.append(t)
    return out


def is_machinery(r: str, seed: Path) -> bool:
    """A path a graft's installer, engine tool or coverage plan may change: the
    installer's state, a mapped seed source, a generated view, a projection of
    a plant node, the instruction ledger (its own gate). index.md is not here:
    the rootstock row reads its diff by name."""
    if r.startswith(".cypress/") or r == ADOPTED:
        return True
    if graft_audit.is_seed_owned_graph_path(r):
        return True
    if graft_audit.seed_source_for(r, seed) is not None or graft_audit.generator_for(r, seed) is not None:
        return True
    if r in graft_audit.GENERATED_FILES or r.startswith(graft_audit.GENERATED_VIEWS):
        return True
    return graft_audit.projected_sub(r) is not None


def porcelain(run: Run):
    """{path: (status, content hash)} of the copy's tracked changes, or None
    when the copy is not a Git work tree of its own."""
    out = run.git("status", "--porcelain", "-z", "--untracked-files=no")
    if out is None:
        return None
    entries, parts, i = {}, out.split("\0"), 0
    while i < len(parts):
        e = parts[i]
        i += 1
        if len(e) < 4:
            continue
        code, path = e[:2], e[3:]
        if code[0] in "RC":
            i += 1  # the rename's source follows
        f = run.copy / path
        try:
            h = hashlib.sha256(f.read_bytes()).hexdigest() if f.is_file() else None
        except OSError:
            h = None
        entries[path] = (code, h)
    return entries


def line_of(text: str, pattern: str) -> str:
    for l in text.splitlines():
        if re.search(pattern, l):
            return l.strip()
    return ""


def main() -> int:
    plant_arg, seed_arg, stage_arg, tools_arg, exclude_arg = parse_args(sys.argv[1:])
    plant, seed = Path(os.path.realpath(plant_arg)), Path(os.path.realpath(seed_arg))
    stage = Path(os.path.realpath(stage_arg))
    if not plant.is_dir():
        print(f"  !! {plant_arg} is not a directory: not a plant root")
        return 2
    if not ((seed / "install.sh").is_file() and (seed / "manifest.json").is_file()
            and (seed / "protocols/graft.md").is_file()):
        print(f"  !! {seed_arg} has no install.sh, manifest.json and protocols/graft.md: not a seed checkout")
        return 2
    if plant == seed:
        print(f"  !! the plant and the seed are the same directory ({plant}); refusing")
        return 2
    exclude = {Path(x).as_posix() for x in exclude_arg}
    why = refuse_stage(str(plant), str(seed), str(stage)) or next(
        filter(None, (refuse_exclude(plant, x) for x in exclude_arg)), None)
    if why:
        print(f"  !! refused: {why}")
        return 2
    stamp = read_stamp(plant)
    adapters = tools_arg or str(stamp.get("tools") or "").split()
    if not adapters:
        inferred = infer_adapters(plant)
        print(f"  !! the plant's {STAMP_REL} names no adapters under `tools` (a stamp older "
              f"than that key), so the adapters to re-install need your confirmation")
        if not inferred:
            print("     no adapter projection was found either; name the adapters the plant "
                  "uses with --tools <a,b,...> and run again")
            return 1
        print("     inferred from the projections the plant carries:")
        for name, sub in inferred:
            print(f"       {name}  ({sub}/)")
        print(f"     confirm by running again with --tools={','.join(n for n, _ in inferred)}; "
              f"nothing was written")
        return 1
    gates = gate_rows(seed)
    if not gates:
        print("  !! no gate rows found in the seed's protocols/graft.md Phase 7 table")
        return 1

    # 1. the stage and its copy; nothing below this line reads the plant again
    copy = stage / (plant.name if plant.name != LOGS else plant.name + "-plant")
    stage.mkdir(parents=True, exist_ok=True)
    run = Run(seed, stage, copy)
    run.logs.mkdir()
    copy_tree(plant, copy, exclude)
    print(f"graft-run: plant {plant}")
    print(f"graft-run: seed {seed}")
    print(f"graft-run: stage copy {copy} (logs in {run.logs})")
    if exclude:
        print(f"graft-run: excluded from the stage copy (--exclude): {', '.join(sorted(exclude))}")
    escaping = links_into(copy, str(plant))
    if escaping:
        print(f"  !! {len(escaping)} symlink(s) in the plant resolve into the plant itself, so a "
              f"write in the copy would land in the plant; stopped before any write:")
        for e in escaping[:20]:
            print(f"       {e}")
        return 1

    before = porcelain(run)
    stamps_before = bak_stamps(copy)
    agents_dir = copy / GRAPH_HOME / "agents"
    agents_before = {p.name for p in agents_dir.glob("*.md")} if agents_dir.is_dir() else set()
    # Match install.sh's PRIOR_INSTALL before it restores any missing protocols.
    protocols = copy / GRAPH_HOME / "protocols"
    prior_install = (copy / STAMP_REL).is_file() or any(protocols.rglob("*.md"))
    tokens = derive_tokens(copy, seed, stamp)
    # whether this graft brings the worth check, and whether a baseline is
    # already the plant's (SPEC-0010 GRAFT_RECORDS_THE_FIRST_WORTH_BASELINE)
    worth_before = ((copy / GRAPH_HOME / "worth-check.py").is_file(),
                    os.path.lexists(copy / GRAPH_HOME / WORTH_BASELINE))

    shapes = runpy.run_path(str(Path(__file__).with_name("graft-shapes.py")))
    try:
        shape_report, _ = shapes["survey"](copy)
        notice = runpy.run_path(str(Path(__file__).with_name("graft-assignments.py")))["notice"](
            shape_report["assignments"])
        if notice:
            print(notice)
        (run.logs / "shapes-before.json").write_text(json.dumps(shape_report, indent=2) + "\n")
    except (OSError, ValueError) as e:
        print(f"record survey BLOCK before placement: {e}")
        return 1
    plans_before = plan_defects(run, "before")    # the plant's own engines

    # 2. the ledger, before the installer writes
    rc, out = run.tool("ledger.txt", "graft-ledger.py", copy, seed)
    ledger = {m.group(2): (m.group(1), m.group(3)) for m in LEDGER_ROW.finditer(out)}
    # the bytes of each file the plant diverged on, before the installer runs
    diverged = {p: (copy / p).read_bytes() for p, (c, _) in ledger.items()
                if c in DIVERGED and (copy / p).is_file() and not (copy / p).is_symlink()}
    base_line = line_of(out, r"^base: ")
    base_rev = base_line.split()[1] if base_line and "!!" not in base_line else ""
    changed_forms = shapes["changed_forms"](base_rev)
    print(f"ledger: {line_of(out, r'^totals: ') or f'not printed (exit {rc})'}; "
          f"{base_line or 'base: not found'}")
    lower = line_of(out, r"base predates seed history")
    if lower:
        print(lower)

    # 3. the installer, once, for the adapters the plant carries
    symlinked = protocols.is_dir() and any(p.is_symlink() for p in protocols.iterdir())
    cmd = ["bash", seed / "install.sh", *adapters] + (["--symlink"] if symlinked else []) \
        + ["--keep-diverged", "--project-dir", copy]
    install_rc, install_out = run.sh("install.log", cmd)
    print(f"install: install.sh {' '.join(adapters)}{' --symlink' if symlinked else ''} "
          f"--keep-diverged exited {install_rc}")

    # Rehearse the same bounded adoption the steward can run after placement.
    # A speculative merge on this disposable copy can still teach us which
    # plans the new engine rejects. Never call that a safe live migration.
    inspect = runpy.run_path(str(Path(__file__).with_name("graft-ready.py")))["inspect"]
    adoption = ""
    if not install_rc:
        try:
            inspect(copy, seed, base_rev or None)
        except (OSError, ValueError, SyntaxError, subprocess.SubprocessError) as e:
            adoption = str(e)

    # 4. the three engines, each keeping its config
    engines = {}
    for e in ENGINE_FILES:
        pe = copy / GRAPH_HOME / e
        if pe.is_symlink() or not pe.is_file():
            engines[e] = "not reconciled: " + ("a symlink" if pe.is_symlink() else "absent")
            continue
        erc, eout = run.tool("engines.txt", "graft-graph-engine.py", pe,
                             seed / "templates/knowledge-graph" / e)
        engines[e] = f"exit {erc}: {eout.strip().splitlines()[-1] if eout.strip() else ''}"
    print("engines: " + "; ".join(f"{e} {v}" for e, v in engines.items()))

    if not install_rc and not adoption:
        try:
            inspect(copy, seed)
        except (OSError, ValueError, SyntaxError, subprocess.SubprocessError) as e:
            adoption = str(e)

    # 5. the audit, over this run's backups only
    stamps_after = bak_stamps(copy)
    new = {p: s for p, s in stamps_after.items() if p not in stamps_before and s}
    date = common_prefix(new.values()) if new else ""
    shared = sorted(p for p, s in stamps_before.items() if date and s.startswith(date))
    pairs = [f"--engine={copy / GRAPH_HOME / e}:{seed / 'templates/knowledge-graph' / e}"
             for e in ENGINE_FILES]
    print(f"tokens: --tokens={','.join(tokens)}")
    if date:
        args = [copy, seed, f"--date={date}", f"--tokens={','.join(tokens)}", *pairs]
        if base_rev:
            args.append(f"--base={base_rev}")
        audit_rc, audit = run.tool("audit.txt", "graft-audit.py", *args)
        print(f"audit: --date={date}{' --base=' + base_rev if base_rev else ''} exited {audit_rc}")
    else:
        # nothing was replaced: the backup half has nothing to read, and a
        # named date that matches no backup is refused as vacuous, so the
        # currency checks run on their own
        buf = io.StringIO()
        with redirect_stdout(buf):
            ok = graft_audit._kernel_currency(copy, seed)
            ok = graft_audit._schema_currency(copy, seed) and ok
            ok = all([graft_audit._engine_currency(p[len("--engine="):]) for p in pairs]) and ok
        audit_rc, audit = (0 if ok else 1), "  backups audited: 0\n" + buf.getvalue()
        with open(run.logs / "audit.txt", "a") as f:
            f.write("(no backup written by this run: currency checks only)\n" + audit)
        print("audit: this run wrote no backup; currency checks only")
    unf_rc, unfilled = run.tool("unfilled.txt", "graft-audit.py", copy, seed, "--unfilled")

    # 6. coverage: refresh the plan, then hold the plant to it
    # --after-graft: an open plant need is a note on the report, not a block
    plan_rc, _ = run.tool("coverage.txt", "growth-audit.py", copy, seed, "--plan", "--after-graft")
    cov_rc, coverage = run.tool("coverage.txt", "growth-audit.py", copy, seed, "--after-graft")

    # 7. the copy's own linters, run from the copy's root
    routes = []
    g = copy / GRAPH_HOME
    if (g / "graph-lint.py").is_file():
        routes.append(("graph-lint", *run.sh("routes.txt", [sys.executable, g / "graph-lint.py"])))
        prc, pout = run.sh("routes.txt", [sys.executable, g / "graph-lint.py", "--plan", PLAN_TASK])
        routes.append(("--plan", prc if "LOAD" in pout else prc or 1, pout))
    if (g / "agent-lint.py").is_file():
        routes.append(("agent-lint --lint", *run.sh("routes.txt", [sys.executable, g / "agent-lint.py", "--lint"])))
        routes.append(("agent-lint --eval", *run.sh("routes.txt", [sys.executable, g / "agent-lint.py", "--eval"])))
    # graft.gate.routes' second half: install.sh <host> --check once per host,
    # which runs each wired context hook (SPEC-0001 CHECK_EXECUTES_EACH_WIRED_HOOK)
    # and names each harness entry with no graph home, RETIRED or ORPHAN
    # --tools narrows placement. The stamp also retains previously installed
    # hosts, whose views can now be out of sync with their shared graph.
    installed = read_stamp(copy)
    recorded = installed.get("tools") if not install_rc else None
    retained = recorded.split() if isinstance(recorded, str) else []
    check_hosts = dict.fromkeys(adapters + [h for h in retained if h in ADAPTER_PROJECTIONS])
    hook_checks = [(a, *run.sh("hook-check.txt", ["bash", seed / "install.sh", a, "--check",
                                                  "--project-dir", copy]))
                   for a in check_hosts]
    reg = None
    if (g / "status-register.py").is_file():
        reg = run.sh("status-register.txt", [sys.executable, g / "status-register.py", "--root", "docs/graph"])

    worth_line, worth_judgment = worth_baseline(run, g, *worth_before)
    if worth_line:
        print(worth_line)

    plans_after = plan_defects(run, "after")      # the seed's engines, after step 4
    try:
        if shapes["check"](copy, run.logs / "shapes-after.json") != shape_report:
            raise ValueError("project records changed under placement. Compare both shapes reports")
        notes = [r for r in shape_report["records"] if r["action"] == "optional"]
        print(f"project records: {len(shape_report['records'])} checked, {len(notes)} optional "
              "changes (shapes-before.json, shapes-after.json)")
    except (OSError, ValueError) as e:
        adoption = "; ".join(filter(None, (adoption, f"{e} (shapes-before.json, shapes-after.json)")))
    judgment = trust_items(run, g) + worth_judgment
    if changed_forms is None:
        judgment.append("Unknown shape baseline. Compare the former seed forms before handoff.")
    elif changed_forms:
        judgment.append("Review applicability to existing records before handoff. Changed since "
                        + base_rev + ": " + ", ".join(changed_forms))
    after = porcelain(run)
    evidence = {
        "plans_before": plans_before, "plans_after": plans_after,
        "stamp": installed, "prior_install": prior_install, "date": date, "new": new,
        "shared": shared, "tokens": tokens, "base_line": base_line, "base_rev": base_rev,
        "audit": (audit_rc, audit), "unfilled": (unf_rc, unfilled),
        "coverage": (plan_rc, cov_rc, coverage), "routes": routes, "register": reg,
        "hook_checks": hook_checks, "adoption": adoption,
        # read from the copy's graph by the seed's own composer, so a failed
        # installer or a failed --check cannot hide a finding the graph holds
        "adaptation_flags": graft_audit.adaptation_flags(copy, seed),
        "before": before, "after": after, "agents_before": agents_before,
        "install": (install_rc, install_out), "engines": engines, "ledger": ledger, "diverged": diverged,
    }
    # an installer that stopped on a role adaptation it cannot compose names
    # each finding; the row carries them, so the steward reads which node
    findings = [l.strip() for l in install_out.splitlines()
                if re.match(r"\s+docs/graph/\S+: role adaptation", l) or "adapted by" in l]
    install_cause = (f"; it stopped on {len(findings)} role adaptation finding(s): "
                     + "; ".join(findings[:3]) + (" ..." if len(findings) > 3 else "")) if findings else ""
    table = []
    for gid, cls, judge in gates:
        if cls == "judgment":
            table.append((gid, "not run", f"a judgment gate; judge: {judge}"))
            continue
        if install_rc != 0 and gid == "graft.gate.routes":
            # the copy's own linters and the adaptation reader ran on the copy
            # as it stands; say that, and say what the installer did not do
            verdict, why = CHECKS[gid](run, evidence)
            table.append((gid, "BLOCK", f"install.sh exited {install_rc} ({run.logs / 'install.log'})"
                                        f"{install_cause}; placement and recomposition did not run, so "
                                        f"the copy's projections are the plant's own; what ran on the "
                                        f"copy as it stands: {why}"))
            continue
        if install_rc != 0:
            table.append((gid, "BLOCK", f"not checked: install.sh exited {install_rc} "
                                        f"({run.logs / 'install.log'}){install_cause}"))
            continue
        check = CHECKS.get(gid)
        verdict, why = check(run, evidence) if check else (
            "BLOCK", "graft-run has no check for this gate; run its Command by hand")
        table.append((gid, verdict, why))
    blocked = any(v == "BLOCK" for _, v, _ in table)
    if judgment:
        print("")
        print(f"Judgment items ({len(judgment)}; the steward settles each, and each left open is "
              f"named in the Phase 8 entry and put to the owner as a numbered decision):")
        for line in judgment:
            print(f"  {line}")
    print("")
    print("Integrity gate (Phase 7; mechanical rows run on the stage copy, judgment rows not run):")
    for gid, verdict, why in table:
        print(f"{gid}: {verdict} — {why}")
    return 1 if blocked else 0


def trust_items(run, g: Path) -> list:
    """The trust markers the copy leaves unsettled, one line each, from the
    copy's own graph-lint.py --trust-unsettled (SPEC-0005
    TRUST_MARKER_IS_SETTLED). An engine that does not answer is named, so a
    silent engine never reads as nothing to settle."""
    if not (g / "graph-lint.py").is_file():
        return []
    rc, out = run.sh("trust.txt", [sys.executable, g / "graph-lint.py", "--trust-unsettled"])
    try:
        items = json.loads(out.strip().splitlines()[-1])["unsettled"] if rc == 0 else None
    except (ValueError, KeyError, IndexError, TypeError):
        items = None
    if items is None:
        return [f"trust: graph-lint.py --trust-unsettled did not answer (exit {rc}, "
                f"{run.logs / 'trust.txt'}): read each crosscut node's `trust:` by hand"]
    return [f"trust: {i['settle']}" for i in items]


def worth_baseline(run, g: Path, had_check: bool, had_baseline: bool):
    """(a line to print or None, judgment items) for the worth check (SPEC-0010
    GRAFT_RECORDS_THE_FIRST_WORTH_BASELINE). The graft that brings the check
    to a plant with no baseline runs the copy's worth-check.py --write-baseline
    once and reports how many tests the baseline holds. A plant that already
    had the check, or a baseline, keeps its baseline as it is, and the tests
    the check flags outside it are one judgment item. Graft removes no test
    and proposes no removal."""
    if not (g / "worth-check.py").is_file():
        return None, []
    rel = f"{GRAPH_HOME}/{WORTH_BASELINE}"
    if not had_check and not had_baseline:
        rc, out = run.sh("worth-check.txt", [sys.executable, g / "worth-check.py", "--write-baseline"])
        m = re.search(r"baseline written: \S+ holds (\d+) test", out)
        if rc == 0 and m:
            return (f"worth: baseline holds {m.group(1)} tests, recorded once in {rel} by "
                    f"docs/graph/worth-check.py --write-baseline, in the graft that brings the "
                    f"worth check; no test removed, none proposed for removal"), []
        if rc == 0 and "not configured" in out:
            return ("worth: the worth check is not configured for this plant (no TEST_GLOBS in "
                    "docs/graph/spec-lint.py), so no baseline was recorded"), []
        return None, [f"worth: worth-check.py --write-baseline recorded no baseline (exit {rc}, "
                      f"{run.logs / 'worth-check.txt'}): run python3 docs/graph/worth-check.py by hand"]
    line = None
    if had_baseline:
        try:
            n = sum(1 for l in (g / WORTH_BASELINE).read_text(encoding="utf-8").splitlines()
                    if l.strip() and not l.startswith("#"))
            line = f"worth: baseline present, holds {n} tests; left as it is ({rel})"
        except (OSError, UnicodeDecodeError):
            line = f"worth: baseline present and unreadable; left as it is ({rel})"
    return line, worth_items(run, g)


def worth_items(run, g: Path) -> list:
    """The tests the copy's own worth check flags that no baseline holds, as
    one judgment item. The plant's own check fails on them until the plant's
    own work settles each; graft writes no baseline over one the plant has and
    removes no test. A plant whose check is not configured, or that flags
    nothing new, adds no item."""
    rc, out = run.sh("worth-check.txt", [sys.executable, g / "worth-check.py", "--json"])
    try:
        report = json.loads(out)
        new = [t["test"] for t in report.get("tests", [])
               if t.get("verdict") == "flagged" and not t.get("in_baseline")]
    except (ValueError, KeyError, TypeError, AttributeError):
        return [f"worth: worth-check.py --json did not answer (exit {rc}, "
                f"{run.logs / 'worth-check.txt'}): run python3 docs/graph/worth-check.py by hand"]
    if not report.get("configured") or not new:
        return []
    shown = ", ".join(new[:5]) + (f" and {len(new) - 5} more" if len(new) > 5 else "")
    return [f"worth: the plant's worth check flags {len(new)} test(s) its baseline does not hold "
            f"({shown}; {run.logs / 'worth-check.txt'}): the plant's own check fails on them "
            f"until the plant's own work settles each; graft leaves them and the baseline as "
            f"they are"]


# -- one check per mechanical row: (verdict, evidence) -------------------------

def counts_of(audit: str) -> dict:
    m = re.search(r"backups audited: (\d+)(?: -> (\{.*\}))?", audit)
    if not m:
        return {}
    c = {"audited": int(m.group(1))}
    for k, v in re.findall(r"'([A-Z-]+)': (\d+)", m.group(2) or ""):
        c[k] = int(v)
    return c


def check_backups(run, ev):
    if not ev["date"]:
        return "N-A", "this run replaced no file (no new .bak in the stage copy)"
    rc, audit = ev["audit"]
    c = counts_of(audit)
    shared = f"; {len(ev['shared'])} earlier backup(s) share the date prefix" if ev["shared"] else ""
    if not c or "refusing" in audit:
        return "BLOCK", f"graft-audit.py exited {rc} without a classification (audit.txt){shared}"
    if c.get("UNMAPPED", 0):
        return "BLOCK", f"{c['UNMAPPED']} UNMAPPED of {c['audited']} backup(s) for --date={ev['date']}{shared}"
    return "PASS", f"backups audited: {c['audited']} for --date={ev['date']}, 0 UNMAPPED{shared}"


def check_rootstock(run, ev):
    rc, audit = ev["audit"]
    hits = re.search(r"(\d+) knowledge overwrite", audit)
    n_hits = int(hits.group(1)) if hits else 0
    if ev["before"] is None or ev["after"] is None:
        return "BLOCK", (f"{n_hits} knowledge overwrite(s); the copy is not a Git work tree of its "
                         f"own, so the status half did not run")
    changed = sorted(p for p, v in ev["after"].items()
                     if ev["before"].get(p) != v and not is_machinery(p, run.seed))
    index = f"{GRAPH_HOME}/index.md"
    others = [p for p in changed if p != index]
    parts = [f"{n_hits} knowledge overwrite(s)",
             f"{len(others)} plant-authored tracked file(s) changed"
             + (f" ({', '.join(others[:5])})" if others else "")]
    if index in changed:
        parts.append(f"{index} changed (fill_plant_facts, previous bytes in index.md.bak-<stamp> "
                     f"beside it): read `git diff {index}` in the stage copy before ratifying")
    return ("BLOCK" if n_hits or changed else "PASS"), "; ".join(parts)


def check_customization(run, ev):
    toks = f"--tokens={','.join(ev['tokens'])}"
    if not ev["date"]:
        return "PASS", f"no backup to read: this run overwrote nothing ({toks})"
    rc, audit = ev["audit"]
    c = counts_of(audit)
    n = c.get("CUSTOMIZED", 0)
    how = "from the tag" if "from the tag" in ev["base_line"] else "inferred"
    base = f", --base={ev['base_rev']} ({how})" if ev["base_rev"] else ", no --base (no base was found)"
    if not c:
        return "BLOCK", f"graft-audit.py exited {rc} without a classification ({toks}, --date={ev['date']})"
    return ("BLOCK" if n else "PASS"), f"CUSTOMIZED: {n} ({toks}, --date={ev['date']}{base})"


def check_kernel(run, ev):
    rc, audit = ev["audit"]
    line = line_of(audit, r"KERNEL (STALE|EXTENDED)|kernel: ")
    ok = bool(line) and "!!" not in line
    tools = str(ev["stamp"].get("tools") or "").split()
    if "github-copilot" in tools:
        cp = run.copy / ".github/copilot-instructions.md"
        same = cp.is_file() and cp.read_bytes() == (run.seed / "core/AGENTS.md").read_bytes()
        line += f"; .github/copilot-instructions.md {'==' if same else '!='} core/AGENTS.md"
        ok = ok and same
    return ("PASS" if ok else "BLOCK"), line or "no kernel line in the audit output"


def check_schema(run, ev):
    line = line_of(ev["audit"][1], r"node schema")
    return ("PASS" if line.startswith("node schema: current") else "BLOCK"), line or "no node-schema line"


def check_engine(run, ev):
    lines = [l.strip() for l in ev["audit"][1].splitlines() if "graph engine" in l]
    current = sum(1 for l in lines if l.startswith("graph engine: current"))
    ok = current == len(ENGINE_FILES) and len(lines) == len(ENGINE_FILES)
    why = f"{current} of {len(ENGINE_FILES)} engines current"
    stale = [l for l in lines if not l.startswith("graph engine: current")]
    if stale:
        why += "; " + stale[0]
    return ("PASS" if ok else "BLOCK"), why


def check_workflow(run, ev):
    if ev["adoption"]:
        return "BLOCK", ev["adoption"]
    failed = [host for host, rc, _ in ev["hook_checks"] if rc]
    if failed:
        return "BLOCK", "repair and recheck " + ", ".join(failed) + " (hook-check.txt)"
    return "PASS", "workflow files and configured engines current on stage. Verify the applied plant separately"


def check_scaffolds(run, ev):
    rc, out = ev["unfilled"]
    line = line_of(out, r"unfilled scaffolds") or f"graft-audit.py --unfilled exited {rc}"
    return ("PASS" if rc == 0 else "BLOCK"), line


def check_coverage(run, ev):
    plan_rc, rc, out = ev["coverage"]
    tail = [l.strip() for l in out.strip().splitlines() if l.strip()]
    line = tail[-1] if tail else ""
    plan = "after --plan" if plan_rc == 0 else f"after --plan exited {plan_rc}"
    return ("PASS" if rc == 0 and plan_rc == 0 else "BLOCK"), f"growth-audit.py exited {rc} {plan}: {line}"


HOOK_RAN = re.compile(r"--check: hook \S+ \S+ ran and printed its context")
HOOK_FAILED = re.compile(r"WARNING: --check: (hook \S+ \S+ (is wired but|failed|printed nothing)"
                         r"|(?:\.claude/|OpenCode )durable-hook\.py:"
                         r"|\S+ is not a readable hook config|Codex hooks:|could not classify the harness)")
HARNESS_FLAG = re.compile(r"--check: (RETIRED|ORPHAN) (\S+):")
# graft-audit.py --harness's role-adaptation line: `ADAPTATION <node>: <class>: <finding>; <repair>`
ADAPTATION_FLAG = re.compile(r"--check: ADAPTATION (\S+): (orphaned target|collision|broken reference"
                             r"|unsupported format|malformed): ([^;]*)")
FLAG_NOUN = {"RETIRED": "entr", "ORPHAN": "harness entr"}
RETIRED_LINT_CLAUSE = ("{n} graph-lint error(s) name a RETIRED node ({ids}): each clears when "
                       "the steward deletes that node by name, migration (d)")


def retired_lint_clause(copy: Path, retired: list, lint_out: str) -> str:
    """RETIRED_LINT_CLAUSE (SPEC-0001 GRAFT_RUN_TIES_LINT_ERRORS_TO_RETIRED_NODES):
    the graph-lint error lines that name a RETIRED node's id as a whole word,
    counted once each, with those ids in path order; '' when none does."""
    ids = []
    for rel in retired:
        f = copy / rel
        if rel.startswith(GRAPH_HOME + "/") and f.is_file():
            v = graft_audit._fm_value(graft_audit._frontmatter(f), "id")
            if v and v not in ids:
                ids.append(v)
    words = {i: re.compile(rf"(?<![A-Za-z0-9._-]){re.escape(i)}(?![A-Za-z0-9._-])") for i in ids}
    errors = [l for l in lint_out.splitlines() if l.strip().startswith("✗")]
    named = [i for i in ids if any(words[i].search(l) for l in errors)]
    n = sum(1 for l in errors if any(words[i].search(l) for i in ids))
    return RETIRED_LINT_CLAUSE.format(n=n, ids=", ".join(named)) if n else ""


def check_routes(run, ev):
    if not ev["routes"]:
        return "BLOCK", "no docs/graph/graph-lint.py in the stage copy"
    parts, ok = [], True
    for name, rc, out in ev["routes"]:
        tail = [l.strip() for l in out.strip().splitlines() if l.strip()]
        verdicts = [l.strip() for l in out.splitlines()
                    if re.match(r"(graph-lint|agent-lint)( --\w+)?: (OK|FAIL|PASS|\d)", l.strip())]
        first = verdicts[-1] if verdicts else (tail[0] if tail else "")
        parts.append(f"{name} exit {rc}" + (f" ({first})" if first and name != "--plan" else ""))
        ok = ok and rc == 0
    # the hook half gates on the hook lines alone: a drifted view also fails
    # --check, and that is graft.gate.projection-drift's finding, not this row's.
    # A RETIRED or ORPHAN entry is named for migration (c) and (d), never gated.
    flags, adapted = {}, {}
    for host, rc, out in ev.get("hook_checks", []):
        ran, failed = len(HOOK_RAN.findall(out)), len(HOOK_FAILED.findall(out))
        parts.append(f"{host} --check exit {rc}, {ran} hook(s) ran, {failed} failed")
        ok = ok and failed == 0
        for verdict, path in HARNESS_FLAG.findall(out):
            flags.setdefault(path, verdict)
        for path, cls, finding in ADAPTATION_FLAG.findall(out):
            adapted.setdefault((path, cls, finding.strip()), None)
    # a role adaptation the running seed cannot compose blocks the row: it is
    # plant knowledge, so graft names it and the owner repairs it; nothing
    # retargets, merges or removes it on the owner's behalf
    seen = {(p, c) for p, c, _ in adapted}
    for path, cls, finding in ev.get("adaptation_flags", []):
        if (path, cls) not in seen:
            adapted.setdefault((path, cls, finding), None)
    if adapted:
        ok = False
        parts.append(f"{len(adapted)} role adaptation finding(s) the owner repairs, then recomposes: "
                     + "; ".join(f"{p} {c}: {f}" for p, c, f in adapted))
    for verdict in ("RETIRED", "ORPHAN"):
        named = sorted(p for p, v in flags.items() if v == verdict)
        if named:
            parts.append(f"{len(named)} {verdict} {FLAG_NOUN[verdict]}{'y' if len(named) == 1 else 'ies'} "
                         f"({', '.join(named[:3])}{' ...' if len(named) > 3 else ''}; "
                         f"migration (c)/(d), not gated)")
    # the row keeps graph-lint's verdict; the clause only says which of its
    # errors a RETIRED node causes and how they clear
    lint_out = next((out for name, _, out in ev["routes"] if name == "graph-lint"), "")
    clause = retired_lint_clause(run.copy, sorted(p for p, v in flags.items() if v == "RETIRED"), lint_out)
    if clause:
        parts.append(clause)
    return ("PASS" if ok else "BLOCK"), "; ".join(parts) + f" ({run.logs / 'hook-check.txt'})"


PLAN_LINTS = ("grill-lint.py", "spec-lint.py")
DEFECT = re.compile(r"^\s*- (.+)$")


def plan_defects(run, tag: str):
    """{lint: set of defect lines} of the copy's own plan linters, run from the
    copy's root; None where the plant carries no such linter. Run once before
    the installer (the plant's engines) and once after (the seed's), so the
    plans row gates only what the upgrade raised over plans that already
    existed (graft.gate.plans)."""
    out = {}
    for lint in PLAN_LINTS:
        f = run.copy / GRAPH_HOME / lint
        if f.is_file():
            rc, text = run.sh(f"plans-{tag}.txt", [sys.executable, f])
            out[lint] = {m.group(1).strip() for m in map(DEFECT.match, text.splitlines()) if m}
            prefix = lint.split("-")[0] + " lint: "
            verdict = re.findall("^" + prefix + r"(PASS|SKIP|FAIL)\b", text, re.M)
            comparable = ((rc == 0 and verdict in (["PASS"], ["SKIP"])) or
                          (rc == 1 and "FAIL" in verdict and out[lint]))
            if not comparable or "Traceback (most recent call last)" in text:
                out[lint] = None  # a failed reader is never a comparable defect set
    return out


def check_plans(run, ev):
    before, after = ev.get("plans_before") or {}, ev.get("plans_after") or {}
    for tag, results in (("before", before), ("after", after)):
        for lint, defects in results.items():
            if defects is None:
                return "BLOCK", f"{lint} failed without a usable verdict (plans-{tag}.txt)"
    if not after:
        return "N-A", "no docs/graph/grill-lint.py or spec-lint.py in the stage copy"
    raised, kept = [], 0
    for lint, defects in after.items():
        old = before.get(lint, set())
        raised += [f"{lint}: {d}" for d in sorted(defects - old)]
        kept += len(defects & old)
    note = f"{kept} defect(s) the plant's plans already had, not gated"
    if not raised:
        return "PASS", f"the upgraded engines raise no new plan defect; {note}"
    shown = "; ".join(raised[:3]) + (" ..." if len(raised) > 3 else "")
    return "BLOCK", (f"{len(raised)} plan defect(s) the upgraded engines raise over the plant's "
                     f"existing plans: {shown}. Put each to the owner as a numbered decision "
                     f"(Phase 8) before the next work session; {note} "
                     f"({run.logs / 'plans-after.txt'})")


def check_status_register(run, ev):
    if ev["register"] is None:
        return "N-A", "no docs/graph/status-register.py in the stage copy"
    rc, out = ev["register"]
    return ("PASS" if rc == 0 else "BLOCK"), line_of(out, r"status register") or f"exit {rc}"


def check_prose(run, ev):
    return "N-A", ("this run authored no node; run prose-lint.py --file on each node "
                   "Phases 4-6 write")


def seed_kernels(run) -> dict:
    """{bytes: its name} of every seed kernel the installer counts as the
    seed's own (install.sh earlier_seed_kernel): the current one and, when the
    seed root is a Git work tree, each revision of core/AGENTS.md."""
    kernels = {}
    def git(*args):
        return subprocess.run(["git", "-C", run.seed, *args], capture_output=True, env=run.env)
    top = git("rev-parse", "--show-toplevel")
    if top.returncode == 0 and os.path.samefile(top.stdout.decode().strip(), run.seed):
        for rev in git("log", "--format=%H", "--", "core/AGENTS.md").stdout.decode().split():
            old = git("show", f"{rev}:core/AGENTS.md")
            if old.returncode == 0:
                kernels[old.stdout] = f"seed revision {rev[:12]}"
    kernels[(run.seed / "core/AGENTS.md").read_bytes()] = "the current seed kernel"
    return kernels


def check_adopted(run, ev):
    date = ev["date"]
    baks = sorted(p for p in ev["new"] if p.split(".bak-")[0] in KERNEL_BACKUPS) if date else []
    note = run.copy / ADOPTED
    text = note.read_text(errors="replace") if note.is_file() else ""
    if not baks and not text:
        return "N-A", "no kernel backup and no instruction ledger: nothing to report"
    unmatched = [b for b in baks if b not in text]
    # install.sh deliberately omits an unchanged seed kernel from the
    # instruction ledger. Prove that independently from the backed-up bytes.
    forwarded, named = [], []
    if unmatched:
        kernels = seed_kernels(run)
        for b in unmatched:
            path = run.copy / b
            if path.is_file() and not path.is_symlink():
                body = path.read_bytes().removeprefix(b"@AGENTS.md\n\n")
                if body in kernels:
                    forwarded.append(b)
                    named.append(f"{b} = {kernels[body]}")
        unmatched = [b for b in unmatched if b not in forwarded]
    open_rows = len(re.findall(r"^- \[ \] ", text, re.M))
    why = (f"{len(baks)} kernel backup(s), {len(forwarded)} verified seed copies"
           + (f" ({'; '.join(named)})" if named else "") + ", "
           f"{len(unmatched)} with no ledger row"
           + (f" ({', '.join(unmatched)})" if unmatched else "")
           + f"; {open_rows} unstruck row(s) for docs-librarian")
    return ("BLOCK" if unmatched else "PASS"), why


def check_recreated(run, ev):
    f = run.copy / ".cypress/recreated-nodes.txt"
    if f.is_file():
        nodes = [l.strip() for l in f.read_text().splitlines() if l.strip() and not l.startswith("#")]
        src = ".cypress/recreated-nodes.txt"
    else:
        nodes = re.findall(r"^\[seed\]\s+(docs/graph/\S+)\s*$", ev["install"][1], re.M)
        src = "install.log"
    if not nodes and not ev["prior_install"]:
        return "N-A", "no previous stamp or installed protocol and no re-created nodes"
    # a node the ledger calls SEED-NEW was in neither the base nor the plant:
    # placed for the first time, no deletion to re-apply
    new = [n for n in nodes if ev["ledger"].get(n, ("",))[0] == "SEED-NEW"]
    nodes = [n for n in nodes if n not in new]
    src += f"; {len(new)} SEED-NEW node(s) placed for the first time, not counted" if new else ""
    if not nodes:
        return "PASS", f"no node re-created ({src}; install.log kept)"
    return "BLOCK", (f"{len(nodes)} node(s) re-created ({', '.join(nodes[:5])}"
                     f"{' ...' if len(nodes) > 5 else ''}): re-apply the deletion or ratify each "
                     f"({src}; install.log kept)")


def check_roster(run, ev):
    agents_dir = run.copy / GRAPH_HOME / "agents"
    now = {p.name for p in agents_dir.glob("*.md")} if agents_dir.is_dir() else set()
    added = sorted(now - ev["agents_before"])
    if not ev["base_rev"]:
        return "BLOCK", (f"{len(added)} specialist(s) added ({', '.join(added)}); no base, so "
                         f"renames were not checked")
    ls = subprocess.run(["git", "-C", str(run.seed), "ls-tree", "--name-only", ev["base_rev"], "agents/"],
                        capture_output=True, text=True, env=run.env)
    if ls.returncode != 0:
        return "BLOCK", f"the base {ev['base_rev']}'s roster could not be read"
    base = {Path(p).name for p in ls.stdout.split() if p.endswith(".md")}
    seed_now = {p.name for p in (run.seed / "agents").glob("*.md")}
    gone = sorted(base - seed_now)
    why = (f"{len(added)} added ({', '.join(added) or 'none'}), {len(gone)} renamed or removed since "
           f"the base {ev['base_rev']} ({', '.join(gone) or 'none'})")
    if added or gone:
        why += ": hand them to the plant's next session (delegation.harness-registration); not verified spawnable"
    return "PASS", why


def check_stamp(run, ev):
    try:
        want = str(json.loads((run.seed / "manifest.json").read_text()).get("version", ""))
    except (OSError, ValueError):
        want = ""
    got = str(ev["stamp"].get("version") or "")
    stale = line_of(ev["coverage"][2], r"\bSTALE\b")
    ok = bool(got) and got == want and not stale
    return ("PASS" if ok else "BLOCK"), (f"stamp {got or 'absent'}, seed manifest.json {want or 'absent'}"
                                         + (f"; {stale}" if stale else "; growth-audit reports no STALE"))


def check_projection(run, ev):
    projections = ev["stamp"].get("agent_projections")
    if not isinstance(projections, list) or not projections:
        return "BLOCK", "the stamp lists no agent_projections, so there is nothing to compare"
    nodes = sorted((run.copy / GRAPH_HOME / "agents").glob("*.md"))
    host_checks = {host: (rc, out) for host, rc, out in ev["hook_checks"]}
    drift, unverified, checked = [], [], []
    for pr in projections:
        if not isinstance(pr, dict):
            continue
        tool, path = str(pr.get("tool", "")), str(pr.get("path", ""))
        # Claude's stamp says verbatim but its compositions extend the
        # charter. Only the host check compares the entire prompt and skills.
        if tool != "claude-code" and pr.get("verbatim") is True and "{name}" in path:
            for n in nodes:
                view = run.copy / path.replace("{name}", n.stem)
                if not (view.is_file() and view.read_bytes() == n.read_bytes()):
                    drift.append(rel(view, run.copy))
            checked.append(f"{tool} ({len(nodes)} verbatim)")
        else:
            if tool in host_checks:
                rc, out = host_checks[tool]
            else:
                rc, out = run.sh("projection-check.txt", ["bash", run.seed / "install.sh", tool,
                                                          "--check", "--project-dir", run.copy])
            checked.append(f"{tool} --check exit {rc}")
            # A separate hook failure still blocks workflow and routes.
            if rc and not (tool == "claude-code" and
                           "[seed] --check: claude-code projections verified." in out.splitlines()):
                unverified.append(tool)
    if drift:
        checked.append(f"{len(drift)} drifted ({', '.join(drift[:5])})")
    if unverified:
        checked.append("could not verify projections for " + ", ".join(unverified))
    if drift or unverified:
        return "BLOCK", "; ".join(checked)
    return "PASS", "; ".join(checked) + "; none drifted"


def seed_lines_missing(run, ev, src: str, plant: bytes) -> list:
    """The lines the seed added to `src` since the base that `plant` does not
    carry: what a MERGE still owes. None when the base text cannot be read."""
    if not ev["base_rev"]:
        return None
    r = subprocess.run(["git", "-C", str(run.seed), "show", f"{ev['base_rev']}:{src}"],
                       capture_output=True, env=run.env)
    if r.returncode != 0:
        return None
    base = set(r.stdout.decode(errors="replace").splitlines())
    have = set(plant.decode(errors="replace").splitlines())
    seed = (run.seed / src).read_text(errors="replace").splitlines()
    return [l for l in seed if l.strip() and l not in base and l not in have]


def ledger_kept(run, ev) -> tuple:
    """(problems, kept, merged) over the ledger's KEEP-PLANT and MERGE rows the
    plant carried: each must still be the plant's after the install, and a
    MERGE must carry every line the seed added since the base. The engines are
    graft.gate.engine's."""
    problems, kept, merged = [], 0, 0
    for path, before in sorted(ev["diverged"].items()):
        cls, src = ev["ledger"][path]
        if path.rsplit("/", 1)[-1] in ENGINE_FILES:
            continue
        f = run.copy / path
        now = f.read_bytes() if f.is_file() else None
        if now != before:
            baks = sorted(b for b in ev["new"] if b.split(".bak-")[0] == path)
            problems.append(f"{cls} {path} was replaced by the install"
                            + (f" (the plant's version is {baks[-1]})" if baks else ""))
            continue
        if cls == "KEEP-PLANT":
            kept += 1
            continue
        missing = seed_lines_missing(run, ev, src, now)
        if missing is None:
            problems.append(f"MERGE {path}: the base's {src} could not be read, so the merge was not checked")
        elif missing:
            problems.append(f"MERGE {path} is not merged: {len(missing)} line(s) the seed added to "
                            f"{src} are not in it (Phase 3: author the holistic re-integration, "
                            f"or ratify each line's absence)")
        else:
            merged += 1
    return problems, kept, merged


def check_kept(run, ev):
    # The ledger half: the install just rehearsed ran with --keep-diverged, so
    # each file the plant diverged on must still be the plant's, and a MERGE
    # must carry the seed's new lines.
    problems, kept, merged = ledger_kept(run, ev)
    half = (f"{kept} KEEP-PLANT and {merged} merged MERGE file(s) still the plant's"
            + (f"; {len(problems)} not: {'; '.join(problems[:3])}{' ...' if len(problems) > 3 else ''}"
               if problems else ""))
    # The record half: on the stage the newest entry is the previous graft's:
    # the install just rehearsed is what would overwrite the files it kept.
    # This graft's own entry is re-checked in the plant once it is written.
    record = run.copy / GRAPH_HOME / "changelog.md"
    text = record.read_text(errors="replace") if record.is_file() else ""
    entry = graft_audit.newest_graft_entry(text)
    if entry is None:
        tail = (f"the copy's {GRAPH_HOME}/changelog.md holds no graft entry yet; once this "
                f"graft's entry is written, run graft-audit.py <plant> <seed> --record "
                f"{GRAPH_HOME}/changelog.md last")
        if problems:
            return "BLOCK", f"{half}; {tail}"
        return ("PASS" if ev["diverged"] else "N-A"), f"{half}; {tail}"
    rc, out = run.tool("kept.txt", "graft-audit.py", run.copy, run.seed, f"--record={record}")
    lost = [" ".join(l.split()) for l in out.splitlines() if re.match(r"\s*(LOST|MISSING|NO-PATH)\b", l)]
    if rc == 0 and not problems:
        return "PASS", f"{half}; every file the newest entry ({entry[0]}) merged or kept still carries its delta"
    why = half
    if rc != 0:
        why += (f"; {len(lost)} file(s) the newest entry ({entry[0]}) merged or kept lost their "
                f"delta after this install: {'; '.join(lost[:3])}"
                f"{' ...' if len(lost) > 3 else ''} ({run.logs / 'kept.txt'})")
    return "BLOCK", why


CHECKS = {
    "graft.gate.backups": check_backups,
    "graft.gate.rootstock": check_rootstock,
    "graft.gate.customization": check_customization,
    "graft.gate.kernel": check_kernel,
    "graft.gate.schema": check_schema,
    "graft.gate.engine": check_engine,
    "graft.gate.workflow": check_workflow,
    "graft.gate.scaffolds": check_scaffolds,
    "graft.gate.coverage": check_coverage,
    "graft.gate.routes": check_routes,
    "graft.gate.status-register": check_status_register,
    "graft.gate.plans": check_plans,
    "graft.gate.prose": check_prose,
    "graft.gate.adopted-instructions": check_adopted,
    "graft.gate.recreated-nodes": check_recreated,
    "graft.gate.roster-delta": check_roster,
    "graft.gate.stamp": check_stamp,
    "graft.gate.projection-drift": check_projection,
    "graft.gate.kept-deltas": check_kept,
}


if __name__ == "__main__":
    sys.exit(main())
