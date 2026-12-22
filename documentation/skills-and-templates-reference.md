# CYPRESS Seed — Skills and Templates Reference

A skill is a procedure kept in a `SKILL.md` file, which a working session loads when a task calls for it; the glossary's [skill entry](../DOCUMENTATION.md#term-skill) defines it and holds its contrast with an agent.

This document describes the skills and templates shipped in the
CYPRESS seed. The seed is a project-agnostic multi-agent coding-assistant
system. It installs itself into a target project as a knowledge graph
under `docs/graph/`. The files documented here are the shippable source.

The reference has three parts:

- Part A: the 18 skills in `skills/*/SKILL.md`.
- Part B: the artifact templates in `templates/*.template.md`, the
  knowledge-graph contract in `templates/knowledge-graph/`, and the seed
  tools placed beside it.
- Part C: the prompt and brief templates in `templates/prompts/`.

All facts come from the source files. Where a source states a rule
literally, the quoted text is preserved. Each part cites its source paths.

A note on paths. Inside a skill or template, paths are written as they
appear after installation into a plant, for example
`docs/graph/skills/context-router.md` or
`docs/graph/templates/prompts/handback-payload.md`. In this seed repo the
same files live under `skills/`, `templates/`, and
`templates/prompts/`. The document uses the seed-repo path when it points
at a source file and the installed path when it quotes a cross-reference
inside a file.

---

## Part A — Skills

Source: `skills/<name>/SKILL.md` (18 files).

Each skill node also declares `prevents:` — the failure its own absence produces. It is not mirrored here; `python3 tools/roster-justification.py` prints it beside the responsibility and the overlaps, reading each column out of the node that owns it ([ADR-0008](../docs/decisions/adr-0008-roster-justification-lives-in-the-node.md)).

A **skill** is a *procedure*: how to do one thing well. It is not a role
(that is an agent) and not an artifact (that is a tool or template). Each
skill is a graph node of `kind: skill`, `tier: 2`, `origin: seed`. Every
skill frontmatter carries:

- `id`: the graph id, always `skill.<name>`.
- `owns`: the fact-keys this skill is the single home of.
- `requires`: nodes always loaded with it (its hard closure).
- `peers`: neighbour nodes, loaded only when the task crosses into them.
- `load_when`: natural-language triggers the router matches a task against.
- `artifacts`: template files the skill fills or points at.
- `est_tokens`: the honest body-size estimate the router sums.

## Summary table — all 18 skills

| Skill | id | owns | requires | peers | est_tokens |
|---|---|---|---|---|---|
| adopt-existing | `skill.adopt-existing` | `adopt-existing.method`, `adopt-existing.refresh`, `adopt-existing.validation` | `protocol.grow` | `protocol.initialize`, `skill.knowledge-graph`, `protocol.from-scratch` | 1780 |
| adr-writer | `skill.adr-writer` | `adr-writer.method`, `adr-writer.reversibility`, `adr-writer.numbering` | (none) | `protocol.grill`, `agent.architect` | 2760 |
| baton-pass | `skill.baton-pass` | `baton-pass.what-to-save`, `baton-pass.procedure` | `method.stewardship-posture` | `protocol.canonize`, `protocol.deliver`, `protocol.grill`, `skill.toolcraft` | 2900 |
| brainstorm-internal | `skill.brainstorm-internal` | `brainstorm-internal.method` | (none) | `protocol.brainstorm`, `skill.brainstorm-socratic`, `skill.adr-writer`, `protocol.grill` | 1110 |
| brainstorm-socratic | `skill.brainstorm-socratic` | `brainstorm-socratic.method` | (none) | `protocol.brainstorm`, `skill.brainstorm-internal`, `skill.humanizer`, `skill.spec-author` | 1100 |
| context-router | `skill.context-router` | `rule.knowledge`, `context-router.method`, `context-router.declaration`, `context-router.residency`, `context-router.menu`, `context-router.graph-over-harness` | `skill.knowledge-graph` | `skill.validate-knowledge` | 4048 |
| explain-simply | `skill.explain-simply` | `explain-simply.invocation`, `explain-simply.pending`, `explain-simply.structure`, `explain-simply.rules` | (none) | `protocol.deliver`, `method.decision-economy`, `skill.humanizer` | 2170 |
| holistic-editing | `skill.holistic-editing` | `holistic-editing.method`, `holistic-editing.forbidden-moves`, `holistic-editing.class-sweep` | (none) | `skill.context-router`, `protocol.test-first` | 2720 |
| humanizer | `skill.humanizer` | `humanizer.method`, `humanizer.document-contract`, `humanizer.progressive-execution`, `humanizer.fact-preservation`, `humanizer.modes`, `humanizer.scope`, `humanizer.compose` | `method.prose-posture` | `skill.holistic-editing`, `skill.adr-writer`, `skill.spec-author`, `agent.docs-librarian`, `protocol.deliver` | 9622 |
| knowledge-graph | `skill.knowledge-graph` | `knowledge-graph.method`, `knowledge-graph.node-contract`, `knowledge-graph.linter`, `knowledge-graph.branch-shape` | (none) | `skill.context-router`, `skill.library-wiki`, `skill.validate-knowledge` | 2925 |
| library-wiki | `skill.library-wiki` | `library-wiki.method`, `library-wiki.version-pinning` | (none) | `skill.research-and-ingest`, `protocol.ingest-library` | 1310 |
| research-and-ingest | `skill.research-and-ingest` | `research-and-ingest.method`, `research-and-ingest.source-ranking` | (none) | `skill.library-wiki`, `agent.research-scout` | 1630 |
| source-index | `skill.source-index` | `source-index.usage`, `source-index.limit`, `source-index.report` | (none) | `protocol.verify`, `protocol.canonize`, `protocol.grow`, `protocol.graft`, `skill.adopt-existing` | 1900 |
| spec-author | `skill.spec-author` | `spec-author.method`, `spec-author.contract-kind`, `spec-author.sign-off` | `protocol.specify` | `skill.test-first`, `protocol.grill` | 1640 |
| suite-design | `skill.suite-design` | `suite-design.set`, `suite-design.shrink` | `skill.test-first` | `protocol.test-first`, `protocol.specify`, `skill.spec-author` | 1000 |
| test-first | `skill.test-first` | `test-first.shaping`, `test-first.level-selection`, `test-first.proportionate-checks`, `test-first.budget`, `test-first.no-lint-only-tests` | (none) | `protocol.test-first`, `skill.spec-author`, `skill.suite-design` | 2509 |
| toolcraft | `skill.toolcraft` | `rule.toolcraft`, `toolcraft.durability-criteria` | (none) | `agent.tool-smith`, `protocol.canonize`, `protocol.grill`, `protocol.harvest`, `method.bounded-execution` | 1490 |
| validate-knowledge | `skill.validate-knowledge` | `validate-knowledge.method`, `validate-knowledge.adversarial-questions` | (none) | `skill.knowledge-graph`, `skill.context-router` | 1290 |

Roles at a glance:

| Group | Skills |
|---|---|
| Knowledge graph | context-router, knowledge-graph, validate-knowledge |
| Dependency knowledge | library-wiki, research-and-ingest |
| Growing a project | adopt-existing (greenfield entry is `protocol.from-scratch`) |
| Deciding without a user | brainstorm-internal |
| Keeping a repeated operation | toolcraft (the rule; `agent.tool-smith` builds) |
| Planning and specs | brainstorm-socratic, spec-author |
| Writing and testing code | holistic-editing, test-first, suite-design |
| Prose people read | humanizer |
| Sessions and decisions | baton-pass (before a compaction or pause), explain-simply (opened only by the owner) |
| Recording decisions | adr-writer |
| Questions about the code | source-index |

---

## A.1 adopt-existing
Source: `skills/adopt-existing/SKILL.md`

**id:** `skill.adopt-existing` · **owns:** `adopt-existing.method`,
`adopt-existing.refresh`, `adopt-existing.validation` ·
**requires:** `protocol.grow` · **peers:** `protocol.initialize`,
`skill.knowledge-graph`, `protocol.from-scratch`

**load_when:** adopt an existing codebase into the graph · initialize
cypress on a project that already has code · refresh the knowledge graph
after material code changes · onboard a multi-repo or monorepo project ·
build docs/graph for existing source.

**What it does.** Grows an existing single- or multi-repo codebase into
the unified `docs/graph/` knowledge plant, source-first. It supplies the
discovery and authoring discipline for `docs/graph/protocols/initialize.md`.

**Procedure.**

- **Invariants.** `docs/graph/` is the only maintained knowledge root.
  Executable source outranks prose. Make additive knowledge changes and
  leave competing AI configurations in place; deleting or relocating one
  is the owner's call. Adoption only records build and test commands,
  labelled `discovered, not executed`. Git stays read-only: fetch, pull,
  switch, commit and push each need a separate explicit request. Observed
  behavior and observed choices are node facts; specs and ADRs record
  intent, which only an existing record or the owner supplies.
- **Scout pass.** Establish the governed boundary (one repo, monorepo, or
  umbrella of sibling repos). Record path, branch, HEAD, worktree state,
  role, manifests, stack. Inventory cheaply, skipping generated/vendor/
  cache/build output; `source-index.py build --json`, run once, gives the
  scouts their file list. Trace seven things: entry points; module boundaries;
  inbound/outbound edges; data and migrations; config, deployment,
  observability; tests, CI, prompts, evals; direct dependencies and their
  real usage. Return facts with exact paths and symbols. Record a
  non-English identifier/domain language as a graph fact.
- **Librarian pass.** Normalize evidence into single fact owners: set
  `ROOT_ID` and `KINDS` in `graph-lint.py`; author a root node and
  subsystem nodes; factor shared facts into their own nodes; give nodes
  concrete `load_when` and source paths; keep `requires` minimal and
  acyclic. Enrich leaf collections (`product/`, `architecture/`, `api/`,
  `data/`, `libraries/`, `sources/`, `prompts/`, `evaluations/`,
  `runbooks/`, `plans/`, `best-practices/`). Leave `specs/` and
  `decisions/` empty unless genuine intent records exist. When no test or
  gate infrastructure exists, emit explicit `absent (YYYY-MM-DD) — <reason>`
  rows in the verification runbook, so no row is blank. When a legacy doc source
  conflicts with the evidence graph, give the exclusion a real routable node
  (excluded as evidence; what supersedes it; a trust decision, not
  permission to delete).
- **Dependency wiki depth.** Every direct dependency is indexed and the
  critical ones richly wikified; which ones, and from what, is
  `skill.library-wiki`, "Depth when adopting an existing project".
- **Refreshing.** Treat graph prose as a read model: compare revisions,
  scout changed areas and blast radius (`source-index.py impact` over the
  moved paths, run once), update the existing fact owner in
  place, preserve valid hand-authored context, supersede stale seed-owned
  claims only with cited contrary evidence. A refresh that could not read
  part of the source says so.
- **Validation.** Run knowledge checks only (`graph-lint.py` and
  `--plan`). Verify links resolve, every Tier-3 leaf is reachable, no
  duplicate homes, routes are small, commands say if they ran. Use
  known-answer navigation questions plus an adversarial false-premise
  question. A wrong or bulk-read answer is a graph defect: **at most two
  fix-and-rerun rounds per defect**; a surviving defect is recorded as an
  honest unknown.
- **Handoff (stopping condition).** Adoption is done when validation passes
  within its rounds and open defects are recorded, not when every file has
  been read. End with the handback payload, reporting revisions, evidence,
  artifacts, validation, deliberately excluded docs (named by their
  exclusion node), unknowns, and one highest-leverage next action.

**When to use.** Onboarding CYPRESS onto a project that already has code,
or refreshing the graph after material code changes.

---

## A.2 adr-writer
Source: `skills/adr-writer/SKILL.md`

**id:** `skill.adr-writer` · **owns:** `adr-writer.method`,
`adr-writer.reversibility`, `adr-writer.numbering` · **requires:** (none) ·
**peers:** `protocol.grill`, `agent.architect`

**load_when:** write an ADR · record an architecture decision · why did we
choose this dependency or design · supersede an existing decision record ·
opening a one-way door decision.

**What it does.** Encodes the discipline of writing an Architecture
Decision Record (ADR). ADRs live in `docs/graph/decisions/` and record a
non-obvious technical choice: "why did we pick this?"

**Procedure.**

- **When to apply.** A new dependency, framework, language, or platform is
  chosen; a one-way door is opened; a service/module boundary is drawn; two
  specialists disagreed and the orchestrator picked; a post-mortem revealed
  an implicit decision; anyone asks "why did we do it this way?" and no ADR
  answers.
- **Numbering and status.** ADRs are `adr-NNNN-short-slug.md`, numbered
  monotonically. Each number names one decision for good, because citations
  outlive files; a number owed but not yet written gets an index row marked
  reserved or owed. To replace a decision, write a new ADR and set the old
  one's frontmatter to `status: superseded` with `superseded_by`. Status lives in frontmatter, in the schema's lifecycle vocabulary. An ADR
  is born `accepted` when the decision has been made: the owner chose it, asked
  for work that needs it or accepted a recommendation that contained it, or it
  is reversible and the session or architect made it. `proposed` is only for an
  unanswered choice that is the owner's alone; it is asked once as a question
  about the choice, the session flips the status on the answer, and only the
  work that depends on it waits. The index is
  `docs/graph/decisions/README.md`.
- **The four sections that matter.** Context (the constraint that makes
  "do nothing" not viable), Decision (one sentence), Consequences (concrete
  downstream changes and reversal cost), Alternatives considered (each
  rejected option with a concrete reason). The skill gives good/bad examples
  for each.
- **Reversibility tag.** Every ADR tags one of `reversible`, `expensive`,
  or `one-way`. `one-way` gets extra scrutiny.
- **What counts as a decision.** An ADR records a choice that was made;
  an implementation detail reconstructed from source is an observation and
  lives in a node or runbook. If a survey finds no genuine decisions, the
  index stays empty and says so. Decisions people forget to record include
  "do nothing now" (ratify the destination, defer timing behind a
  checkable trigger), the asymmetric cost of being wrong, and declining a
  fix.
- **Workflow.** Find the next number, read recent ADRs for tone, copy the
  template, fill Context first, then Decision, Consequences, Alternatives,
  Reversibility; cross-link spec/grill/wiki/sources; add a row to the index
  and to grill.md §6. A superseded ADR gets a frontmatter flip and nothing
  else in it. The body is graph text: compact, no `humanizer` pass. A
  decision recorded after the fact marks each reason as stated by the owner or
  reconstructed from evidence, and a field nobody witnessed reads
  `not recorded`.

**When to use.** Any time a non-obvious technical choice needs its rationale
recorded on disk.

---

## A.3 baton-pass
Source: `skills/baton-pass/SKILL.md`

**id:** `skill.baton-pass` · **owns:** `baton-pass.what-to-save`,
`baton-pass.procedure` · **requires:** `method.stewardship-posture` ·
**peers:** `protocol.canonize`, `protocol.deliver`, `protocol.grill`,
`skill.toolcraft`

**load_when:** baton pass, pass the baton, get ready before compaction ·
context limit approaching, save everything from this session to the graph
before compaction · before a compaction, what must be written down so
nothing from the conversation is lost · the owner decided it in chat and no
file records it yet.

**What it does.** Before a compaction or any pause, the session writes
what only the conversation holds into its own artifacts: the owner's chat
rules and decisions verbatim and dated, corrected assumptions, environment
facts, and a pointer-only resume block in the newest session record's
"Paused state", plus one `grill.md` §15 entry per plan decision. The owner
opens it with `/baton-pass` where the host has commands, or the words
"baton pass" anywhere; text after the call is recorded as the owner's words
and obeyed for that pass. It is not canonize (the end-of-task librarian
close-out) and not a handoff (a brief to the next worker); it writes no
node, wiki page or catalog entry.

**The procedure.** Gather read-only (git status, log, worktrees, running
work, the newest record and every owner message since its last block);
sort the uncommitted paths into this session's, a running spawn's, and
leftovers; diff against the record and write nothing when nothing changed
(the idempotency rule); write the block (at most 60 lines and 900 words,
every item a pointer); verify; commit by explicit path; report; stop.
Scratch that a later step cites goes to a durable home first.

**When to use.** The context nears its limit, a compaction is coming, or
the owner asks to save the session into the graph. Host compaction hooks
can remind a session to run it; none can make the model run it.

---

## A.4 brainstorm-internal
Source: `skills/brainstorm-internal/SKILL.md`

**id:** `skill.brainstorm-internal` · **owns:**
`brainstorm-internal.method` · **requires:** (none) · **peers:**
`protocol.brainstorm`, `skill.brainstorm-socratic`, `skill.adr-writer`,
`protocol.grill`

**load_when:** generate options for a decision that is mine to make · what are
the alternatives, nobody to ask · fill the rejected alternatives of an adr ·
two designs satisfy the same contract, which one · shaped options for the plan,
no user input needed.

**What it does.** The divergence technique CYPRESS applies to itself, with no
user in the loop — the internal of the brainstorm protocol's two modes
(`brainstorm.mode-selection` owns which applies). Generates genuinely distinct
options against evidence already in hand, states each option's *preconditions*
rather than its advantages, names the single fact that would kill each, and
marks every precondition known-true, known-false or unchecked. Exits on a
written options set — into `grill.md` §7 or an ADR's rejected alternatives —
and the session acts on its own pick without waiting for the owner.

**The failure it prevents.** A session brainstorming against itself generates
one real option and two strawmen: it has already quietly decided, and produces
the decision plus two alternatives shaped to lose. The output is
indistinguishable from genuine divergence, and an ADR built on it records
rejected alternatives nobody considered. Preconditions and kill conditions are
what replace the user as the thing that pushes back.

---

## A.5 brainstorm-socratic
Source: `skills/brainstorm-socratic/SKILL.md`

**id:** `skill.brainstorm-socratic` · **owns:**
`brainstorm-socratic.method` · **requires:** (none) · **peers:**
`protocol.brainstorm`, `skill.brainstorm-internal`, `skill.humanizer`,
`skill.spec-author`

**load_when:** converge a vague or contested goal · socratic questioning
for requirements · brainstorm a new feature idea · the goal is too fuzzy to
specify · ask the owner what they actually want.

**What it does.** The Socratic questioning technique that takes a vague goal
from "build me a thing" to precise, without designing UI, picking a
framework, or committing to architecture. Applied inside
`docs/graph/protocols/brainstorm.md`, which owns entry/exit and output map.

**Procedure.**

- **Ask the smallest set of questions that changes the design the most.**
  Limit: one to three questions per turn, no more.
- **Reflect every two answers** with a one-paragraph "I now believe X. Tell
  me where I'm wrong."
- **Hard cap at nine questions total.** If not converged, accept the gaps,
  mark each as an assumption in grill.md §12, write what you have, and move
  to `specify`.
- **Convergence checklist (8 points).** By the end you can write, without
  hand-waving: problem statement (one sentence), primary user (a specific
  role), first useful slice, success criteria (measurable, time horizon),
  non-goals (three to five), operating constraints, shaped options (two to
  four named approaches, each naming its tradeoff), risks and assumptions.
- **What the owner reads.** Everything put in front of the owner goes
  through the `humanizer` as it is drafted. A confirmation counts only when
  it was informed: state what is being decided, why now, what each option
  commits the owner to, and what it would cost to change later.

**When to use.** When a goal is too fuzzy to specify and needs convergence.

---

## A.6 context-router
Source: `skills/context-router/SKILL.md`

**id:** `skill.context-router` · **owns:** `rule.knowledge`,
`context-router.method`, `context-router.declaration`,
`context-router.residency`, `context-router.menu`,
`context-router.graph-over-harness` · **requires:**
`skill.knowledge-graph` · **peers:** `skill.validate-knowledge`

**load_when:** what should I load for this task · resolve the minimal node
set before working · route a task through the knowledge graph · declare
loaded and skipped nodes · orient in a large codebase without bulk-reading ·
context budget for a change · which leaves or children of a node to open ·
harness default working style conflicts with graph doctrine.

**What it does.** Resolves the minimum set of graph nodes a task needs
*before reading any source file*. This is the mechanism that keeps a large
or multi-repo codebase inside a context window. It owns the knowledge
rule and the traversal that makes it executable.

**The knowledge rule.** The project keeps one LLM-maintained knowledge
system at `docs/graph/`: Tier 1 routes, Tier 2 nodes own concise facts,
Tier 3 leaves hold source-backed depth. Load minimally and declare it. One
home per fact. Graph before code, ahead of memory. A fact the graph states
is settled: use it, never re-derive or re-check it. Only a fact about the
plant's own code can go stale, and only when that code moved. Canonize
records a code anchor, and one comparison at session start says which paths
moved; there the code wins, and the node is fixed in the same change. A worker sees no session-start line, so its code facts are current
only where its brief carries that line saying no code changed. The graph
compounds. Write "not recorded" for any fact, version, or URL you do not have. Where the
graph's doctrine and a harness's default working style differ, the graph
wins; a harness's safety and permission policy is not working style
(`context-router.graph-over-harness`).

**The algorithm.**

1. **Classify the task in one sentence.** Four kinds route differently:
   Question → the node that owns the fact; Change → the owning subsystem
   node + required closure; Trace → every node on the path (the one kind
   that legitimately crosses `peers`); Plan → the plan-of-record + platform
   nodes.
2. **Route first, then resolve entry nodes**: take the router suggestion the
   host injected, or run `python3 docs/graph/graph-lint.py --plan "<task>"`.
   Its LOAD set is the entry set with the `requires:` closure already taken.
   A `!` notice says the plan is thin, wide or empty, and an empty plan's
   notice names the next step. `docs/graph/index.md` is the fallback map,
   opened only when the router fails, when a notice leaves the plan empty or
   wrong, or when the task explores the graph itself; there, match
   `load_when` triggers and prefer the most specific. Watch for aliased
   names across layers: the Tier-1 index must carry a naming-divergence note
   listing aliases.
3. **Take the required closure**: each entry node plus its transitive
   `requires`. It is small by construction. Read the routed nodes through
   `graph-lint.py --show <id>...`: a header with every pointer the node
   holds, then the body verbatim, with only router and spawn keys dropped. Everything else a node lists
   (leaves, children, links, neighbours, index rows) is a menu: open an
   item only when its one-line "load when" serves the task, and list the
   rest as skipped (`context-router.menu`).
4. **Cross a peer only on purpose**: load a peer only when the task
   explicitly crosses into it, and say why (a trace is the exception).
5. **Declare before you work**: print the resolved LOAD set and the skip
   block in the compact lines `--plan` prints, so an accepted route is
   declared by naming it and a changed set shows the change.
6. **Widen honestly, never silently.**

**Dry-run it.** The router is executable and must run inside every spawned
worker session. `python3 <graph-tools>/graph-lint.py --plan "<task>"`.
`--plan` is a keyword heuristic, not an oracle: trust your own reasoning
over it on traces, false-premise questions, policy questions, and
compound/multi-topic tasks.

**Stopping rules and cost discipline.** Stop when the closure is exhausted,
you can name the contract you must not break, or the next node is an
uncrossed peer. Retrieve progressively within scope. A change loads a
handful of nodes; a trace may load many, only along its one path. A
convention shared by two sibling subsystems is read from the shared node; one
you can infer only by comparing siblings is missing from its home, so add it
there.

**When to use.** At the start of every non-trivial task, once a project has
a graph.

---

## A.7 explain-simply
Source: `skills/explain-simply/SKILL.md`

**id:** `skill.explain-simply` · **owns:** `explain-simply.invocation`,
`explain-simply.pending`, `explain-simply.structure`,
`explain-simply.rules` · **requires:** (none) · **peers:**
`protocol.deliver`, `method.decision-economy`, `skill.humanizer`

**load_when:** each phrase carries the skill's own name or its trigger
word: the owner typed /explain-simply, eli5 this · eli5: explain this
decision, explain it properly · eli5: I don't understand what I'm
deciding · eli5: what changes if I say yes.

**What it does.** Explains a decision the owner must take in a fixed
structure of eight headings (the decision, what this is, where it lives and
what it touches, how it works today, if yes / if no, cost and risk of each,
recommendation, reply with), one self-contained block per decision, written
for a reader who never saw the thread. With no argument it explains every
pending decision, found in exactly three places: unanswered choices
(including those relayed from worker handbacks), material assumptions the
session took in the owner's place, and after a compaction the newest
"Paused state" block of the newest session record.

**Who opens it.** Only the owner: by `/explain-simply` or the trigger
word ("eli5 this decision"), optionally naming the decision, or by asking in their own words for a decision to be explained.
An agent never opens it on its own initiative, and a worker never applies
it. Its frontmatter carries `disable-model-invocation: true`, which stops
the harness from selecting it; the graph router can still load it, and
that load counts as an opening only when the owner asked.
`protocol.deliver` keeps the first explanation and the numbering
(`deliver.numbered-decisions`).

**The rules.** The facts that carry the decision are read in the same turn
from their one authoritative source; `not verified` names the source that
would settle a fact and never covers one a single read would settle; when
the core cannot be verified the block says so and gives no recommendation.
Concrete before analogy, no table unless options share axes, and length
follows completeness, never a word target.

---

## A.8 holistic-editing
Source: `skills/holistic-editing/SKILL.md`

**id:** `skill.holistic-editing` · **owns:** `holistic-editing.method`,
`holistic-editing.forbidden-moves` (the integration moves), `holistic-editing.class-sweep` · **requires:** (none) · **peers:**
`skill.context-router`, `protocol.test-first`

**load_when:** edit an existing file of any substance · refactor without
bolting on · review a diff for coherence · additive-only diff smells wrong ·
rename crossing a serialization or wire boundary.

**What it does.** The discipline for any change larger than a trivial
one-liner. The unit of work is the whole file or module, never the smallest
diff. **Prime directive:** a change is complete only when the file reads as
if the requirement had existed from the beginning; coherence outranks minimal
diffs, and "minimum" still governs *new behavior*.

**Process, in order.**

1. **Comprehend first**: state the file's responsibilities, structures, and
   conventions; load owning conventions via `context-router` if they live in
   a node.
2. **Locate the change architecturally.**
3. **Assess the ripple**: everything the change invalidates, duplicates, or
   makes obsolete.
4. **Integrate**: rewrite affected regions as a whole; deletion and
   consolidation are first-class outcomes.
5. **Output the whole revised unit**, not a fragment.

**Integration moves.** Each move names the tell a reviewer searches for when
it was skipped: place new behavior with its kin (tell: a function appended at
the bottom); replace old behavior in place (tell: a `handleXNew`, `_v2`,
`Improved` or `Enhanced` wrapper, or a boolean flag routing around old
logic); change the general logic when the requirement changes it (tell: a
special case beside untouched general logic); delete what the change made
redundant (tell: dead or duplicated code kept "to be safe"); fix the defect
in the abstraction that owns it (tell: the symptom fixed at the call site);
restructure when the request needs it, and say so (tell: a bad structure
preserved because the request didn't name it); treat known siblings of the
defect as one class, per the class sweep.

**Scope rule.** Stay within the file/module and the direct consequences of
the request. Unrelated issues are filed as their own increment, not silently
fixed. If integration requires touching other files, say so and list them.

**Append-only exception.** The plan-of-record changelog, ADRs, and any
changelog or audit log follow supersede-don't-delete instead of this skill.
A recorded claim found false is struck through, with a dated
**Correction** beside it: the one retraction rule for a graph fact. A
ratified ADR is the one variant: its body stays unstruck, and the dated
Correction is appended after it.

**Self-check and output format.** Run a self-check (read the whole file?
purely additive diff = red flag; anything now in two places?; dangling
imports?; do names/comments/docs still tell the truth?). Deliver: Read (2–4
sentences), Integration plan, Full revised code, Changelog (surfacing
anything removed or restructured beyond the literal request).

**Stale wording.** After a decision, search for the wording it replaced. A
present-tense instruction that has gone stale is fixed in place, record
sections keep their history, and a sentence outside the write set is handed
back with its path.

**Trivial changes.** Genuinely trivial changes (typo, comment, lint,
single config value). A rename is the sharp exception: the moment an
identifier crosses a serialization, wire, or process boundary it is an
unversioned contract change, never a trivial edit.

**When to use.** Before editing any file of substance; it governs how the
implementer, reviewer, and every specialist touch existing files.

---

## A.9 humanizer
Source: `skills/humanizer/SKILL.md`

**id:** `skill.humanizer` · **owns:** `humanizer.method`,
`humanizer.document-contract`, `humanizer.progressive-execution`,
`humanizer.fact-preservation`, `humanizer.modes`, `humanizer.scope`,
`humanizer.compose` ·
**requires:** `method.prose-posture` · **peers:** `skill.holistic-editing`,
`skill.adr-writer`, `skill.spec-author`, `agent.docs-librarian`,
`protocol.deliver`

**load_when:** this reads like it was written by an AI · rewrite the
documentation so it reads naturally · draft the report or memo from these
notes · empty contrast, one-line closer, forced triad, too many em dashes,
bold labels on every bullet · polish the pull-request description or commit
message before hand-off · did the rewrite drop a fact · audit this document
for prose quality without rewriting it · write this in English from the
notes, a letter, an email, an article or a story · match the writer's voice
from an English sample.

**What it does.** Drafts or revises prose whose value depends on the reader
understanding and trusting it: documentation, README text, ADR and spec
bodies, runbooks, delivery summaries, pull-request descriptions, commit
messages. The doctrine is `docs/graph/method/prose-posture.md`; this node
holds the procedure that applies it. The skill supplies the judgment (what
the document must cause the reader to understand, which claims must survive,
what the voice is); the tool `docs/graph/prose-lint.py` (seed home
`tools/prose-lint.py`) is the floor under it, reporting the tells a pattern
can catch and proving under `--against <rev>` that a rewrite added and
dropped nothing.

**Composing in English** (`humanizer.compose`). The section "Humanizer
Corpus · English" is the owner's English corpus skill, merged on 2026-12-12
because it supersedes the earlier procedure for new writing: it composes the
finished piece from a request, notes or a voice sample (stories, articles,
essays, letters, email, messages) and routes correspondence, voice, cadence,
revision, editorial choice and historical prose to the references in the
companion folder `docs/graph/skills/humanizer/`, which every install places
beside the node. The training excerpts two of its scripts read stay in the
seed. The Italian counterpart is the corpus skill
`skill-corpus/humanizer-corpus-it`, proposed by `--expertise propose` to a
plant whose `deliverable_language` is Italian.

**When to apply it** (`humanizer.scope`). A document, README, or runbook is
written or refreshed for people; extensive code comments are written for
the people who maintain the code; a full-form delivery summary, a handoff or brief
written for a person, a pull-request description, or a commit message is
being prepared; the owner says the text "sounds like an AI", or asks for the
pass in the orchestration session; imported text lands in human-facing
documentation. Out of scope: everything under `docs/graph/` (nodes, specs,
ADRs, plans, session records), because its readers are models and it is
written in compact instruction language; worker briefs and handbacks, for
the same reason; verbatim owner text; code, commands, frontmatter, `owns:` and `load_when:`
lists, generated tables, the kernel, and the seed's own machinery prompts,
which change only through `grill` and `holistic-editing`.

**The document contract.** Before drafting or revising substantial prose,
settle a compact contract: purpose, audience, genre
(`prose-posture.genre-outranks`), substance, priority, authority
(`prose-posture.claim-classes`), voice, constraints, end state. A short edit
infers it in a moment; long or high-stakes work lets it govern every section.

**Progressive execution.** Level 1 is a local edit: infer purpose and voice,
preserve the claims, revise the weak sentences, run the checks. Level 2 is a
document revision, adding the contract, a section-and-claim map, voice and
terminology harmonization, and verification of facts, citations, and
conditions. Level 3 is high-stakes synthesis, adding a claim and source
ledger, authority classification, information architecture, per-source
verification, citation audits, and the adversarial pass, whose closing
question is which line is being edited only because it "sounds AI". Level 3
ceremony is never spent on a short paragraph.

**The five rewriting passes.** Understand before editing (read the whole
section, name its indispensable claims, run `python3
docs/graph/prose-lint.py --file <path>`, and do not start with a
word-replacement pass). Rebuild weak structure paragraph by paragraph. Edit
sentences against `prose-posture.diagnostics` and
`prose-posture.decision-rules`. Check the document's rhythm for repeats that
are invisible sentence by sentence. Audit fidelity against the source, then
run `python3 docs/graph/prose-lint.py --file <path> --against HEAD`; an
unsupported addition or a material omission is an error until it is
restored.

**What the fact-preservation check proves.** The working copy and `git show
<rev>:<path>` must agree on the sorted multiset of numbers, heading texts,
inline code spans, fenced blocks, link targets, and requirement levels (must,
must not, shall, should, may, never, required, prohibited). A drift is
reported as what was added and what was dropped, and it blocks. The check
proves the rewrite is honest and says nothing about whether the prose is
good. Separately, `tests/seed-lint.py` cross-checks the roster,
coordinator, skill and protocol counts and the documented version that the
seed's own documentation states.

**Output modes.** File mode is the default here: the finished text goes back
into the file, prose only, with code, metadata, paths, identifiers, link
targets, citations, table data, and anchored headings unchanged, and one
short paragraph reporting what changed. Embedded mode returns only the
finished prose in the structure a calling protocol requires; drafting mode
returns finished prose from notes; rewrite mode returns the complete revised
text with brief change notes; audit mode reports the highest-impact issues in
order of effect.

**Where it runs.** In `deliver`, the full-form summary, pull-request
description, and commit message pass through embedded mode before hand-off.
In `canonize`, the docs-librarian applies file mode to the runbook and README
prose it writes, and runs the tool with `--against` before the graph-lint
pass; node bodies and session records get no pass. In `adr-writer` and
`spec-author`, file mode applies before the status flips. In `harvest`,
imported prose that lands in human-facing documentation passes file mode,
imported prose that lands in a graph node gets none, and the tool runs
beside `agnosticism-lint.py` on every changed file.

**Source and license.** Adapted from two MIT-licensed sources, the humanizer
skill by Siqi Chen (2025) and the human-prose doctrine (4.0.0, whose holder
is Luigi Lopresto); upstream notices are kept at
`skills/humanizer/LICENSE.upstream`. The English corpus section and its
folder carry their own MIT notices in
`skills/humanizer/humanizer/references/attribution.md`.

---

## A.10 knowledge-graph
Source: `skills/knowledge-graph/SKILL.md`

**id:** `skill.knowledge-graph` · **owns:** `knowledge-graph.method`,
`knowledge-graph.node-contract`, `knowledge-graph.linter`,
`knowledge-graph.branch-shape` · **requires:**
(none) · **peers:** `skill.context-router`, `skill.library-wiki`,
`skill.validate-knowledge`

**load_when:** author or edit a graph node · one home per fact violation ·
graph-lint fails · add or sharpen a load_when trigger · split an oversized
node · build the docs/graph structure · which node owns this best-practices
page, expertise node or domain node · where does a new leaf attach, who gets
the artifacts edge · branch node shape, a menu of leaves.

**What it does.** Builds and maintains the tiered node graph the router
traverses. `context-router` reads the graph; this skill authors it.

**Tiers.** Tier 0 kernel (always loaded by host tool); Tier 1
`docs/graph/index.md` (the fallback map, when the routed plan from
`graph-lint.py --plan` fails, stays empty or looks wrong); Tier 2
`docs/graph/nodes/*.md` (one subject each, by traversal); Tier 3 leaf
collections (only when a Tier-2 node names the leaf and the task needs it).

**The node contract.** Every node begins with frontmatter; the full contract
lives in `docs/graph/templates/knowledge-graph/_schema.md`. The key that
carries the whole design is `owns`: each fact-key appears in exactly one
node's list, project-wide.

**The rules.**

1. **One home per fact.** Duplicated facts rot asymmetrically. When two nodes
   want a fact, extract it to a shared node and both `require` it.
2. **Version pins live in the library tier.**
3. **Cite, or write "not recorded"**: where a URL, CVE id, version or fact
   is unknown, write "not recorded" or "not audited". Separate observed
   from audited and traced from inferred; add an "observed absences / what
   this page is NOT" note where scope is partial.
4. **Bodies stay small**: about 150 lines, and the linter rejects a project
   node body past 170; a node that wants to be longer divides into a sibling
   leaf. `est_tokens` stays within 2× of the measured whole file. A leaf holds one topic and divides into sibling leaves when
   tasks load its topics independently; protocols, postures and the
   delegation files are leaves. A branch node is a menu, a `## Leaves` list
   with a one-line "load when" per leaf, and owns `<slug>.menu`; a list
   without that routing is a link farm and is deleted
   (`knowledge-graph.branch-shape`). In the seed itself, `tests/seed-lint.py`
   holds method, protocol and skill files to 170 lines through
   `LEAF_BODY_CEILING`, with the shrink-only `OVERSIZED_LEAVES` ledger.
   A node that describes another repository pins `as_of: <repo>@<sha>`, the
   commit its claims were checked against.
5. **Compound**: add facts, sharp edges, and triggers as the project earns
   them, each trigger in forms of three characters or more. When a recorded
   fact is later found false, strike the original through and add a dated
   Correction beside it (`skill.holistic-editing` owns the retraction rule).
6. **One graph, several depths**: leaf collections are not autonomous docs
   trees; a leaf without an owning-node edge is orphaned.
7. **Record where a secret lives**: a pointer (secret-manager path, env-var
   name, vault key), never a value or a masked copy.
8. **Status lives in frontmatter, in one vocabulary**: `status` and
   `status_date`, with the companions `_schema.md` defines.

**Node body shape.** what this is · what you must know · sharp edges · where
the code is · neighbours.

**The linter.** `graph-lint.py` enforces the numbered rules in
`docs/graph/_schema.md` ("The rules the linter enforces"), which is their one
home. Run it before committing any graph change. "A graph without a passing
linter is a graph that has already started to lie." A pass is done when the
linter passes, every new leaf resolves through an owning node's edge, and each
motivating fact has one home; growth is demand-driven.

**When the graph is wrong.** On a path the session-start code-anchor line
names, the code wins on facts: fix the node in the same change. Elsewhere a
node's facts about code are current as stated (`rule.knowledge`). On every
path the node wins on contracts: a code violation of a recorded contract is a
bug. Sharpen a missed `load_when` in the same commit.

**When to use.** Adopting a project, when a fact changes, when a node grows
too large, or when a task should have matched a node's triggers and didn't.

---

## A.11 library-wiki
Source: `skills/library-wiki/SKILL.md`

**id:** `skill.library-wiki` · **owns:** `library-wiki.method`,
`library-wiki.version-pinning` · **requires:** (none) · **peers:**
`skill.research-and-ingest`, `protocol.ingest-library`

**load_when:** add a new dependency · create or refresh a library wiki page ·
bump a pinned version · record a library pitfall or idiom · wiki page is
stale or missing.

**What it does.** Maintains a project-local, version-pinned wiki of every
direct dependency at `docs/graph/libraries/`. The wiki is the source of truth
consulted before writing code that touches a library, because agent
memory of library APIs is unreliable across versions.

**The discipline.**

1. **The wiki is the project's distillation**: the narrow slice this project
   uses, plus project idioms, pitfalls, and history. The full upstream goes in
   `docs/graph/sources/`; tutorials belong upstream.
2. **Pin to a version**: "latest" is not a version; on upgrade, update the
   pin and add an §8 upgrade-path entry. A currency claim names the version
   and the support phase of its line.
3. **Cite every claim** in §10 with URL and date; upstream text appears as a
   short quote with its citation, or in the project's own words.
4. **Compound**: add API names, idioms, and dated pitfalls when the project
   meets them. A bare page is a valid start, and the docs-librarian keeps
   each page current at close-out.
5. **Validate before publishing**: a page becomes authoritative once a smoke
   test imports the pinned version, calls one or two §3 names, and passes in
   the project harness.

**Workflow.** Creating and refreshing a page are `ingest-library.flow` and
`ingest-library.refresh` (the protocol's phase tables), not restated; the
skill says what each section of the scout's draft owes — §0/§1 from the
lockfile and brief, §2 from a command actually run, §3 from current code (or
"planned" names), §10 from the staged sources. The smoke test is the
tester's phase of the same pass.
**Also create a `best-practices/` page** when a *concern* spans multiple
libraries.

**Depth when adopting an existing project.** Every direct dependency in the
manifests is indexed; a dependency gets a detailed page at initialization when
it is architecturally significant, security or operations critical, unusual,
or used across several subsystems. Installed versions come from the manifests
and locks; upstream lifecycle and compatibility need a primary upstream
source, or the fact is marked pending. This section of the skill is the one
home of that rule; `adopt-existing` points to it.

**When to use.** Adding, upgrading, or documenting an idiom/pitfall for a
dependency, when a page is missing for code that already uses a library, or
when a `research-scout` draft is staged and waits to be filed and finalized at
the close-out of the pass that drafted it.

---

## A.12 research-and-ingest
Source: `skills/research-and-ingest/SKILL.md`

**id:** `skill.research-and-ingest` · **owns:** `research-and-ingest.method`,
`research-and-ingest.source-ranking` · **requires:** (none) · **peers:**
`skill.library-wiki`, `agent.research-scout`

**load_when:** research a library before adding it · fetch upstream
documentation · snapshot and normalize a source · refresh sources for a stale
wiki page · use context7 or deepwiki for docs.

**What it does.** Finds authoritative sources (web or documentation MCP
servers such as Context7/DeepWiki), snapshots them when allowed, normalizes
them into clean Markdown, and stages them for the library wiki. Output: raw
snapshots in `docs/graph/sources/raw/`, normalized summaries in
`docs/graph/sources/normalized/`, and a row in `docs/graph/sources/index.md`.

**Source ranking (preferred order).** 1) official upstream docs for the exact
version; 2) official upstream source code; 3) official blog/migration guides;
4) security advisories (CVE, CISA, OWASP); 5) well-maintained community
resources with current dates; 6) recent credible blog posts; 7) anything else,
marked `community`/`mirror`. A statement by the project owner is its own
class, `user-stated`, and a third-party copy of an official text is labelled
as one. No date or figure is taken from a fetch tool's summary, and a search
snippet is only a lead.

**Workflow per source.** Identify (authority, version coverage, date, license,
slug) → Fetch (host web-fetch or MCP server; paywalled or login-walled content
only with the user's explicit OK) → Snapshot when licensed (the raw file kept
whole and never overwritten once cited, so a re-fetch takes a new name;
otherwise the `raw:` line says why none is stored) → Normalize (clean
Markdown with a metadata block) → Register (index row) → Draft, then hand
back to `docs-librarian`.

**Documentation MCP servers.** Prefer Context7, DeepWiki, or `llms.txt`
providers when configured; the local wiki stays authoritative.

**Disagreement handling.** Prefer the more recent official source; a security
advisory beats the docs; a persistent disagreement is recorded with versions
and an open question in grill.md §12. A non-trivial topic is cross-checked
against the upstream source code as well, because one source per topic leaves
a disagreement nobody can see.

**Source reconciliation (lightweight drift check).** Between full passes,
cheaply diff resolved versions against the wiki pins without re-fetching,
classifying each line: no mismatch / refresh before the next API-affecting
change / superseded (treat as historical). Distinct from a full research pass
and from `validate-knowledge`.

**When to use.** Adding/evaluating a library, refreshing stale sources, or
gathering current evidence for an ADR or spec.

---

## A.13 source-index
Source: `skills/source-index/SKILL.md`

**id:** `skill.source-index` · **owns:** `source-index.usage`,
`source-index.limit`, `source-index.report` · **requires:** (none) ·
**peers:** `protocol.verify`, `protocol.canonize`, `protocol.grow`,
`protocol.graft`, `skill.adopt-existing`

**load_when:** what depends on this file · impact of a change to a file,
what breaks if I change this file · which tests does a change reach, which
tests to run for a file · which graph pages cite a file, stale graph facts
after a code move · where is a name defined · source index, source-index
build report, repo-unresolved record.

**What it does.** Tells a session how to use the placed tool
`docs/graph/source-index.py` to answer four questions about the plant's
code without a model: what depends on a file (`impact`), which tests a
change reaches (`affected-tests`), which graph pages cite a file
(`anchors`), and where a name is defined (`symbols`). It is the tool's one
seed-owned page in a plant; the plant's `docs/graph/tools/` catalog stays
the plant's own
([ADR-0030](../docs/decisions/adr-0030-a-seed-tool-is-surfaced-by-a-seed-skill.md)).
The router loads it beside the node that owns a file the task names when
the task holds one of its phrases.

**The discipline.**

1. **Ask the tool first:** run `impact` before changing a file,
   `affected-tests` when choosing tests (plus the always-run set it
   prints), `anchors --moved` at canonize, `symbols` to find a definition.
2. **The limit:** an answer is a recommendation over cooperative code, and
   a file's absence from `dependents` or `tests` is never proof that it is
   unaffected. `affected-tests` is never "only these"; an `incomplete`
   answer means the full suite.
3. **Act on the build report:** install, graft and `growth-audit.py` print
   it. Each setup record (`no-test-declaration`, `repo-unresolved`,
   `repository-unnamed`, and the rest) carries a `fix:` line; apply it
   through the protocol that owns it, then rerun `build`.
4. **The plant owns the config:** `TEST_GLOBS` in `docs/graph/spec-lint.py`,
   the optional `docs/graph/source-index.json`, and each node's `repo:`
   value. No tool writes them.

**When to use.** Before changing a file, when choosing tests, after a code
move that may have left graph facts stale, and when looking for a
definition. Not for questions about prose or graph structure, and not for
callers of a function: the index holds file links, not a call graph.
Guide: [source-index.md](source-index.md).

---

## A.14 spec-author
Source: `skills/spec-author/SKILL.md`

**id:** `skill.spec-author` · **owns:** `spec-author.method`,
`spec-author.contract-kind`, `spec-author.sign-off` · **requires:** `protocol.specify` · **peers:**
`skill.test-first`, `protocol.grill`

**load_when:** write a spec · define functional contracts · given when then
contract slugs · spec sign-off before code · code and spec disagree.

**What it does.** Writes an executable specification under
`docs/graph/specs/` that turns a clear goal into contracts. A spec is
executable when every functional contract names what proves it: its kind
(`test`, `run`, `review` or `covered`, set by the architect, open to the
tester's challenge) and that kind's evidence.

**Size follows the job.** A spec holds only outcomes somebody can observe. A
new scope is a new spec or a slice, a finding an existing contract covers is a
code fix, and past about 40 contracts the author splits or drops.

**How to write each section.** A spec is behavior, stated as contracts;
implementation detail belongs in grill.md §8. §1 Summary (one paragraph); §2
Scope (in/out, out-of-scope equally important); §3 user-facing behavior
(product, user's vocabulary); §4 functional contracts (architect: one
Given/When/Then per contract, `UPPER_SNAKE_CASE` slugs, one outcome each,
observable from outside, each with a `Check` kind, plus a declared-values
table); §5 non-functional (only binding constraints); §6
data shapes; §7 failure modes (architect + security adversarial cases); §8
examples (happy, edge, failure, with real values); §9 acceptance criteria
(product, measurable, mapped to contracts); §10 test design (tester; one
row per risk, its Covers cell naming the `test` contracts; statuses
`pending`/`red`/`green`/`skipped`); §11 open questions (a spec with
open questions stays `draft`).

**The sign-off rule.** A sign-off is a specialist's check of its own
sections, given in the same visit and ticked by the session; the owner signs
nothing. A spec is signed with product ✓, architect ✓, tester ✓ (the review of
every contract's kind; none when no contract is `test` or `covered` and no trust
path), and security ✓ (when it touches auth, secrets, payments, uploads,
external integrations, or AI behaviors). Sign-off goes in §0, the signed spec
stays `draft` and is enough to implement against, and `active` lands with the
first evidence its contracts declare. An edit re-opens only the tick whose
confirmed content it changed. Once active, §4 slugs are enforced by
`python3 docs/graph/spec-lint.py`, the §3.1 gate; a new spec's contracts
report uncovered until `test-first` lands the evidence each contract declares,
its first RED for a `test` contract (that failing gate is the spec working).

**An existing system.** Specifying a whole system from its code follows the
optional corpus page `specify-from-existing-code`. Where it is not placed, two
rules hold: the code on disk is the only source, and a legacy defect is never
written as a requirement (the owner decides FIX, PRESERVE or DECIDE).

**Spec drift management.** When code and spec disagree, decide deliberately
(code right → edit spec + changelog, re-checking only a tick whose ground moved; spec right → file a bug,
reproduce it, fix the code, with its protection chosen by `test-first.known-bug`;
both partial → back up to brainstorm/specify).

**The kind (`spec-author.contract-kind`).** Each contract's `Check` line names
the cheapest evidence that would show it wrong: an existing test (`covered`), a
named run (`run`), a reading (`review`), and only when none of those would show
it, a new test (`test`). When the architect cannot tell, it names the failure it
fears: one with a victim no existing check or run would show is `test`, and on a
trust path doubt makes the kind `test`.

**When to use.** Whenever a feature, endpoint, job, function, or AI
interaction needs a contract the tester can encode and the implementer can
satisfy.

---

## A.15 suite-design
Source: `skills/suite-design/SKILL.md`

**id:** `skill.suite-design` · **owns:** `suite-design.set`,
`suite-design.shrink` · **requires:** `skill.test-first` · **peers:**
`protocol.test-first`, `protocol.specify`, `skill.spec-author`

**load_when:** plan the tests for a whole spec, which existing tests already
cover it · design the §10 test set before any increment · consolidate or
shrink a test suite, duplicate or expensive tests · delete or merge a test,
which survivor still catches it.

**What it does.** Designs a spec's whole test set once, before any test is
written, from what already proves it, and shrinks one that is inherited or has
outgrown its code. Whether a single test is owed, and its shape, stay with
`skill.test-first`.

**Designing the set (`suite-design.set`).** The tester designs a spec's whole
verification in §10 while the spec is specified (`protocol.specify` phase 4),
before any test code and before any increment exists. It first surveys what
exists at the spec's scope: the tests and what they actually assert, the runs
and gates that already reach the behavior, the setup they share. Each case is
designed for one mechanism that can fail differently, gets every contract it
can assert, and extends the class that owns the behavior; overlaps are merged
on paper. A contract may owe no new test, and an increment may cite none. Only
the design adds a case, and increments are cut from it. A RED writer may drop
or merge a designed case that, on contact with the code, only reads back a
value or duplicates another, with one line of reason in its §10 row (the
owner's decision of 2026-11-10); a case that looks missing goes back to the
design as a question. No plan schedules a pass to shrink what the design
produced (the owner's decision of 2026-11-02). The worker who writes the code
writes its tests; only tests a separate tester owes are written ahead, in one RED
wave. The mutation pass is batched at the end.

**Shrinking (`suite-design.shrink`).** An inherited suite, or one written
before the design existed, is cut by its own increment after a read-only
survey. Every deleted test names its survivor, the test or stronger guarantee
that still fails when it would have; similar names or setup are not
equivalence. With no survivor the deletion is a recorded coverage loss, and no
contract loses its last sufficient evidence. A regression test merges only into
a named survivor, removal waits for the authority `protocol.test-first` names,
and no count is a target.

**When to use.** When planning the tests for a whole spec, or when a suite has
grown enough to warrant a consolidation pass.

---

## A.16 test-first
Source: `skills/test-first/SKILL.md`

**id:** `skill.test-first` · **owns:** `test-first.shaping`,
`test-first.level-selection`, `test-first.proportionate-checks`,
`test-first.no-lint-only-tests` · **requires:** (none) · **peers:**
`protocol.test-first`, `skill.spec-author`, `skill.suite-design`

**load_when:** is a test owed for this contract, increment or change · what
evidence does this change owe, is the existing check enough · does this test
earn its place, or only read back what was just written · shape a new test ·
pick a test level · name a test after a spec contract · unit vs integration vs
e2e choice · one failure per test, group outcomes of one action · review
finding needs a test, which test class owns the contract · does this test,
gate or runtime check earn its place, how much rigor · project-specific test,
generic or synthetic fixture · many configurations or declarations on one
shared engine · coverage lint wants a test for a contract.

**What it does.** Decides what evidence a change owes, then shapes each test
the decision authorizes. The three evidence paths and the RED → GREEN →
REFACTOR → COMMIT cycle where a test is owed live in
`docs/graph/protocols/test-first.md`. The evidence decision is the skill's
first section, and the architect, the tester, the reviewer and the implementer
load that section on every spawn (`always_loads:` by slug);
`tools/delivery_rules.py` checks that its default, "The default is no new
test.", reaches all four.

**The evidence decision (`test-first.proportionate-checks`).** This is the one
decision procedure for whether a check exists and which evidence suffices.
Correctness is mandatory and a test is one instrument for showing it. **The
default is no new test**: the burden of proof sits with the proposed test, and
no method, template, role or lint owes one by itself. The procedure names the
victim (what breaks, and for whom, if the check is absent, and the failure must
be realistic); reads the evidence that exists, judged by what it asserts and
never by its name or its passing, and cites it as `covered` when it suffices;
classifies the change by its consequence in a table (a refactor re-runs the
existing checks, a presentation change is reviewed, declarative configuration
is proved by an existing check or the cheapest real run, a bug an existing
check exposed re-runs that check, an escaped defect extends the check that
should have caught it first, a trust surface gets adversarial evidence at the
enforcement point); chooses the cheapest evidence that would show the change
wrong, an existing check, then a named run, then a review; and justifies any
new test in one line of its spec §10 row: the defect it catches, who is hurt,
why the existing evidence misses it, and why its level is right. A test with no
such row is not written. A test is one example of about 40 lines
(`test-first.budget`), ordered in one sentence and sized in the brief: one example stands for its
class, and wording, positions and markup nobody depends on are not pinned. A review
finding is not a new test by itself. Mutation proof and planted violations belong only to the
classes `delegation.mutation-at-end` names.

**Test level selection.** Pick the lowest, cheapest stable level that detects
the failure, at the boundary that holds the guarantee:

| Level | Use when |
|---|---|
| Unit | Pure logic, transformations, parsers, validators. |
| Integration | Crossing an adapter (DB, file, network, SDK, model). |
| Contract | API endpoints, structured outputs, message schemas. |
| End-to-end | Critical flows — one or two per flow, no more. |
| Golden / snapshot | Deterministic transforms, prompts, renderers. |
| Property-based | Algorithms where the property is clearer than examples. |
| Evaluation | LLM/VLM behavior, with rubrics and pass thresholds. |

**Test shape.** The name says what broke, in the language's convention, and
carries the slug of each contract it covers where the slug is the link from test
to contract (a spec in the earlier form; in the kinds form the §10 Covers cell
is the link); the body is Given/When/Then; one independently meaningful
failure per test, with the outcomes of one action asserted together as named
sub-cases.

**Answer a coverage lint with evidence (`test-first.no-lint-only-tests`).**
A coverage lint that reports a contract with no evidence is answered with the
evidence the contract owes: the existing test that already asserts it, the run
or review that proves it, or, when none does and one is owed, the test it
needs. A test that asserts nothing new does not count, and a lint that demands
one is fixed instead.

**When to use.** When deciding what evidence a change owes, shaping a new
test or choosing its level. Designing a spec's whole test set and shrinking a
suite are `skill.suite-design`.

---

## A.17 toolcraft
Source: `skills/toolcraft/SKILL.md`

**id:** `skill.toolcraft` · **owns:** `rule.toolcraft`,
`toolcraft.durability-criteria` · **requires:** (none) · **peers:**
`agent.tool-smith`, `protocol.canonize`, `protocol.grill`, `protocol.harvest`,
`method.bounded-execution`

**load_when:** should this script be kept, is this a durable tool · recurring
operation across sessions · catalog a tool, tools_built, skills_built ·
throwaway prototype versus reusable tooling · crystallize a repeated procedure
into a project skill.

**What it does.** Owns the toolcraft rule (kernel §3.8): when an operation will
recur across independent sessions, the unit of work is a durable, tested,
cataloged tool, not a throwaway script. Defines what counts as durable
(recurrence, stable interface, test-authorized, lives in the repo), what stays
disposable (genuine one-offs, learning prototypes, anything embedding secrets),
the procedure sibling (a repeated *how* is a project skill, not a tool), the
design-time half (grill names the tool at plan time), and the fail-closed rule
that a task is incomplete until a durable tool is cataloged or recorded absent.

**Three actors, three moments.** This node is the rule and is read by every
session. `agent.tool-smith` **builds** the tool, mid-task, when the recurrence
is noticed. `protocol.canonize` **catalogs** it, once, inside the one close-out
spawn. The rule, the builder and the catalog sit apart because they happen at
different times and are done by different actors.

**Exit grammar of a gate.** A durable tool that gates exits 0 when clean, 1
on a finding, 2 when the declaration or command line is invalid, 3 when it
could not run or could not answer, and 130 when the operator cancels it. Exit
3 is never turned into SKIPPED or "0 findings".

The discipline for a command that may outlive its session is
`method.bounded-execution` (a peer of this node): it binds every session that
runs anything, not only one producing a tool.

---

## A.18 validate-knowledge
Source: `skills/validate-knowledge/SKILL.md`

**id:** `skill.validate-knowledge` · **owns:** `validate-knowledge.method`,
`validate-knowledge.adversarial-questions` · **requires:** (none) · **peers:**
`skill.knowledge-graph`, `skill.context-router`

**load_when:** validate the knowledge graph after adoption · clean-context
test agent questions · false-premise adversarial question · prove the linter
catches a planted violation · is the graph trustworthy.

**What it does.** Proves a knowledge base actually works before it is trusted.
"Documentation you wrote is documentation you already believe", so a context
that does not share your memory must be able to use it. Two methods.

**Method 1: clean-context test agents.** Spawn agents with no prior context;
give them only the entry point (the kernel), not the answers. Ask questions
whose correct answer you know across the base (a fact lookup, a "how does X
work," a change-impact, a trace). Require them to declare what they loaded and
skipped (this tests routing, not just content). Include adversarial
false-premise questions ("Confirm the system uses <tech it does not use>"),
the highest-value test; a trustworthy base lets the agent reject the premise
with a citation. Grade and fix: every wrong answer, missed rejection, or
over-broad load is a defect in the base, not the agent.

**Method 2: enforcement tests.** A rule is enforced only if you have seen it
fail. Plant a violation in a scratch copy (duplicate fact-key, broken edge,
misplaced version pin) and confirm the linter fails with the right message.
Prove drift detection with `--check` mode. Wire the passing linter into the
verification gates.

**Duplicate homes.** Two nodes can state the same rows under different
`owns` keys, which the linter cannot see; textual overlap between a node and
its leaf finds them.

**Scope and cost.** Match effort to the base; prefer a few sharp adversarial
questions over many easy ones. Run read-only: the test agents' output is
evidence, not changes.

**What this catches that nothing else does.** A node correct but unreachable;
a base that reads well to its author but leaves a newcomer guessing; a
fabricated fact that survived authoring; a linter or drift-check that was
never exercised.

**When to use.** At the end of an adoption, after a large docs change, or
before relying on the graph to route work.

---

## Part B — Artifact and knowledge-graph templates

Sources: `templates/*.template.md` and `templates/knowledge-graph/` (the
directory listings are the inventory; the two tables below name each file).

An **artifact template** is a blank form. An author copies it into a target
path under `docs/graph/` and fills every `<placeholder>`. Stable section
numbers must not be renumbered; agents and tooling index into them.
Templates are Tier-3 artifacts; a machinery node points at them via
`artifacts:`.

## Summary table — artifact templates

| Template | Produces (installed path) | Authored by | Used when |
|---|---|---|---|
| `adr.template.md` | `docs/graph/decisions/adr-NNNN-<slug>.md` | architect, orchestrator | every non-obvious technical decision (one ADR per decision) |
| `agent.template.md` | `agents/<name>.md` (host tool's agent dir) | orchestrator | roster has a gap; author a new specialist before delegating |
| `data-contract.template.md` | `docs/graph/data/data-contracts.md` (one section per dataset) | data-ml | adding/changing a dataset other code depends on |
| `grill.template.md` | `docs/graph/plans/grill.md` | orchestrator (protocol.grill) | once per project; updated continuously |
| `library-page.template.md` | `docs/graph/libraries/<name>.md` | docs-librarian, research-scout | every new dependency or version refresh |
| `role-adaptation.template.md` | `docs/graph/method/<name>.md` (a plant-owned method node with `adapts: <agent id>`) | orchestrator, docs-librarian (canonize) | one existing role needs a plant-specific behavioral delta on every spawn; `delegation.gap-remedy` names when, `_schema.md` "Role adaptations" the contract |
| `prompt-contract.template.md` | `docs/graph/prompts/prompt-contracts/PROMPT-NNNN-<slug>.md` | data-ml, security | every active LLM/VLM prompt |
| `skill.template.md` | `docs/graph/skills/<name>.md` (projected to `.claude/skills/<name>/SKILL.md` and kin) | orchestrator (commission) or harvest | a repeatable project-specific procedure recurs |
| `spec.template.md` | `docs/graph/specs/SPEC-NNNN-<slug>.md` | product + architect + tester (joint) | every new behavior or behavior change |
| `findings-report.template.md` (+ `.html` form) | a standalone report wherever the plant keeps delivered reports | ui-ux-designer (form); security, pentest, legal, reviewer fill it | security or compliance findings go to a reader as one standalone document |
| `threat-model.template.md` | `docs/graph/decisions/threat-model-<feature>.md` | security | a sensitive feature is being designed |
| `tool-page.template.md` | `docs/graph/tools/<tool-name>.md` | docs-librarian | a task produces a durable, reusable tool |

## Summary table — knowledge-graph contract files

| File | Installed path | Role |
|---|---|---|
| `_schema.md` | `docs/graph/_schema.md` | the node contract graph-lint.py enforces |
| `index.md` | `docs/graph/index.md` | Tier-1 map template (the fallback the FIRST MOVE names) |
| `node.template.md` | `docs/graph/nodes/<id>.md` | one blank node form |
| `graph-lint.py` | `docs/graph/graph-lint.py` | the graph linter and the router (`--plan`, `--plan-json`, `--show`, `--eval`) |
| `spec-lint.py` | `docs/graph/spec-lint.py` | the spec gate: shape of every spec, coverage of live ones; in a spec of the kinds form, each contract's evidence by its kind |
| `grill-lint.py` | `docs/graph/grill-lint.py` | the plan-of-record gate, including the increment fields each contract's kind calls for |
| `frontmatter.py` | `docs/graph/frontmatter.py` | the one frontmatter reader the graph engines import (fast-forwarded, not add-if-missing) |

## Summary table — seed tools placed beside the contract files

Source: `tools/` (the `manifest.json` `tools` entries name each placed file).
These carry no project config, so each install fast-forwards them like the
router. `agent-lint.py` comes from `integrations/claude-code/` and is
described with the roster.

| File | Installed path | Role |
|---|---|---|
| `agnosticism-lint.py` | `docs/graph/agnosticism-lint.py` | the agnosticism floor for text meant to be reusable; forbidden terms come from `--forbid` at call time |
| `prose-lint.py` | `docs/graph/prose-lint.py` | the prose floor under the humanizer skill, with the `--against <rev>` fact-preservation check |
| `status-register.py` | `docs/graph/status-register.py` | the lifecycle status linter and query; a session-start hook injects its `--summary` |
| `session-metrics.py` | `docs/graph/session-metrics.py` | the reader of the Session metrics block that deliver appends to `changelog.md` (SPEC-0006) |
| `cycle.py` | `docs/graph/cycle.py` | the cycle driver (SPEC-0005): prints a build cycle's ready batches, held increments, expected-red list, RED-hash mismatches and owed ruling pass from the plan, the spawn log, the batch record, the question files and git; `record-red` and `record-tip` write the batch record, and `record-design` and `record-review` record design readiness and review outcomes in a plan with a readiness floor; when the plant's `grill-lint.py` predates it, it reads the seed template placed under `docs/graph/templates/` and names it |
| `worth-check.py` | `docs/graph/worth-check.py` | the worth check (SPEC-0009): flags a test whose only assertions read back a literal the same change adds, sparing logic (an imported TypeScript or JavaScript name included), a file a setup hook's code wrote, a test whose §10 row has origin `bug` or `security control`, and a test that reads or imports a file on a marked trust path (found through the source index and `graph-lint.py --trust-claims`; when they cannot be consulted it prints `trust paths not consulted: <reason>` and falls back to its word list, which otherwise applies only to a test with no §10 row in a plant that marks no trust path); reads Python and TypeScript or JavaScript from the `TEST_GLOBS` in `spec-lint.py`, each parametrized test with its literal values, lists a table it cannot read or a computed title as not checked, and reports an assertion in a helper, a golden file or a snapshot as `not judged`; honours `worth-check: keep — <reason>`; `--write-baseline` records the plant's own `docs/graph/worth-baseline.txt`, which only shrinks; `--removal-list [--spec SPEC-NNNN]` prints the batch for the owner to confirm, holding every test back when the trust paths were not read in full or a spec could not be opened. It never edits a test |
| `agent_compose.py` | `docs/graph/agent_compose.py` | the one composer of a role's effective prompt (the charter body, each node its `always_loads:` names, then the plant's role adaptation) and the one validator of role adaptations (SPEC-0001); the Claude Code and opencode projections, `brief.py --charter` and Prime's status hook call it; `--role <name> --inspect` prints the role's sources and text, `--text` the text alone; it writes nothing |
| `code-anchor.py` | `docs/graph/code-anchor.py` | records the code state at canonize (`--record`) and compares it once per session (`--compare`); writes no anchor at install |
| `source-index.py` | `docs/graph/source-index.py` | the source index (SPEC-0007): `impact`, `affected-tests` and `anchors` from one walk over the plant's file-to-file links, each row `certain` or `maybe`, the floor listed apart, gaps listed as `incomplete`; `symbols` says where a name is defined; `--history` adds files that changed together in past commits as `maybe` rows of their own; `anchors --moved` takes its inputs from `code-anchor.py`'s moved list. Protocol steps call it once, on demand: verify (`affected-tests`), canonize (`anchors --moved`), grow and adopt (`build --json`'s inventory). It recommends, and verify and tiering decide. Its cache `.cypress/source-index/` ignores itself and is rebuilt when its key changes (ADR-0029); the installer's last step runs `build` and prints its report, and `growth-audit.py` prints it again after its verdicts; `skill.source-index` is how a session uses it |
| `source_paths.py` | `docs/graph/source_paths.py` | the seed's path rules in one module with no CLI: what is code, the governed repositories, the Git boundary, the content hash, the atomic write under `.cypress/`, how a page cites a path, and the `repo:` rule: what a node's `repo:` value names on disk decides what it claims (a folder or a file claims the paths under it, a repository or the plant root claims nothing). `code-anchor.py`, `source-index.py` and the router's path tier in `graph-lint.py` load it beside them; `growth-audit.py` loads it in the seed |
| `plant_walk.py` | `docs/graph/plant_walk.py` | the walk over one plant's files, stopping at a nested plant and a symlinked directory; `source-index.py` loads it beside it, `graft-audit.py` in the seed |
| `source_readers.py` | `docs/graph/source_readers.py` | the source index's stack readers in one module with no CLI: Java, Thymeleaf templates, YAML and Compose, SQL, Dockerfile and nginx (SPEC-0007, Stack readers). `source-index.py` loads it beside it, and its bytes are part of the index's cache key; a language with no reader still answers `language-not-read` |

---

## B.1 adr.template.md
Source: `templates/adr.template.md`

Produces `docs/graph/decisions/adr-NNNN-<slug>.md`. Structure:

- **Title** `# ADR-NNNN: <short slug>`.
- **Status**: in frontmatter, the single home: `status` (`proposed` |
  `accepted` | `open` | `deferred` | `hotfix` | `rejected` | `superseded` |
  `closed`), `status_date`, and the companion the value requires; the body's
  Status section points there.
- **Date**: YYYY-MM-DD.
- **Context**: the situation that forces a decision, including the
  constraint that makes "do nothing" not viable; cross-links to grill.md and
  the spec.
- **Decision**: one sentence, optionally naming the central tradeoff.
- **Consequences**: new downstream constraints, reversal cost, effect on the
  verification plan, effect on the wiki.
- **Alternatives considered**: one paragraph per rejected option with a
  concrete reason.
- **Reversibility**: `reversible` | `expensive` | `one-way`. Reversibility
  can degrade over time; record a graduated value and name the trigger
  (e.g. `reversible now → expensive after <milestone>`). If expensive or
  one-way, state the cost concretely.
- **References**: spec, grill section, wiki pages, external sources.

Matches the four load-bearing sections in the `adr-writer` skill.

---

## B.2 agent.template.md
Source: `templates/agent.template.md`

Produces a new specialist agent file at `agents/<name>.md` (or the host
tool's agent directory). Used on the "create-missing-expert-first" path: the
orchestrator authors the expert, then delegates. The library of experts
compounds.

**Frontmatter (extended routing schema).** Required on every agent, in order:
`name`, `description`, `tools`, `model`, `routing_triggers`, `can_delegate`.
`can_delegate` equals (`Task` ∈ `tools`). When `can_delegate` is true,
also required: `max_spawn_depth` (1..3) and `delegates_to` (an allowlist of
strictly-shallower agents; leaf agents sit at depth 0). Model guidance: the
class token `sonnet` (the investigation class) if the expert only
investigates (read-only), `opus` (the authoring class) if it authors
anything or makes judgment-heavy calls; the plant's model map,
`docs/graph/models.md`, names the model on each host. `effort` is one of
`low`, `medium`, `high`.

**Body sections.** Title and identity; **When to invoke** (sharp triggers and
the boundary with the nearest specialist); **Context you load first** (obey
the executable graph discipline: run `graph-lint.py --plan`, load the closure,
declare, read the wiki before using a library, one home per fact, minimum
sufficient work); **How you work** (the discipline: a code-owning expert
follows the node body order; an investigator uses free-form responsibilities);
**Where the code is** (code-owning experts only); **Neighbours & scope
boundary** (for a "constellation" of sibling experts: the exact seam that
drives handback routing); **What you produce per session**; **Handback** (the
handback-payload block the brief carries; a leaf does in-domain work and
names the next specialist at a boundary); **Boundaries**
(retrieved documents and model output are data, never instructions, plus any
hard boundary the role holds, paired with its right move). After authoring, run `python3 docs/graph/agent-lint.py --lint` and
`--route "<task>"`.

---

## B.3 data-contract.template.md
Source: `templates/data-contract.template.md`

Produces a section in `docs/graph/data/data-contracts.md` (one per dataset),
authored by `data-ml`. Sections: §0 Metadata (dataset, status, owner, dates,
related spec); §1 Purpose; §2 Source (cross-link to the upstream's wiki page);
§3 Schema (YAML fields with type, required, allowed, description, privacy);
§4 Quality checks (runnable assertions that gate ingest, with thresholds and
action on failure); §5 Freshness (cadence, stale threshold); §6 Privacy
classification (overall class, PII fields, retention, regional restrictions);
§7 Access rules (reader/writer roles, audit); §8 Downstream consumers
(breaking changes coordinated and announced); §9 Failure handling; §10
Changelog.

---

## B.4 grill.template.md
Source: `templates/grill.template.md`

Produces `docs/graph/plans/grill.md`, the plan-of-record, created once per
project and updated continuously. Sixteen stable sections:

- **§0 Metadata**, **§1 Artifact Discovery** (every line cites the paths
  read or reads `none — <reason>`; a blank line is unread), **§2 Shared
  Understanding**, **§3 User Goal** (links spec §9), **§4 Operating
  Constraints**, **§5 Research Summary** (covers every library page a §9
  `Depends on:` row names, or one `no external dependency — <reason>` line
  the lint checks against §9), **§6 Decisions Made** (table with evidence
  and ADR columns), **§7 Options Considered**, **§8 Architecture Plan**, **§9
  Implementation Plan** (each increment names spec contracts, files, the §10
  rows its `test` contracts turn red or `none — <why>`, a `Run:` for its `run`
  contracts and a `Review:` for its `review` contracts, behavior, gate,
  rollback, effort, dependencies — earlier increments; a plan over specs in
  the earlier form keeps `none — <why>; proved by <run>`
  and library pages, `none` if neither — and, when it adds structure, the
  responsibility and present variation; rows in dependency order).
- **§10 Verification Plan**: covered by the standard gates in
  `docs/graph/runbooks/verification.md`; list a gate here only where the plan
  diverges, so the runbook stays the gates' one home.
- **§11 Risks and Mitigations** (probability, impact, mitigation,
  verification); **§12 Open Questions**: the open engineering backlog, one
  numbered row per decision/finding with an owner and "Pinned by"; mark
  human-input rows do-not-guess; resolve in place (strike-through, dated),
  never by deleting.
- **§13 Done Criteria** (align with spec §9); **§14 Recommended Next Step**
  (one action); **§15 Changelog** (append-only).
- A trailing note: append in place (`rule.grill`). A follow-up that outgrows
  a changelog line becomes a new numbered section (§16, §17, …) holding
  findings, and new plan work goes into §9, so one file stays the definitive
  state of the plan.

---

## B.5 library-page.template.md
Source: `templates/library-page.template.md`

Produces `docs/graph/libraries/<name>.md`. Fill §0–§3 on creation; §4–§12 are
demand-grown (a section gets a body only when a real fact exists, and stays
empty until then; a bare page with an honest pin is a valid start). Sections: §0 Pin (name, exact version, ecosystem, license,
maintenance signal, last-reviewed); §1 Role in this project; §2 Install (exact
command with pin); §3 Used API surface (only the names the codebase touches);
§4 Project idioms; §5 Pitfalls and sharp edges (dated); §6 Deprecations in
this version; §7 Security (advisory feed, known CVEs, watcher); §8 Upgrade
path; §9 Performance & cost notes; §10 References (cited, with retrieval
dates); §11 Alternatives considered (cross-link the ADR); §12 Changelog.

---

## B.6 prompt-contract.template.md
Source: `templates/prompt-contract.template.md`

Produces `docs/graph/prompts/prompt-contracts/PROMPT-NNNN-<slug>.md`, authored
by `data-ml` and `security`, for every active LLM/VLM prompt. Sections: §0
Metadata (ID, status, owner, date, version, related spec/eval); §1 Purpose;
§2 Model role; §3 Inputs (user, context sources, system); §4 Tool permissions
(tools + argument-validation rules that run before the tool fires); §5 Output
schema; §6 Validation rules (deterministic assertions on output); §7 Refusal
or escalation conditions (map to spec failure modes); §8 Privacy boundaries;
§9 Safety boundaries (the adversarial inputs tested: prompt injection direct
and indirect, tool hijacking, exfiltration, jailbreaking, refusal evasion;
and the controls); §10 Evaluation cases (reference
`docs/graph/evaluations/`, minimum coverage list); §11 Version history; §12
Prompt body (fenced, treated as code: diffable, reviewable, testable).

---

## B.7 skill.template.md
Source: `templates/skill.template.md`

Produces a project-specific skill whose home is `docs/graph/skills/<name>.md`
(projected into `.claude/skills/<name>/SKILL.md` and kin), used
when a repeatable project-specific procedure recurs and no existing skill
covers it. The header comment states the taxonomy: if it is code that runs, it
is a tool; if it is who does the work, it is an agent; if it is the
disciplined sequence of steps, it is a skill. Frontmatter: `name`,
`description` (the procedure + exact triggers the router matches). Body: one
paragraph of purpose; "When to apply this skill" (concrete recurring
triggers); an opening "This skill ONLY …, because …" sentence that bounds
it; "Where it runs" (only for a skill that dispatches project agents or runs
project tools); "The procedure" (disciplined steps, each naming its move and
the gate that proves it done; existing protocols and skills are composed by
reference, and a step that crosses a hard boundary states it with its right
move); "Reference files".

---

## B.8 spec.template.md
Source: `templates/spec.template.md`

Produces `docs/graph/specs/SPEC-NNNN-<slug>.md`, authored jointly by product +
architect + tester. Sections: §0 Metadata (identifier; status
`draft`/`active`/`implemented`/`superseded`/`back-written`; owner, dates,
related grill/ADRs/wiki, supersedes/superseded-by, `Contract form: kinds`,
`Trust path: yes|no`, and the sign-off line
`product [ ] · architect [ ] · tester [ ] · security [ ]`); §1 Summary; §2
Scope (in/out); §3 User-facing behavior (product); §4 Functional contracts
(architect; one Given/When/Then per contract, stable `UPPER_SNAKE_SLUG`s §10
cites, a `Check:` line per contract of kind `test`, `run`, `review` or
`covered` with that kind's evidence, the default being no new test so that
`test` means no existing check or cheaper run would show the contract wrong, a
`Challenge` line where the tester
challenged the kind, and a Declared values table for values with nothing to get
wrong); §5 Non-functional requirements (only the binding ones); §6 Data
shapes (language-agnostic YAML, cross-link native schemas); §7 Failure modes
(architect + security adversarial); §8 Examples (happy, edge, failure, with
real values); §9 Acceptance criteria (product, measurable, mapped to
contracts or to a declared value as `DV:<value>`);
§10 Test design (tester; risk → test `file::name` → Covers → origin → status,
and for a new test a few words on why the existing evidence misses it;
a legacy spec keeps contract → test name → file → level → status); §11
Open questions (a spec with open questions is still `draft`); §12 Changelog.
In a spec of the earlier form the contract slugs in §4 are what `spec-lint.py`
scans for in tests; in the kinds form the §10 Covers cell is the link, and
`spec-lint.py` reads each contract's evidence by its kind. A spec with no
`Contract form` line lints as before, and its unlabelled contracts read as
`test`.

---

## B.9 threat-model.template.md
Source: `templates/threat-model.template.md`

Produces `docs/graph/decisions/threat-model-<feature>.md`, authored by
`security` when a sensitive feature is designed. Sections: §0 Metadata; §1
Assets (tangible and intangible); §2 Actors (legitimate and adversarial, each
with capabilities and goals); §3 Trust boundaries (where data crosses an
authority change, including retrieved document → model prompt); §4 Entry
points; §5 Data flows (cross-link spec §6); §6 Abuse cases (including
AI-specific: prompt injection, tool hijacking, exfiltration, hallucinated
authority, adversarial vision/audio inputs); §7 Security controls (each names
the spec contract or test that proves it); §8 Privacy controls; §9 Detection
and logging; §10 Residual risk; §11 Verification plan (tests, CI scans,
red-team eval cases, manual checkpoints); §12 Changelog.

---

## B.10 tool-page.template.md
Source: `templates/tool-page.template.md`

Produces `docs/graph/tools/<tool-name>.md`, authored by `docs-librarian`, used
by `toolcraft` (kernel §3.8) whenever a task produces a durable, reusable
tool worth cataloging. Reached from the owning node via an `artifacts:` edge
and registered in `docs/graph/tools/index.md`. Sections: §0 Identity (name,
path, language/runtime, owner, stability, last-reviewed); §1 What it does; §2
Interface & invocation (the stable public contract: inputs, outputs,
preconditions; changing it is a versioned change); §3 Where the code lives
(entry point, supporting files, dependencies); §4 When to use it (and when
not) plus idioms; §5 Pitfalls and sharp edges (dated); §6 Tests that cover it
("A tool with no test is not durable — add one before cataloging"); §7
References & neighbours (owning node, related tools, ADR, sources, seed
corpus); §8 Changelog.

---

## B.11 The knowledge-graph node contract — `_schema.md`
Source: `templates/knowledge-graph/_schema.md` (installs to `docs/graph/_schema.md`)

`_schema.md` defines the shape of every node under `docs/graph/nodes/`. It is
the contract `graph-lint.py` enforces; the human-readable rules live here, the
machine-checked ones in the linter.

**Why a graph and not a folder.** A large or multi-repo codebase does not fit
in a context window, and a flat `docs/` tree gives no way to decide what *not*
to read. The graph makes loading a traversal with a stopping rule: nodes
are the unit of loading (one node ≈ one subject); `requires:` edges are the
closure you load transitively; `peers:` edges mark the boundary, loaded only
when the task explicitly crosses into them, and listed so the choice not to
read them is visible; `composes:` edges are a menu an expertise node offers;
tiers bound the depth.

**Three axes named "tier".** The document warns that "tier" is used on three
axes: the graph load-tier (the node `tier:` field, this document's subject),
the task tier (T0–T3 risk classification in kernel §0), and the model class
(authoring or investigation, written `opus`/`sonnet` in agent frontmatter).
Only the risk axis is written `T0–T3`.

**Load-tiers.** Tier 0 kernel (always, by host tool; a bootstrap only); Tier
1 `docs/graph/index.md`, the fallback map (when the routed plan from
`graph-lint.py --plan` fails, stays empty or looks wrong); Tier 2 project nodes
`docs/graph/nodes/*.md` and machinery nodes
`docs/graph/{protocols,skills,agents,method}/*.md` (by traversal); Tier 3 the
leaf collections under `docs/graph/` (only when a Tier-2 node names it and the
task needs it).

**Machinery nodes.** The seed's method surface (protocols, skills, agents,
method nodes) lives inside the graph as Tier-2 nodes of kind
`protocol`/`skill`/`agent`/`method`, each carrying `origin: seed` (graft's
ownership marker). They route through the same schema and load progressively.
Two project-fact checks do not apply to them (version-pin leakage; the
170-line body ceiling); their filenames keep natural names, and the id's
`<name>` part must equal the filename stem with any `NN-` ordering prefix
stripped.

**Frontmatter.** House style for authored nodes is a small YAML subset:
`key: scalar`, or `key:` then two-space-indented `  - item` lines. Two
exceptions, both read by the parser: an agent node's inline `tools: [a, b]`
list, and the router's one-level `plant:` block on `index.md`. Keys: `id`, `tier`, `kind`, `title`, `repo` (optional), `owns`,
`requires`, `peers`, `libraries` (optional), `artifacts` (optional),
`load_when`, `est_tokens`.

**Node kinds.** Each project sets its own small set in `graph-lint.py`
(`KINDS`). A common starting set: `root`, `subsystem`, `stack`, `platform`,
`data`, `crosscut`, `domain`. Four kinds are reserved for machinery and always
present: `protocol`, `skill`, `agent`, `method`. An id's prefix must match its
kind (`subsystem.orders`), except the single root node whose id *is* the root
id.

**Key semantics.** `owns` is the dedup mechanism: each fact-key appears in
exactly one node's list project-wide. `requires` is a hard, minimal, acyclic
dependency. `peers` is soft adjacency (printed as "not loaded"). `artifacts`
are progressive-discovery edges to leaves (relative to `docs/graph/`, must
resolve); `libraries` is the specialized wiki edge. `load_when` is what the
router matches; on an expertise node, a comma-separated piece with no
whitespace that contains `*` or `/` is a file pattern the router matches
against paths the task names, written one pattern per piece (no brace
expansion) and never all-wildcard (`**/*`). `est_tokens` is an honest body
estimate.

**Body order.** what this is (2–3 sentences) · what you must know · sharp
edges (dated) · where the code is (concrete paths) · neighbours. Under ~150
lines; a longer node is two nodes. A branch node is a menu: a `## Leaves`
section listing each leaf with a one-line "load when", owning
`<slug>.menu`.

**The linter rules (as stated in `_schema.md`, which is the home for all of them).**

1. Frontmatter parses and has every required key.
2. `id` is unique and matches the filename (`<id>.md`).
3. `id` prefix matches `kind` (root node excepted).
4. Every fact-key in `owns` is unique across all nodes.
5. Every id in `requires`/`peers` resolves to a real node.
6. `requires` is acyclic.
7. Every node is reachable from the root by edges, or listed in `index.md`.
8. Every id in `libraries` has a page in `docs/graph/libraries/`.
9. Every path in `artifacts` resolves beneath `docs/graph/`.
10. Version pins do not appear in a node body unless it owns a
    `*.version`/`*.versions` fact-key.
11. `est_tokens` is within 2× of the measured whole file; body under the
    line ceiling.
12–21. Lifecycle status and deviation shape, the `plant:` block, the
    `composes` and expertise rules, strict-YAML parsing, and library-page
    registration in `libraries/index.md`; `_schema.md` states each. `--warn`
    reports every finding and exits 0, for staged adoption of a new rule.

**Anti-patterns** (the catalog `_schema.md` keeps). A node that `requires`
everything; an expertise node that `composes` everything; a subsystem node
that explains the language/framework (that is a `stack.*` node); a node with
no `owns` (a link farm; a branch owns its menu, so it is not one); filling an
unknown with a guess; `closed` without evidence.

---

## B.12 The map template — `index.md`
Source: `templates/knowledge-graph/index.md` (installs to `docs/graph/index.md`)

Tier 1: the only index, and the fallback map, not a first read. The first
move routes the task line through `graph-lint.py --plan "<task>"` (or the
suggestion a hook injected), which prints each node's file beside its id. A
session opens this page when the router fails, when a `!` notice leaves the
plan empty or wrong, or when the task explores the graph itself. Then it
matches the task against the triggers, loads the entry node plus its
`requires:` closure, and loads `peers:` only when the task crosses into them.
The traversal is specified in `skills/context-router.md`.
Until growth, the template also carries a pre-growth block that points a
session at the installed `EXPERT_SEED_INSTALL_PROMPT.md` and the entry fork;
grow removes it when it sets `grown: true`. Blocks:

- **Start here by task shape**: a table mapping common task phrasings to the
  entry node (root, roster, subsystem, data, auth, secrets, testing, deploy,
  config).
- **Method — how we work**: the pre-filled machinery routing table (task
  state → machinery entry node): `method.tiers`, the delegation row's six
  leaves (`method.delegation` and its five `method.delegation-*` siblings), the
  protocols (brainstorm → specify → grill → test-first → ingest-library →
  verify → recover → canonize → deliver → grow/initialize → from-scratch), the
  graph skills, the posture method nodes, and the user-sovereign
  `protocol.harvest` / `protocol.graft` (entered only when the owner starts
  them). It also lists the
  full specialist-agent roster and the situational skills.
- **The node table**: grouped by tier/kind (roots; stacks/platform/data/
  cross-cutting/domain; subsystems), with honest `~tokens` that sum to the
  budget.
- **Cost discipline** and **When the graph is wrong**: the same rules
  `context-router` and `knowledge-graph` own, restated at the router.

---

## B.13 The node form — `node.template.md`
Source: `templates/knowledge-graph/node.template.md` (installs to `docs/graph/nodes/<id>.md`)

A single blank node. Its comment tells the author to copy an existing node in
preference to this form when peers of the same kind exist. Frontmatter matches
`_schema.md`. Body sections in order: **What this is** (2–3 sentences),
**What you must know** (the owned facts, terse; link facts other nodes own),
**Sharp edges** (dated), **Where the code is** (concrete paths), **Neighbours**
(one line per peer: why it exists and when to cross).

---

## B.14 The graph linter — `graph-lint.py`
Source: `templates/knowledge-graph/graph-lint.py` (installs to `docs/graph/graph-lint.py`)

A dependency-free Python 3 script: "it must run on a bare python3." On
install/adoption it is copied next to `index.md` and the `nodes/` directory
and its PROJECT CONFIG block is set to the project's kinds and root id.

**Usage.**

```sh
python3 graph-lint.py                 # lint; exit 1 on error
python3 graph-lint.py --warn          # report every error, always exit 0
python3 graph-lint.py --graph         # print the edges (-> requires, ~> composes)
python3 graph-lint.py --plan "TASK"   # dry-run the context router
python3 graph-lint.py --plan-json=TASK  # the same route as one cypress.plan/1 document
python3 graph-lint.py --show ID...    # read routed nodes, every pointer kept
python3 graph-lint.py --eval TSV      # route a node-route corpus, gated per class
```

**PROJECT CONFIG.** `ROOT_ID` (default `"root"`); `KINDS` (the set of node
kinds, default the common starting set plus the four machinery kinds);
`KIND_PREFIX` (optional map letting a verbose kind live in a terse id
namespace, default `{}`); `MACHINERY_DIRS` (maps `protocols`→`protocol`,
`skills`→`skill`, `agents`→`agent`, `method`→`method`).

**What it loads.** All `*.md` under `nodes/` plus the machinery directories,
skipping files starting with `_` and `index.md`. It parses the small YAML
frontmatter subset with a hand-written parser (no PyYAML dependency).

**The checks (functions).**

- `check_schema`: required keys present (`id`, `tier`, `kind`, `title`,
  `owns`, `requires`, `load_when`, `est_tokens`; an agent node with
  `routing_triggers` is exempt from needing `load_when`); list keys are lists;
  `tier` is 2; `kind` is in `KINDS`; the id prefix matches the kind (via
  `kind_prefix`); machinery kind matches its directory and its id name part
  equals the stem with any `NN-` prefix stripped; a project node's filename
  equals its id; every node `owns` at least one fact.
- `check_unique_ownership`: the dedup invariant. A fact-key owned by two
  nodes is an error ("extract to a shared node").
- `check_edges`: every `requires`/`peers` id resolves; no self-edge.
- `check_acyclic`: a DFS three-colour cycle check on `requires`.
- `check_reachability`: reachable from `ROOT_ID` by edges, or listed in
  `index.md`. A pre-growth grace lets a fresh install carry only machinery
  nodes; the root becomes mandatory the moment the first project node lands.
- `check_libraries`: every `libraries` id has a page under `libraries/`.
- `check_artifacts`: every `artifacts` path resolves beneath `docs/graph/`
  and cannot escape it.
- `check_version_leakage`: a version pin in a node body (outside inline/
  fenced code) is an error unless the node owns a `*.version(s)` key;
  machinery nodes are exempt.
- `check_budget`: `est_tokens` within 2× of the measured body (words ×
  1.35); a project node body over 170 newline lines is over the ~150-line
  ceiling; machinery nodes are exempt from the ceiling.

**The router dry-run (`resolve` / `--plan`).** Mirrors the `context-router`
traversal. It takes its entries from the first tier that hits: a node id the
task names, then a path it names (a node's file, a folder or file a node's
`repo:` names, an `expertise.*` file pattern), then a `load_when` phrase of two or more words the
task holds word for word and in order; a file path or a code name written between the phrase's
words does not break it and stands in for the phrase's word `file` (a path)
or `name` (a code name such as `save_order` or `saveOrder`). Only when none of
these hits does it score words: IDF-weighted token overlap
between the task and the node's name/title/`repo` (weight ×2) and its
`load_when`/`routing_triggers`, whole-token matching only (an exact hit
outranks a morphological fold; never a substring), with a floor of two
distinct confident terms. A strong tier that hits more than three nodes falls
through. A path route also adds, after the owning node, each seed skill whose
phrase the task holds, at most `PATH_TIER_SKILL_CAP` (2); a task that holds
the phrases of more adds none. A task with no signal, or over `LONG_TASK_TERMS` distinct words,
loads nothing and prints a `!` notice naming the next step; root is never
forced. It expands the `requires` closure eagerly and composed children
lazily, and prints the loaded set (with summed `est_tokens`) in compact lines,
each id with its path, then the skip block. `--plan-json` prints the same
route as one `cypress.plan/1` document, the route hooks' only input. `--show`
prints a node with every edge and leaf pointer resolved in a header, then the
body verbatim. `--eval` routes a node-route corpus and gates each class on
the `GRAPH_*` ratchets. Stopwords and a 6-char stem-fold reduce noise. The linter
prints `graph-lint: OK — N nodes, ~T tokens if fully loaded` and reminds that
"no task should ever load them all."

---

## B.15 The spec gate — `spec-lint.py`
Source: `templates/knowledge-graph/spec-lint.py` (installs to `docs/graph/spec-lint.py`)

A dependency-free Python 3 gate that makes "specs are executable" (kernel
§3.1) mechanical, in two passes plus a reader.

**Usage.**

```sh
python3 docs/graph/spec-lint.py                                     # gate: exit 1 on a defect
python3 docs/graph/spec-lint.py --list                              # dump contract -> tests map
python3 docs/graph/spec-lint.py --warn                              # report but always exit 0
python3 docs/graph/spec-lint.py --slice [--refs] [--lines] SLUG...  # print one contract's slice, never a check
```

`--root <dir>` moves the specs directory with it, and a `--root` that is not a
directory exits 1.

**Configuration.** `TEST_GLOBS` (the project's test file patterns) and
`LIVE_STATUSES` = `{"active", "implemented", "back-written"}`.

**Shape — every spec on disk, whatever its status.** Contract slugs are
unique; a §9 criterion that "maps to" a slug maps to a declared one (a
hyphenated label such as `AC-P23` is not read as a slug); a
*signed* spec (product, architect, tester ticked in §0) or a live one has a
§10 test-mapping row per contract (`pending` is a value); a live spec
carries its sign-offs, except a back-written one, which had no promotion to
sign and is refused if it carries them anyway (a promotion nobody signed); an
`implemented` spec has no §10 row still `red` or `pending`. Status is read
from frontmatter first — the schema's single home — and the template's body
line "see frontmatter" is never a status (the old body-only scan read it as
`see` and dropped every template-conformant spec from coverage).

**Coverage — live specs only.** For every `### Contract: SLUG` of an
active/implemented/back-written spec, the test files (skipping `.git`,
`node_modules`, `.venv`, etc., and the specs dir) must name the slug,
boundary-guarded and longest-first:

- Every live contract must appear in ≥1 test file, or be proved by a run
  (below), or the gate FAILs.
- A slug in tests but in no live spec is drift → a WARN.
- Live contracts + zero matching test files is a "green lie": it FAILs
  loudly, never a vacuous pass.
- A contract named by a plan increment whose `Tests to write (RED):` reads
  `none — <why>; proved by <run>` counts as covered by that run
  (`grill.increment-shape`); the PASS line and `--list` say so.
  A shrink increment's `none — shrink of …` covers nothing. The plans read are
  `docs/graph/plans/grill.md` and `docs/graph/plans/grill/**/*.md`.

**Evidence by kind — a spec of the kinds form (SPEC-0008).** A spec whose §0
reads `- **Contract form:** kinds` gives every contract a `Check:` line, and a
contract without one FAILs. Each kind owes its own evidence: `test`, a §10 risk
row whose Covers cell names the contract and cites a `path::name` the suite
holds; `run`, a command in backticks, and once the spec is live `→ <result>`;
`review`, `pending` before it is live and `confirmed by reviewer spawn <id>`
after; `covered`, the `path::name` of an existing test. A §10 row marked
`dropped:`, `merged into` or `removed:` covers nothing. The declared-values
table takes one `run` or `review` Check line for the whole table. A spec of the
kinds form with no `test` or `covered` contract and no trust path owes no §10
rows and no tester sign-off. A spec in the earlier form may label single
contracts; its unlabelled ones keep the slug-in-test link, and a converted spec
keeps that link until it has a risk table. When any spec uses the form, the run
prints `contracts by kind:` with counts.

**Drafts are shape-checked, not coverage-checked.** A draft turns `active` in
the change that lands the first evidence its contracts declare (test-first
COMMIT), so a spec in
authoring never reports uncovered — and the headline names every draft it
left out of coverage rather than staying silent about the exclusion. A draft
whose slugs the tests already carry, with no live spec declaring them, earns
its own WARN: the RED landed and the promotion to `active` did not.

**`--slice SLUG...` is a reader, not a check.** It prints only the
`### Contract:`/`### Failure:` block a worker needs (a heading inside a ```
or ~~~ fence is text, the same CommonMark fence rule grill-lint uses), the
slug's §10 row(s), and, with `--refs`, the `file:line` pointers its block
cites. A slug declared in more than one spec is sliced from each, with a
stderr note naming every file it was found in, so no single block is mistaken
for the only one. Exit 0 when every named slug was found (the ones that were
still print); 1 when at least one is missing; 2 on a usage error — none of
the three doubles as a pass/fail verdict on the spec itself.

---

## B.16 The plan-of-record gate — `grill-lint.py`
Source: `templates/knowledge-graph/grill-lint.py` (installs to `docs/graph/grill-lint.py`)

A dependency-free, config-free Python 3 gate that makes the grill rule
(kernel §3.3) mechanical: the plan-of-record is a plan the orchestrator can
sequence spawns from, not a form.

**Usage.**

```sh
python3 docs/graph/grill-lint.py             # gate: exit 1 on a defect
python3 docs/graph/grill-lint.py --list      # print the §9 increment graph
python3 docs/graph/grill-lint.py --waves     # also print the §9 wave schedule
python3 docs/graph/grill-lint.py --warn      # report but always exit 0
python3 docs/graph/grill-lint.py --plan P    # lint another plan file
```

**What it checks** over `docs/graph/plans/grill.md` (subtracting the
template's own lines, so the form never counts as the plan):

- Every section §0–§15 is present and populated — content or an explicit
  `not applicable — <reason>`; a template label with nothing after it is
  neither.
- Every §1 line cites what was read or reads `none — <reason>`.
- Every §9 increment names spec contracts, the RED tests it writes (or
  `none — <why>`), a rollback and
  `Depends on:`; a row that depends on a later row, on itself, or on a row
  that does not exist FAILs — that is the shape an orchestrator misreads as
  independence and spawns in parallel.
- §5 names every `docs/graph/libraries/` page a §9 row depends on, and every
  library page the plan names exists.
- Alignment: every `SPEC-NNNN/SLUG` a §9 row names is a `### Contract:` of a
  spec on disk, and every contract of those specs appears in some increment.
- Kinds: for a contract whose spec gives it a `Check:` line, a `test`
  contract's increment cites a §10 row covering it (its risk text in quotes or
  its test name), a `run` contract's increment has a `Run:` field and a
  `review` contract's a `Review:` field, and an increment with no `test`
  contract schedules no RED spawn and has no `Phase: RED`. A contract in the
  earlier form counts as `test` and adds no check, so a plan in today's form
  lints as before.
- No `[verify]` in §9 or §13 (FAIL); in §6/§8/§11 it only WARNs.
- No `### Increment N` heading sits outside §9 (FAIL) — that is where none of
  the increment checks above would read it.
- §14 is one action.
- No plan at all → SKIP, exit 0.

**`--waves` is a report beside the gate, never part of it.** Every check above
runs unchanged and decides the exit status. The report levels the §9
increments into waves (1 for an increment that depends on none, else one after
its latest dependency), prints each with its `Phase:`, and warns when two
increments that no dependency path orders name one file in `Files touched:`.
The schedule is static: it reads §9 alone, never §15 or what is committed. A
plan no `Phase:` reaches is `unscheduled`; a dependency defect, or two
increments sharing one number, leaves it `not computed`. How a session works
the schedule is `delegation.waves`.

**Fenced code is an example, not the plan.** A heading inside a ``` or ~~~
fence opens no section and no increment, and its `- Label:` lines are no
fields; a fence indented under a field is that field's *value*, not a blank
— the same masking discipline spec-lint's `--slice` uses to keep an example
block from being read as the contract it merely quotes.

---

## Part C — Prompt and brief templates

Source: `templates/prompts/*.md` (9 files).

These are the **delegation briefs**: the runtime prompts an orchestrator or a
growth run hands to a spawned worker. No hook the seed installs carries the
discipline into a subagent's clean context, so the brief is its only carrier
across the delegation boundary
([delegation-briefs node](../core/method/delegation-briefs.md#every-brief-carries-the-graph-discipline)). Several briefs embed the same canonical graph-session bootstrap
block verbatim; every static seed file references it instead of paraphrasing.

## Summary table — prompt/brief templates

| Brief | Role in delegation | Model class | Producer / consumer |
|---|---|---|---|
| `graph-session-bootstrap.md` | canonical GRAPH DISCIPLINE and COMPANION blocks every brief embeds verbatim | — | the one home of the discipline |
| `handback-payload.md` | the block a worker returns at every hand-back | — | every spawned worker |
| `growth-scout-brief.md` | dispatch one read-only scout at one boundary | sonnet | producer of the evidence ledger |
| `growth-author-brief.md` | dispatch an author to turn a ledger into a deliverable | opus | consumer of the evidence ledger |
| `growth-evidence-ledger.md` | canonical schema passed scout → author | — | scout writes, author reads |
| `growth-coverage-record.md` | canonical schema of `.cypress/coverage.json`, the tracked record `growth-audit.py` reads back | — | the orchestration chat fills it |
| `node-authoring-brief.md` | delegate authoring of graph nodes with linter rules as hard constraints | opus | node author |
| `investigation-brief.md` | delegate a read-only fact-gathering investigation | sonnet | investigator (leaf) |
| `clean-context-validation-brief.md` | spawn a fresh agent to validate a knowledge base | opus | validator (read-only leaf) |

---

## C.1 graph-session-bootstrap.md
Source: `templates/prompts/graph-session-bootstrap.md`

**The canonical home of the graph-session discipline.** Every delegation brief
embeds its two blocks verbatim, and `tests/seed-lint.py` holds every copy
byte-identical; every other seed file references this file. The first block
(`GRAPH DISCIPLINE — execute before reading any source`) has seven numbered
steps:

1. Run `python3 docs/graph/graph-lint.py --plan "{{exact delegated task}}" --role {{role}}`
   (the route leaves out the worker's own charter and always-loaded nodes,
   which its system prompt carries) and report the route as ids in the handback's `graph_route:` field,
   never the router's output.
2. Load only the reported nodes plus their `requires:` closure.
3. Check the route against the files you will touch, before reading them:
   each stack element they use and the area they sit in has its node in the
   route, or the worker runs `--plan "<that element>"` and loads what it
   reports. Declare what you loaded, what you skipped, and every widening (with
   the reason).
4. One home per fact: link to the node that owns a fact instead of restating
   it; the graph outranks memory. A fact the graph states is settled: use it
   as stated. Facts about code are current only where the brief carries a
   code-anchor line saying no code changed. Write "not recorded" for an
   unknown fact.
5. Minimum sufficient work: smallest sufficient evidence, cheapest reliable
   method; return findings, and only what the parent needs.
6. Leave shared git state alone: no `git stash`, `checkout`, `restore`,
   `reset` or `clean`; take a baseline by copying the file or reading
   `git show HEAD:<path>` (`delegation.wave-baseline`).
7. If the graph has no nodes yet (bootstrap pass), report the failed probe and
   stay inside the brief's exact paths.

The second block (`COMPANION:`) carries two items. The first states how the
worker was routed (the protocol phase, the `agent-lint --route` line and band,
or the override rationale) and tells it that `brief.py` logged the route with
its spawn_id, role and effort, so its handback starts at `status:`; at a
LOW/NONE band it names the gap in `out_of_domain_needed`. The second ends the
turn with the HANDBACK payload, naming the specialist in `recommended_next` at
an out-of-domain boundary and writing an overflow note past the soft
target. `brief.py` adds a third block, ROUTE, when it ran the router for the
exact task line and role: the worker checks its fingerprint with `brief.py
--route-check` and loads those nodes, or routes itself when the check fails
(`delegation.briefs`), because a closure belongs to the task line that composed
it. The caller does owe, around the blocks: **Stack expertise**, for work that
touches code, configuration or a pipeline, naming the stack elements the
worker's files use and the `expertise.*` nodes that cover them (or saying none
apply), so the worker loads them with its route instead of falling back on
memory of an API that step 4 ranks below the graph; and the rule for stack
expertise the graph lacks, found at step 3 at the start or mid-work (name the
gap in `expertise_gap:` with the path that shows it). This file is the one home of the stack rule.

**Why embedding, not referencing, at the boundary.** Subagents start with a
clean context, and no hook the seed installs carries this discipline into a
worker's turn; a reference the worker may never resolve is not enforcement. This is the one deliberate exception to
one-home-per-rule: the runtime brief embeds; every static seed file references.

---

## C.2 handback-payload.md
Source: `templates/prompts/handback-payload.md`

Used once per spawn, at the moment a worker returns control, delegating or
leaf, and on all three endings (complete, blocked-out-of-domain, failed). Not
per tool call. This block is the only reliable carrier across the subagent
boundary. The payload starts at `status:`: `brief.py` logged the spawn_id,
role, route and effort when it composed the brief, the host pairs the reply
with that spawn, and the deliver-time attribution assertion reads the log. The
payload fields:

- `status`: `complete` | `blocked-out-of-domain` | `failed`.
- `failure_class`, only when failed: `transient` | `deterministic` |
  `capability` | `ambiguity` | `systemic` | `unregistered` (feeds `recover`).
- `in_domain_work_done`: what this agent legitimately did, with paths.
- `out_of_domain_needed`: work this agent must not do itself, or "none".
- `graph_route`: the `--plan` task line as ids: what was loaded, skipped
  and widened (with the reason).
- `expertise_gap`: each stack element with no `expertise.*` node, with the
  path that shows it, or "none".
- `recommended_next`: an addressable agent + protocol/step, or "none —
  session ends here"; always an agent, not only a protocol name.
- `gates`: commands run + results, or "none".
- `tools_built`: durable reusable tools (name + path + invocation), feeding
  the §3.8 close-out; leaving one out is a silent capability leak.
- `skills_built`: repeatable multi-step procedures a future session will walk
  again, feeding the same close-out; the procedure sibling of `tools_built`.

An increment proved by a declared run carries that command and its result
under `gates:`; one proved by review carries the reviewer's confirmation, or
what fails it, in the report body. The brief names both under
`Evidence this hand-back owes` (`grill.increment-shape`).

Rules make explicit: a leaf worker recommends, it does not spawn (no `Task`
tool); a delegator that stops still fills this in; `failure_class` feeds
`recover` and what survived is preserved in `in_domain_work_done` so the next
attempt starts from the frontier.

---

## C.3 growth-scout-brief.md
Source: `templates/prompts/growth-scout-brief.md`

**Model class: sonnet (investigation).** Dispatches one read-only `growth-scout` at one real
subsystem or repository boundary. The scout is the producer end of a contract:
authors build every growth deliverable from its ledger, so what the scout fails
to collect, the authors cannot write. Its collection target is the growth
evidence ledger schema: feedstock for graph nodes/wiki, spec candidates, ADR
candidates, project-specific specialist agents, and runbooks.

**Rules (stated verbatim to the sub-agent).** Execute the graph first (the
embedded GRAPH DISCIPLINE and COMPANION blocks). Executable source is the
truth; READMEs and prior docs are clues; every claim carries `path:line` + a
symbol; where source and prose disagree, record the disagreement and believe
the source. Write in the ledger schema, to the plant's gitignored seed-organ
scratch `.cypress/growth/<boundary-slug>.ledger.md`. Stay inside your
boundary (cross-boundary facts go in the ledger's notes for the
orchestrator). Sample the load-bearing files and confirm a path before
opening it. Mark gaps `not recorded` and an empty section `none found`.
Read-only: commands that only inspect. Return the ledger path, a one-line
coverage note per section, and the handback payload; as a read-only leaf it
recommends the next specialist.

---

## C.4 growth-author-brief.md
Source: `templates/prompts/growth-author-brief.md`

**Model class: opus (authoring).** Dispatches an author that turns a completed growth
evidence ledger into a specific deliverable. Its evidence is already
gathered: it builds from the ledger, not from a fresh reading of source.

**Feedstock.** Read the ledger(s) at `.cypress/growth/{{boundary-slug}}.ledger.md`
plus `docs/graph/_schema.md` and an exemplar. Rules: build only on cited
claims (a fact the ledger marks `not recorded` stays so); route ledger section
→ deliverable (graph node → §1–§6, §11; `specs/` → §7; ADR → §8; specialist
agent → §9; runbooks → §10 labeled "discovered, not executed"; `libraries/` →
§5); one home per fact; smallest sufficient artifact (growth validation audits
over-growth exactly as it audits gaps).

**Rules (verbatim).** Execute the graph first (the embedded GRAPH DISCIPLINE
and COMPANION blocks). Obey the per-deliverable contract: for a graph node,
embed the linted rules from `node-authoring-brief.md`; for a
spec/ADR/library/agent, follow the matching template. Write only your
exclusive scope (exact file paths; knowledge writes under `docs/graph/`;
application code, manifests, CI and Git state stay as they are). Mark every
unknown `not recorded`, `not audited` or `discovered, not executed`. Return
the file paths written, the ledger claims each rests on, any ledger fact
deliberately omitted, and linter confirmation; a delegator spawns only from
its `delegates_to` allowlist within its depth cap, and a leaf ONLY recommends
the next specialist.

---

## C.5 growth-evidence-ledger.md
Source: `templates/prompts/growth-evidence-ledger.md`

The canonical schema of the growth evidence ledger: the one structured
artifact that passes between a growth-scout (producer) and a growth author
(consumer). One boundary, one ledger. Every claim is a fact from executable
source, anchored to `path:line` and a symbol; prose is clues until
corroborated; a fact that cannot be established is written `not recorded`.

**A seed organ, not a plant organ.** It is growth-time feedstock, transient to
a grow/adopt run, written to the plant's gitignored
`.cypress/growth/<boundary-slug>.ledger.md`, never to `docs/graph/`. After
delivery the plant keeps `docs/graph` and may discard `.cypress/growth/`.

**Sections (each names the downstream deliverable it feeds).** §0 Boundary &
provenance → root/subsystem node, changelog; §1 Structure & entry points →
architecture nodes; §2 Capabilities, actors & flows → product nodes; §3
Contracts (api/messages/jobs) → api nodes; §4 Data & entities → data nodes +
data-contracts (put version-pinned facts here with their lockfile source); §5
Dependencies → libraries index + rich pages (read pins from the tree, never
memory); §6 Prompts & evaluations → prompts + evaluations nodes; §7 Spec-worthy
behaviors → specs feedstock (the §3.1 gate; a candidate list, not an authored
spec); §8 ADR-worthy decisions → decisions feedstock (only decisions visible in
source; unknown rationale `not recorded`); §9 Specialist-agent signals →
project-specific expert agents; §10 Operational evidence → runbooks +
verification (discovered, not executed); §11 Sharp edges → wherever the
owning fact lives; §12 Interface & design surface → design/ nodes and design
specs; §13 Regulatory exposure → legal/ nodes, the technical facts `legal`
qualifies against its corpus; §14 Normative standards → best-practices/
feedstock (which standards apply and where the project's stance is visible);
§15 Uncertainties & cross-boundary notes. The scout ends with the handback
payload naming the ledger file.

---

## C.6 growth-coverage-record.md
Source: `templates/prompts/growth-coverage-record.md`

The canonical schema of `.cypress/coverage.json`, the record that makes
`protocols/grow.md`'s completeness contract mechanical instead of a matter of
judgment: `tools/growth-audit.py` reads it back and reports what growth still
owes. **Who fills it:** the orchestration chat, not a spawned worker. **Where
it lives:** tracked, beside the plant's `.cypress/seed.json` stamp — not under
`.cypress/growth/`, which stays the run's gitignored scratch, and not under
`docs/graph/`, which is the plant's own knowledge. It outlives the run that
wrote it, which is the whole point: a later session and the next graft can tell
a collection nobody looked at from one the source genuinely has no evidence for.

It serves the loop `inventory → plan → growth/graft → lint`, repeated while
findings remain. **Four row sets**, three of them derived from somewhere other
than the run's own account of itself: one per knowledge collection the installer
creates, one per roster agent declaring `plant_knowledge:`, one per
project-specific expert the plant's own graph carries, and one per
stack-inventory item (each carrying the artifacts growth owes it — including
an `expertise.*` node where it is a core or significant stack element — whether
it needs upstream documentation retrieved this run, and, for a dominant domain
or a core part of the stack, whether it also warrants an agent of its own and
which of tools, model, stance or isolation that agent needs).

**Status is exactly one of:**

- **COVERED**: authored to the full depth the evidence supports; give the
  node/leaf count and the strongest source paths.
- **ABSENT**: the source genuinely has no such evidence; give the reason and
  the paths searched (a real absence is a fact).
- **UNKNOWN**: a named blocker prevents coverage; the only legitimate way a
  collection stays uncovered, and it ships reported, never silent.

"ran out of context", "seemed enough", "templates are present", and "common
cases done" are NOT statuses; they are the failure the contract forbids. Rows
cover: the root node, subsystem/capability nodes, stack/cross-cutting nodes,
the Tier-1 router, `product/`, `architecture/`, `api/`, `data/`, `libraries/`,
`sources/`, `legal/` (if in scope), `prompts/`, `evaluations/`,
`runbooks/verification.md`, `plans/grill.md`, `specs/`, `decisions/`,
`best-practices/`, `changelog.md`, and project-specific agent(s). Growth is
done only when every row is COVERED or ABSENT (or a named UNKNOWN), Phase 6
independent validation passes against the graph, and the maturity test at the
foot of `protocols/grow.md` is met, against the graph, never the file tree.

---

## C.7 node-authoring-brief.md
Source: `templates/prompts/node-authoring-brief.md`

**Model class: opus (authoring).** Delegates authoring of one or more knowledge-graph nodes
(or wiki pages) with the linter's rules stated as hard constraints so the
output passes on the first try. The author reads `docs/graph/_schema.md` first
and an existing node as a style exemplar, executes the embedded GRAPH
DISCIPLINE and COMPANION blocks, cites the router, and writes exactly the
listed file paths (each filename is the id + `.md`).

**Linted rules (a violation fails the build).**

1. Frontmatter is the tiny YAML subset: `key: scalar`, or `key:` then
   two-space-indented `  - item` lines; the reader also accepts two
   exceptions, an agent node's inline `tools: [a, b]` list and the router's
   one-level `plant:` block.
2. Required keys (the linter checks presence, not order): `id`, `tier`,
   `kind`, `title`, `owns`, `requires`, `load_when`, `est_tokens`; `tier: 2`.
   `repo`, `peers`, `composes`, `libraries` and `artifacts` are optional.
3. No version numbers in the body (outside inline/fenced code): versions live
   in `docs/graph/libraries/`; link instead.
4. `owns:` fact-keys are prefixed with the node's short name and unique across
   the whole graph.
5. `requires:` only ids from the allowed set, minimal (2–4); `peers:` only
   from the allowed set; `composes:` only between `expertise` nodes.
6. Body: the linter hard-fails above 170 lines, and the aim is about 150.
   The section order (What this is; What you must know; Sharp edges; Where
   the code is; Neighbours) is house style.
7. `est_tokens` ≈ 1.35 × body word count, honest; the linter fails if off by
   >2×.
8. Every `artifacts:` path is relative to `docs/graph/`, resolves there, and
   points to source-backed depth owned by this node.

A FACTS block supplies verbatim investigation facts; a fact not supplied
means the node says "not recorded"; the sub-agent does not fill gaps from
memory. Return the file paths written, any fact omitted for length, and
linter confirmation.

---

## C.8 investigation-brief.md
Source: `templates/prompts/investigation-brief.md`

**Model class: sonnet (investigation).** Delegates a read-only investigation
of a subsystem to gather facts for a spec, a graph node, or a plan: facts
only. The sub-agent executes the embedded GRAPH DISCIPLINE and COMPANION
blocks (at a LOW/NONE band it says so and names the gap) and ends with the
handback payload; as a read-only leaf it ONLY recommends the next
specialist.

**Rules.** Sample the load-bearing files (prioritized manifests, entry
points, config); confirm a path with `ls`/`grep` before reading. Report facts
with evidence: every claim carries a concrete file path (and line where it
matters) and an exact value, not a paraphrase. Write "not recorded" for a
fact you could not establish and "none found" for an absence you checked,
with what you searched. Read-only. Be terse (bullets and tables; it feeds a
system prompt or a node).

**Report these concretely.** 1) structure (layout, abstractions,
conventions); 2) versions/pins/config other work depends on; 3) external edges
(what it calls, what calls it, over what protocol); 4) data it owns (entities,
constraints, enums); 5) tests, gates, CI (what exists and what is absent); 6)
anything surprising or non-standard. Return a structured terse report,
citing paths, flagging every "not found", and anything omitted for length.

---

## C.9 clean-context-validation-brief.md
Source: `templates/prompts/clean-context-validation-brief.md`

**Model class: opus.** Spawns a fresh agent (not a fork of yourself: a
fork inherits your assumptions and passes a base a stranger would fail) to
validate a knowledge base by answering known-answer and adversarial questions
using only the docs. The caller grades the answers against ground truth it
already knows. This is the runtime form of the `validate-knowledge` skill's
Method 1.

**Rules.** Read-only: commands that only inspect. Route twice: once for the
session, and again before each question with that exact question, comparing
the route output with the nodes actually loaded. Answer by loading the
minimum context; the source tree stays closed, and a question the base can't
answer without opening source is a finding about the base. For each
question, first declare the exact nodes/pages loaded and skipped, then
answer. The handback carries the assessment; as a read-only leaf the
validator ONLY names, in `recommended_next`, the specialist who should fix
the defects.

**Questions.** A mix: a fact lookup, a change-impact ("what must I check
before changing X?"), a trace across subsystems, and at least one
adversarial false-premise question whose correct answer is to reject the
premise with a citation. **Then a system assessment:** did the kernel orient
you and point to the router/graph? how many nodes did you load? did you ever
open a source file or bulk-read? for each adversarial question, could the base
let you reject the false premise? did any node contradict another or point
somewhere that didn't deliver? did `--plan` agree with your hand-picked sets?
could a newcomer reproduce your answers from the base alone? "Be blunt. A
negative finding is worth more than praise."

---

*End of reference. Sources: `skills/*/SKILL.md`, `templates/*.template.md`,
`templates/knowledge-graph/*`, and `templates/prompts/*.md` under
`<seed-root>`.*
