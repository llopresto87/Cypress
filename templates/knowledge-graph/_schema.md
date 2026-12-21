<!--
Template: knowledge-graph/_schema.md
Lives at: docs/graph/_schema.md
Used: as the node contract the graph-lint.py linter enforces.
On install/adoption, copy this file and graph-lint.py into docs/graph/,
then replace {{PLACEHOLDERS}} with the project's own kinds and root id.
This file is documentation for humans and agents; the machine-checked
rules live in graph-lint.py.
-->

# The knowledge graph — node contract

This file defines the shape of every node under `docs/graph/nodes/`.
It is the contract `graph-lint.py` enforces. Read it once; after that,
copy an existing node.

## Why a graph and not a folder of docs

A large or multi-repo codebase does not fit in a context window, and a
flat `docs/` tree gives an agent no way to decide what *not* to read.
The graph makes context loading a **traversal with a stopping rule**:

- Nodes are the unit of loading. One node ≈ one subject.
- `requires:` edges are the closure an agent loads with the node to
  work on it correctly, transitively.
- `peers:` edges mark the boundary: an agent loads one only when the
  task explicitly crosses into it. They are listed so the choice not to
  read them is visible.
- `composes:` edges are a menu rather than a closure: an expertise node
  lists its specialisations, and the router descends into only those the
  task names specifically. They exist so depth is available without
  every task paying for all of it.
- Tiers bound the depth. Tier 3 is the collection of project-knowledge
  leaves below `docs/graph/`; a leaf is opened only when a loaded node
  names it and the task needs it.

The result: an agent working on one subsystem loads a few nodes, not
the whole tree, and can say precisely what it did not read and why.

## Tiers

These are the graph **load-tiers** (what loads, and when), the axis the node
`tier:` field records. They are distinct from the **task tier** (T0–T3, the
risk classification in kernel §0) and the **model class** (authoring or
investigation, written `opus`/`sonnet` in agent frontmatter): three
axes that share the word loosely, only the risk axis written `T0–T3`.

| Tier | What | Loaded |
|---|---|---|
| 0 | `AGENTS.md` / `CLAUDE.md` | Always, by the host tool — a bootstrap only: identity, first move, tiers, rule anchors, boundaries |
| 1 | `docs/graph/index.md` — the fallback map | When the routed plan (`graph-lint.py --plan`) fails, stays empty or looks wrong |
| 2 | `docs/graph/nodes/*.md` (project) and `docs/graph/{protocols,skills,agents,method}/*.md` (machinery) | By traversal from the router |
| 3 | `docs/graph/{libraries,sources,specs,decisions,plans,runbooks,product,architecture,api,data,evaluations,prompts,best-practices,tools,templates}/**` | Only when a Tier-2 node names it and the task needs it |

**Machinery nodes.** The seed's method surface lives inside the graph
as Tier-2 nodes of kind `protocol`/`skill`/`agent`/`method`, each in
its kind's directory: protocols (how work flows), skills (how a
technique is executed), agents (who does what), and method nodes
(tiers, delegation, engineering posture). They carry `origin: seed`
(graft's ownership marker), route through this same schema, and load
progressively exactly like project nodes: nothing about *how to work*
is always-loaded except the kernel bootstrap. Two project-fact checks
do not apply to them (version-pin leakage; the 170-line body ceiling),
and their filenames keep natural names: the id's `<name>` part must
equal the filename stem with any `NN-` ordering prefix stripped.
Templates under `docs/graph/templates/**` are Tier-3 artifacts (blank
forms carry no routable knowledge); machinery nodes point at them via
`artifacts:`.

## Frontmatter

Every node begins with YAML frontmatter. House style for authored nodes is
a small subset: `key: scalar`, or `key:` followed by two-space-indented
`  - item` lines. Two exceptions, both read by the parser: an agent node's
inline `tools: [a, b]` list, and the router's one-level `plant:` block on
`index.md`.

```yaml
---
id: {{kind}}.{{name}}          # unique, dotted, lowercase
tier: 2
kind: {{kind}}                 # one of the project's node kinds (below)
title: {{name}} — one-line description
repo: {{repo-or-path}}         # optional; one plant-relative path: a repository, a folder or a file; omit for non-code subjects
owns:                          # facts this node is the only home of
  - {{name}}.responsibility
  - {{name}}.{{another-fact}}
requires:                      # transitive closure; loaded with this node
  - {{kind}}.{{dependency}}
peers:                         # loaded only when the task crosses into them
  - {{kind}}.{{neighbour}}
composes:                      # lazy, downward, expertise nodes only; descended into
  - expertise.{{sub-slug}}     # only for the children the task names specifically
libraries:                     # Tier-3 wiki pages this node depends on (optional)
  - {{library-name}}
artifacts:                     # graph-relative knowledge leaves (optional)
  - architecture/{{subject}}.md
  - api/{{contract}}.md
load_when:                     # natural-language triggers for the router
  - "editing {{repo-or-path}}/**"
  - "{{concept}}, {{synonym}}, {{the phrase a dev would type}}"
est_tokens: {{honest-estimate}}
trust: true                    # crosscut only: a trust surface; a change under its paths takes the security pass
status: open                   # lifecycle status (optional on most kinds; see below)
status_date: YYYY-MM-DD
owner: {{agent-or-person}}     # required while open | hotfix | deferred
---
```

### Lifecycle status

Anything that can be *open* carries its status in frontmatter, so an agent
reads a field instead of inferring a state. One base vocabulary for every
kind:

| value | means | requires |
|---|---|---|
| `open` | live, unresolved | `owner` |
| `deferred` | deliberately parked | `owner`, `reopen_when` |
| `hotfix` | resolved **improperly**; a proper fix is owed — never reads as closed | `owner` |
| `rejected` | considered and declined; the reason is in the body | — |
| `superseded` | replaced | `superseded_by` |
| `closed` | resolved **with evidence** | `status_evidence` (a path#anchor, commit, or gate-run id) |

Kind extensions, only where the base cannot express a real state: ADR adds
`proposed | accepted`; spec adds `draft | active | implemented | back-written`;
`deviation` adds `standing` (open by design until `ends_when` fires; it is then
retired as `closed` with `status_evidence`, and takes no other status).
A `back-written` spec was written after the behaviour it describes, so no RED
landed with it and no promotion was signed; it may still be fully tested, and
its §10 rows are held to the same standard as any other live spec.
`status_date` is always present. A body `## Status` section may exist only as a pointer to
the frontmatter; a body value that disagrees is a lint failure, because two
homes for one fact is how status drift starts. `legal_status` in the legal corpus
is a *domain* fact (in force / repealed), not a lifecycle, and is separate.

`graph-lint.py` checks status on every node it loads; the delivered
`status-register.py` checks Tier-3 leaves (ADRs, specs, risk rows) and is
the query surface (`--open --hotfix --summary`) a session-start hook injects.

### Node kinds

Each project defines its own small set of kinds and sets them in
`graph-lint.py` (`KINDS`). Pick kinds that carve the project at its
joints. A common starting set:

- `root`: the single entry node describing the whole project and its
  map. (Its id is exactly the root id, e.g. `root` or `program`.)
- `subsystem`: a service, package, or module.
- `stack`: a language/framework's shared conventions **in this
  project**: layout, build, house rules, which projects target what.
  Requires the matching `expertise.*` node, which owns applicability.
- `expertise`: **when** a language, runtime, framework, library, or
  platform is in play for a task, what goes wrong without it, and
  which sub-expertises apply under which condition. Lives in `nodes/`
  as `expertise.<slug>.md`, the slug unversioned (see `composes`). Owns
  exactly `<slug>.applicability` and `<slug>.composition`; every fact,
  pin, and standard stays in `libraries/` and `best-practices/`,
  reached by `libraries:`/`artifacts:`. An expertise node with no such
  depth edge routes to nothing and fails lint. Where a plant runs two
  majors of one stack at once, the unversioned node composes one child
  per major (`expertise.dotnet-8`), the only place a version enters a
  slug; the retired child is `superseded`.
- `platform`: infra: gateway, config, discovery, messaging, deploy,
  observability.
- `data`: the data model and where it lives.
- `crosscut`: concerns spanning subsystems: auth, secrets, privacy,
  testing. A crosscut that grants, gates or checks (auth, a disabled action, a
  secret, a permission) carries `trust: true` and claims its paths (its
  `repo:`, a file pattern in `load_when`): an increment that writes under one
  takes the security pass whatever its reviewer rates
  (`test-first.security-path`; `graph-lint.py --trust-claims PATH...`). Any
  other crosscut carries `trust: false`. Lint warns on a `trust: true` node
  that claims no path; `--trust-unsettled` lists those and every crosscut with
  no `trust:` field, for a graft or a grow to settle.
- `domain`: the problem-domain vocabulary and workflows.
- `deviation`: a **deliberate, standing departure from a known standard**,
  with the reason, its scope, and the condition that ends it. Lives in
  `nodes/` as `deviation.<slug>.md` with `status: standing` while it holds, `departs_from`
  (the fact key or standard it departs from), `reason`, `scope`, `ends_when`,
  `recorded_in` (the ADR that holds the history). The ADR is the record;
  the deviation node is the standing truth the router surfaces exactly when
  the topic comes up, so a lapse is never mistaken for a decision or a
  decision re-litigated as a lapse.

Four kinds are reserved for the seed's machinery and always present:
`protocol`, `skill`, `agent`, `method` (see "Machinery nodes" above).

An `id`'s prefix must match its `kind` (`subsystem.orders`,
`stack.python`), except the single root node whose id *is* the root id.
Projects that want a terser namespace may map a kind to a different
prefix via the `KIND_PREFIX` table in `graph-lint.py`'s PROJECT CONFIG
block (e.g. `{"subsystem": "sub"}` lets `sub.orders` carry
`kind: subsystem`); unmapped kinds keep the identity rule. The graft
engine preserves this config across seed updates.

### The `plant:` block (on `index.md`)

The router's own frontmatter carries the facts **only the owner can assert**
and that agents otherwise re-ask or guess:

```yaml
plant:
  environment_class: ephemeral-test | staging | real-production | mixed
  commit_attribution: none | <trailer text>
  deliverable_language: <bcp47>
  comment_language: <bcp47>
```

Asked once, in grow Phase 1 or adopt-existing. `mixed` requires a
per-deployment declaration in the deployment node. Rules about synthetic
data, disposable credentials, rollback readiness, and build-on-host key off
`environment_class` instead of being adjudicated case by case. The linter
**fails** a grown plant that lacks the block and **warns** an adopted one.
A value is read as YAML reads it: an inline `# comment` tail is dropped,
and a `<placeholder>` left in place is not declared.

## Key semantics

**`owns`** is the dedup mechanism, and the most important key. Each
entry is a fact-key this node is the single source of truth for. A
fact-key appears in exactly one node's `owns` list, project-wide. If
two nodes both want a fact, extract it to a shared node and have both
`require` it.

**`requires`** lists hard dependencies: you cannot be correct on this node
without them. Keep it minimal, because every edge is context every future
agent pays for. Must be acyclic on its own (see `composes`).

**`peers`** mark soft adjacency, the boundary you are not crossing. The
router prints these as "not loaded" so the choice is visible.

**`composes`** is lazy, downward, and task-conditioned; expertise nodes
only, toward expertise nodes only. Where `requires` is a closure the
router always takes, `composes` is a menu it reads: a composed child
loads only when the task names, exactly, a term in the child's own
vocabulary: its `load_when` tokens and its whole slug, minus the
parent's. Family words on the parent therefore never descend a child;
a child's triggers must be its own. `composes` is acyclic on its own.
Its union with `requires` is deliberately not: `parent composes child`
and `child requires parent` is the intended shape (the eager edge
points up, the lazy one down), and a child that `requires` an expertise
node must appear in that node's `composes` — lint names the line to
add. The router prints un-composed children as "not loaded" with the
reason, so the choice is visible.

**`artifacts`** are progressive-discovery edges from a node to detailed
knowledge leaves. Paths are relative to `docs/graph/`, must remain
inside it, and must resolve. `libraries` is the specialized wiki edge;
all other leaf kinds use `artifacts`.

**`load_when`** is what the router matches a task description against.
On `kind: agent` nodes, `routing_triggers` (the same key the harness
roster uses) substitutes for `load_when`; the linter accepts either.
Write the phrases a developer would actually type, including globs.

On a `kind: expertise` node, each entry is split on commas into pieces.
A piece with no whitespace that contains `*` or `/` is a **file
pattern**; any other piece is a trigger phrase. The router loads the
node when the task names a path the pattern matches: `*.tf`,
`**/.terraform.lock.hcl`, and a manifest or lockfile written as a
pattern, such as `**/package.json`. A pattern with no `/` matches the
path's last segment, and `*` also crosses `/`. Three rules for writing
them:

- **One pattern per piece.** Brace expansion is not supported.
  `*.{ts,tsx}` splits at the comma into `*.{ts`, which matches nothing,
  and `tsx}`, a trigger phrase that loads the node on any task naming a
  `.tsx` path. Write `*.ts, *.tsx`.
- **Every pattern carries a literal.** At least one character besides
  `*`, `?` and `/`, because a pattern like `**/*` matches every path and
  floods every task that names one. No lint catches it.
- **A bare name without an extension is not a path.** A task naming
  `Dockerfile` infers nothing; the task writes `./Dockerfile`.

A trigger phrase that selects a version carries the whole version token,
such as `net10.0`, because the router drops phrase parts under three
characters: `dotnet 10 target` reads as `dotnet target` and matches
every major.

A trigger phrase writes the place of a file or a name the task will
name as `this file`, `a file` or `a name`: a path the task names holds
`file`, an identifier (`save_order`, `saveOrder`) holds `name`, and
either one between two words of a phrase does not break it. A content
word in that place still breaks it.

**`est_tokens`** is an honest estimate of the whole file, frontmatter
included: what a loader pays to open it, not the prose alone. The router
sums these to report context cost before work starts.

## Body

Answer exactly these, in this order: **what this is** (2–3
sentences) · **what you must know** (the owned facts, terse) · **sharp
edges** (what will bite, dated) · **where the code is** (concrete
paths) · **neighbours** (why each peer exists, when to cross). Under
~150 lines (the linter rejects past 170); a longer node is two nodes.

An `expertise` node answers a routing question instead, so its order is
**what this is in play for** · **what goes wrong without it** ·
**composition** (one line per composed child, naming the condition it
applies under) · **version in play** (a pointer to
`libraries/<slug>.md`) · **depth** (which leaf serves
which purpose). The same ceiling applies, and is generous: a node that
needs more room is restating a leaf.

A **branch** node (the router index, a hub, a subsystem or domain node,
or a thin parent) is a menu. Its body is a `## Leaves` section listing
each leaf as `` - `<node id or graph-relative path>`: load when <text> ``,
plus only the doctrine that binds every leaf and cannot live in one. It
owns `<slug>.menu`: which leaf answers which need. The doctrine, and
the leaf rule it pairs with, is `knowledge-graph.branch-shape`
(`docs/graph/skills/knowledge-graph.md` §4).

## Role adaptations

A role adaptation is a plant-owned method node that carries this plant's
behavioral delta for ONE existing agent role: how that role works here,
delivered inside the role's own prompt. It changes no roster identity, no
charter, and no capability. Whether an adaptation is the right remedy at all,
rather than knowledge or a new agent, is `delegation.gap-remedy`
(`docs/graph/method/delegation.md`); `docs/graph/templates/role-adaptation.template.md`
is an optional authoring form.

```yaml
---
id: method.{{name}}                   # file: docs/graph/method/{{name}}.md
tier: 2
kind: method
origin: project
format: cypress.role-adaptation/1
adapts: agent.{{role}}                 # one existing agent id, exactly
title: {{role}} in this plant, one line
owns:
  - {{name}}.role-delta
requires:                              # empty
load_when:                             # documentation only; activation is the binding
  - "{{the work this delta concerns}}"
est_tokens: {{honest-estimate}}
---
```

- **Candidate.** A node is a candidate when it carries `adapts`, or a
  `format` that starts with `cypress.role-adaptation/`. Every candidate is held
  to every rule here, and a malformed one is a lint error: it is never read as
  an ordinary method and never as an absent adaptation.
- **Required.** It lives in `docs/graph/method/` with `kind: method`,
  `origin: project`, the exact supported `format` (`cypress.role-adaptation/1`;
  another version in the family names the machinery that reads it), an
  `adapts` that is one existing agent id spelled exactly, a unique id, and a
  non-empty body.
- **Written once.** `adapts`, `format`, `id`, `kind`, `origin` and `name` are
  each written once on a candidate; a repeat (in either order, identical or
  not) is a lint error naming each line, because the reader keeps only the last
  value and a duplicate must not choose a role or hide the candidate. A
  candidate's body must hold text beyond headings, comments and reference
  lists, and its `adapts` target must be carried by exactly one `kind: agent`
  charter in `docs/graph/agents/`.
- **The binding is `adapts`, alone.** Every other key on a candidate is
  ordinary metadata (an `owner`, a `motivated_by` citation) that carries no
  authority. A near-miss key (`adapt`, `adapts_to`) is named in the finding and
  never read as a binding.
- **Agent and lifecycle fields stay the charter's.** A candidate carries none
  of `name`, `description`, `tools`, `model`, `effort`, `can_delegate`,
  `delegates_to`, `max_spawn_depth`, `routing_triggers`, `always_loads`,
  `plant_knowledge`, `permissions`, `permissionMode`, `disallowedTools`,
  `skills`, `mcpServers`, `hooks`, `status`: an adaptation changes how a role
  works, while what the role may do, which model runs it, and whom it spawns
  stay where the charter sets them.
- **No edges of its own.** `requires:` stays empty and `composes` is absent.
- **One per role.** A role has at most one adaptation; two nodes adapting one
  role are merged into one.
- **Reached by its binding only.** No other node's `requires`, `composes` or
  `always_loads` names it. The match is on the base id, so `method.x`,
  `method.x#3` and `method.x#slug` all name it. `peers`, an `index.md` row
  and a prose link stay valid.
- **Listed in `index.md`**, so it is reachable like any node (rule 7).
- **Never routed.** `adapts` is not a traversal edge, and the router sets every
  candidate aside before any tier runs: `--plan`, a named id, a named path and
  a lexical match all behave as if it were absent, so it never enters a
  dependency closure. `load_when` describes the work it concerns and controls
  nothing. `graph-lint.py --show <id>` prints it for inspection.
- **Composition.** The role's prompt is its charter body, then each
  `always_loads` node in order, then the adaptation under
  `## Plant adaptation of <agent id> (<node id>)`.
  `python3 docs/graph/agent_compose.py --role <role> --inspect` shows the
  resolved role, its sources, the adaptation (absent, bound or invalid) and
  the effective text, and writes nothing. Claude Code, OpenCode, Codex and
  Prime compose it. GitHub Copilot carries no adaptation.
- **Its life is its presence.** It carries no `status:`: present and valid
  means active. To retire one, delete the node, its `index.md` row and every
  reference to it, record the decision in the plant's own history (the
  `changelog.md` close-out entry, the commit), and recompose the hosts. To
  re-home its text, move it to its proper owner (a knowledge node,
  `crosscut.operator`, a project skill) and remove BOTH `format` and `adapts`;
  removing one of the two leaves a malformed candidate.

Three facts answer "is this adaptation in effect", each with its own check:

1. **Canonical validity**: the node binds as written. `agent_compose.py
   --inspect` and `graph-lint.py` (rule 22) say so.
2. **Projection freshness**: each host's generated agent file matches a fresh
   composition. `install.sh <host> --check` names a stale projection and its
   sources; `install.sh <host> --recompose-agents` refreshes it (Claude Code
   and OpenCode).
3. **Session activation**: a running session keeps the prompt it loaded, so a
   new session carries the change; a Prime parent re-receives its role context
   at each reset event.

Binding validity is mechanical, and these checks establish it. Whether the
delta makes the role behave better in this plant is a judgment made on
evidence (the requirement, the evidence and the distinguishing scenario the
body records), and no check claims it. An older graph engine reads `adapts`
as nothing and would route the body as an ordinary method: moving a plant
back to an earlier seed is the coordinated recovery in `graft.reversibility`
(`docs/graph/protocols/graft.md`).

## The rules the linter enforces

1. Frontmatter parses and has every required key.
2. `id` is unique and matches the filename (`<id>.md`). A file named
   `_*.md` is a blank form, and the linter skips it.
3. `id` prefix matches `kind` (root node excepted).
4. Every fact-key in `owns` is unique across all nodes.
5. Every id in `requires` and `peers` resolves to a real node
   (`composes` has its own rule, 15).
6. `requires` is acyclic.
7. Every node is reachable from the root by edges, is listed in
   `index.md`, or carries `origin: corpus@<version>` (a page the installer
   placed from a seed corpus).
8. Every id in `libraries` has a page in `docs/graph/libraries/`.
9. Every path in `artifacts` resolves beneath `docs/graph/`.
10. Version pins do not appear in a node body unless it owns a
   `*.version`/`*.versions` fact-key. Versions belong in
   `docs/graph/libraries/`. Fenced and inline code are exempt:
   quoting a real config line is not restating a fact.
11. `est_tokens` is within 2× of the measured file size, as `graph-lint.py`
    measures it: the whole file, frontmatter included, not the body alone;
    body under the line ceiling.
12. `status`, where present, is a vocabulary value for the node's kind and
    carries its required companions (`owner`, `reopen_when`, `superseded_by`,
    `status_evidence`, `ends_when`); a body `## Status` value never disagrees.
13. A `deviation` node has `status: standing` (or `closed`, once `ends_when`
    has fired), `departs_from`, `reason`, `scope`, `ends_when`, `recorded_in`.
14. `index.md` carries a complete `plant:` block; a missing one is a failure
    on a grown plant and a warning on an adopted one.
15. Every id in `composes` resolves, and both ends are `kind: expertise`.
16. `composes` is acyclic (its union with `requires` is not checked; see
    `composes`).
17. An expertise node that `requires` an expertise node is listed in that
    node's `composes`.
18. An expertise node has at least one `libraries` or `artifacts` edge.
19. An expertise id ending in `-<digits>` is composed by the id without the
    suffix.
20. Every frontmatter value also parses under a strict-YAML loader, not only
    the lenient reader: a top-level unquoted, non-list scalar carries no inner
    `: ` (colon-space) and no trailing bare `:`. A strict-YAML host (e.g. Prime
    Agent) reads an inner `: ` as a nested mapping and drops the node; the
    lenient reader keeps it, so the two hosts diverge silently. Quote the value
    or reword the clause.
21. An ingested library page, meaning one carrying a `## 0. Pin` heading, is
    registered by `libraries/index.md`: a link whose target resolves to it, or
    a table cell holding its name or stem whole. Case does not matter; a page
    an index titles the way the library's own docs do is the same page. What
    does matter is which section the row sits in. A row under a heading marked
    `pending`, `planned`, `unwritten`, `not yet`, `to ingest`, `backlog` or
    `TODO` records that the page has *not* been written, so it registers
    nothing: counting it would make the check green on precisely the omission
    it exists to catch. Those words are the contract; `graph-lint.py`
    reads every other section and skips these.
22. A role adaptation candidate meets the contract of "Role adaptations"
    above: required fields, one exact existing agent in `adapts`, none of the
    agent or lifecycle fields, empty `requires`, no `composes`, a body, one
    adaptation per role, and no `requires`, `composes` or `always_loads`
    reaching it by base id. `graph-lint.py` reads the rules from
    `docs/graph/agent_compose.py` beside it, and names a missing composer as
    a finding.

A machinery upgrade can install a rule this graph has never been linted
against, and a plant that was green the day before goes red on work nobody
asked it for. `--warn` is the staged window for that: it prints every finding
in full and exits 0, so the findings are visible while the plant closes them
and the check is never quietly weakened to buy the time. `grill-lint.py`
carries the same flag with the same meaning, so there is one adoption mode
across both linters. Run the plain form once the window closes; a plant that
leaves `--warn` in its gate has a gate that cannot fail.

```sh
python3 docs/graph/graph-lint.py            # lint
python3 docs/graph/graph-lint.py --warn     # report every finding, exit 0 (staged adoption)
python3 docs/graph/graph-lint.py --graph    # print the edges: `→` requires, `~>` composes
python3 docs/graph/graph-lint.py --plan "<task>"   # dry-run the router
```

## Anti-patterns

- **A node that `requires` everything** is a bulk read in disguise.
- **An expertise node that `composes` everything** is the same bulk read
  wearing a menu. If every child descends on every task, the children
  are carrying the family's words instead of their own.
- **A subsystem node that explains the language/framework** is doing the
  work of a `stack.*` node.
- **A node with no `owns`** is a link farm; delete it. A branch owns
  its menu (`<slug>.menu`, "Body"), so a menu with a "load when" per
  item is not one.
- **Filling an unknown with a guess**: write "not recorded" instead.
- **`closed` without evidence** is `hotfix` or `deferred` wearing a
  green badge.
