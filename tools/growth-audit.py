#!/usr/bin/env python3
"""growth-audit: prove a growth or a graft actually GREW what it planned to grow.

THE PROBLEM THIS CLOSES

`grow` and `graft` both promise coverage and neither could be held to it. The
growth completeness ledger was prose an orchestrating model filled in about its
own work, written to gitignored scratch and discarded when the run ended — so a
plant carried no durable answer to "what did growth cover, and what did it
deliberately leave alone?". A later session, and the next graft, could not tell
a collection that is empty because the source has no such evidence from one
that is empty because nobody ever looked. `graft-audit.py --unfilled` catches
only the narrow case of a leaf still byte-identical to its template; a one-word
edit passes it, and a collection with no template leaf at all is invisible to
it. The result is the failure this tool exists to make impossible: plants whose
design/, legal/, or library pages were never grown, reported as grown.

THE PIPELINE

    inventory  ->  plan  ->  growth/graft  ->  lint --+
    (what the     (what      (author it)      (this tool:  |
     project       growth                      did every   |
     is made of)   owes it)                    planned     |
        ^                                      artifact    |
        |                                      appear?)    |
        +----------- repeat while findings remain ---------+

The loop is the point. A finding is not a report the run ends on — it names a
row that is still owed, so the run goes back: an item the scouts missed extends
the INVENTORY, an artifact nobody owed extends the PLAN, an artifact that was
owed and never written sends an author back to write it, and the lint runs
again. The gate is green or the cycle turns; there is no third outcome and no
budget at which a red gate becomes acceptable.

INVENTORY is what the growth scouts found the project to actually be made of:
each language and its version, each runtime and framework, each direct
dependency, the infrastructure it runs on, its data stores, the external and AI
services it calls, its design surface, its regulatory exposure. One row per
item, each anchored to the source path that proves it.

PLAN turns each inventory item into the artifacts growth owes it — a library
page for a framework, a best-practices page stating the external standard that
framework is held to, a legal page for a regulatory exposure, a design leaf for
a screen surface — and records whether the item requires EXTERNAL GROUNDING:
upstream documentation retrieved from the open web this run by a research-scout
and normalized under docs/graph/sources/. `--plan` writes those defaults; the
orchestrator edits and extends them. Planning is a recorded stage, not a
decision a model makes silently in its own head.

LINT (the default mode) reads the plan back after the work and checks, per row,
that every planned artifact exists, is substantive rather than a scaffold, and
that every grounding obligation resolves to a real retrieved source. What is
genuinely absent must say so with a reason and the paths that were searched —
per collection where an agent declares several and this project has the subject
of only some, because that is where the absence is true.
Nothing here is a matter of judgment: a planned artifact is present or it is
not.

THE RECORD

    <plant>/.cypress/coverage.json

Tracked, beside the plant's `.cypress/seed.json` stamp — NOT under
`.cypress/growth/`, which is the run's transient scratch, and not under
`docs/graph/`, which is the plant's own knowledge. The coverage record is a
fact about the seed's work on the plant, so it lives with the seed's other
plant-side state and survives the run that wrote it.

WHAT MAKES IT DETERMINISTIC

Three of the four sets of required rows are derived from something other than
the record itself, so a row cannot go missing by being left out:

  * one COLLECTION row per knowledge collection the installer creates
    (every top-level directory and leaf of the seed's templates/docs/**,
    except `models.md`, the plant's model map, which is its configuration),
  * one AGENT row per roster agent that declares `plant_knowledge:` — the
    collections that agent must be able to read to do its job at all,
  * one EXPERT row per project-specific expert the PLANT's own graph carries
    (anything under docs/graph/agents/ that is not `origin: seed`), which is
    the supply side of the staffing question,
  * one INVENTORY row per item the scouts found, each carrying its own
    planned artifacts and — where the item is a dominant domain or a core
    part of the stack — its own staffing decision, the demand side.

A graft to a newer seed that adds a collection or an agent therefore adds
required rows the plant does not yet answer, and they surface as MISSING until
the graft grows them. That is the "grafted is not grown" gap, made mechanical.

PLANT NEEDS (SPEC-0011) are a fifth set: a fact a landed capability reads from
the plant (its gate commands, its model map and billing, where a host reports
token usage, its trust paths, its test layout, an engine the cycle driver can
read). The NEEDS table below is their one home. Each is probed from the
plant's files on every run; `--plan` writes a `needs` row per need with what
it found and prints `PLANT NEED` for each open one. Where it blocks is the
owner's decision of 2026-11-11: in a fresh growth (the default) an open need
is an UNGROWN verdict; after a graft (`--after-graft`, which graft passes) it
is a `note: plant need <id> is not configured for this plant` line, listed on
the summary line and left out of the exit code, and so is a language's missing
`<slug>.testing-idiom`. The owner's decision to go without a need is its row's
`status: ABSENT` and `reason`, a note in either mode. No tool a plant runs day
to day reads a need.

ROLE ADAPTATIONS (docs/graph/method/, `format: cypress.role-adaptation/1`,
`adapts: <agent id>`) are plant graph knowledge and open no row: the record
keeps its `cypress.coverage/1` shape, a roster agent with no row may carry one,
and an agent row's `artifacts` may cite one like any graph file. Both modes
validate each candidate with the seed's tools/agent_compose.py, beside this
tool, read against the plant's graph (no plant code runs here, so a plant
without a placed docs/graph/agent_compose.py is audited the same way), and
report each finding as CONTRADICTED. That is structure and resolution only; whether a delta
suits its role is a review question no check here answers. --json appends
{"role_adaptations": {...}} when the graph carries a candidate.

VERDICTS (a row fails the gate unless noted)

  MISSING      a required row is absent from the record entirely
  BLANK        the row exists with no status — growth never reached it
  UNGROWN      a planned artifact does not exist in the plant — or, where
               the artifact an incidental item owes is a line in an index, no
               row of that index names it; in a fresh growth, an open plant need
  HOLLOW       a planned artifact exists but is not one: byte-identical to
               its seed template (for an expert, to the agent template or to a
               seed agent), still carrying {{placeholders}}, too small to carry
               a fact, or — for an expert — missing the frontmatter that makes
               it a node the graph and the harness can use
  UNGROUNDED   an item requiring external grounding cites no retrieved source
               that resolves under docs/graph/sources/, and does not declare
               `grounding.unavailable` with the reason no upstream exists
  DANGLING     a COVERED row cites evidence paths that do not exist
  UNJUSTIFIED  an ABSENT row gives no reason, or no paths it searched; a
               normalized source under a COVERED sources/ that keeps no raw
               snapshot and states no reason in its `raw:` line
  CONTRADICTED a collection is claimed COVERED but holds only scaffolds or
               `.unfilled.md` markers — the plant's own files disagree; an
               agent or expert row claimed ABSENT whose searched paths include
               a filled leaf of this plant's graph — something to read, found,
               then called absent; a role adaptation whose structure does not
               hold the binding it declares (named by the seed's composer)
  UNSTAFFED    a surface that has to answer the staffing question records no
               decision, answers it with something other than a boolean,
               gives no reason, or names a project-specific expert the plant
               does not carry. Deliberately its own verdict rather than BLANK
               or UNJUSTIFIED: those speak about a ROW that was left unfilled,
               while this speaks about the PROJECT — a surface with nobody
               assigned to it. The row itself may be complete and correct.
  SILENT       an UNKNOWN row whose blocker the record names and the plant's
               own changelog never does. UNKNOWN passes on one condition,
               reported, and the record is not where anyone reads: a decision
               filed there was never put to the owner it waits on
  STALE        the record was written against an older seed than the plant now
               carries; re-plan before trusting it
  UNKNOWN      an honest blocker, named. Reported always, never a failure —
               the one legitimate way a row stays uncovered — where reported
               means named in docs/graph/changelog.md, the entry the delivery
               writes (see SILENT). A row that declares its grounding
               unavailable is reported the same way, on the same condition.

Usage:
  growth-audit.py <plant-root> <seed-root>            lint (the gate)
  growth-audit.py <plant-root> <seed-root> --plan     create/refresh the plan
  growth-audit.py <plant-root> <seed-root> --agents   agent + expert rows only
        (the inventory's staffing decisions are part of the full lint, not this)
  growth-audit.py <plant-root> <seed-root> --json     machine-readable findings
  ... --after-graft   with or without --plan: the audit of a graft, where an open
        plant need and a missing testing idiom are notes (graft Phase 5)

The lint (with or without --json, not --agents) then runs the seed's
tools/source-index.py build from the plant root and prints its report after
the verdicts, as advice: it is never a verdict and never sets the exit code.
--json appends it as one last item, {"source_index_report": [<line>, ...]},
empty when the build did not answer; an item {"plant_needs": [...]} precedes it
when a plant need is not configured.

Exit 0 when every required row is answered and every planned artifact is
present and substantive; 1 on any failing verdict; 2 on a malformed command
line or an unreadable record. Dependency-free.

Exit 0 establishes coverage only. Before handing off a grown plant, follow
grow.gate.readiness in docs/graph/protocols/grow.md for the separate check
of the installed workflow.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

# The one frontmatter reader, from beside this file (byte-identical copies sit
# next to every consumer; the linters that ship into plants are standalone
# scripts with no package to import from).
import importlib.util as _ilu
_fm_spec = _ilu.spec_from_file_location(
    "cypress_frontmatter", Path(__file__).resolve().parent / "frontmatter.py")
_frontmatter = _ilu.module_from_spec(_fm_spec)
_fm_spec.loader.exec_module(_frontmatter)
# The walk that stops at a plant's edge, shared with graft-audit.py: a nested
# plant (its own .cypress/seed.json) and a symlinked directory are not walked.
_pw_spec = _ilu.spec_from_file_location(
    "cypress_plant_walk", Path(__file__).resolve().parent / "plant_walk.py")
plant_walk = _ilu.module_from_spec(_pw_spec)
_pw_spec.loader.exec_module(plant_walk)
# The seed's path rules, shared with code-anchor.py: the citation grammar, its
# suffix parse and cite_problem, the strict reading of a cited path.
_sp_spec = _ilu.spec_from_file_location(
    "cypress_source_paths", Path(__file__).resolve().parent / "source_paths.py")
source_paths = _ilu.module_from_spec(_sp_spec)
_sp_spec.loader.exec_module(source_paths)

SCHEMA = "cypress.coverage/1"
RECORD_REL = ".cypress/coverage.json"
STAMP_REL = ".cypress/seed.json"
GRAPH_HOME = "docs/graph"
TEMPLATE_DOCS = "templates/docs"
UNFILLED_SUFFIX = ".unfilled.md"
# The plant's model map (ADR-0022): configuration the plant owns, not a
# collection a scout gathers, so it is no collection row. An unfilled map means
# every agent runs on its caller's model; the audit discloses it and passes.
MODEL_MAP = "models.md"

STATUSES = ("COVERED", "ABSENT", "UNKNOWN")
# Every verdict this tool can emit. The protocols quote from this set for their
# own readers; seed-lint holds them to it, so a protocol cannot promise a check
# that no longer exists.
VERDICTS = ("MISSING", "BLANK", "UNGROWN", "HOLLOW", "UNGROUNDED", "DANGLING",
            "UNJUSTIFIED", "CONTRADICTED", "UNSTAFFED", "SILENT", "STALE",
            "UNKNOWN")
# Where a delivery lands in the plant: grow's close-out and graft's Phase 8
# entry both write here, so it is where an UNKNOWN row is either named or not.
CHANGELOG_REL = f"{GRAPH_HOME}/changelog.md"
# The two halves of retrieved provenance. A normalized snapshot names its raw
# sibling, or the reason there is none, in this key of its metadata block.
# The seed's legal-corpus/, and where install.sh places it in a plant. Whole or
# not at all: see legal-corpus/_schema.md §"Whole corpus, or none".
LEGAL_CORPUS_DIR = "legal-corpus"
LEGAL_CORPUS_REL = "legal/corpus/"
NORMALIZED_DIR = "sources/normalized"
RAW_DIR = "sources/raw"
RAW_KEY = "raw"
# The source index build report (SPEC-0007 GROWTH_AUDIT_PRINTS_THE_BUILD_REPORT),
# printed after the verdicts as advice: never a verdict, never the exit code.
# The seed's own copy runs, so no plant code runs and a plant whose placed copy
# is older still gets the current report.
SOURCE_INDEX_TOOL = "tools/source-index.py"
GROWTH_REPORT_TIMEOUT = 120
GROWTH_REPORT_HEAD = 'source index (advice, not a verdict; SPEC-0007 "Build report"):'
GROWTH_REPORT_FAILED = ("source index: the build did not answer ({why}); run python3 "
                        "docs/graph/source-index.py build from the plant root")

# A leaf smaller than this carries a heading and nothing else. It is the floor
# for "a file that states a fact", not a quality bar — quality is the
# reviewer's job, presence is this tool's.
#
# The measurement is of the AUTHORED body: the lines this plant added on top of
# whatever the seed's template at that path already said. Byte-difference alone
# was the first version of this check and it was worthless — appending one
# character to the seed's own `design/README.md` or `legal/index.md` made those
# collections read as covered, which is precisely the "a one-word edit passes"
# failure this tool exists to close. A leaf that inherits its whole body from
# the template has been touched, not filled.
MIN_SUBSTANTIVE_BYTES = 400
# `${{ ... }}` is a GitHub Actions expression, not an unfilled placeholder, and
# a runbook authored from real CI evidence is full of them. Same for anything
# that looks like an expression rather than a prompt to the author.
PLACEHOLDER = re.compile(r"(?<!\$)\{\{\s*([^}]*?)\s*\}\}")
PLACEHOLDER_PROSE = re.compile(r"^[A-Za-z][A-Za-z0-9 ,'/-]*$")

# Inventory kinds and what growth owes each. `expect` paths are templates
# resolved against the item's slug; `grounding` says whether the item must cite
# upstream documentation retrieved from the open web during this run. These are
# the defaults `--plan` writes — the orchestrator extends them from evidence,
# but it may not silently drop one: lint requires every item to carry at least
# one planned artifact.
#
# The third column says whether the item also owes an EXPERTISE NODE — the
# Tier-2 handle that says when this stack element is in play, what must not be
# done without it, and which sub-expertises apply under which condition. Six
# kinds owe one because they are the stack a worker writes against. Five more
# already have a routable owner for their depth (prompts/, design/, legal/,
# architecture/, plans/) and would gain a pass-through node, not a home.
# `domain` is neither: it owes a best-practices page and its own
# `domain.{slug}` routing node — carried in the first column — so it mints no
# second `expertise.{slug}` home for a subject the graph already routes, which
# is why its third column is false. `objective` is what the project is FOR; its
# rows are inferred from executable source, its one artifact is plans/objectives.md,
# and its grounding is one hop away through the `grounded_by` edge (SPEC-0001 §6).
KIND_PLAN = {
    "language":            (["libraries/{slug}.md", "best-practices/{slug}.md"], True, True),
    "runtime":             (["libraries/{slug}.md", "best-practices/{slug}.md"], True, True),
    "framework":           (["libraries/{slug}.md", "best-practices/{slug}.md"], True, True),
    "dependency":          (["libraries/{slug}.md"], True, True),
    "infrastructure":      (["architecture/{slug}.md", "best-practices/{slug}.md"], True, True),
    "datastore":           (["data/{slug}.md", "best-practices/{slug}.md"], True, True),
    "external-service":    (["architecture/{slug}.md"], True, False),
    "ai-provider":         (["prompts/{slug}.md", "evaluations/{slug}.md"], True, False),
    "design-surface":      (["design/{slug}.md"], True, False),
    "regulatory-exposure": (["legal/{slug}.md"], True, False),
    "domain":              (["best-practices/{slug}.md", "nodes/domain.{slug}.md"], True, False),
    "objective":           (["plans/objectives.md"], False, False),
}
# An incidental dependency earns an index line, not a page of its own, and
# nothing is retrieved for it. Significance is the scout's call, recorded.
SIGNIFICANCE = ("core", "significant", "incidental")
# The kinds whose expertise node must route to the item's own pin home. These
# are the ones whose depth IS a library page, so a node that does not name it
# in `libraries:` points at nothing and the version distinction has no home.
PINNED_KINDS = ("language", "runtime", "framework", "dependency")
EXPERTISE_PATH = "nodes/expertise.{slug}.md"

# The inventory kinds that must answer the staffing question. A dominant domain
# is what the evidence ledger's §9 specialist signal exists for, and a core item
# is the other place an ad-hoc expert is plausibly earned. The default answer is
# now the expertise node above, which is owed mechanically rather than decided;
# a spawnable AGENT is warranted only for what a node cannot serve, and the
# decision names which of those four it is.
STAFFED_KINDS = ("domain",)
# What an agent can do that an expertise node cannot. A staffing decision that
# says `warranted: true` names one of these, because "this surface is important"
# is not a reason to spawn: knowledge composes through the graph for free, and
# only a different tool grant, model class, stance, or context boundary needs an
# agent of its own.
SPAWN_TRIGGERS = ("tools", "model", "stance", "isolation")


class Finding:
    def __init__(self, verdict, row, detail, need=None):
        self.verdict, self.row, self.detail = verdict, row, detail
        self.need = need        # the plant need this finding is, if it is one

    def fatal(self):
        return self.verdict != "UNKNOWN"

    def __str__(self):
        return f"  {self.verdict:<12} {self.row}\n               {self.detail}"


def die(msg, code=2):
    print(f"  !! {msg}")
    sys.exit(code)


def parse_args():
    a, pos, opt = sys.argv[1:], [], {}
    for x in a:
        if x.startswith("--"):
            key = x[2:]
            if key not in ("plan", "agents", "json", "after-graft"):
                die(f"unknown option --{key}")
            opt[key] = True
        else:
            pos.append(x)
    if len(pos) != 2:
        print(__doc__)
        sys.exit(2)
    return Path(pos[0]), Path(pos[1]), opt


def slugify(name):
    return re.sub(r"[^a-z0-9]+", "-", str(name).strip().lower()).strip("-")


def majors_in_play(rec, slug):
    """The distinct major versions the inventory records for one slug. Two
    majors of the same stack running at once is the one case where
    applicability genuinely differs by version — hosting model, defaults,
    what the compiler accepts — and the only case where a version enters a
    node id at all."""
    majors = []
    for item in rec.get("inventory", []):
        if (item.get("slug") or slugify(item.get("name", ""))) != slug:
            continue
        # A major is read from the front of the version, or from a target
        # framework moniker (`net8.0`, `.NET 8`) where that is what the scouts
        # recorded — the same fact wearing the ecosystem's own spelling.
        raw = str(item.get("version") or "")
        m = re.match(r"\s*v?(\d+)", raw) or re.search(r"(\d+)", raw)
        if m and m.group(1) not in majors:
            majors.append(m.group(1))
    # Sorted as numbers: as strings, 10 sorts before 8 and the message reads
    # like the older major is the newer one.
    return sorted(majors, key=int) if len(majors) > 1 else []


def planned_artifacts(item, majors=()):
    """Everything an inventory item owes the graph, in one place: the base
    artifacts its kind implies, the incidental exception, the expertise node,
    and — where a plant runs two majors of one stack — one version-qualified
    child per major. Returns (expect rows, grounding required).

    The incidental rule is the pre-7.5.0 behaviour, unchanged: an incidental
    DEPENDENCY earns an index line and nothing retrieved, while an incidental
    item of any other kind keeps its kind's pages and its grounding. What is
    new is that no incidental item owes an expertise node — the graph gains a
    routing handle for the stack a worker writes against, not for every name
    in the lockfile."""
    kind = item.get("kind", "")
    slug = item.get("slug") or slugify(item.get("name", ""))
    paths, ground, expertise = KIND_PLAN.get(kind, ([], False, False))
    incidental = item.get("significance") == "incidental"
    if incidental and kind == "dependency":
        return [{"path": "libraries/index.md",
                 "why": f"{kind} {slug} — incidental"}], False
    rows = [{"path": p.format(slug=slug), "why": f"{kind} {slug}"} for p in paths]
    if incidental or not expertise:
        return rows, ground
    rows.append({"path": EXPERTISE_PATH.format(slug=slug),
                 "why": f"{kind} {slug} — applicability and composition"})
    for major in majors:
        rows.append({"path": EXPERTISE_PATH.format(slug=f"{slug}-{major}"),
                     "why": f"{kind} {slug} major {major} — applicability for "
                            f"this major, composed by expertise.{slug}"})
    return rows, ground


# ---------------------------------------------------------------- seed truth

def required_collections(seed):
    """Every knowledge collection the installer creates, derived from the seed's
    templates/docs/** — the same walk place_docs_skeleton does. A directory is
    one collection row; a leaf that sits at the root of templates/docs (or is a
    runbook, where each file is its own procedure) is a row of its own. Deriving
    this from the seed is what stops a collection from being forgotten: adding a
    template to the seed adds a required row to every plant's next audit.
    `models.md` is the one root leaf that is no row: it is the plant's model
    map, configuration rather than knowledge a scout gathers, and do_lint
    discloses it while unfilled.

    `legal/corpus/` is the one collection that does not come from a template.
    It is the seed's `legal-corpus/` placed whole on the owner's
    `--legal-corpus yes` (7.11.0), so it exists as a collection wherever the
    seed carries one — and it is a required row on every plant, including the
    plants whose owner said no. That is the point: an owner who declined
    answers `ABSENT` with the reason, and the decision becomes a fact the next
    graft can read instead of an absence it has to guess at. This function is
    the ONE home for the collection set (seed-lint defers to it), so the row is
    derived here rather than special-cased in each linter."""
    troot = seed / TEMPLATE_DOCS
    if not troot.is_dir():
        die(f"{seed} has no {TEMPLATE_DOCS}/ — not a seed root")
    rows = set()
    for t in sorted(p for p in plant_walk.files(seed, TEMPLATE_DOCS) if p.is_file()):
        rel = t.relative_to(troot).as_posix()
        parts = rel.split("/")
        if len(parts) == 1:
            if parts[0] in ("README.md", MODEL_MAP):
                continue          # the shape's preamble; the plant's model map
            rows.add(rel)         # changelog.md and friends: leaf-as-collection
        elif parts[0] == "runbooks":
            rows.add(rel)         # each runbook is its own procedure to cover
        elif parts[0] == "nodes":
            continue              # blank forms, filled per node, never as a set
        else:
            rows.add(parts[0] + "/")
    if (seed / LEGAL_CORPUS_DIR).is_dir():
        rows.add(LEGAL_CORPUS_REL)
    return sorted(rows)


def parse_frontmatter(path):
    """Delegates to the one frontmatter reader (see frontmatter.py beside this).

    Held its own parser, one of seven — permissive by accident, dropping any
    line its two regexes did not recognise. Returns {} on an unreadable block,
    as before: this is an audit, and a node it cannot read is reported through
    the audit's own rows rather than by raising here.
    """
    try:
        meta, _body = _frontmatter.parse_file(path)
    except (_frontmatter.FrontmatterError, OSError):
        return {}
    return meta


def required_agents(seed):
    """One row per roster agent that declares `plant_knowledge:` — the plant
    collections it must be able to read before it can do its job on this
    project. An agent that declares one and finds nothing is the defect this
    reports.

    Not declaring is a decision, not an oversight, and three classes of agent
    make it: those that work from what their brief hands them rather than from
    standing project knowledge (`devils-advocate` attacks the artifact under
    review; `orchestrator` routes from the router, which every plant has by
    construction); those that run BEFORE a graph exists (`growth-scout`,
    `growth-orchestrator`, `seed-installer`); and those whose reads are already
    another agent's declared row, where a second row would report the same
    absence twice without adding a signal."""
    out = {}
    adir = seed / "agents"
    if not adir.is_dir():
        die(f"{seed} has no agents/ — not a seed root")
    for p in sorted(adir.glob("*.md")):
        fm = parse_frontmatter(p)
        reads = fm.get("plant_knowledge") or []
        if isinstance(reads, str):
            reads = [reads]
        if reads:
            out[str(fm.get("name") or p.stem)] = list(reads)
    return out


class Templates(dict):
    """The seed's `templates/docs/**` indexed by the plant-relative path each
    leaf installs to, and the seed root beside it.

    The seed root rides along because two artifact classes have no template at
    their own path — an agent node and an expertise node are authored from a
    form that lives nowhere near them — and `is_substantive()` is the one place
    that has to find it. Threading the seed through every lint function's
    signature instead would put a second parameter on callers that have no
    other use for it (`lint_inventory` has none at all)."""

    def __init__(self, seed):
        troot = seed / TEMPLATE_DOCS
        super().__init__(
            (p.relative_to(troot).as_posix(), p.read_bytes())
            for p in plant_walk.files(seed, TEMPLATE_DOCS) if p.is_file())
        self.seed = seed


def template_bytes(seed):
    return Templates(seed)


def scaffold_for(seed, rel):
    """What a plant file at `rel` must not still be, when the seed ships no
    template at that same path: the form it was authored from, plus every seed
    file a copy of which would be byte-identical to it.

    Two artifact classes need this. An agent node's form is
    `templates/agent.template.md`, and a seed agent copied under a new name is
    the other way a roster entry can be a form rather than an expert. An
    expertise node's form is `templates/docs/nodes/_expertise.template.md`,
    which installs under `nodes/` beside the node itself but with a leading
    underscore, so the same-path lookup never finds it. Without this, the
    form's own instructional prose counts as the plant's authored content and
    a filled-in scaffold reads as knowledge — the hole this tool exists to
    close, reopened once per template-less artifact.

    Returns (template text or None, the set of byte-identical scaffolds)."""
    if rel.startswith("agents/"):
        tmpl = seed / "templates" / "agent.template.md"
        blobs = {p.read_bytes() for p in (seed / "agents").glob("*.md")}
    elif re.match(r"^nodes/expertise\.[a-z0-9.-]+\.md$", rel):
        tmpl = seed / "templates" / "docs" / "nodes" / "_expertise.template.md"
        blobs = set()
    else:
        return None, set()
    text = None
    if tmpl.is_file():
        blobs.add(tmpl.read_bytes())
        text = tmpl.read_text(encoding="utf-8", errors="replace")
    return text, blobs


# ------------------------------------------------------------ plant material

def _body(text):
    return text.split("\n---\n", 1)[-1] if text.startswith("---\n") else text


def _norm(line):
    """A template line and the same line with its placeholder braces rubbed off
    are the same inherited line. Deleting `{{` and `}}` was the cheapest way to
    make a template stop looking like one — every line then differed from its
    source and the whole form read as authored content."""
    return re.sub(r"\s+", " ", line.replace("{{", "").replace("}}", "")).strip()


def authored_bytes(text, template_text):
    """Bytes of non-blank lines the leaf holds that its seed template does not.
    A leaf at a path the seed ships a template for (a collection README, an
    index, a runbook) is only as grown as the lines the plant added; a leaf the
    seed has no template for is authored in full."""
    inherited = {_norm(ln) for ln in _body(template_text).splitlines() if _norm(ln)}
    return sum(len(ln.strip()) for ln in _body(text).splitlines()
               if _norm(ln) and _norm(ln) not in inherited)


def is_substantive(plant, rel, templates):
    """A file states a fact when it exists, keeps no unfilled {{placeholder}},
    and carries enough of its OWN content — measured against the seed template
    it was authored from — to hold one. Deliberately mechanical: this asks
    whether growth reached the file, not whether what it wrote is good.

    The template is normally the seed's file at the SAME path; where the seed
    ships none there, `scaffold_for()` resolves the form the artifact was
    authored from (an agent node, an expertise node) and the seed files a copy
    would be identical to. Without that resolution the form's own instructional
    prose counts as this plant's authored content and a filled-in scaffold
    reads as knowledge."""
    f = plant / GRAPH_HOME / rel
    if not f.is_file():
        return False, "does not exist"
    raw = f.read_bytes()
    template = templates.get(rel)
    if template is None:
        # No template at this path: resolve the form the artifact was authored
        # from. `blobs` already contains that form's bytes, so the identity
        # test below is subsumed and only the same-path case still needs it.
        text_t, blobs = scaffold_for(templates.seed, rel)
        if raw in blobs:
            return False, ("byte-identical to the form it was authored from, "
                           "or to a seed file copied as a starting point")
        template = text_t.encode("utf-8") if text_t is not None else None
    elif template == raw:
        return False, "byte-identical to its seed template (an unfilled scaffold)"
    text = raw.decode("utf-8", errors="replace")
    for m in PLACEHOLDER.finditer(_body(text)):
        if PLACEHOLDER_PROSE.match(m.group(1)):
            return False, f"still carries the template placeholder {m.group(0)}"
    written = authored_bytes(text, (template or b"").decode("utf-8", errors="replace"))
    if written < MIN_SUBSTANTIVE_BYTES:
        detail = (f"holds {written} bytes this plant wrote — under the "
                  f"{MIN_SUBSTANTIVE_BYTES}-byte floor for a leaf that states "
                  f"a fact")
        if template is not None:
            detail += " (the rest is inherited from its seed template)"
        return False, detail
    return True, ""


def collection_leaves(plant, name):
    """Files under a collection, split into the ones that carry knowledge and
    the `.unfilled.md` markers that record a deliberate blank. Any `_`-named
    or `*.template.md` file is outside the collection's judgment: the
    seed-wide name convention for a delivered blank form, the same exclusion
    `graft-audit.py`'s scaffold audit applies. The filter reads names only,
    never content. A directory collection is walked to this plant's edge: a
    nested plant and a symlinked directory, the collection's own included,
    are another tree and hold none of its leaves (tools/plant_walk.py)."""
    if name.endswith("/"):
        files = sorted(plant_walk.files(plant, f"{GRAPH_HOME}/{name.rstrip('/')}", "*.md"))
    else:
        f = plant / GRAPH_HOME / name
        marker = f.with_name(f.stem + UNFILLED_SUFFIX)
        files = [q for q in (f, marker) if q.is_file()]
    files = [p for p in files
             if not (p.name.endswith(".template.md") or p.name.startswith("_"))]
    live = [p for p in files if not p.name.endswith(UNFILLED_SUFFIX)]
    unfilled = [p for p in files if p.name.endswith(UNFILLED_SUFFIX)]
    return live, unfilled


def _is_collection_descriptor(name, path):
    """True for a directory collection's own `index.md` / `README.md` — the
    file that describes the collection rather than adding knowledge to it.
    For a collection named as a single file the file IS the knowledge, so it
    is never its own descriptor."""
    return name.endswith("/") and path.stem.lower() in ("index", "readme")


def resolves(plant, ref):
    """Whether a cited path resolves — the yes/no reading of cite_problem,
    for the callers that do not report a reason."""
    return source_paths.cite_problem(plant, ref) is None


def graph_leaf_filled(plant, ref, templates):
    """Whether a cited path is a filled leaf of this plant's own graph — the
    thing an agent row exists to find. A source path, a directory, or a leaf
    still byte-identical to its scaffold is not."""
    _, raw, _ = source_paths.split_citation(ref)
    if not raw.startswith(GRAPH_HOME + "/") or not resolves(plant, raw):
        return False
    return is_substantive(plant, raw[len(GRAPH_HOME) + 1:], templates)[0]


LINK_RE = re.compile(r"\[([^\]]*)\]\(([^)\s]+)\)")


def index_names(plant, rel, *names):
    """Whether a table row of the index at `rel` names one of `names` whole —
    as a cell, a backticked or bold cell, or a link's text or target stem.
    Whole-cell, never substring: graph-lint's first index check asked
    `stem in text` and passed a page whose stem sat inside a sibling's name
    (7.9.0). Header rows are harmless here — a column is not called `tsx`."""
    f = plant / GRAPH_HOME / rel
    if not f.is_file():
        return False
    want = {n.strip().lower() for n in names if n and n.strip()}
    for line in f.read_text(encoding="utf-8", errors="replace").splitlines():
        if not line.lstrip().startswith("|"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if all(re.fullmatch(r":?-{2,}:?", c) for c in cells if c):
            continue
        for cell in cells:
            m = LINK_RE.fullmatch(cell)
            cands = {m.group(1), Path(m.group(2)).stem} if m else {cell.strip("`*")}
            if any(c.strip().lower() in want for c in cands):
                return True
    return False


def file_names_row(plant, rel, *names):
    """Whether the file at `rel` names one of `names` — in a table row (via
    `index_names`) or a Markdown heading. `plans/objectives.md` is one file for
    every `objective` row, so a row it does not name is a false COVERED exactly
    like the twenty-four-row index that named none of an incidental item: one
    artifact satisfies eight rows only if each row can point at the section that
    is its own. A heading token is matched whole, never as a substring, for the
    same reason `index_names` matches a whole cell — `o1` must not answer for a
    heading that only mentions `o10`."""
    if index_names(plant, rel, *names):
        return True
    f = plant / GRAPH_HOME / rel
    if not f.is_file():
        return False
    want = {n.strip().lower() for n in names if n and n.strip()}
    for line in f.read_text(encoding="utf-8", errors="replace").splitlines():
        s = line.lstrip()
        if not s.startswith("#"):
            continue
        tokens = {t.lower() for t in re.findall(r"[A-Za-z0-9-]+", s.lstrip("#"))}
        if want & tokens:
            return True
    return False


# A snapshot path named inside a `raw:` value, per SPEC-0001 §6: a maximal run
# of `[A-Za-z0-9._/-]` that BEGINS `raw/` and ends in a 1-5 character extension.
# The lookbehind is what makes the run maximal, and it is why a long-form
# `docs/graph/sources/raw/x.html` carries no existence claim (the disclosed
# residual AUDIT_RAW_PATH_WRITTEN_LONG_FORM_IS_UNSCANNED); backticks, brackets,
# parentheses and a trailing `.,;)]` fall outside the class, so they delimit the
# run rather than join it. A prose filename, a bare URL and a backticked
# `claude-code.md` never begin `raw/`, so none of them is opened.
RAW_TOKEN_RE = re.compile(
    r"(?<![A-Za-z0-9._/-])raw/[A-Za-z0-9._/-]*\.[A-Za-z0-9]{1,5}(?![A-Za-z0-9])")
# `raw/` is relative to the PARENT of RAW_DIR, because RAW_DIR is `sources/raw`.
RAW_TOKEN_BASE = Path(RAW_DIR).parent.as_posix()


def raw_retained(plant, rel):
    """Whether a normalized snapshot keeps its provenance: a `raw:` line in its
    metadata block naming the snapshot(s) kept — each of which is OPENED, never
    assumed — or the reason none was, or, for a page that names no path at all,
    a raw sibling under sources/raw/ (`<stem>-<date>.<ext>` or `<stem>.<ext>`).

    "When the license permits" was the research skill's only out, and an out
    nobody has to record is one every scout takes: the plant this closed on
    cited 23 library pages to one retrieval date with not a single artifact
    behind it, and the next graft audited a pass it could not re-inspect.

    SPEC-0001 §6 fixes the evaluation order, and the order IS the contract. A
    value that names paths is decided by those paths alone: the sibling scan
    keeps its job — "this page named nothing, is a snapshot here anyway" — and
    loses its veto over a page that did name something. It held that veto
    silently, and both halves shipped: four pages of a plant whose snapshots
    were all on disk were reported missing because the filenames came from the
    upstream document rather than the page's slug, while a page pointing at a
    snapshot that genuinely was not there passed on a same-stem coincidence."""
    f = plant / GRAPH_HOME / rel
    val = parse_frontmatter(f).get(RAW_KEY)
    val = (val if isinstance(val, str) else " ".join(val or [])).strip()

    tokens = list(dict.fromkeys(RAW_TOKEN_RE.findall(val)))
    if tokens:
        # Every token must resolve, and the finding names the filesystem path
        # that was opened, so a reader can `ls` the same string the tool tested.
        missing = [(t, f"{GRAPH_HOME}/{RAW_TOKEN_BASE}/{t}") for t in tokens
                   if not (plant / GRAPH_HOME / RAW_TOKEN_BASE / t).is_file()]
        if missing:
            return False, "names " + "; ".join(
                f"`{RAW_KEY}: {t}`, which does not exist — resolved to {p}"
                for t, p in missing)
        return True, ""

    # No path named: byte-for-byte the behaviour that shipped.
    raw_dir = plant / GRAPH_HOME / RAW_DIR
    if raw_dir.is_dir() and any(
            q.is_file() and (q.stem == f.stem or q.name.startswith(f.stem + "-"))
            for q in raw_dir.iterdir()):
        return True, ""
    if not val:
        return False, (f"retains no raw snapshot under {GRAPH_HOME}/{RAW_DIR}/ "
                       f"and states no reason — its metadata block's `{RAW_KEY}:` "
                       f"line names the snapshot kept, or why none was (the "
                       f"license, a host without fetch, an MCP summary with no "
                       f"page behind it)")
    if re.fullmatch(r"[\w./-]+\.[A-Za-z0-9]{1,5}", val):
        # One bare token, no `raw/` prefix: resolved against sources/raw/, the
        # resolution that shipped and is kept verbatim so no existing plant
        # changes meaning. What it resolves to is OPENED, exactly as a prefixed
        # token's is — the two branches print the same existence verdict, so
        # they owe the same check, and a branch that prints the verdict without
        # performing it reports a snapshot missing while it sits at the path
        # the message names.
        if (plant / GRAPH_HOME / RAW_DIR / val).is_file():
            return True, ""
        return False, (f"names `{RAW_KEY}: {val}`, which does not exist — "
                       f"resolved to {GRAPH_HOME}/{RAW_DIR}/{val}")
    return True, ""


# ------------------------------------------------------------------- record

def load_record(plant):
    f = plant / RECORD_REL
    if not f.is_file():
        return None
    try:
        rec = json.loads(f.read_text(encoding="utf-8"))
    except json.JSONDecodeError as e:
        die(f"{RECORD_REL} is not valid JSON: {e}")
    if not isinstance(rec, dict):
        die(f"{RECORD_REL} must hold a JSON object")
    # Plan and lint both index named rows by name. Validate before either
    # can silently select the last answer and planning writes it back.
    for key, label in (("collections", "collection"), ("agents", "agent"),
                       ("experts", "expert"), ("inventory", "inventory"),
                       ("needs", "need")):
        rows(rec, key, label)
    return rec


def seed_version(seed):
    mf = seed / "manifest.json"
    if mf.is_file():
        try:
            return json.loads(mf.read_text(encoding="utf-8")).get("version")
        except json.JSONDecodeError:
            return None
    return None


def _stamp(plant):
    f = plant / STAMP_REL
    if f.is_file():
        try:
            val = json.loads(f.read_text(encoding="utf-8"))
            if isinstance(val, dict):
                return val
        except json.JSONDecodeError:
            return {}
    return {}


def plant_seed_version(plant):
    return _stamp(plant).get("version")


def plant_projections(plant):
    """The harness directories this plant's roster is projected into, read from
    the stamp `install.sh` wrote. The installer owns that mapping because the
    installer is what creates the directories; keeping a copy here was a second
    home for one fact, and a second home drifts — a renamed directory or a
    changed filename pattern would have gone on being demanded, or stopped
    being demanded, with nothing to notice.

    Returns None when the stamp records none, which is a different answer from
    "this plant has no harnesses" and is reported as such rather than passing
    every projection check by default."""
    stamp = _stamp(plant)
    raw = stamp.get("agent_projections")
    if not isinstance(raw, list) or not raw:
        return None
    out = []
    for entry in raw:
        if not isinstance(entry, dict):
            return None
        tool, path, verbatim = (entry.get(k) for k in ("tool", "path", "verbatim"))
        if (not isinstance(tool, str) or not tool.strip() or not isinstance(verbatim, bool)
                or not isinstance(path, str) or "{name}" not in path
                or Path(path).is_absolute() or ".." in Path(path).parts):
            return None
        out.append((tool, path, verbatim))
    # A partial stamp must not silently exempt a recorded host.
    tools = stamp.get("tools")
    if isinstance(tools, str) and set(tools.split()) - {tool for tool, _, _ in out}:
        return None
    return out


# An ordering prefix on a roster filename is presentation, not identity, and
# `install.sh` strips this prefix when it writes projections by callable name.
ORDER_PREFIX_RE = re.compile(r"^\d+-")


def spawn_name(stem):
    """The name an agent file is callable by, from its filename.

    Harnesses disagree about which identifier that is, so neither one settles
    it alone: one spawns a subagent by the frontmatter `name`, another
    discovers the roster by filename and its projection carries no `name` at
    all, and a third has no `name` key in its agent contract to read. What
    every one of them needs is that the two AGREE, with the ordering prefix a
    file may carry for its reader taken off first — which is the relationship
    the seed's own roster keeps, and the rule a check applied to somebody
    else's roster has to encode."""
    return ORDER_PREFIX_RE.sub("", stem)


def plant_experts(plant, seed):
    """Every expert the PLANT authored, derived from its own graph rather than
    from the record — `docs/graph/agents/` is where 6.0.0 put every agent node,
    and anything there the SEED did not put there is this project's own.

    Seed-ness is derived from the seed's roster, never from the file's own
    `origin:`. Trusting the declaration inverted the check it was paired with:
    an expert copied from a seed agent as a starting point keeps `origin: seed`,
    and the one wrong value the `origin: project` finding exists to catch was
    the single value that made the file invisible to it.

    Keyed by FILE STEM, because that is what the installer projects by
    (`03-reviewer.md` -> `.claude/agents/03-reviewer.md`). Keying by the
    frontmatter `name` asked for a projection at a path nothing writes, and
    collapsed two files that happened to share a name into one row."""
    out = {}
    adir = plant / GRAPH_HOME / "agents"
    if not adir.is_dir():
        return out
    seeded = {p.stem for p in (seed / "agents").glob("*.md")}
    for p in sorted(adir.glob("*.md")):
        if p.stem in seeded:
            continue
        fm = parse_frontmatter(p)
        reads = fm.get("plant_knowledge") or []
        if isinstance(reads, str):
            reads = [reads]
        out[p.stem] = {"path": p, "origin": str(fm.get("origin") or "").strip(),
                       "declared_name": str(fm.get("name") or "").strip(),
                       "reads": list(reads)}
    return out


def needs_staffing(item, closed=False):
    """Whether an inventory item has to answer the staffing question at all.

    `closed` is a row that has declared itself ABSENT or UNKNOWN. Such a row is
    held to what it DECLARES — core significance asks the staffing question
    wherever it is written — but not to the kind-derived arm: what a row of a
    given kind owes once it has established its absence is the open question
    behind KIND_PLAN (grill.md §12 row 11), and answering it here in passing is
    exactly the decision this pass declined to make."""
    if closed:
        return item.get("significance") == "core"
    return (item.get("kind") in STAFFED_KINDS
            or item.get("significance") == "core")


# The inventory kinds whose expertise node also owns the stack's testing idiom:
# how a test is written in it here (SPEC-0011
# LANGUAGE_EXPERTISE_OWNS_ITS_TESTING_IDIOM). The tester writes against it and
# the worth check's reviewer reads it; a language is the stack a test is in.
TESTING_IDIOM_KINDS = ("language",)
TESTING_IDIOM_KEY = "{slug}.testing-idiom"


def testing_idiom_gap(plant, item):
    """Why the item's expertise node does not yet own its testing idiom, or
    None when it does or the item owes none."""
    if item.get("kind") not in TESTING_IDIOM_KINDS or item.get("significance") == "incidental":
        return None
    slug = item.get("slug") or slugify(item.get("name", ""))
    rel = EXPERTISE_PATH.format(slug=slug)
    key = TESTING_IDIOM_KEY.format(slug=slug)
    owns = parse_frontmatter(plant / GRAPH_HOME / rel).get("owns") or [] \
        if (plant / GRAPH_HOME / rel).is_file() else []
    if isinstance(owns, str):
        owns = [owns]
    if key in owns:
        return None
    return (f"{GRAPH_HOME}/{rel} owns no `{key}` — a language's expertise node "
            f"carries how a test is written in it here (the runner and where its "
            f"tests live, how a test feeds inputs to the code it guards, what a "
            f"fixture is), which the tester writes against")


def blank_row(**kw):
    row = {"status": "", "evidence": [], "reason": "", "searched": [],
           "blocker": ""}
    row.update(kw)
    return row


# ------------------------------------------------------------- plant needs
#
# A capability the seed landed reads a fact only the plant can supply: the
# gate commands it runs, the model each class runs on, the billing that sets
# its cache lifetimes, where a host reports token usage, which paths are trust
# paths, where its tests live, an engine the cycle driver can read. Installing
# the capability carries it; it is grown when the plant supplies the fact. Each
# need is probed from the plant's own files on every run (SPEC-0011), so the
# record holds no verdict about it a later edit could leave stale: `--plan`
# writes one row per need with what the probe found, and keeps only the
# owner's answer (`status: ABSENT` with a `reason`) when the owner decided the
# plant goes without. An unconfigured need is named as not configured for this
# plant, never as clean. It fails the gate of a fresh growth and is a note after
# a graft (the owner's decision of 2026-11-11); either way the capability keeps
# its safe default (inherit the caller's model, `not recorded`, read every
# increment as a trust path, the worth check's own "not configured" line), so
# no work a plant runs day to day waits on it.

RUNBOOK_REL = "runbooks/verification.md"
GATE_PLACEHOLDER_ROW = re.compile(r"^\|\s*`<gate>`\s*\|", re.M)
MAP_ROW = re.compile(r"^\|\s*(authoring|investigation)\s*\|\s*(\w+)\s*\|(.*)\|\s*$", re.M)
MAP_COLUMNS = {"prime-agent": "Prime Agent", "opencode": "opencode"}
FACT_LINE = "^- {}:[ \t]*(.+)$"
CACHE_FACTS = ("Billing", "Lead cache lifetime", "Worker cache lifetime")
TOKEN_FACT = "Token usage"
TRANSCRIPT_HOSTS = ("claude-code",)
SPAWNING_HOSTS = ("opencode", "prime-agent", "codex", "github-copilot")


def _read(path):
    try:
        return path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return None


def _section(text, heading):
    m = re.search(rf"^## {re.escape(heading)}\s*$(.*?)(?=^## |\Z)", text, re.M | re.S)
    return m.group(1) if m else None


def _fact(text, name):
    """The value of a `- Name: value` line, None when the line is absent, ""
    when it still holds its `<placeholder>`."""
    m = re.search(FACT_LINE.format(re.escape(name)), text, re.M)
    if not m:
        return None
    return "" if "<" in m.group(1) else m.group(1).strip()


def stamped_tools(plant):
    raw = _stamp(plant).get("tools") or ""
    return raw.split() if isinstance(raw, str) else [str(t) for t in raw]


def need_gate_output(plant, seed, tools):
    text = _read(plant / GRAPH_HOME / RUNBOOK_REL)
    tail = ("so no gate of this plant is recorded as printing its failing ids and "
            "a one-line summary with its log kept (verify.null-result), and no slow "
            "command is marked to run detached or before the spawn "
            "(toolcraft.bounded-execution)")
    if text is None:
        return f"{GRAPH_HOME}/{RUNBOOK_REL} does not exist, {tail}"
    if GATE_PLACEHOLDER_ROW.search(text):
        return (f"{GRAPH_HOME}/{RUNBOOK_REL} still holds the template's placeholder "
                f"gate row `<gate>`, {tail}")
    gates = _section(text, "Gates") or ""
    rows = [r for r in re.findall(r"^\|\s*`([^`]+)`\s*\|", gates, re.M)
            if r != "worth-check"]
    if not rows:
        return (f"{GRAPH_HOME}/{RUNBOOK_REL} names no gate of this plant beyond "
                f"the worth check, {tail}")
    return None


def need_cycle_driver(plant, seed, tools):
    text = _read(plant / GRAPH_HOME / "grill-lint.py")
    if text is None:
        return (f"{GRAPH_HOME}/grill-lint.py does not exist, so {GRAPH_HOME}/cycle.py "
                f"reads the plan through the seed template's engine")
    if "def plan_graph(" not in text or "def pack(" not in text:
        return (f"{GRAPH_HOME}/grill-lint.py predates {GRAPH_HOME}/cycle.py (no "
                f"plan_graph or pack), so the cycle driver reads §9 through the "
                f"seed template's engine and its configuration; graft Phase 3 "
                f"reconciles the plant's engine")
    return None


def need_model_map(plant, seed, tools):
    text = _read(plant / GRAPH_HOME / MODEL_MAP)
    inherit = "so every agent runs on its caller's model"
    if text is None:
        return f"{GRAPH_HOME}/{MODEL_MAP} does not exist, {inherit}"
    map_text = _section(text, "Map") or ""
    header = next((ln for ln in map_text.splitlines()
                   if ln.startswith("|") and "Class" in ln), "")
    cols = [c.strip() for c in header.strip().strip("|").split("|")][2:]
    rows = [[c.strip() for c in m.group(3).split("|")] for m in MAP_ROW.finditer(map_text)]
    filled = lambda cell: bool(cell) and "<" not in cell
    codex = {(m[1], m[2]): m[3].strip() for m in MAP_ROW.finditer(_section(text, "Codex") or "")}
    if not any(filled(c) for row in rows for c in row) and not any(filled(c) for c in codex.values()):
        return f"{GRAPH_HOME}/{MODEL_MAP} is unfilled, {inherit}"
    gaps = []
    if "codex" in tools:
        pairs = (("authoring", "high"), ("authoring", "medium"), ("authoring", "low"),
                 ("investigation", "medium"), ("investigation", "low"))
        empty = sum(not filled(codex.get(pair)) for pair in pairs)
        if empty:
            gaps.append(f"its Codex section lacks a choice in {empty} of {len(pairs)} rows, "
                        "so those spawns inherit the caller's model")
    for host, col in MAP_COLUMNS.items():
        if host not in tools or col not in cols:
            continue
        i = cols.index(col)
        empty = sum(1 for row in rows if i >= len(row) or not filled(row[i]))
        if empty:
            gaps.append(f"its {col} column holds the placeholder in {empty} of "
                        f"{len(rows)} rows, so those {host} agents run on their "
                        f"caller's model")
    return "; ".join(gaps) or None


def need_cache_lifetime(plant, seed, tools):
    if not set(TRANSCRIPT_HOSTS) & set(tools):
        return None
    text = _read(plant / GRAPH_HOME / MODEL_MAP)
    tail = ("so the lead's and the workers' prompt-cache lifetimes are the host's "
            "defaults, which nobody chose for this plant's billing "
            "(integrations/claude-code/README.md)")
    if text is None:
        return f"{GRAPH_HOME}/{MODEL_MAP} does not exist, {tail}"
    values = {name: _fact(text, name) for name in CACHE_FACTS}
    if all(v is None for v in values.values()):
        return (f"{GRAPH_HOME}/{MODEL_MAP} records no billing mode or cache "
                f"lifetime (the page predates its `## Billing and cache lifetime` "
                f"section, which the seed's templates/docs/models.md carries), {tail}")
    open_ = [n for n, v in values.items() if not v]
    if open_:
        return (f"{GRAPH_HOME}/{MODEL_MAP} leaves {', '.join(open_)} unfilled, {tail}")
    return None


def need_token_ledger(plant, seed, tools):
    hosts = [t for t in tools if t in SPAWNING_HOSTS]
    if not hosts:
        return None
    text = _read(plant / GRAPH_HOME / MODEL_MAP) or ""
    if _fact(text, TOKEN_FACT):
        return None
    return (f"{GRAPH_HOME}/{MODEL_MAP} records no `{TOKEN_FACT}:` reader for "
            f"{', '.join(hosts)}, and brief.py reads a usage transcript on Claude "
            f"Code only, so the Tokens line of `brief.py --log` reads `not "
            f"recorded` for a spawn there; record how the lead obtains a spawn's "
            f"usage JSON on that host (`brief.py --tokens <spawn id> --usage <file>`)")


def need_trust_paths(plant, seed, tools):
    nodes = plant / GRAPH_HOME / "nodes"
    for p in sorted(nodes.rglob("*.md")) if nodes.is_dir() else []:
        head = (_read(p) or "").split("---", 2)
        fm = head[1] if len(head) == 3 else ""
        if re.search(r"^kind:\s*crosscut\s*$", fm, re.M) \
                and re.search(r"^trust:\s*true\s*$", fm, re.M | re.I):
            return None
    return (f"no crosscut node under {GRAPH_HOME}/nodes/ carries `trust: true`, "
            f"so brief.py reads every increment as on a trust path and owes each a "
            f"tester RED spawn (SPEC-0008); mark each security, data-integrity or "
            f"money crosscut `trust: true` with the paths it claims "
            f"(`graph-lint.py --trust-unsettled` names the candidates)")


def _test_globs(path):
    import ast
    try:
        tree = ast.parse(_read(path) or "")
    except SyntaxError:
        return None
    for node in tree.body:
        if isinstance(node, ast.Assign) and any(
                isinstance(t, ast.Name) and t.id == "TEST_GLOBS" for t in node.targets):
            try:
                return ast.literal_eval(node.value)
            except ValueError:
                return None
    return None


def need_test_layout(plant, seed, tools):
    have = _test_globs(plant / GRAPH_HOME / "spec-lint.py")
    if not have:
        return (f"{GRAPH_HOME}/spec-lint.py sets no TEST_GLOBS, so the spec lint "
                f"and the worth check read no test of this plant "
                f"(grow.gate.spec-wired)")
    if have == _test_globs(seed / "templates" / "knowledge-graph" / "spec-lint.py"):
        return (f"TEST_GLOBS in {GRAPH_HOME}/spec-lint.py is still the seed's "
                f"default, which no owner confirmed, so the spec lint and the "
                f"worth check read only the conventional test layouts "
                f"(grow.gate.spec-wired)")
    return None


# (id, what the plant supplies, its probe). One home: the grow step
# `grow.plant-needs` and SPEC-0011 §6 quote this table.
NEEDS = (
    ("gate-output", "the plant's gate commands in runbooks/verification.md, "
     "each printing its failing ids and a one-line summary and keeping its log, "
     "the slow ones marked", need_gate_output),
    ("cycle-driver", "a plan-reading engine the cycle driver can use "
     "(docs/graph/grill-lint.py with plan_graph and pack)", need_cycle_driver),
    ("model-map", "a model for each class and effort on each host that reads "
     "docs/graph/models.md (delegation.model-map)", need_model_map),
    ("cache-lifetime", "the billing mode and the lead's and workers' cache "
     "lifetimes the owner chose, in docs/graph/models.md", need_cache_lifetime),
    ("token-ledger", "where each host other than Claude Code reports a spawn's "
     "token usage, in docs/graph/models.md", need_token_ledger),
    ("trust-paths", "the trust-path marking: `trust: true` on each security, "
     "data-integrity or money crosscut", need_trust_paths),
    ("test-layout", "TEST_GLOBS in docs/graph/spec-lint.py set to the layout "
     "the owner confirmed", need_test_layout),
)
# The hosts whose plants owe a need at all; None is every plant.
NEED_HOSTS = {"cache-lifetime": TRANSCRIPT_HOSTS, "token-ledger": SPAWNING_HOSTS}


def plant_needs(plant, seed, rec=None):
    """[(id, what, detail or None, declined reason or None)] for each need this
    plant owes, in table order."""
    tools = stamped_tools(plant)
    answered = {n.get("name"): n for n in (rec or {}).get("needs") or []
                if isinstance(n, dict)}
    out = []
    for name, what, probe in NEEDS:
        hosts = NEED_HOSTS.get(name)
        if hosts is not None and not set(hosts) & set(tools):
            continue
        detail = probe(plant, seed, tools)
        row = answered.get(name) or {}
        declined = None
        if detail and str(row.get("status") or "").strip().upper() == "ABSENT" \
                and str(row.get("reason") or "").strip():
            declined = str(row["reason"]).strip()
        out.append((name, what, detail, declined))
    return out


def do_plan(plant, seed, opt):
    """Create or refresh the plan. Required collection and agent rows come from
    the seed, so a seed that grew a new collection gives every plant a new blank
    row to answer. Rows already filled are preserved verbatim — planning never
    overwrites a verdict growth earned. Each inventory item gets its planned
    artifacts and its grounding obligation filled in from its kind where they
    are empty."""
    rec = load_record(plant) or {}
    rec["schema"] = SCHEMA
    rec.setdefault("run", "grow")
    rec["seed_version"] = seed_version(seed)
    rec.setdefault("inventory", [])

    added = []
    cols = {c.get("name"): c for c in rec.get("collections", []) if c.get("name")}
    for name in required_collections(seed):
        if name not in cols:
            cols[name] = blank_row(name=name, leaves=0)
            added.append(f"collection {name}")
    rec["collections"] = [cols[k] for k in sorted(cols)]

    ags = {a.get("name"): a for a in rec.get("agents", []) if a.get("name")}
    for name, reads in required_agents(seed).items():
        if name not in ags:
            ags[name] = blank_row(name=name, reads=reads, artifacts=[])
            added.append(f"agent {name}")
        else:
            ags[name]["reads"] = reads      # the seed owns this fact, not the record
        # A declared collection whose subject this project has not got is
        # closed here, one entry at a time, rather than pinning the row open.
        ags[name].setdefault("absent", {})
    rec["agents"] = [ags[k] for k in sorted(ags)]

    # The expert set comes from the plant's own graph, so an expert authored in
    # Phase 4 becomes a required row on the next plan — and stays one.
    exs = {e.get("name"): e for e in rec.get("experts", []) if e.get("name")}
    for name, info in plant_experts(plant, seed).items():
        if name not in exs:
            exs[name] = blank_row(name=name, motivated_by=[],
                                  home=f"{GRAPH_HOME}/agents/{name}.md")
            added.append(f"expert {name}")
        exs[name]["reads"] = info["reads"]   # the agent file owns this fact
        exs[name].setdefault("absent", {})
    rec["experts"] = [exs[k] for k in sorted(exs)]

    majors = {}
    for item in rec["inventory"]:
        slug = item.get("slug") or slugify(item.get("name", ""))
        item["slug"] = slug
        # Computed once per slug: it walks the whole inventory, and the hint
        # loop below asks the same question of the same rows.
        if slug not in majors:
            majors[slug] = majors_in_play(rec, slug)
        expect, ground = planned_artifacts(item, majors[slug])
        # Migration is one-directional in both columns. `expect` is a UNION:
        # a kind that gains an obligation (a `domain` row that now owes its
        # best-practices page) reaches an already-planned record through no
        # other path — lint iterates the recorded `expect` and never asserts
        # that what a kind owes is a subset of it — so the newly owed paths are
        # added here, and the hand-written ones the tool cannot derive are kept.
        existing = item.get("expect") or []
        have = {(row.get("path") if isinstance(row, dict) else str(row))
                for row in existing}
        for row in expect:
            if row.get("path") not in have:
                existing.append(row)
        item["expect"] = existing
        item.setdefault("grounding", {})
        # Grounding only ever RISES. A kind that now demands external evidence
        # (a `domain` row, false on every grown plant) is raised to required;
        # a kind that does not keeps whatever the record carried. Lowering it
        # would silently drop an obligation, so `ground` false never overwrites
        # a recorded true.
        if ground:
            item["grounding"]["required"] = True
        else:
            item["grounding"].setdefault("required", ground)
        item["grounding"].setdefault("sources", [])
        if needs_staffing(item):
            item.setdefault("expert", {})

    # The probe answers each need; the record keeps only the owner's answer.
    kept = {n.get("name"): n for n in rec.get("needs") or [] if isinstance(n, dict)}
    needs = plant_needs(plant, seed, rec)
    rec["needs"] = [{"name": name, "what": what, "configured": detail is None,
                     "detail": detail or "",
                     "status": (kept.get(name) or {}).get("status", ""),
                     "reason": (kept.get(name) or {}).get("reason", "")}
                    for name, what, detail, _declined in needs]

    out = plant / RECORD_REL
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(rec, indent=2, ensure_ascii=False) + "\n",
                   encoding="utf-8")
    # A `domain` row now carries a mechanical plan (its best-practices page and
    # its `domain.{slug}` node), so `expect` is never empty and the old
    # empty-expect prompt would never fire. The hand work a domain owes moved to
    # its grounding: retrieve the upstream literature and cite it. Re-key the
    # prompt on the kind and the empty `sources`, or it dies silently.
    ungrounded = [i.get("name") for i in rec["inventory"]
                  if i.get("kind") == "domain"
                  and not (i.get("grounding") or {}).get("sources")]
    # An `objective` row's expertise is grounded one hop away, through the
    # `grounded_by` edge naming the domain rows it rests on. The tool cannot
    # derive that edge from source, so it prompts for it.
    ungrounded_by = [i.get("name") for i in rec["inventory"]
                     if i.get("kind") == "objective" and not i.get("grounded_by")]
    blank = [c["name"] for c in rec["collections"] if not c.get("status")]
    blank += [f"agent:{a['name']}" for a in rec["agents"] if not a.get("status")]
    print(f"  planned {out}")
    print(f"  collections: {len(rec['collections'])}   "
          f"agents: {len(rec['agents'])}   experts: {len(rec['experts'])}   "
          f"inventory items: {len(rec['inventory'])}")
    for a in added:
        print(f"  NEW ROW      {a}")
    until = ('until then the graft lists it under "Grafted but not yet grown" '
             'with its reason' if opt.get("after-graft")
             else "the coverage gate fails until then")
    for name, what, detail, declined in needs:
        if detail and not declined:
            print(f"  PLANT NEED   {name} — not configured for this plant: {detail}. "
                  f"Supply {what} (grow.plant-needs), or record the owner's "
                  f"decision to go without in this row; {until}")
    if not rec["inventory"]:
        print("  !! the inventory is empty — growth has nothing to be held to. "
              "Fill it from the scouts' reconciled ledgers (one row per "
              "language, runtime, framework, dependency, infrastructure "
              "component, datastore, external/AI service, design surface, "
              "regulatory exposure, domain, and objective the source shows) and "
              "re-run --plan.")
        return 1
    for name in ungrounded:
        print(f"  NEEDS GROUNDING domain {name} — this domain now owes external "
              f"grounding; dispatch a research-scout for the upstream "
              f"literature, normalize it under sources/, and cite it")
    for name in ungrounded_by:
        print(f"  NEEDS GROUNDED_BY objective {name} — name the domain slugs in "
              f"this record whose expertise this objective rests on; each must "
              f"be a domain row whose own grounding is required")
    for item in rec["inventory"]:
        slug = item.get("slug", "")
        if majors.get(slug) and KIND_PLAN.get(item.get("kind", ""), ((), False, False))[2]:
            print(f"  NEEDS COMPOSITION {slug} runs majors "
                  f"{', '.join(majors[slug])} — expertise.{slug} composes one child "
                  f"per major, and each child's load_when carries that "
                  f"target's own tokens")
        gap = testing_idiom_gap(plant, item)
        if gap:
            print(f"  NEEDS TESTING IDIOM {item.get('kind')} {item.get('name', '?')} — "
                  f"{gap}")
        if needs_staffing(item) and "warranted" not in (item.get("expert") or {}):
            print(f"  NEEDS EXPERT {item.get('kind', 'item')} "
                  f"{item.get('name', '?')} — this surface owes an expertise "
                  f"node either way; record whether it ALSO warrants an agent "
                  f"of its own, and which of {', '.join(SPAWN_TRIGGERS)} that "
                  f"agent needs which a node cannot serve")
    if blank:
        print(f"  {len(blank)} row(s) still unanswered — that is the work, "
              f"not a defect, until growth declares itself done.")
    return 0


# --------------------------------------------------------------------- lint

def check_row_shape(label, row, findings):
    """Every answered row keeps the promise its status makes: COVERED cites
    evidence, ABSENT names a reason and where it looked, UNKNOWN names its
    blocker. A status outside the vocabulary is not a lesser answer, it is no
    answer."""
    status = (row.get("status") or "").strip().upper()
    if not status:
        findings.append(Finding("BLANK", label,
                                "no status — growth never reached this row"))
        return None
    if status not in STATUSES:
        findings.append(Finding("BLANK", label,
                                f"status {status!r} is not one of "
                                f"{', '.join(STATUSES)}"))
        return None
    if status == "ABSENT":
        if not (row.get("reason") or "").strip():
            findings.append(Finding("UNJUSTIFIED", label,
                                    "ABSENT with no reason — an absence is a "
                                    "fact only when it is established"))
        elif not row.get("searched"):
            findings.append(Finding("UNJUSTIFIED", label,
                                    "ABSENT with a reason but no searched "
                                    "paths — name where you looked"))
    if status == "UNKNOWN" and not (row.get("blocker") or "").strip():
        findings.append(Finding("UNJUSTIFIED", label,
                                "UNKNOWN with no named blocker"))
    return status


def lint_collections(plant, seed, rec, templates, findings):
    have = {c.get("name"): c for c in rec.get("collections", []) if c.get("name")}
    for name in required_collections(seed):
        label = f"collection {name}"
        row = have.get(name)
        if row is None:
            findings.append(Finding("MISSING", label,
                                    "the seed installs this collection and the "
                                    "record does not answer for it — re-run "
                                    "--plan, then cover it or establish its "
                                    "absence"))
            continue
        status = check_row_shape(label, row, findings)
        if status is None:
            continue
        if status == "UNKNOWN" and (row.get("blocker") or "").strip():
            # The branch lint_inventory has carried since the disclosure duty
            # landed, and this reader never got: a row closing UNKNOWN with a
            # named blocker becomes a non-fatal finding, so it reaches the
            # summary's carried count and lint_disclosure's SILENT check
            # instead of leaving no trace at all.
            findings.append(Finding("UNKNOWN", label, row["blocker"]))
        live, unfilled = collection_leaves(plant, name)
        if status == "COVERED":
            substantive = [p for p in live
                           if is_substantive(
                               plant,
                               p.relative_to(plant / GRAPH_HOME).as_posix(),
                               templates)[0]]
            if not substantive:
                detail = ("claimed COVERED but holds no leaf that states a "
                          "fact")
                if unfilled:
                    detail += (f" — {len(unfilled)} leaf/leaves are "
                               f"`.unfilled.md`, the plant's own record that "
                               f"it declined to fill them")
                findings.append(Finding("CONTRADICTED", label, detail))
            for ref in row.get("evidence", []):
                why = source_paths.cite_problem(plant, ref)
                if why:
                    findings.append(Finding("DANGLING", label,
                                            f"cites {ref!r}, which {why}"))
            if name == "sources/":
                lint_sources(plant, label, templates, findings)
        if status == "ABSENT" and live:
            # Classify by what a leaf CONTAINS, never by whether the seed
            # happens to template its path. Asking the path answers a
            # different question: it calls a leaf the plant genuinely authored
            # an unfilled scaffold forever, which makes the gate unpassable
            # for a steward who did exactly what the contract asks — state the
            # absence and the paths searched. `is_substantive` is the one
            # definition of "states a fact"; the COVERED branch above already
            # uses it, and a second definition is how two tools drift apart.
            authored, identical, hollow = [], [], []
            for q in live:
                qrel = q.relative_to(plant / GRAPH_HOME).as_posix()
                ok, why = is_substantive(plant, qrel, templates)
                if ok:
                    # A collection's own index/README is where an absence is
                    # stated, so an authored one is the record, not a
                    # contradiction. Any OTHER authored leaf is content, and
                    # content means the collection is not absent.
                    if not _is_collection_descriptor(name, q):
                        authored.append(q.name)
                elif "byte-identical" in why:
                    identical.append(q.name)
                else:
                    hollow.append((q.name, why))
            if authored:
                findings.append(Finding("CONTRADICTED", label,
                                        f"claimed ABSENT but the collection "
                                        f"holds {len(authored)} authored "
                                        f"leaf/leaves ({', '.join(authored[:3])})"))
            elif identical:
                # The seed's own README/index sitting in an honestly-empty
                # collection is not a contradiction — it is a scaffold the
                # steward has not disposed of yet. Byte-identity is what
                # `--unfilled` judges, so that remedy can act on these.
                findings.append(Finding("CONTRADICTED", label,
                                        f"claimed ABSENT but still carries the "
                                        f"seed's unfilled scaffold "
                                        f"({', '.join(identical[:3])}) — rename "
                                        f"it with `graft-audit.py <plant> "
                                        f"<seed> --unfilled --rename` so the "
                                        f"router stops reading it as knowledge"))
            elif hollow:
                # Started and abandoned: no longer byte-identical, so
                # `--unfilled` cannot see it and naming that remedy here would
                # send the steward to a command that reports zero. Say what is
                # actually wrong with the leaf and let them finish or remove it.
                shown = ", ".join(f"{n} ({w})" for n, w in hollow[:2])
                findings.append(Finding("CONTRADICTED", label,
                                        f"claimed ABSENT but holds a leaf that "
                                        f"neither states a fact nor records a "
                                        f"deliberate blank — {shown}. Finish it, "
                                        f"or remove it so the router stops "
                                        f"reading it as knowledge"))


def lint_sources(plant, label, templates, findings):
    """Every normalized snapshot in a COVERED sources/ keeps its provenance —
    the raw artifact, or the recorded reason there is none. Reported once, at
    the collection, rather than once per inventory item that cites it."""
    d = plant / GRAPH_HOME / NORMALIZED_DIR
    if not d.is_dir():
        return
    for q in sorted(d.glob("*.md")):
        if q.name.endswith(UNFILLED_SUFFIX) or q.stem.lower() in ("index", "readme"):
            continue
        rel = q.relative_to(plant / GRAPH_HOME).as_posix()
        if not is_substantive(plant, rel, templates)[0]:
            continue
        ok, why = raw_retained(plant, rel)
        if not ok:
            findings.append(Finding("UNJUSTIFIED", label,
                                    f"{GRAPH_HOME}/{rel} {why}"))


def absence_found_something(plant, label, row, templates, findings):
    """An agent or expert row claimed ABSENT names, in `searched`, where the
    material would be and was not. A filled leaf of this plant's graph in that
    list is the opposite of an absence: something to read, found, and then
    called absent — a redirect the record knows and the router cannot see.
    The plant this closed on marked its designer ABSENT with the design
    material's real paths in `searched`, and left the agent node pointing at
    the empty directory; a cold session spawned it there."""
    found = [ref for ref in row.get("searched", [])
             if graph_leaf_filled(plant, ref, templates)]
    if found:
        findings.append(Finding("CONTRADICTED", label,
                                f"claimed ABSENT, yet {found[0]!r} — among the "
                                f"paths it searched — is a filled leaf of this "
                                f"plant's graph. An absence is established by "
                                f"looking where the material would be and "
                                f"finding nothing. If that leaf is this agent's "
                                f"material, re-home it into the collection the "
                                f"agent reads (a move keeps one home) and cover "
                                f"the row; if it is not, cite the source paths "
                                f"you searched instead"))


NODE_REF_RE = re.compile(r"^[a-z][a-z0-9-]*\.[a-z0-9.-]+$")


def read_target(plant, entry):
    """The files one `plant_knowledge:` entry stands for.

    Three forms, one question — "does this hold anything this plant wrote?".
    A collection (`design/`) stands for its leaves; a single row
    (`runbooks/rollback.md`) for that file; a PROJECT node id
    (`expertise.dotnet`) for `nodes/<id>.md`, where the filename equals the id.
    Machinery ids are deliberately not a form: they keep NN-prefixed natural
    names the id does not encode, and a plant expert declares what project
    knowledge it reads, not which seed protocol it obeys."""
    if entry.endswith("/") or entry.endswith(".md"):
        return collection_leaves(plant, entry)[0]
    if NODE_REF_RE.match(entry):
        f = plant / GRAPH_HOME / "nodes" / f"{entry}.md"
        return [f] if f.is_file() else []
    return []


def empty_reads(plant, reads, templates, content_only=False):
    """Which of the things an agent declares it must read hold nothing this
    plant wrote. All-of, never any-of: pooling them let one `best-practices/`
    page written for the implementer mark the ui-ux-designer covered with an
    empty `design/` — the row would pass on exactly the plant it was built to
    catch. Shared by the roster arm and the expert arm, which ask the same
    question of two different row sets.

    Both ask it of the declaration minus whatever the row established absent
    by design (`absent_by_design`), so all-of holds over the entries this
    project could have had rather than over the ones it never could."""
    out = []
    for entry in reads:
        live = read_target(plant, entry)
        if content_only:    # a collection's own index states an absence
            live = [q for q in live if not _is_collection_descriptor(entry, q)]
        if not any(is_substantive(
                plant, q.relative_to(plant / GRAPH_HOME).as_posix(),
                templates)[0] for q in live):
            out.append(entry)
    return out


def absent_by_design(plant, label, row, reads, templates, findings):
    """The declared entries this row establishes as absent one at a time, each
    held to the bar a row-level absence is held to.

    A row answers for an agent, and an agent declares several collections a
    project may have severally rather than jointly. Where it has the subject of
    some and not of others, the row had no honest status left: all-of correctly
    refuses COVERED, a filled sibling refuses ABSENT, and what remained was the
    status that means nobody looked — so an agent whose material half exists
    was recorded exactly like an agent nobody audited, at the row where the
    distinction between ungrown and absent is most worth having. Absence is
    established where it is true, which is per collection. An `absent` map on
    the row (`{"<entry>": {"reason": …, "searched": [...]}}`) closes the
    entries whose subject this project has not got, and the entries left over
    answer for themselves.

    It closes a row, so it is not a way past one: an entry absent by design
    names its reason and where it looked, must be an entry the agent actually
    declares, must not be the collection this plant wrote in, and cannot be
    claimed of every entry at once by a row that also claims coverage."""
    declared = row.get("absent")
    if not isinstance(declared, dict):
        return set()
    out = set()
    for entry, claim in sorted(declared.items()):
        claim = claim if isinstance(claim, dict) else {}
        if entry not in reads:
            findings.append(Finding("UNJUSTIFIED", label,
                                    f"records {entry!r} absent by design and "
                                    f"does not declare it reads it — an "
                                    f"absence answers a declaration, and there "
                                    f"is no declaration here to answer"))
            continue
        out.add(entry)
        if not (claim.get("reason") or "").strip():
            findings.append(Finding("UNJUSTIFIED", label,
                                    f"records {entry!r} absent by design with "
                                    f"no reason — an absence is a fact only "
                                    f"when it is established"))
        elif not claim.get("searched"):
            findings.append(Finding("UNJUSTIFIED", label,
                                    f"records {entry!r} absent by design with "
                                    f"a reason but no searched paths — name "
                                    f"where you looked"))
        if not empty_reads(plant, [entry], templates, content_only=True):
            findings.append(Finding("CONTRADICTED", label,
                                    f"records {entry!r} absent by design, and "
                                    f"it holds a filled leaf of this plant's "
                                    f"graph — the collection this project was "
                                    f"said not to have is one it wrote in"))
        absence_found_something(plant, label, claim, templates, findings)
    if out and not [e for e in reads if e not in out] \
            and (row.get("status") or "").strip().upper() == "COVERED":
        findings.append(Finding("CONTRADICTED", label,
                                "claims COVERED and records every collection "
                                "it declares as absent by design — no "
                                "declaration is left for the coverage to be "
                                "about"))
    return out


def lint_agents(plant, seed, rec, templates, findings):
    """The question the plant could not previously answer: can each agent on
    the roster read anything project-specific in its own domain? An agent
    declares the collections it needs; a COVERED row must point at real, filled
    leaves inside them."""
    have = {a.get("name"): a for a in rec.get("agents", []) if a.get("name")}
    for name, reads in sorted(required_agents(seed).items()):
        label = f"agent {name}"
        row = have.get(name)
        if row is None:
            findings.append(Finding("MISSING", label,
                                    f"reads {', '.join(reads)} and the record "
                                    f"does not answer whether the plant holds "
                                    f"any of it"))
            continue
        status = check_row_shape(label, row, findings)
        if status == "ABSENT":
            absence_found_something(plant, label, row, templates, findings)
        excused = absent_by_design(plant, label, row, reads, templates, findings)
        if status != "COVERED":
            continue
        empty = empty_reads(plant, [e for e in reads if e not in excused],
                            templates)
        if empty:
            findings.append(Finding("CONTRADICTED", label,
                                    f"claimed COVERED but "
                                    f"{', '.join(empty)} "
                                    f"{'holds' if len(empty) == 1 else 'hold'} "
                                    f"no filled leaf — this agent would "
                                    f"work on this project with nothing "
                                    f"project-specific to read there"))
        for ref in row.get("artifacts", []):
            if not resolves(plant, ref):
                findings.append(Finding("DANGLING", label,
                                        f"names {ref!r}, which does not exist"))


def lint_experts(plant, seed, rec, templates, findings):
    """The staffing question from the supply side.

    Growth is supposed to end with experts this project needs and the base
    roster does not carry — the evidence ledger's §9 signal, turned into an
    agent. Through 7.3.x nothing checked that it happened, and worse, nothing
    checked that it took: an expert authored into `docs/graph/agents/` and
    never projected into the harness is on disk and unspawnable, because the
    host reads its roster from the projection directory, not from the graph.
    Growth would report a specialist the plant could never call.

    Every expert the plant's graph carries, plus every expert an inventory row
    names, answers here: it is a real node rather than a filled-in template, it
    is marked as the plant's own, it cites what motivated it, it can read
    something in the collections it declares, and it is projected into every
    harness this plant was installed with."""
    have = {e.get("name"): e for e in rec.get("experts", []) if e.get("name")}
    on_disk = plant_experts(plant, seed)
    projections = plant_projections(plant)
    named = {}
    for item in rec.get("inventory", []):
        ex = item.get("expert") or {}
        nm = str(ex.get("name") or "").strip()
        if ex.get("warranted") is True and nm:
            named.setdefault(nm, item.get("name") or item.get("slug") or "an item")
    if on_disk and projections is None:
        findings.append(Finding("STALE", STAMP_REL,
                                "needs a usable `agent_projections` entry for "
                                "each installed host to verify expert registration — re-run "
                                "the installer for each adapter this plant "
                                "uses, then re-audit"))
    for name in sorted(set(on_disk) | set(named)):
        label = f"expert {name}"
        row, info = have.get(name), on_disk.get(name)
        if row is None:
            findings.append(Finding(
                "MISSING", label,
                (f"the plant's graph carries this expert"
                 if info else
                 f"the inventory item {named[name]!r} is staffed with it")
                + " and the record does not answer for it — re-run --plan"))
            continue
        status = check_row_shape(label, row, findings)
        if status is None or status == "UNKNOWN":
            continue
        if status == "ABSENT":
            absence_found_something(plant, label, row, templates, findings)
        if info is None:
            findings.append(Finding("UNSTAFFED", label,
                                    f"{named.get(name, 'an item')!r} names this "
                                    f"expert and {GRAPH_HOME}/agents/{name}.md "
                                    f"does not exist — the surface was staffed "
                                    f"on paper only"))
            continue
        if status == "ABSENT":
            findings.append(Finding("CONTRADICTED", label,
                                    f"claimed ABSENT while "
                                    f"{info['path'].relative_to(plant).as_posix()} "
                                    f"exists — an expert on disk is a fact "
                                    f"about this plant, so answer for it"))
            continue
        rel = info["path"].relative_to(plant / GRAPH_HOME).as_posix()
        ok, why = is_substantive(plant, rel, templates)
        if not ok:
            findings.append(Finding("HOLLOW", label,
                                    f"{GRAPH_HOME}/{rel} — {why}"))
        if info["declared_name"] and info["declared_name"] != spawn_name(name):
            findings.append(Finding("HOLLOW", label,
                                    f"its frontmatter name is "
                                    f"{info['declared_name']!r} while "
                                    f"{name}.md is callable as "
                                    f"{spawn_name(name)!r} — one harness spawns "
                                    f"by the declared name and another "
                                    f"discovers by filename and projects no "
                                    f"name at all, so a disagreement names an "
                                    f"agent that only some of them can call"))
        if info["origin"] != "project":
            findings.append(Finding("HOLLOW", label,
                                    "carries no `origin: project`, so a graft "
                                    "cannot tell this plant's own expert from "
                                    "the seed machinery it replaces"))
        excused = absent_by_design(plant, label, row, info["reads"], templates,
                                   findings)
        if not info["reads"]:
            findings.append(Finding("HOLLOW", label,
                                    "declares no `plant_knowledge:` — the one "
                                    "agent authored FOR this project's surface "
                                    "would be the only one exempt from the "
                                    "check that asks whether it has anything "
                                    "project-specific to read"))
        else:
            # An entry that stands for nothing at all is a dangling
            # declaration, not an empty collection — the expert names a place
            # that does not exist, and "holds nothing this plant wrote" would
            # send the reader looking for a directory that was never there.
            # This covers a node the graph does not carry AND a mistyped or
            # slash-less collection, which is the same defect wearing a
            # different name.
            resolvable = []
            for entry in info["reads"]:
                if entry in excused:
                    continue
                if read_target(plant, entry):
                    resolvable.append(entry)
                    continue
                kind = ("node" if NODE_REF_RE.match(entry) and
                        not entry.endswith((".md", "/")) else "collection")
                findings.append(Finding("DANGLING", label,
                                        f"declares it reads {kind} {entry!r}, "
                                        f"which this plant does not carry — a "
                                        f"declaration that stands for nothing "
                                        f"cannot be answered either way"))
            empty = empty_reads(plant, resolvable, templates)
            if empty:
                findings.append(Finding("CONTRADICTED", label,
                                        f"declares it reads "
                                        f"{', '.join(info['reads'])}, and "
                                        f"{', '.join(empty)} "
                                        f"{'holds' if len(empty) == 1 else 'hold'} "
                                        f"nothing this plant wrote"))
        if not row.get("motivated_by"):
            findings.append(Finding("UNJUSTIFIED", label,
                                    "cites nothing that motivated it — an "
                                    "expert is a claim about the source (a "
                                    "dominant domain, a high-risk surface, a "
                                    "recurring task shape), never a preference"))
        for ref in list(row.get("motivated_by") or []) + list(row.get("evidence") or []):
            if not resolves(plant, ref):
                findings.append(Finding("DANGLING", label,
                                        f"cites {ref!r}, which does not exist "
                                        f"in the plant"))
            elif str(ref).replace("\\", "/").startswith(f"{GRAPH_HOME}/agents/"):
                # An expert citing itself, or a sibling expert, is a roster
                # justifying its own existence. The citation has to point at
                # the SOURCE that earned it.
                findings.append(Finding("UNJUSTIFIED", label,
                                        f"cites {ref!r} — an agent file, not "
                                        f"the source that earned this expert; "
                                        f"a roster cannot be its own evidence"))
        for tool, pattern, verbatim in (projections or []):
            # A transformed projection uses the callable name, a verbatim one
            # the file stem. The host's --check validates transformed content.
            key = name if verbatim else spawn_name(name)
            if tool == "codex" and not verbatim:
                key = info["declared_name"] or key
            projected = pattern.replace("{name}", key)
            proj = plant / projected
            if Path(projected).is_absolute() or ".." in Path(projected).parts:
                findings.append(Finding("STALE", STAMP_REL,
                                        f"invalid {tool} projection for {name}: {projected}"))
                continue
            if not proj.is_file():
                findings.append(Finding("UNGROWN", label,
                                        f"{projected} — authored into the "
                                        f"graph and never projected, so no "
                                        f"{tool} session can spawn it: the "
                                        f"host reads its roster from there, "
                                        f"not from the graph"))
            elif verbatim and not projects_verbatim(proj.read_bytes(), info["path"].read_bytes()):
                findings.append(Finding("CONTRADICTED", label,
                                        f"{projected} has drifted from its "
                                        f"home in {GRAPH_HOME}/agents/ — a "
                                        f"projection is a copy, not a second "
                                        f"home; re-project it"))


# A role adaptation (docs/graph/method/, `format: cypress.role-adaptation/1`,
# `adapts: <agent id>`) is plant graph knowledge, not a coverage row: it owes no
# agent or expert row, it is never counted as expertise, and an agent row's
# `artifacts` may cite it like any other graph file. The audit checks its
# STRUCTURE and RESOLUTION only, through the SEED's composer beside this file
# (the same validation install.sh and graph-lint.py run), read against the
# plant's graph: like the source-index report, no plant code runs in this
# process. Whether the delta suits its role is the reviewer's judgment, which
# no mechanical check here stands in for.
COMPOSER = Path(__file__).resolve().parent / "agent_compose.py"
# The repair command a finding names: the plant's placed copy of the composer.
COMPOSER_REL = f"{GRAPH_HOME}/agent_compose.py"
ADAPTATION_SCOPE = ("structure and resolution only (binding, format, fields, "
                    "references); whether a delta suits its role is a review "
                    "question this audit does not answer")


def _load_composer():
    """The seed's tools/agent_compose.py as a module, loaded by file path the
    way frontmatter.py is. It ships beside this tool, so a failure to load it
    is a broken seed checkout, named and exit 2."""
    try:
        spec = _ilu.spec_from_file_location("cypress_agent_compose", COMPOSER)
        mod = _ilu.module_from_spec(spec)
        spec.loader.exec_module(mod)
    except Exception as e:  # noqa: BLE001 — name the seed defect, never a traceback
        die(f"{COMPOSER} could not be loaded ({type(e).__name__}: {e}); the seed "
            f"checkout is incomplete — restore tools/agent_compose.py")
    return mod


def lint_adaptations(plant, findings):
    """The number of role-adaptation candidates in the plant's graph, each
    validated by the seed's composer whether or not the plant carries a placed
    copy. Each structural finding is CONTRADICTED (the node declares a binding
    its structure does not hold), never a verdict on the delta's content."""
    mod = _load_composer()
    records, problems = mod.load_records(str(plant / GRAPH_HOME))
    _found, errors = mod.adaptations(records)
    cands = [r for r in records if mod.is_adaptation_candidate(r["meta"])]
    for err in list(problems) + list(errors):
        head, sep, rest = err.partition(": ")
        row, detail = (head, rest) if sep else (COMPOSER_REL, err)
        if detail.startswith("role adaptation: "):
            detail = detail[len("role adaptation: "):]
        findings.append(Finding(
            "CONTRADICTED", f"role adaptation {row}",
            f"{detail} — a structural finding: a fresh composition of the graph fails, so "
            f"`install.sh <host> --recompose-agents` refuses to write and no new session can "
            f"receive this binding. Scope: every host, because one composer serves them all. "
            f"Native files generated before the fault may still carry the earlier text, and a "
            f"running session keeps the prompt it loaded; both are old output, not a "
            f"composition. Repair: fix {row} (python3 {COMPOSER_REL} --role <name> --inspect "
            f"names it), recompose Claude Code, opencode and Codex with install.sh <host> "
            f"--recompose-agents, and start a new session (Prime reads the graph again at a "
            f"session start or reset)"))
    return len(cands) + len(problems)


def projects_verbatim(projected: bytes, home: bytes) -> bool:
    """A verbatim projection is its home's bytes, or, for a charter that names
    `always_loads:`, the Claude Code composition that begins with them
    (SPEC-0005 ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES); `install.sh
    claude-code --check` compares the whole composition. A charter a role
    adaptation binds is composed the same way, its adaptation section following
    the home (SPEC-0001 ROLE_ADAPTATION_IS_COMPOSED_ONCE)."""
    if projected == home:
        return True
    head = home.rstrip(b"\n") + b"\n\n## "
    if projected.startswith(head + b"Plant adaptation of "):
        return True
    return (b"\nalways_loads:" in home.split(b"\n---\n", 1)[0]
            and projected.startswith(head + b"Always loaded: "))


def lint_inventory(plant, rec, templates, findings):
    """The heart of it: every item the scouts found the project to be made of
    names the artifacts growth owed it, and each one is present or it is not."""
    inventory = rec.get("inventory") or []
    if not inventory:
        # An audit of no rows is not a green. The only non-empty guard was a
        # print on the `--plan` path, so emptying the inventory was the
        # cheapest possible `coverage complete`: nothing here can be wrong when
        # the record claims nothing at all.
        findings.append(Finding("MISSING", RECORD_REL,
                                "its `inventory` is empty, so this record "
                                "holds nothing growth can be held to — re-run "
                                "--plan and fill the inventory from the "
                                "scouts' reconciled ledgers"))
        return
    for item in inventory:
        name = item.get("name") or item.get("slug") or "<unnamed>"
        kind = item.get("kind", "")
        label = f"{kind or 'item'} {name}"
        if kind not in KIND_PLAN:
            findings.append(Finding("BLANK", label,
                                    (f"kind {kind!r} is not one of "
                                     if kind else
                                     "carries no kind, so nothing decides what "
                                     "it owes the graph or whether it has to "
                                     "answer the staffing question — give it "
                                     "one of ")
                                    + f"{', '.join(sorted(KIND_PLAN))}"))
        sig = item.get("significance")
        if sig and sig not in SIGNIFICANCE:
            findings.append(Finding("BLANK", label,
                                    f"significance {sig!r} is not one of "
                                    f"{', '.join(SIGNIFICANCE)}"))
        if not item.get("evidence"):
            findings.append(Finding("UNJUSTIFIED", label,
                                    "no evidence path — an inventory item is a "
                                    "finding about the source, not a guess"))
        else:
            for ref in item["evidence"]:
                why = source_paths.cite_problem(plant, ref)
                if why:
                    findings.append(Finding("DANGLING", label,
                                            f"evidence {ref!r} {why}"))
        status = (item.get("status") or "").strip().upper()
        closed = status in ("UNKNOWN", "ABSENT")
        if closed:
            # An inventory row closes on the same terms as a collection or an
            # agent row: an absence names its reason and where it looked, a
            # blocker is named. Waving one through with a bare `UNKNOWN` was
            # how a design surface or a regulatory exposure could leave the
            # inventory without ever being answered.
            #
            # What `status` decides is WHICH of reason/searched/blocker the row
            # owes — never whether the rest of the row is read. This used to
            # `continue`, so a row could stop the artifact, grounding and
            # staffing checks by declaring itself absent: 30 rows set ABSENT
            # with 57 planned artifacts deleted still printed `coverage
            # complete`. A row is held to what it DECLARES, absent or not.
            if (check_row_shape(label, item, findings) == "UNKNOWN"
                    and (item.get("blocker") or "").strip()):
                findings.append(Finding("UNKNOWN", label, item["blocker"]))
        expect = item.get("expect") or []
        # What this item owes, asked of the one function that owns the answer.
        # The orchestrator may extend a plan from evidence, so `expect` is not
        # required to equal this — but an expertise node it does not owe is
        # over-growth, and that judgment belongs here rather than in a second
        # copy of the rule.
        owed = {row["path"] for row in
                planned_artifacts(item, majors_in_play(rec, item.get("slug", "")))[0]}
        if not expect and not closed:
            # The ABSENT-shaped escape this check keeps. Whether a closed row
            # must declare artifacts at all is a statement about what each kind
            # owes — the owner's open KIND_PLAN question (grill.md §12 row 11)
            # — so this one stays where it was while the rest of the row stops
            # hiding behind the same word.
            findings.append(Finding("BLANK", label,
                                    "no planned artifacts — every inventory "
                                    "item owes the graph something, or says "
                                    "ABSENT with a reason"))
        if expect and not closed:
            # `owed` is what the CURRENT KIND_PLAN says this kind owes; `expect`
            # is what the record was planned with. lint iterates the recorded
            # `expect`, so a KIND_PLAN obligation added after the record was
            # planned reaches it through no path — the plant carries the old
            # plan until `--plan` re-unions it, and until then the new
            # obligation is invisible. Asserting `owed <= expect` closes that:
            # a row whose plan predates its kind's obligations is named, within
            # a version, not only across a seed bump the STALE stamp catches.
            # Scoped to an open row with a plan, to stay clear of the ABSENT
            # escape above (grill.md §12 row 11) and to leave the orchestrator
            # free to EXTEND a plan beyond what the table derives.
            recorded = set()
            for planned in expect:
                p = planned.get("path", "") if isinstance(planned, dict) else str(planned)
                p = p[len(GRAPH_HOME) + 1:] if p.startswith(GRAPH_HOME + "/") else p
                recorded.add(p)
            missing = owed - recorded
            if missing:
                findings.append(Finding("BLANK", label,
                                        f"its plan is missing "
                                        f"{', '.join(sorted(missing))}, which "
                                        f"its kind owes — a KIND_PLAN obligation "
                                        f"the record predates; re-run --plan to "
                                        f"union it in"))
        for planned in expect:
            rel = planned.get("path", "") if isinstance(planned, dict) else str(planned)
            rel = rel[len(GRAPH_HOME) + 1:] if rel.startswith(GRAPH_HOME + "/") else rel
            if not rel:
                findings.append(Finding("BLANK", label,
                                        "a planned artifact with no path — "
                                        "name the file this item owes the "
                                        "graph, or drop the entry"))
                continue
            if rel.startswith("nodes/expertise.") and rel not in owed:
                # Over-growth is a finding too, and what is owed has one home:
                # this asks `planned_artifacts` rather than re-deriving the
                # incidental rule beside it, so the two cannot disagree.
                findings.append(Finding("BLANK", label,
                                        f"plans {GRAPH_HOME}/{rel}, which this "
                                        f"item does not owe — an expertise node "
                                        f"is for the stack a worker writes "
                                        f"against, not for every name in the "
                                        f"lockfile"))
                continue
            if rel.endswith("/index.md") and item.get("significance") == "incidental":
                # The line IS the artifact, so the file's own size says
                # nothing: a fresh index with one true row is under the
                # substantive floor, and an index of twenty-four rows with
                # none for this item passed as COVERED on a real plant.
                if not (plant / GRAPH_HOME / rel).is_file():
                    findings.append(Finding("UNGROWN", label,
                                            f"{GRAPH_HOME}/{rel} — does not "
                                            f"exist"))
                elif not index_names(plant, rel, item.get("name"), item.get("slug")):
                    findings.append(Finding("UNGROWN", label,
                                            f"{GRAPH_HOME}/{rel} has no row "
                                            f"naming {name!r} — the index line "
                                            f"is the artifact an incidental "
                                            f"item owes, and a COVERED row "
                                            f"pointing at an index that never "
                                            f"mentions it is a false COVERED"))
                continue
            ok, why = is_substantive(plant, rel, templates)
            if not ok:
                verdict = "UNGROWN" if why == "does not exist" else "HOLLOW"
                findings.append(Finding(verdict, label,
                                        f"{GRAPH_HOME}/{rel} — {why}"))
                continue
            if kind == "objective" and not file_names_row(
                    plant, rel, item.get("name"), item.get("slug")):
                # `plans/objectives.md` is one file for every objective row.
                # Substantive says growth reached the file; this says the file
                # reached THIS row. Without it, one page is a false COVERED for
                # every objective the record carries.
                findings.append(Finding("UNGROWN", label,
                                        f"{GRAPH_HOME}/{rel} names no section "
                                        f"for {name!r} — one file answers every "
                                        f"objective row, so a row it never "
                                        f"names is not covered by it"))
                continue
            if rel.startswith("nodes/expertise.") and kind in PINNED_KINDS:
                # The node owns applicability, never the pin. If it does not
                # route to this item's own library page, the version
                # distinction has nowhere to live and the node is the second
                # home it was designed not to be.
                fm = parse_frontmatter(plant / GRAPH_HOME / rel)
                libs = fm.get("libraries") or []
                if isinstance(libs, str):
                    libs = [libs]
                if item["slug"] not in libs:
                    findings.append(Finding("HOLLOW", label,
                                            f"{GRAPH_HOME}/{rel} names no "
                                            f"`libraries: {item['slug']}` — an "
                                            f"expertise node routes to the pin "
                                            f"home rather than restating it, so "
                                            f"without that edge it routes to "
                                            f"nothing"))
        node = EXPERTISE_PATH.format(slug=item.get("slug") or slugify(name))
        if (plant / GRAPH_HOME / node).is_file():
            gap = testing_idiom_gap(plant, item)
            if gap:
                findings.append(Finding("HOLLOW", label, gap, need=TESTING_IDIOM_KEY.format(
                    slug=item.get("slug") or slugify(name))))
        if needs_staffing(item, closed):
            # The decision ledger §9 was always supposed to force, recorded
            # where it survives the run. A dominant domain or a core part of
            # the stack either earns a project-specific expert or is recorded
            # as not earning one; what it may not do is leave the question
            # unasked, which is indistinguishable from never having read §9.
            ex = item.get("expert")
            if not isinstance(ex, dict) or "warranted" not in ex:
                findings.append(Finding("UNSTAFFED", label,
                                        "records no staffing decision — say "
                                        "whether this surface warrants a "
                                        "project-specific expert, and why"))
            elif not isinstance(ex.get("warranted"), bool):
                # `"no"`, `"false"` and `0` are all truthy-or-falsy by accident.
                # A decision is a boolean; anything else is a note to self.
                findings.append(Finding("UNSTAFFED", label,
                                        f"`warranted` is "
                                        f"{ex.get('warranted')!r}, not true or "
                                        f"false — a staffing decision is a "
                                        f"boolean, not a remark"))
            elif ex["warranted"] is False:
                if not str(ex.get("why") or "").strip():
                    findings.append(Finding("UNSTAFFED", label,
                                            "`warranted: false` with no reason "
                                            "— declining to staff a surface is "
                                            "a decision, and a decision carries "
                                            "its why"))
            else:
                if not str(ex.get("name") or "").strip():
                    findings.append(Finding("UNSTAFFED", label,
                                            "warrants a project-specific expert "
                                            "and names none"))
                if not str(ex.get("why") or "").strip():
                    findings.append(Finding("UNSTAFFED", label,
                                            "warrants a project-specific expert "
                                            "and gives no reason — the why is "
                                            "what the expert's charter is "
                                            "written from"))
                if ex.get("needs") not in SPAWN_TRIGGERS:
                    # Every surface already owes an expertise node, which the
                    # router composes in for free. Spawning on top of that is
                    # warranted only by something a node cannot be — so the
                    # decision names which.
                    findings.append(Finding("UNSTAFFED", label,
                                            f"`needs` is {ex.get('needs')!r} — "
                                            f"name which of "
                                            f"{', '.join(SPAWN_TRIGGERS)} this "
                                            f"agent needs that its expertise "
                                            f"node cannot serve; knowledge "
                                            f"alone composes through the graph "
                                            f"without a spawn"))
        ground = item.get("grounding") or {}
        if ground.get("required"):
            # The citation has to be a real, filled file under sources/ — the
            # place research-scout normalizes what it retrieved. Accepting any
            # path that merely existed let `docs/graph/sources/` itself, or the
            # seed's own untouched sources README, stand in for retrieval, and
            # UNGROUNDED is the only thing between a library page and model
            # memory.
            grounded = False
            for ref in ground.get("sources", []):
                if not resolves(plant, ref):
                    continue
                _, rel, _ = source_paths.split_citation(ref)
                rel = rel[len(GRAPH_HOME) + 1:] if rel.startswith(GRAPH_HOME + "/") else rel
                if rel.startswith("sources/") and is_substantive(plant, rel, templates)[0]:
                    grounded = True
                    break
            unavailable = declared_unavailable(item)
            if not grounded and unavailable:
                # A source that does not exist cannot be retrieved, and holding
                # the row to a citation it can never carry blocked the gate on
                # a blocker the record already named. The declaration is not a
                # pass: it is reported, and put to the owner (SILENT otherwise).
                findings.append(Finding("UNKNOWN", label,
                                        f"grounding declared unavailable: "
                                        f"{unavailable}"))
            elif not grounded:
                findings.append(Finding("UNGROUNDED", label,
                                        "requires external grounding and cites "
                                        "no retrieved source that resolves to a "
                                        "filled file under docs/graph/sources/ "
                                        "— dispatch a research-scout for the "
                                        "upstream documentation and normalize "
                                        "it there, or, where no upstream "
                                        "exists, declare `grounding.unavailable` "
                                        "with the reason"))
        if kind == "objective":
            # An objective's own evidence is in-tree (Cypress/...:line); its
            # EXPERTISE is grounded one hop away, through `grounded_by` naming
            # the domain rows it rests on, each of which now carries required
            # grounding. The hop is mechanical, which is why it is a check and
            # a prose "what this rests on" is not: a slug resolves to a domain
            # row in this record whose grounding is required, or it does not.
            by = item.get("grounded_by")
            domains = {i.get("slug"): i for i in inventory
                       if i.get("kind") == "domain"}
            if not isinstance(by, list) or not by:
                findings.append(Finding("UNGROUNDED", label,
                                        "an objective names no `grounded_by` — "
                                        "list the domain slugs in this record "
                                        "whose expertise it rests on, so its "
                                        "grounding is one enforced hop away"))
            else:
                for s in by:
                    row = domains.get(s)
                    if row is None:
                        findings.append(Finding("UNGROUNDED", label,
                                                f"`grounded_by` names {s!r}, "
                                                f"which is no domain row in this "
                                                f"record — the hop resolves to "
                                                f"nothing"))
                    elif not (row.get("grounding") or {}).get("required"):
                        findings.append(Finding("UNGROUNDED", label,
                                                f"`grounded_by` names domain "
                                                f"{s!r} whose grounding is not "
                                                f"required — the objective rests "
                                                f"on expertise nobody grounded"))


def declared_unavailable(item):
    """The reason an item declares its upstream unavailable, or "" when it
    declares none. A blank or non-string value declares nothing."""
    why = (item.get("grounding") or {}).get("unavailable")
    return why.strip() if isinstance(why, str) else ""


def unknown_rows(rec):
    """Every row the record closes UNKNOWN, or whose grounding it declares
    unavailable, labelled as the lint labels it, with the names a delivery
    entry would call it by."""
    out = []
    for key, prefix in (("collections", "collection"), ("agents", "agent"),
                        ("experts", "expert")):
        for row in rec.get(key, []):
            if ((row.get("status") or "").strip().upper() == "UNKNOWN"
                    and row.get("name")):
                out.append((f"{prefix} {row['name']}",
                            [str(row["name"]).rstrip("/")]))
    for item in rec.get("inventory", []):
        if ((item.get("status") or "").strip().upper() == "UNKNOWN"
                or declared_unavailable(item)):
            name = item.get("name") or item.get("slug") or "<unnamed>"
            out.append((f"{item.get('kind') or 'item'} {name}",
                        [n for n in (item.get("name"), item.get("slug")) if n]))
    return out


def lint_disclosure(plant, rec, findings):
    """UNKNOWN passes the gate on one condition — reported — and the record is
    not where anyone reads. The plant's changelog is where grow's delivery and
    graft's Phase 8 entry land, so a blocker the changelog never names was
    filed, not put to the owner it waits on. The plant this closed on marked
    its legal corpus UNKNOWN — "the owner's determination, not the graft's" —
    in a 43 KB JSON, and its delivery entry never said the word."""
    f = plant / CHANGELOG_REL
    text = f.read_text(encoding="utf-8", errors="replace") if f.is_file() else ""
    for label, names in unknown_rows(rec):
        if any(re.search(r"(?<![\w-])" + re.escape(n) + r"(?![\w-])", text, re.I)
               for n in names if n):
            continue
        where = (f"{CHANGELOG_REL} never names it" if text
                 else f"{CHANGELOG_REL} does not exist")
        findings.append(Finding("SILENT", label,
                                f"UNKNOWN with its blocker named in the record "
                                f"and nowhere the owner reads — {where}. A "
                                f"decision filed in JSON was never asked: name "
                                f"this row, what it waits on, and who, in the "
                                f"delivery entry"))


def rows(rec, key, label):
    """Validate identities before building lookup tables. Inventory can
    legitimately repeat a name for multiple versions of one dependency."""
    val = rec.get(key, [])
    if not isinstance(val, list):
        die(f"{RECORD_REL}: {key!r} must be a list of {label} rows")
    seen = {}
    for i, row in enumerate(val):
        if not isinstance(row, dict):
            die(f"{RECORD_REL}: {key}[{i}] must be an object, not "
                f"{type(row).__name__}")
        if key == "inventory":
            continue
        name = row.get("name")
        if not isinstance(name, str) or not name.strip():
            die(f"{RECORD_REL}: {key}[{i}] needs a non-empty name")
        if name in seen:
            die(f"{RECORD_REL}: duplicate {key} name {name!r} at rows "
                f"{seen[name]} and {i}. Reconcile both answers before re-planning")
        seen[name] = i
    return val


def source_index_report(plant, seed):
    """The seed's `source-index.py build` run from the plant root: (its stdout
    lines, None) on exit 0, else ([], why). Isolated mode (-I) keeps every file
    of the plant off the module path and -B writes no bytecode; stdin is closed
    and the build's stderr is never read, so nothing it did not mean as its
    report reaches this tool's output (SPEC-0007 §5 Security, S1 and S2)."""
    try:
        r = subprocess.run([sys.executable, "-I", "-B", str((seed / SOURCE_INDEX_TOOL).resolve()), "build"],
                           cwd=plant, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                           stderr=subprocess.DEVNULL, timeout=GROWTH_REPORT_TIMEOUT)
    except subprocess.TimeoutExpired:
        return [], "timeout"
    except (OSError, ValueError, subprocess.SubprocessError) as e:
        return [], type(e).__name__
    if r.returncode != 0:
        return [], f"exit {r.returncode}"
    return r.stdout.decode("utf-8", errors="replace").splitlines(), None


def do_lint(plant, seed, opt):
    rec = load_record(plant)
    findings = []
    if rec is None:
        detail = ("this plant carries no coverage record, so nothing about it "
                  "can be said to have been grown. Run --plan, fill the "
                  "inventory from the growth ledgers, then grow.")
        if opt.get("json"):
            print(json.dumps([{"verdict": "MISSING", "row": RECORD_REL,
                               "detail": detail}], indent=2))
        else:
            print(f"  MISSING      {RECORD_REL}")
            print(f"               {detail}")
        return 1
    if rec.get("schema") != SCHEMA:
        die(f"{RECORD_REL} declares schema {rec.get('schema')!r}; "
            f"this tool speaks {SCHEMA!r}")
    want, has = seed_version(seed), rec.get("seed_version")
    stamped = plant_seed_version(plant)
    if want and not has:
        findings.append(Finding("STALE", RECORD_REL,
                                f"names no seed_version, so nothing says which "
                                f"seed's collections and agents these rows "
                                f"answer for — re-run --plan against {want}"))
    elif want and has and has != want:
        findings.append(Finding("STALE", RECORD_REL,
                                f"planned against seed {has}, audited against "
                                f"{want} — re-run --plan so the collections and "
                                f"agents this seed added become rows to answer"))
    elif stamped and has and stamped != has:
        findings.append(Finding("STALE", RECORD_REL,
                                f"the plant is stamped at seed {stamped} but "
                                f"the record was planned against {has}"))

    templates = template_bytes(seed)
    if opt.get("agents"):
        lint_agents(plant, seed, rec, templates, findings)
        lint_experts(plant, seed, rec, templates, findings)
    else:
        lint_collections(plant, seed, rec, templates, findings)
        lint_agents(plant, seed, rec, templates, findings)
        lint_experts(plant, seed, rec, templates, findings)
        lint_inventory(plant, rec, templates, findings)
        lint_disclosure(plant, rec, findings)
    # Both modes: an adaptation changes how a roster agent works, so the agent
    # audit answers for its structure too. It opens no coverage row.
    adapted = lint_adaptations(plant, findings)

    # The full lint only: --agents is a partial audit and runs no build.
    report, why = source_index_report(plant, seed) if not opt.get("agents") else (None, None)
    # SPEC-0011: named, never clean; an open need fails a fresh growth and is
    # a note after a graft, as a language's missing testing idiom is.
    needs = [] if opt.get("agents") else \
        [(n, w, d, dec) for n, w, d, dec in plant_needs(plant, seed, rec) if d]
    if opt.get("after-graft"):
        needs += [(f.need, "", f.detail, None) for f in findings if f.need]
        findings = [f for f in findings if not f.need]
    else:
        findings += [Finding("UNGROWN", f"plant need {n}",
                             f"not configured for this plant — {d}. Supply {w} "
                             f"(grow.plant-needs), or record the owner's decision "
                             f"to go without in this need's row of {RECORD_REL}: "
                             f"`status: ABSENT` with the owner's reason")
                     for n, w, d, dec in needs if not dec]
        needs = [x for x in needs if x[3]]
    needs = [(n, d, dec) for n, _w, d, dec in needs]
    if opt.get("json"):
        doc = [{"verdict": f.verdict, "row": f.row, "detail": f.detail} for f in findings]
        if needs:
            doc.append({"plant_needs": [{"name": n, "configured": False, "detail": d,
                                         "declined": dec or ""} for n, d, dec in needs]})
        if report is not None:
            doc.append({"source_index_report": report})
        if adapted:
            doc.append({"role_adaptations": {"candidates": adapted,
                                             "scope": ADAPTATION_SCOPE}})
        print(json.dumps(doc, indent=2))
    else:
        for f in findings:
            print(f)
        for name, detail, declined in needs:
            print(f"  note: plant need {name} is not configured for this plant"
                  + (f", by the owner's decision: {declined}" if declined else f" — {detail}"))
        # After the verdicts and before the summary line, which stays the last
        # line (graft-run.py reads it as the coverage gate's evidence).
        if report is not None:
            print(GROWTH_REPORT_HEAD)
            for line in report:
                print(f"  {line}")
            if why is not None:
                print(GROWTH_REPORT_FAILED.format(why=why))
        if adapted:
            print(f"  role adaptations: {adapted} candidate(s) checked for "
                  f"{ADAPTATION_SCOPE}")
        fatal = [f for f in findings if f.fatal()]
        unknown = [f for f in findings if not f.fatal()]
        scope = ("agent and expert coverage" if opt.get("agents")
                 else f"{len(rec.get('collections', []))} collection(s), "
                      f"{len(rec.get('agents', []))} agent(s), "
                      f"{len(rec.get('experts', []))} expert(s), "
                      f"{len(rec.get('inventory', []))} inventory item(s)")
        print(f"  audited {scope}")
        if fatal:
            print(f"  !! {len(fatal)} finding(s) — growth is not complete. "
                  f"Cover each row, or establish its absence with a reason and "
                  f"the paths you searched.")
        else:
            print(f"  coverage complete"
                  + (f" ({len(unknown)} named blocker(s) carried)"
                     if unknown else "")
                  + (f"; {len(needs)} plant need(s) not configured for this "
                     f"plant: " + ", ".join(n + (" (declined)" if dec else "")
                                            for n, _d, dec in needs)
                     if needs else ""))
    return 1 if any(f.fatal() for f in findings) else 0


def main():
    # `--help` answers on the tool's own terms. This exited 2 through the
    # unknown-option path — the same defect U-10 recorded for graft-audit.py,
    # in the same directory, with the same idiom; fixing one of four closed the
    # instance and left the class.
    if "--help" in sys.argv[1:] or "-h" in sys.argv[1:]:
        print(__doc__ or "")
        return 0
    plant, seed, opt = parse_args()
    if not (plant / GRAPH_HOME).is_dir():
        die(f"{plant} has no {GRAPH_HOME}/ — not a plant root; refusing a "
            f"vacuous audit", 1)
    if not (seed / TEMPLATE_DOCS).is_dir():
        die(f"{seed} has no {TEMPLATE_DOCS}/ — not a seed root", 1)
    return do_plan(plant, seed, opt) if opt.get("plan") else do_lint(plant, seed, opt)


if __name__ == "__main__":
    sys.exit(main())
